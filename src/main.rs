use configure::{CONFIGURES, Mode, PLAIN_CONFIG, Render};
mod action;
mod app;
use app::text_util::{text_hash, type_colour};
use app::{QuickOpen, sidebar::Sidebar};
mod command;
mod configure;
mod control;
mod layers;
pub(crate) use just_open::encoding;
pub(crate) mod highlight;
pub(crate) mod highlight_overlay;
mod mcp;
mod mcp_json;
mod mcp_subscribe;
mod mcp_tools;
mod pack;
mod renderer;
mod settings;
mod settings_keys;
mod setup;
mod snapshot;
mod syntax_packs;
pub(crate) use snapshot::Snapshot;
pub(crate) mod theme;

use just_open::types::document::{Data, Document, Source, Ty};
use just_open::types::kind::Kind;
use std::path::PathBuf;

/// First window size; one layout of this costs ~50 ms.
const WINDOW_BYTES: usize = 64 * 1024;

/// Pointer rest before a tab shows its full path.
const TOOLTIP_DELAY: f32 = 0.6;
/// Height of the find row when it is open.
const FIND_H: f32 = 40.0;
/// Bytes added each time the reader scrolls past the end of a huge file.
const CHUNK_BYTES: usize = 4 * 1024 * 1024;
/// Above this the status bar warns that edits are slow; editing still works.
const MAX_EDIT_BYTES: usize = 8 * 1024 * 1024;
const MAX_LOADED_BYTES: u64 = 128 * 1024 * 1024;
/// Above this a file opens read-only; an edit costs the same at any size.
pub(crate) const READ_ONLY_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy)]
enum Pending {
    CloseTab(usize),
    Quit,
}

pub(crate) use action::Action;
pub(crate) use app::find_state::FindState;
pub(crate) use app::tab_state::{TabEdit, TabFile, TabState, TabView};

pub(crate) struct App {
    pub(crate) quick: Option<QuickOpen>,
    /// When the last crash snapshot was written.
    pub(crate) last_recovery: Option<std::time::Instant>,
    pub(crate) tabs: Vec<Document>,
    pub(crate) state: Vec<TabState>,
    pub(crate) active: usize,
    pub(crate) mode: Mode,
    pub(crate) last_active: Option<usize>,
    pub(crate) config_values: Vec<configure::ParameterValues>,
    pub(crate) find_advance: (u64, i32),
    pub(crate) mappings: configure::Mappings,
    pub(crate) render: Option<Box<dyn Render>>,
    pub(crate) focus_editor: bool,
    pub(crate) notice_since: std::time::Instant,
    pub(crate) notice_seen: Option<String>,
    pub(crate) show_config: bool,
    pub(crate) control: Option<control::Server>,
    pub(crate) quit_requested: bool,
    pub(crate) show_typography: bool,
    pub(crate) typography_changed: bool,
    pub(crate) font_file: Option<String>,
    /// Set when the font stack must be rebuilt (a new face was chosen).
    pub(crate) fonts_dirty: bool,
    pub(crate) show_font_picker: bool,
    pub(crate) font_query: String,
    pub(crate) sidebar_open: bool,
    pub(crate) sidebar_width: f32,
    pub(crate) sidebar: Option<Sidebar>,
    pub(crate) last_extend: Option<(usize, u64)>,
    pub(crate) next_gen: u64,
    pub(crate) last_watch: Option<std::time::Instant>,
    pub(crate) conflicts: std::collections::BTreeSet<usize>,
    pub(crate) loads: Vec<crate::app::big_load::BigLoad>,
    /// When a big file was opened, and thus when the whole-file read may start: not before the
    /// first screen has had a moment to appear, because the read competes with that paint.
    /// The read-only banner's chip: which tab and since when (not a message).
    pub(crate) chip: Option<(usize, std::time::Instant)>,
    pub(crate) notice_shown: std::collections::BTreeSet<usize>,
    pub(crate) outline_open: bool,
    /// Tab being renamed in place: (index, buffer).
    pub(crate) renaming: Option<(usize, String)>,
    /// Whether the rename field grabbed focus already.
    pub(crate) rename_focused: bool,
    /// Close that is waiting for the unsaved-changes answer.
    pub(crate) pending: Option<Pending>,
    pub(crate) timed_first_frame: bool,
    /// Frame clock, running only when `JUST_OPEN_FRAMES` names a file.
    pub(crate) frames: crate::app::perf::Frames,
    /// How long the last frame really took, in milliseconds: a resize the view cannot keep up
    /// with shows the busy arc, one that stays smooth shows nothing.
    pub(crate) frame_ms: f32,
    /// The window size seen last frame, and the count since the last report (see
    /// `App::note_viewport_size`).
    pub(crate) viewport_size: Option<(u32, u32)>,
    pub(crate) resizes: u32,
    pub(crate) resize_since: Option<std::time::Instant>,
    /// The one message channel: what the status bar shows and what `--cmd` answers.
    pub(crate) notice: Option<crate::app::notice::Notice>,
    /// The same messages kept, so one that scrolled away can be read again.
    pub(crate) notices: app::notice_log::NoticeLog,
    /// When the last message arrived, so the strip can let go of it.
    pub(crate) notice_at: std::time::Instant,
    /// A theme chosen without a context in hand; the frame applies it.
    pub(crate) theme_pending: bool,
    pub(crate) show_shortcuts: bool,
    pub(crate) show_about: bool,
    pub(crate) cache: configure::Cache,
    pub(crate) settings: settings::Settings,
    /// Where each file was left last time, so a reopened file lands there.
    pub(crate) places: app::places::Places,
    /// The rows the 文件 → 最近打开 menu drew this frame, so a pick can name one.
    pub(crate) recent_menu: Vec<String>,
    pub(crate) find: FindState,
    pub(crate) goto_open: bool,
    pub(crate) goto_line: String,
    pub(crate) goto_focus: bool,
    pub(crate) browser_find: bool,
}

