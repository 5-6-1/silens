//! One frame: window chrome, menus, body, status, and the resize zones.

use crate::*;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // A frame that panics must not end the session: report it and keep the
        // window alive so nothing typed is lost.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.frame_body(ui);
        }));
        if result.is_err() {
            self.notice_error("内部错误：这一帧被跳过（详情见 %TEMP%\\just-open-panic.log）");
        }
        // One line per start, right after the first frame has drawn.
        if !self.timed_first_frame {
            self.timed_first_frame = true;
            crate::timing("first frame");
        }
        // A link the renderer drew is a request: a document next to this one opens here, a web
        // link goes to the browser.
        for target in crate::app::links::drain(ui.ctx()) {
            match target {
                crate::app::links::Target::Web(url) => crate::app::links::open_web(&url),
                crate::app::links::Target::File(path) => self.follow_file_link(&path),
                crate::app::links::Target::Ignored => {}
            }
        }
    }
}

impl App {
    /// The frame body, separated so `ui` can catch a panic from it.
    pub(crate) fn frame_body(&mut self, ui: &mut egui::Ui) {
        // The only place the appearance is decided; drawing reads the snapshot.
        theme::begin_frame();
        // Anything a shell asked for is applied before this frame is drawn, so a command's
        // answer describes what the window shows right after it.
        self.drain_control();
        // eframe only paints when something asks it to, and an idle window asks nothing — so a
        // command that arrives while the window is quiet would wait for the next mouse move.
        if let Some(server) = self.control.as_ref() {
            server.readvertise();
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
        // Draw the frame anyway: eframe processes the command at the end of it, and returning
        // here left the window open with the request pending.
        if std::mem::take(&mut self.quit_requested) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let ctx = ui.ctx().clone();
        // A mode belongs to its tab: opening another file must not carry the
        // previous one's render/edit choice.
        if self.last_active != Some(self.active) {
            if let Some(previous) = self.last_active
                && let Some(state) = self.state.get_mut(previous)
            {
                state.mode = self.mode;
            }
            self.mode = self.state.get(self.active).map_or(Mode::Edit, |state| state.mode);
            // A file with no render configuration has no render side; a restored or stale mode
            // must not leave the tab showing a text view under the render side's name.
            self.ensure_side();
            self.last_active = Some(self.active);
        }
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = TOOLTIP_DELAY);
        let full = ctx.content_rect();
        ui.painter().rect_filled(full, 0.0, theme::chrome());
        // A hint stays visible until the reader clicks somewhere new.
        // (Clearing on any key event would erase it immediately, because the
        // key *release* arrives in the next frame.)
        if ctx.input(|input| input.pointer.any_pressed()) {
            self.notice = None;
        }
        // It also expires: a message from a command (or from a configuration switch) has no
        // click to dismiss it, and a stuck hint hides the caret position for the rest of the
        // session — which is exactly what made a configuration switch look like it did nothing.
        if self.notice_text() != self.notice_seen.as_deref() {
            self.notice_seen = self.notice_text().map(str::to_owned);
            self.notice_since = std::time::Instant::now();
        } else if self.notice.is_some()
            && self.notice_since.elapsed() > std::time::Duration::from_secs(6)
        {
            self.notice = None;
            self.notice_seen = None;
        }
        let trace = std::env::var_os("JUST_OPEN_TIMING").is_some();
        let phase = std::time::Instant::now();
        self.handle_keys(&ctx);
        let keys_ms = phase.elapsed().as_secs_f64() * 1000.0;
        let phase = std::time::Instant::now();
        self.watch_external_changes();
        let watch_ms = phase.elapsed().as_secs_f64() * 1000.0;
        let phase = std::time::Instant::now();
        self.snapshot_dirty();
        let snapshot_ms = phase.elapsed().as_secs_f64() * 1000.0;
        if trace && (keys_ms > 20.0 || watch_ms > 20.0 || snapshot_ms > 20.0) {
            eprintln!("[frame] keys={keys_ms:.1} watch={watch_ms:.1} snapshot={snapshot_ms:.1}");
        }
        // Closing the window with unsaved edits must ask first.
        if ctx.input(|input| input.viewport().close_requested())
            && self.pending.is_none()
            && self.any_dirty()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }

