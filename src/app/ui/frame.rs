//! One frame: window chrome, menus, body, status, and the resize zones.

use crate::*;

// The eframe shell (the entry point and the window properties) lives next to the drawing loop.
mod shell;

impl App {
    /// The active configuration's own floating layers, and whether one of them is a modal.
    ///
    /// The shell knows neither the cards nor who draws them: it asks the active tab's
    /// configuration, which owns them, and keeps its own layers for last.
    fn configuration_overlays(&mut self, ctx: &egui::Context) -> bool {
        if self.tabs.is_empty() {
            return false;
        }
        let configuration = CONFIGURES[self.resolved_config()];
        configuration.overlays(ctx, self)
    }

    pub(crate) fn frame_body(&mut self, ui: &mut egui::Ui) {
        theme::begin_frame();
        // A stall is a gap between frames, so it is noted before anything else in the frame runs.
        let (held, size) = ui.ctx().input(|input| {
            let size = input.viewport().inner_rect.map_or(egui::Vec2::ZERO, |rect| rect.size());
            (input.pointer.any_down(), size)
        });
        self.stalls.note(held, size);
        // The heartbeat asks a different question: while a resize keeps asking for frames, does
        // the UI thread keep reaching them, and does a second thread stay alive meanwhile?
        self.watch.tick(size.x, size.y);
        // A command changed something on the server's thread: the window has to be told, or it
        // keeps the pixels from before the command.
        if self.drain_control(ui.ctx()) {
            ui.ctx().request_repaint();
        }
        if super::control_keys::feed(self, ui.ctx()) {
            ui.ctx().request_repaint();
        }
        // eframe only paints when something asks it to. The control server wakes the window
        // itself when a command arrives, so an idle window no longer asks for frames at all —
        // which is what kept every core busy when the software renderer was in use.
        if let Some(server) = self.control.as_ref() {
            server.readvertise();
            server.wake_with(ui.ctx());
        }
        if self.poll_big_loads() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        }
        if self.poll_hash_jobs() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
        // Unsaved text outlives the window: a dirty tab is written beside its file every few
        // seconds, so a crash costs at most that much typing.
        self.backup_dirty(ui.ctx());
        // Draw the frame anyway: eframe processes the command at the end of it, and returning
        // here left the window open with the request pending.
        if std::mem::take(&mut self.quit_requested) {
            // One last backup pass, throttle lifted: quitting is the last chance to keep an edit
            // made in the past few seconds.
            self.backup_force();
            // The places are the last thing the reader leaves behind: a file closed by quitting
            // keeps the fold it was folded at only if this runs before the window goes away.
            self.remember_places();
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let ctx = ui.ctx().clone();
        if self.last_active != Some(self.active) {
            if let Some(previous) = self.last_active
                && let Some(state) = self.state.get_mut(previous)
            {
                state.file.mode = self.mode;
            }
            self.mode = self.state.get(self.active).map_or(Mode::Edit, |state| state.file.mode);
            // A stale mode must not leave the tab showing a text view under a renderer's name.
            self.ensure_side();
            self.last_active = Some(self.active);
            // A big file that is only being looked at now still wants to be read: the ask died
            // with the tab it was made for, so switching tabs re-asks for the one in front.
            self.want_load(self.active);
        }
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = TOOLTIP_DELAY);
        let full = ctx.content_rect();
        ui.painter().rect_filled(full, 0.0, theme::band());
        // A message stays until the reader clicks; clearing on key release erased it at once.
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
        self.backup_dirty(&ctx);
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

        // Row 3: body, row 4: the prompt line, row 5: the status strip. A query is typed into the
        // row above the readout — hx's own prompt sits at the bottom, but a reader here types in
        // the line above and reads the facts below it. The two are separated by a gap so they do
        // not read as one bar. The find card floats over the body rather than taking a row.
        let status = egui::Rect::from_min_size(
            egui::pos2(full.left(), full.bottom() - theme::STATUS_H),
            egui::vec2(full.width(), theme::STATUS_H),
        );
        let prompt = egui::Rect::from_min_size(
            egui::pos2(full.left(), status.top() - theme::PROMPT_GAP - theme::PROMPT_H),
            egui::vec2(full.width(), theme::PROMPT_H),
        );
        // Only helix mode has a prompt row: the ordinary editor never types there, and reserving
        // it left a blank band under the text.
        let helixing = self.settings.key_mode == crate::settings::KeyMode::Helix;
        crate::configure::plain::strip::paint_bars(
            ui.painter(),
            status,
            helixing.then_some(prompt),
        );

        let mut body = egui::Rect::from_min_max(
            egui::pos2(full.left(), menubar.bottom()),
            egui::pos2(
                full.right(),
                if helixing { prompt.top() - theme::PROMPT_GAP } else { status.top() },
            ),
        );
        ui.painter().rect_filled(body, 0.0, theme::surface(theme::Surface::Lowest));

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
        // The order a frame is built in: the configuration's own floating layers first, then its
        // body, then the shell's layers below. A configuration that raises a modal keeps the body
        // out of the way — and that is the only thing the shell needs to know about it.
        let modal = self.configuration_overlays(&ctx);
        if !modal {
            self.body(&mut body_ui, &ctx);
        }
        let body_ms = phase.elapsed().as_secs_f64() * 1000.0;
        if trace && body_ms > 20.0 {
            eprintln!("[frame] body={body_ms:.1}");
        }
        // The find card floats over the page, so it is drawn after the text it sits on.
        self.find_bar(&ctx, body);
        self.typography_panel(&ctx);
        self.font_picker(&ctx);
        if std::mem::take(&mut self.fonts_dirty) {
            self.rebuild_fonts(&ctx);
        }
        if std::mem::take(&mut self.theme_pending) {
            theme::use_theme(&ctx, &self.settings.theme);
        }
        if std::mem::take(&mut self.typography_changed) {
            self.persist();
        }
        self.conflict_banner(ui, body);
        self.outline_panel(ui, body);
        self.notice_panel(ui, body);
        self.busy_overlay(ui, body);
        if self.busy().is_some() {
            // The arc has to turn, and a progress bar has to creep, without the pointer moving.
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
        self.start_a_pending_load(&ctx);
        self.status_strip(&ctx, status);
        self.hints_strip(&ctx, prompt);

        self.overlays(&ctx);
        self.resize_zones(ui, &ctx, full);
        // The last word on the pointer: a pass that skipped the body still has to keep the I-beam
        // while a selection is dragged, or the cursor blinks between passes (m17923).
        if crate::configure::plain::dragging_text(&ctx) {
            ctx.set_cursor_icon(egui::CursorIcon::Text);
        }
    }

    /// no system resize border, so these forward to `BeginResize`.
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
