//! The installer the exe runs as when asked: which of the packs beside it should be mounted.
//!
//! It writes one thing — the `mount` list in the reader's settings file — and nothing else. The
//! files themselves are not copied: packs beside the exe are read where they are, so uninstalling
//! the editor cannot leave stale copies behind.

use crate::settings::Settings;
use crate::theme;

/// One offer: a pack beside the exe (or one the reader wrote), and whether it is mounted now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offer {
    pub name: String,
    pub about: String,
    pub shipped: bool,
    pub mounted: bool,
}

/// The offers to show, from what is on disk right now.
pub(crate) fn offers(settings: &Settings) -> Vec<Offer> {
    crate::layers::all()
        .into_iter()
        .map(|profile| Offer {
            mounted: settings.mount.contains(&profile.name),
            name: profile.name,
            about: profile.about,
            shipped: profile.shipped,
        })
        .collect()
}

/// The names to mount, in the order they should apply: what is already mounted keeps its place,
/// anything newly ticked goes on the end (so it wins over what it overlaps).
pub(crate) fn mount_list(settings: &Settings, offers: &[Offer]) -> Vec<String> {
    let mut list: Vec<String> = settings
        .mount
        .iter()
        .filter(|name| offers.iter().any(|offer| offer.name == **name && offer.mounted))
        .cloned()
        .collect();
    for offer in offers.iter().filter(|offer| offer.mounted) {
        if !list.contains(&offer.name) {
            list.push(offer.name.clone());
        }
    }
    list
}

struct Window {
    offers: Vec<Offer>,
    settings: Settings,
    wrote: bool,
}

impl Window {
    fn new() -> Self {
        let settings = Settings::load();
        let offers = offers(&settings);
        Self { offers, settings, wrote: false }
    }

    /// Write the ticked offers, whatever they are.
    ///
    /// It used to write only when the list differed from the one it had just read, and the
    /// checkbox it read was drawn in the theme's own colours — nearly invisible on the dark
    /// themes, so a reader could tick nothing, press 保存, and be told nothing happened.
    fn save(&mut self, ctx: &egui::Context) {
        self.write();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Remember the ticks without needing a window, so the writing itself can be tested.
    fn write(&mut self) {
        self.settings.mount = mount_list(&self.settings, &self.offers);
        self.settings.save();
        self.wrote = true;
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            // The installer is a form, but it is still this product: the same mark, the same paper,
            // a card that holds the offers, and a button that looks like the editor's own. The first
            // version pinned plain widgets into the top-left corner of an empty panel, which read as
            // a different program — no icon, no card, nothing in common with the window it configures.
            let width = 520.0_f32.min((ui.available_width() - 32.0).max(320.0));
            let left = ((ui.available_width() - width) * 0.5).max(16.0);
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.add_space(left);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    header(ui);
                    ui.add_space(14.0);
                    offers_card(ui, &mut self.offers);
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if primary(ui, "保存")
                            || ui.input(|input| input.key_pressed(egui::Key::Enter))
                        {
                            self.save(&ctx);
                        }
                        ui.add_space(8.0);
                        if ui.button("取消").clicked()
                            || ui.input(|input| input.key_pressed(egui::Key::Escape))
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("写进设置文件的 mount 列表，下次启动生效")
                                    .size(11.0)
                                    .color(theme::text3()),
                            );
                        });
                    });
                });
            });
        });
    }
}

/// The product mark and what this window is for.
fn header(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
        theme::paint_chip(ui.painter(), mark, theme::accent());
        ui.painter().text(
            mark.center(),
            egui::Align2::CENTER_CENTER,
            "J",
            egui::FontId::proportional(17.0),
            theme::card(),
        );
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("预设").size(17.0).color(theme::text()));
            ui.label(
                egui::RichText::new("打勾的预设会挂载，取消打勾就卸下；它们不会被复制进程序目录。")
                    .size(11.5)
                    .color(theme::text2()),
            );
        });
    });
}

/// The offers, on a card, one row each.
fn offers_card(ui: &mut egui::Ui, offers: &mut [Offer]) {
    egui::Frame::new()
        .fill(theme::card())
        .stroke(egui::Stroke::new(1.0, theme::border()))
        .corner_radius(theme::radius_md())
        .inner_margin(egui::Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if offers.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "旁边没有预设。把 .conf 放进 exe 旁边的 packs 目录，就会出现在这里。",
                    )
                    .size(12.0)
                    .color(theme::text3()),
                );
                return;
            }
            for (index, offer) in offers.iter_mut().enumerate() {
                if index > 0 {
                    ui.add_space(2.0);
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    // A box we draw ourselves: egui's checkbox takes its colours from a widget
                    // style this window does not set, and on a dark theme it was a black square
                    // on a black panel.
                    let tick = if offer.mounted { "☑" } else { "☐" };
                    if ui
                        .selectable_label(
                            offer.mounted,
                            egui::RichText::new(format!("{tick}  {}", offer.name)).size(13.0),
                        )
                        .clicked()
                    {
                        offer.mounted = !offer.mounted;
                    }
                    let tag = if offer.shipped { "随程序提供" } else { "自己写的" };
                    ui.label(egui::RichText::new(tag).size(10.5).color(theme::text3()));
                    if !offer.about.is_empty() {
                        ui.label(
                            egui::RichText::new(&offer.about).size(11.5).color(theme::text2()),
                        );
                    }
                });
            }
        });
}

/// The one button that finishes the job, in the window's own accent.
fn primary(ui: &mut egui::Ui, text: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(76.0, 26.0), egui::Sense::click());
    let (fill, ink) = if response.hovered() {
        (theme::accent_soft(), theme::text())
    } else {
        (theme::accent(), theme::card())
    };
    ui.painter().rect_filled(rect, theme::radius_sm(), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(13.0),
        ink,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// Run the installer window and return once it closes.
pub(crate) fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 420.0])
            .with_min_inner_size([380.0, 260.0])
            .with_title("just-open · 配置"),
        ..Default::default()
    };
    eframe::run_native("just-open", options, Box::new(|cc| Ok(Box::new(with_theme(cc)))))
}

fn with_theme(cc: &eframe::CreationContext<'_>) -> Window {
    // The window speaks Chinese, so it needs the same font the editor uses.
    crate::app::fonts::install_fonts(&cc.egui_ctx, crate::app::fonts::chosen_face().as_deref());
    crate::theme::apply(&cc.egui_ctx);
    Window::new()
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod setup_tests;
