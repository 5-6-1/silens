//! The installer the exe runs as when asked: which of the packs beside it should be mounted.
//!
//! It writes one thing — the `mount` list in the reader's settings file — and nothing else. The
//! files themselves are not copied: packs beside the exe are read where they are, so uninstalling
//! the editor cannot leave stale copies behind.

use crate::settings::Settings;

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
            ui.heading("选择要挂载的预设");
            ui.label("打勾的配置会写进你的设置文件的 mount 列表，下次启动就生效。");
            ui.add_space(8.0);
            if self.offers.is_empty() {
                ui.weak("（旁边没有预设。把 .conf 放进 exe 旁边的 packs 目录，就会出现在这里。）");
            }
            for offer in &mut self.offers {
                ui.horizontal(|ui| {
                    // A box we draw ourselves: egui's checkbox takes its colours from a widget
                    // style this window does not set, and on a dark theme it was a black square
                    // on a black panel.
                    let tick = if offer.mounted { "☑" } else { "☐" };
                    if ui
                        .selectable_label(offer.mounted, format!("{tick} {}", offer.name))
                        .clicked()
                    {
                        offer.mounted = !offer.mounted;
                    }
                    if offer.shipped {
                        ui.weak("随程序提供");
                    } else {
                        ui.weak("自己写的");
                    }
                    if !offer.about.is_empty() {
                        ui.label(&offer.about);
                    }
                });
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("保存").clicked() {
                    self.save(&ctx);
                }
                if ui.button("取消").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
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