        // Row 1: caption (tabs + window buttons).
        let caption =
            egui::Rect::from_min_size(full.min, egui::vec2(full.width(), theme::CAPTION_H));
        let mut caption_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("caption"),
            egui::UiBuilder::new().max_rect(caption),
        );
        caption_ui.set_clip_rect(caption);
        self.caption(&mut caption_ui, &ctx);

        // Row 2: menus + render/edit switch.
        let menubar = egui::Rect::from_min_size(
            egui::pos2(full.left(), caption.bottom()),
            egui::vec2(full.width(), theme::MENUBAR_H),
        );
        let mut menu_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("menubar"),
            egui::UiBuilder::new().max_rect(menubar),
        );
        menu_ui.set_clip_rect(menubar);
        self.menu_bar(&mut menu_ui, &ctx);

        // Row 3 (optional): find / replace.
        let find_height = if self.find.open && !self.active_is_dir() { FIND_H } else { 0.0 };
        if find_height > 0.0 {
            let find_rect = egui::Rect::from_min_size(
                egui::pos2(full.left(), menubar.bottom()),
                egui::vec2(full.width(), find_height),
            );
            let mut find_ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::unique("findbar"),
                egui::UiBuilder::new().max_rect(find_rect),
            );
            find_ui.set_clip_rect(find_rect);
            self.find_bar(&mut find_ui);
            ui.painter().hline(
                find_rect.x_range(),
                find_rect.bottom(),
                egui::Stroke::new(1.0, theme::border()),
            );
        }

        // Row 4: body, row 5: status.
        let status = egui::Rect::from_min_size(
            egui::pos2(full.left(), full.bottom() - theme::STATUS_H),
            egui::vec2(full.width(), theme::STATUS_H),
        );
        ui.painter().rect_filled(status, 0.0, theme::chrome());
        ui.painter().hline(status.x_range(), status.top(), egui::Stroke::new(1.0, theme::border()));

        let mut body = egui::Rect::from_min_max(
            egui::pos2(full.left(), menubar.bottom() + find_height),
            egui::pos2(full.right(), status.top()),
        );
        ui.painter().rect_filled(body, 0.0, theme::card());

        // Sidebar: a resizable left panel holding the folder tree.
        if self.sidebar_open && self.sidebar_has_content() {
            let width = self.sidebar_width.clamp(140.0, 480.0);
            let side = egui::Rect::from_min_size(body.min, egui::vec2(width, body.height()));
            let mut side_ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::unique("sidebar"),
                egui::UiBuilder::new().max_rect(side),
            );
            side_ui.set_clip_rect(side);
            self.sidebar_ui(&mut side_ui, side);

            ui.painter().vline(
                side.right(),
                side.y_range(),
                egui::Stroke::new(1.0, theme::border()),
            );
            // Six points is invisible to the eye and awkward to hit at 200% scaling; ten
            // with a resize cursor is what every sidebar does.
            let handle = egui::Rect::from_min_max(
                egui::pos2(side.right() - 5.0, body.top()),
                egui::pos2(side.right() + 5.0, body.bottom()),
            );
            let response =
                ui.interact(handle, egui::Id::unique("sidebar-resize"), egui::Sense::drag());
            if response.hovered() || response.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if response.dragged() {
                self.sidebar_width =
                    (self.sidebar_width + response.drag_delta().x).clamp(140.0, 480.0);
            }
            if response.drag_stopped() {
                self.persist();
            }
            body = egui::Rect::from_min_max(egui::pos2(side.right() + 1.0, body.top()), body.max);
        }
        let mut body_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("body"),
            egui::UiBuilder::new().max_rect(body.shrink2(egui::vec2(2.0, 6.0))),
        );
        body_ui.set_clip_rect(body);
        let phase = std::time::Instant::now();
        self.body(&mut body_ui, &ctx);
        let body_ms = phase.elapsed().as_secs_f64() * 1000.0;
        if trace && body_ms > 20.0 {
            eprintln!("[frame] body={body_ms:.1}");
        }
        self.typography_panel(&ctx);
        self.font_picker(&ctx);
        if std::mem::take(&mut self.fonts_dirty) {
            self.rebuild_fonts(&ctx);
        }
        if std::mem::take(&mut self.typography_changed) {
            self.persist();
        }
        self.conflict_banner(ui, body);
        self.outline_panel(ui, body);

        let (left_text, right_text) = self.status_text();
        let mut status_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("status"),
            egui::UiBuilder::new()
                .max_rect(status.shrink2(egui::vec2(10.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        status_ui.set_clip_rect(status);
        // A failure reads red, a note stays grey; the level is also what `--cmd` reports.
        let colour = match self.notice_level() {
            Some(crate::app::notice::Level::Error) => theme::error(),
            _ => theme::text3(),
        };
        status_ui.label(egui::RichText::new(left_text).size(11.5).color(colour));
        status_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Two pills the reader can click: the line ending and the
            // configuration of the side that is showing.
            let eol_label = if self.active_uses_crlf() { "CRLF" } else { "LF" };
            if ui
                .add(egui::Button::new(egui::RichText::new(eol_label).size(10.5)).frame(false))
                .on_hover_text("点击切换换行符")
                .clicked()
            {
                self.toggle_line_endings();
            }
            let config_name = CONFIGURES[self.resolved_config()].name();
            if ui
                .add(egui::Button::new(egui::RichText::new(config_name).size(10.5)).frame(false))
                .on_hover_text("点击切换到下一个适用配置")
                .clicked()
            {
                self.cycle_config();
            }
            ui.label(egui::RichText::new(right_text).size(11.5).color(theme::text3()));
        });

        self.overlays(&ctx);
        self.resize_zones(ui, &ctx, full);
    }

    /// Eight invisible drag zones on the window border. A frameless window has
    /// no system resize border, so these forward to `BeginResize`.
    /// Eight invisible drag zones on the window border.
    ///
    /// A frameless window has no system resize border, and asking the platform to
    /// enter its resize loop (`BeginResize`) is not honoured here, so the zones
    /// adjust the inner size themselves from the per-frame pointer delta.
    pub(crate) fn resize_zones(&mut self, ui: &egui::Ui, ctx: &egui::Context, full: egui::Rect) {
        const B: f32 = 8.0;
        const MIN: egui::Vec2 = egui::vec2(480.0, 320.0);

        // (west, north, east, south) per zone.
        let sides = [
            (false, true, false, false),
            (false, false, false, true),
            (true, false, false, false),
            (false, false, true, false),
            (true, true, false, false),
            (false, true, true, false),
            (true, false, false, true),
            (false, false, true, true),
        ];
        let zones = [
            egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + B)),
            egui::Rect::from_min_max(egui::pos2(full.min.x, full.max.y - B), full.max),
            egui::Rect::from_min_max(full.min, egui::pos2(full.min.x + B, full.max.y)),
            egui::Rect::from_min_max(egui::pos2(full.max.x - B, full.min.y), full.max),
            egui::Rect::from_min_max(full.min, full.min + egui::vec2(B, B)),
            egui::Rect::from_min_max(
                egui::pos2(full.max.x - B, full.min.y),
                egui::pos2(full.max.x, full.min.y + B),
            ),
            egui::Rect::from_min_max(
                egui::pos2(full.min.x, full.max.y - B),
                egui::pos2(full.min.x + B, full.max.y),
            ),
            egui::Rect::from_min_max(egui::pos2(full.max.x - B, full.max.y - B), full.max),
        ];

        for (index, (sides, zone)) in sides.into_iter().zip(zones).enumerate() {
            let response =
                ui.interact(zone, egui::Id::unique(("resize-zone", index)), egui::Sense::drag());
            if response.hovered() {
                ctx.set_cursor_icon(resize_cursor(sides));
            }
            // Hand the drag to the platform the moment it starts: it owns the
            // arithmetic, keeps the opposite edge anchored and respects the
            // screen's minimum size.
            if response.drag_started() || response.clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(resize_direction(sides)));
            }
        }
        let _ = MIN;
    }
}
/// Which native resize a zone asks for.
pub(crate) fn resize_direction(
    (west, north, east, south): (bool, bool, bool, bool),
) -> egui::viewport::ResizeDirection {
    use egui::viewport::ResizeDirection as Dir;
    match (west, north, east, south) {
        (true, true, ..) => Dir::NorthWest,
        (_, true, true, _) => Dir::NorthEast,
        (true, _, _, true) => Dir::SouthWest,
        (_, _, true, true) => Dir::SouthEast,
        (true, ..) => Dir::West,
        (_, true, ..) => Dir::North,
        (_, _, true, _) => Dir::East,
        _ => Dir::South,
    }
}

/// Pointer icon for a resize edge or corner.
fn resize_cursor((west, north, east, south): (bool, bool, bool, bool)) -> egui::CursorIcon {
    use egui::CursorIcon as Icon;
    match (west || east, north || south) {
        (true, true) if (west && north) || (east && south) => Icon::ResizeNwSe,
        (true, true) => Icon::ResizeNeSw,
        (true, false) => Icon::ResizeHorizontal,
        _ => Icon::ResizeVertical,
    }
}