impl App {
    fn new() -> Self {
        let settings = settings::Settings::load();
        // Pick the palette the user asked for (or the system's) before any frame.
        theme::set_dark(match settings.theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => !theme::system_prefers_light(),
        });
        // Saved typography is per configuration, so it is applied to the values table
        // rather than to a global size.
        let mut config_values = app::startup::config_defaults();
        app::startup::apply_saved_typography(&mut config_values, &settings);
        // User mappings come last: an explicit `log.size = 14` beats a saved default.
        let mappings = app::startup::load_mappings();
        app::startup::apply_mapping_values(&mut config_values, &mappings);
        // A development affordance: open a sheet directly, for screenshots and for
        // checking a face without hunting through the menu.
        let panel = std::env::var("JUST_OPEN_PANEL").unwrap_or_default();
        let (show_typography, show_font_picker) =
            (panel == "typography" || panel == "fonts", panel == "fonts");
        let show_config = panel == "config";
        Self {
            tabs: Vec::new(),
            quick: None,
            last_recovery: None,
            state: Vec::new(),
            active: 0,
            mode: Mode::Edit,
            last_active: None,
            mappings,
            find_advance: (0, 0),
            config_values,
            render: None,
            focus_editor: true,
            notice_since: std::time::Instant::now(),
            notice_seen: None,
            show_typography,
            show_config,
            control: control::start(),
            quit_requested: false,
            typography_changed: false,
            font_file: settings.font_file.clone(),
            fonts_dirty: false,
            show_font_picker,
            font_query: String::new(),
            sidebar_open: settings.sidebar_open,
            sidebar_width: settings.sidebar_width,
            sidebar: None,
            last_extend: None,
            next_gen: 1,
            last_watch: None,
            conflicts: std::collections::BTreeSet::new(),
            chip: None,
            loads: Vec::new(),
            notice_shown: std::collections::BTreeSet::new(),
            outline_open: false,
            renaming: None,
            rename_focused: false,
            pending: None,
            notice: None,
            notices: app::notice_log::NoticeLog::default(),
            notice_at: std::time::Instant::now(),
            theme_pending: false,
            timed_first_frame: false,
            frames: crate::app::perf::Frames::new(),
            frame_ms: 0.0,
            viewport_size: None,
            resizes: 0,
            resize_since: None,
            show_shortcuts: false,
            show_about: false,
            cache: configure::Cache::default(),
            places: crate::app::places::Places::load(),
            recent_menu: Vec::new(),
            settings,
            find: FindState::with_probe_query(),
            goto_open: false,
            goto_line: String::new(),
            goto_focus: false,
            browser_find: false,
        }
    }
}

