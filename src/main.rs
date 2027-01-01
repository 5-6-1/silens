use configure::{CONFIGURES, Mode, PLAIN_CONFIG, configure};
#[path = "runtime/action.rs"]
mod action;
mod app;
use app::text_util::{text_hash, type_colour};
use app::{QuickOpen, sidebar::Sidebar};
#[path = "runtime/command.rs"]
mod command;
mod configure;
#[path = "runtime/console.rs"]
mod console;
#[path = "runtime/control.rs"]
mod control;
mod doc_model;
mod fold_op;
mod folds;
#[path = "runtime/geometry/mod.rs"]
mod geometry;
mod i18n;
mod job;
mod lsp;
mod mapped;
mod text;
mod text_edit;
#[path = "runtime/text_size.rs"]
mod text_size;
mod typography;
mod view;
pub(crate) use self::text::*;
pub(crate) use silens::encoding;
mod mcp;
#[path = "runtime/paths.rs"]
mod paths;
pub(crate) use self::mcp::*;
mod theme;
pub(crate) use self::theme::*;
mod settings;
#[path = "runtime/software_present.rs"]
mod software_present;
#[path = "runtime/software_shell.rs"]
mod software_shell;
pub(crate) use silens::types::document::Member;
use silens::types::document::{Data, Document, Source, Ty};
use silens::types::kind::Kind;
pub(crate) use snapshot::Snapshot;
use std::path::PathBuf;
/// First window size; one layout of this costs ~50 ms.
const WINDOW_BYTES: usize = 64 * 1024;
/// Pointer rest before a tab shows its full path.
const TOOLTIP_DELAY: f32 = 0.6;
/// Height of the find row when it is open.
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
pub(crate) use app::tab_state::{ForcedReadOnly, TabEdit, TabFile, TabInstance, TabState, TabView};

pub(crate) struct App {
    pub(crate) quick: Option<QuickOpen>,
    /// Unsaved text, written beside the settings while a tab is dirty.
    pub(crate) backup: crate::app::backup::Backup,
    /// The document tool owns every tab's editor, edit history and view state for the session.
    pub(crate) state: crate::app::edit::document_tool::DocumentTool,
    pub(crate) active: usize,
    pub(crate) mode: Mode,
    pub(crate) last_active: Option<usize>,
    pub(crate) config_values: Vec<configure::ParameterValues>,
    pub(crate) find_advance: (u64, i32),
    pub(crate) mappings: configure::Mappings,
    pub(crate) focus_editor: bool,
    pub(crate) notice_since: std::time::Instant,
    pub(crate) notice_seen: Option<String>,
    pub(crate) show_config: bool,
    pub(crate) show_settings_menu: bool,
    pub(crate) control: Option<control::Server>,
    pub(crate) quit_requested: bool,
    /// The 字体 sheet: family specimens, opened from 视图's 字体 row.
    pub(crate) show_font_sheet: bool,
    pub(crate) typography_changed: bool,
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
    /// Width of the outline column. Not persisted: an outline is opened per session, and a width
    /// remembered for a panel nobody opened again would only surprise the next reader.
    pub(crate) outline_width: f32,
    /// Tab being renamed in place: (index, buffer).
    pub(crate) renaming: Option<(usize, String)>,
    /// Whether the in-place rename field still holds the old name selected for replacement.
    pub(crate) rename_fresh: bool,
    /// The link dialog's answer so far: what the link says, and where it points.
    /// Close that is waiting for the unsaved-changes answer.
    pub(crate) pending: Option<Pending>,
    pub(crate) timed_first_frame: bool,
    /// The window was created hidden, so the first frame has to show it (see `frame::ui`).
    pub(crate) hidden_until_painted: bool,
    /// Frame clock, running only when `SILENS_FRAMES` names a file.
    pub(crate) frames: crate::app::perf::Frames,
    /// Gaps between frames, running only when `SILENS_STALLS` names a file.
    pub(crate) stalls: crate::app::stall::Stalls,
    /// A second thread that keeps ticking, so a stall can be blamed on us or on the machine
    /// (running only when `SILENS_WATCH` is set).
    pub(crate) watch: crate::app::watch::Watch,
    /// How long the last frame really took, in milliseconds: a resize the view cannot keep up
    /// with shows the busy arc, one that stays smooth shows nothing.
    pub(crate) frame_ms: f32,
    /// The window size seen last frame, and the count since the last report (see
    /// `App::note_viewport_size`).
    pub(crate) viewport_size: Option<(u32, u32)>,
    pub(crate) resizes: u32,
    pub(crate) resize_since: Option<std::time::Instant>,
    /// When last written (once a second), and the last proven-normal geometry.
    pub(crate) size_written: Option<std::time::Instant>,
    pub(crate) window_memory: crate::app::view::window_size::WindowMemory,
    /// Whether the remembered size has been fitted to the screen yet (see `viewport_watch::note`).
    pub(crate) fitted: bool,
    /// Characters in the active tab, and the tab and byte length they were counted from: counting
    /// is a walk of the whole buffer, so it is done once per document and not once per frame.
    pub(crate) chars: std::cell::Cell<(usize, usize, usize)>,
    /// The one message channel: what the status bar shows and what `--cmd` answers.
    pub(crate) notice: Option<crate::app::notice::Notice>,
    /// The same messages kept, so one that scrolled away can be read again.
    pub(crate) notices: app::notice_log::NoticeLog,
    /// When the last message arrived, so the strip can let go of it.
    pub(crate) notice_at: std::time::Instant,
    /// A theme chosen without a context in hand; the frame applies it.
    pub(crate) theme_pending: bool,
    pub(crate) show_shortcuts: bool,
    pub(crate) settings_page: app::ui::settings_page::SettingsPage,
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
    /// Keys a control caller asked the window to type, fed one per frame.
    pub(crate) pending_keys: Vec<egui::Event>,
    /// Optional external language services; off until the reader enables one.
    pub(crate) lsp: crate::lsp::LspHost,
}

