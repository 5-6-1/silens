//! The eframe shell: the one entry point eframe calls, and the window properties it owns.
//!
//! Split from `frame.rs` because the window system asks for two things the drawing loop does not
//! need to know about: the Mica backdrop (a window property, asked once) and the colour painted
//! before the first shape.

use crate::i18n;
use crate::*;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // The window's borders belong to the window manager again, so a drag never asks this loop
        // to resize the window from inside a frame.
        self.own_edges(frame);
        // Mica is a window property, so it is asked for once, from the frame that owns the window.
        self.ask_for_mica(frame, ui.ctx());
        let native_normal =
            frame.winit_window().and_then(|window| crate::app::view::window_size::ordinary(window));
        super::super::viewport_watch::note(self, ui.ctx(), native_normal);
        self.frames.begin();
        let started = std::time::Instant::now();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.frame_body(ui);
        }));
        self.frames.end();
        // What this frame itself took, and what eframe says the previous one cost: a stall whose
        // `ui` is small and whose `outside` is seconds was not our drawing.
        let ui_ms = started.elapsed().as_secs_f32() * 1000.0;
        let cpu_ms = frame.info().cpu_usage.map(|used| used * 1000.0);
        self.stalls.leave(ui_ms, cpu_ms);
        // The last frame's real cost: a resize that cannot keep up is what the spinner is for.
        self.frame_ms = ui_ms;
        if result.is_err() {
            self.notice_error(i18n::t("frame-skipped"));
        }
        if !self.timed_first_frame {
            self.timed_first_frame = true;
            crate::timing("first frame");
            // The window is created hidden so a reader never watches an empty frame while the
            // first one is laid out; this is the moment it has something to show.
            if std::mem::take(&mut self.hidden_until_painted) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(true));
            }
        }
        for target in crate::app::links::drain(ui.ctx()) {
            match target {
                crate::app::links::Target::Web(url) => crate::app::links::open_web(&url),
                crate::app::links::Target::File(path) => self.follow_file_link(&path),
                crate::app::links::Target::Ignored => {}
            }
        }
    }

    /// What the window paints before the first shape: the paper, or nothing when the desktop
    /// backdrop is supposed to show through the bands.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if theme::mica() {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            let paper = theme::surface(theme::Surface::Lowest);
            [
                f32::from(paper.r()) / 255.0,
                f32::from(paper.g()) / 255.0,
                f32::from(paper.b()) / 255.0,
                1.0,
            ]
        }
    }
}

impl App {
    /// Ask the window manager to own the resize borders, once.
    fn own_edges(&self, frame: &eframe::Frame) {
        let trace = std::env::var_os("JUST_OPEN_EDGES_LOG").is_some();
        let log = |line: String| {
            if trace {
                use std::io::Write;
                let path = std::env::temp_dir().join("edges.log");
                if let Ok(mut file) =
                    std::fs::OpenOptions::new().create(true).append(true).open(path)
                {
                    let _ = writeln!(file, "{line}");
                }
            }
        };
        let Some(window) = frame.winit_window() else {
            log("[edges] no winit window".to_owned());
            return;
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = window.window_handle() else {
            log("[edges] no window handle".to_owned());
            return;
        };
        log(format!("[edges] handle {:?}", handle.as_raw()));
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            crate::text::window_edges::install(win32.hwnd.get());
            log(format!("[edges] asked to install on {:#x}", win32.hwnd.get()));
        }
    }

    /// Ask DWM for Mica once, if the settings want it. A refusal leaves the opaque look alone.
    fn ask_for_mica(&self, frame: &eframe::Frame, ctx: &egui::Context) {
        if !self.settings.mica {
            return;
        }
        let Some(window) = frame.winit_window() else {
            return;
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = window.window_handle() else {
            return;
        };
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            theme::enable_mica(win32.hwnd.get(), theme::is_dark());
            // The bands change colour the moment DWM accepts, so the next frame must be drawn
            // again even if nothing else moved.
            ctx.request_repaint();
        }
    }
}