impl App {}

impl App {}

/// Process start, for the timing lines below.
pub(crate) static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Milliseconds since [`START`].
pub(crate) fn millis_since_start() -> f64 {
    START.get().map_or(0.0, |start| start.elapsed().as_secs_f64() * 1000.0)
}

pub(crate) fn timing(what: &str) {
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        eprintln!("[timing] {what}: {:.1} ms", millis_since_start());
    }
}

fn main() -> eframe::Result {
    // Wall clock from process start, printed by the open path and the first frame when
    // `JUST_OPEN_TIMING` is set: the only way to tell a slow file from a slow start.
    let _ = START.set(std::time::Instant::now());
    control::run_if_requested();
    if std::env::args().any(|argument| argument == "--mcp") {
        mcp::serve();
        return Ok(());
    }
    // `--setup`: the same exe, one window, choosing which packs beside it to mount.
    if std::env::args().any(|argument| argument == "--setup") {
        return setup::run();
    }
    // Stage 0: numbers before features. Without a window, no GL context is needed.
    if app::bench::run_if_requested() {
        return Ok(());
    }
    // A deterministic search check, for verifying the whole-document path.
    if app::probe::run_if_requested() {
        return Ok(());
    }
    app::startup::install_panic_log();
    let mut app = App::new();
    // Startup order: an explicit path, else the previous session, else the
    // last address. Restoring first would open duplicates of the same file.
    let startup = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(path) = startup {
        app.open(path);
    } else if !app.settings.session.is_empty() {
        app.restore_session();
    } else if let Some(last) = app.settings.last_path.clone() {
        app.open(last);
    }
    app.restore_recovery();

    // Read before the app moves into the closure: a failed OpenGL launch falls back to D3D12.
    let may_fall_back = renderer::may_fall_back(&app.settings);
    let options = renderer::native_options(&app.settings);
    let result = eframe::run_native(
        "just-open",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            app::fonts::install_fonts(&cc.egui_ctx, app::fonts::chosen_face().as_deref());
            // Markdown images go through egui's image loaders; without this call every
            // `![](…)` stays blank no matter what the renderer asks for.
            egui_extras::install_image_loaders(&cc.egui_ctx);
            // A software adapter fills every pixel on the CPU, which a failed display driver
            // leaves as the only option. Nothing here can make that fast; say so, so a slow
            // window is not mistaken for a broken one.
            if renderer::on_software() {
                app.notice_info("显卡驱动不可用，正以软件渲染运行；重启后恢复硬件加速");
            }
            Ok(Box::new(app))
        }),
    );
    let Err(error) = &result else {
        return result;
    };
    if may_fall_back && renderer::no_context(error) {
        renderer::remember_glow();
        match renderer::relaunch() {
            Ok(()) => {
                eprintln!("这个后端打不开窗口，已改用 OpenGL 后端重新打开。");
                return Ok(());
            }
            Err(reason) => eprintln!("改用 OpenGL 后端失败：{reason}"),
        }
    }
    app::startup::explain_launch_failure(error);
    result
}
#[cfg(test)]
#[path = "key_tests.rs"]
mod key_tests;

#[cfg(test)]
#[path = "gui_tests.rs"]
mod gui_tests;

#[cfg(test)]
#[path = "limits_tests.rs"]
mod limits_tests;