impl App {
    fn new() -> Self {
        // A test must not read the machine's real settings: one developer's `key_mode`, remembered
        // session or saved typography would otherwise decide what the suite sees. Only the running
        // program reads the file.
        let mut settings =
            if cfg!(test) { settings::Settings::default() } else { settings::Settings::load() };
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
        if settings::settings::view::adopt_legacy_outline(&mut config_values, &mut settings) {
            settings.save();
        }
        // User mappings are applied when each tab's instance is created, so one suffix's
        // mapping can never leak into another suffix that shares the same configuration.
        let mappings = app::startup::load_mappings();
        // A development affordance: open a sheet directly, for screenshots and for
        // checking a face without hunting through the menu.
        let panel = std::env::var("SILENS_PANEL").unwrap_or_default();
        let (show_font_sheet, show_font_picker) = (panel == "sheet", panel == "fonts");
        let show_config = panel == "config";
        Self {
            quick: None,
            backup: Default::default(),
            state: Default::default(),
            active: 0,
            mode: Mode::Edit,
            last_active: None,
            mappings,
            find_advance: (0, 0),
            config_values,
            focus_editor: true,
            notice_since: std::time::Instant::now(),
            notice_seen: None,
            show_font_sheet,
            show_config,
            show_settings_menu: false,
            control: control::start(),
            quit_requested: false,
            typography_changed: false,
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
            outline_width: 260.0,
            renaming: None,
            rename_fresh: false,
            pending: None,
            notice: None,
            notices: app::notice_log::NoticeLog::default(),
            notice_at: std::time::Instant::now(),
            theme_pending: false,
            timed_first_frame: false,
            hidden_until_painted: false,
            frames: crate::app::perf::Frames::new(),
            stalls: crate::app::stall::Stalls::new(),
            watch: crate::app::watch::Watch::start(),
            frame_ms: 0.0,
            viewport_size: None,
            resizes: 0,
            resize_since: None,
            size_written: None,
            window_memory: Default::default(),
            fitted: false,
            chars: std::cell::Cell::new((0, 0, 0)),
            show_shortcuts: false,
            settings_page: Default::default(),
            cache: configure::Cache::default(),
            places: crate::app::places::Places::load(),
            recent_menu: Vec::new(),
            settings,
            find: FindState::with_probe_query(),
            goto_open: false,
            goto_line: String::new(),
            goto_focus: false,
            browser_find: false,
            pending_keys: Vec::new(),
            lsp: Default::default(),
        }
    }
}

/// Process start, for the timing lines below.
pub(crate) static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Milliseconds since [`START`].
pub(crate) fn millis_since_start() -> f64 {
    START.get().map_or(0.0, |start| start.elapsed().as_secs_f64() * 1000.0)
}

pub(crate) fn timing(what: &str) {
    // Read once: `timing` is called on the open path and on the first frame, and a per-call
    // `std::env::var_os` takes the process environment lock.
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *WANTED.get_or_init(|| std::env::var_os("SILENS_TIMING").is_some()) {
        eprintln!("[timing] {what}: {:.1} ms", millis_since_start());
    }
}

fn main() -> eframe::Result {
    // A console window the system created just for this process is not wanted behind the editor;
    // one shared with a terminal or a redirected stream is left alone for `--cmd`, `--mcp`, probes.
    console::release_sole_console();
    // Wall clock from process start, printed by the open path and the first frame when
    // `SILENS_TIMING` is set: the only way to tell a slow file from a slow start.
    let _ = START.set(std::time::Instant::now());
    control::run_if_requested();
    if std::env::args().any(|argument| argument == "--mcp") {
        mcp::serve();
        return Ok(());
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
    // The colouring grammar set is a few hundred kilobytes of syntax definitions and takes about
    // half a second to load, which would otherwise be paid inside the first frame that paints a
    // file with syntax. Loading it here, on a thread of its own, lets that work overlap the window
    // being created; the first frame then either finds it ready or waits for what is left.
    std::thread::spawn(|| {
        let _ = crate::syntax_packs::set();
    });
    let mut app = App::new();
    // Startup order: an explicit path, else the previous session, else the
    // last address. Restoring first would open duplicates of the same file.
    let startup = app::startup::startup_path();
    if let Some(path) = startup {
        // A path that is not there used to land on the start page without a word, which looks
        // exactly like the reader's file having been lost. Say which path could not be opened.
        if path.exists() {
            app.open(path);
        } else {
            app.notice_error(i18n::tf(
                "open-missing",
                &[("path", i18n::Val::Str(path.display().to_string()))],
            ));
        }
    } else if !app.settings.session.is_empty() {
        app.restore_session();
    } else if let Some(last) = app.settings.last_path.clone() {
        app.open(last);
    }
    app.restore_backups();

    renderer::open(app)
}
#[cfg(test)]
mod gui;
#[cfg(test)]
#[path = "runtime/key_tests.rs"]
mod key_tests;
#[cfg(test)]
#[path = "runtime/limits_tests.rs"]
mod limits_tests;
#[cfg(test)]
#[path = "runtime/test_frame.rs"]
mod test_frame;
