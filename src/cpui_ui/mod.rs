//! The CPUI frontend being built beside the shipped eframe shell.
//!
//! `SILENS_UI=cpui` starts this shell instead of running eframe; everything else in the process
//! (document model, settings, LSP host, backups) is the existing `App`.

mod shell;
mod theme;

use cpui::{Ui, Window};

/// Whether this process was asked to start the CPUI shell.
pub(crate) fn enabled() -> bool {
    std::env::var_os("SILENS_UI").is_some_and(|value| value.to_str() == Some("cpui"))
}

/// Runs the CPUI window on the main thread until the last window closes.
pub(crate) fn run(app: crate::App) {
    if let Err(error) = cpui::run(shell::options(), CpuiApp { app }) {
        eprintln!("cpui: {error}");
    }
}

/// Bridges CPUI's `App` callbacks onto silens's existing application object.
pub(crate) struct CpuiApp {
    pub(crate) app: crate::App,
}

impl cpui::App for CpuiApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        shell::ui(self, ui);
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.app.lsp.shutdown();
        self.app.backup_force();
        self.app.persist();
        true
    }
}
