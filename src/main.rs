use configure::{CONFIGURES, Mode, PLAIN_CONFIG, Render};
mod app;
use app::text_util::{text_hash, type_colour};
use app::{QuickOpen, sidebar::Sidebar};
mod command;
mod configure;
mod control;
pub(crate) use just_open::encoding;
pub(crate) mod highlight;
pub(crate) mod highlight_overlay;
mod mcp;
mod mcp_tools;
mod settings;
mod settings_keys;
mod snapshot;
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    NewFile,
    Rename,
    OpenFile,
    OpenFolder,
    Save,
    SaveAs,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    SelectAll,
    FoldBlock,
    UnfoldAll,
    Wrap,
    Shortcuts,
    About,
    Find,
    Goto,
}

pub(crate) use app::find_state::FindState;
#[derive(Default)]
struct TabState {
    /// Outline scan result, once a worker has finished one.
    pub(crate) outline: Option<Vec<crate::app::outline::Entry>>,
    /// The running outline scan, if any.
    pub(crate) outline_job: Option<crate::app::job::Job<Vec<crate::app::outline::Entry>>>,
    cursor: usize,
    dirty: bool,
    caret: (usize, usize),

    pub(crate) wrap_tail: Option<crate::app::job::Batch<(usize, Vec<usize>)>>,
    pub(crate) mapped: Option<std::sync::Arc<crate::app::mapped::Mapped>>,
    untitled: bool,
    edit_offset: f32,
    pub(crate) x_offset: f32,
    pub(crate) followed_caret: usize,
    render_offset: f32,
    edit_pending: bool,
    render_pending: bool,
    /// Part of the editor id: a new file never inherits the last undo history.
    generation: u64,
    pub(crate) saved: Snapshot,
    /// A hash of the model running on a worker, to settle "未保存" after an undo.
    pub(crate) hash_job: Option<crate::app::job::Job<u64>>,
    pub(crate) keep_caret: Option<(usize, usize)>,
    /// Modification time when the buffer was loaded.
    mtime: Option<std::time::SystemTime>,
    disk_len: u64,
    /// Measured row height of the editor galley (0 = not measured yet).
    row_height: f32,
    /// Pending "scroll to this byte" request, resolved once the row height is known.
    reveal: Option<usize>,
    /// Whether the caret was placed at the start of this document version.
    caret_placed: bool,
    /// Set on the first click or edit: editing cues appear only after that.
    view_config: Option<usize>,
    edit_config: Option<usize>,
    mode: Mode,
    pub(crate) editor: Option<crate::app::doc::Doc>,
    pub(crate) rows: crate::app::viewer_cache::RowCache,
    pub(crate) wrap_cache: Option<crate::app::wrap_map::WrapMap>,
    /// The blocks this tab has folded away; a reload reconciles them with the new line count.
    pub(crate) folds: crate::app::folds::Folds,
    /// The parser state at the start of recently painted rows, so a comment or a string keeps
    /// its colour across rows.
    pub(crate) syntax: crate::app::syntax_rows::SyntaxRows,
    /// Parameters this tab gets from `rule.<suffix>.*`; they belong to the file kind, not to the
    /// configuration, so they live here and never in the shared table.
    pub(crate) values: Option<configure::ParameterValues>,
    pub(crate) cached_dark: bool,
}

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
    pub(crate) pending_load: bool,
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
            pending_load: false,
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
            show_shortcuts: false,
            show_about: false,
            cache: configure::Cache::default(),
            places: crate::app::places::Places::load(),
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

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(app::startup::startup_size())
            .with_min_inner_size([520.0, 340.0])
            .with_decorations(false)
            .with_title("just-open"),
        ..Default::default()
    };
    let result = eframe::run_native(
        "just-open",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            app::fonts::install_fonts(&cc.egui_ctx, app::fonts::chosen_face().as_deref());
            // Markdown images go through egui's image loaders; without this call every
            // `![](…)` stays blank no matter what the renderer asks for.
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
    // No usable OpenGL context (a virtual display, an uninitialised driver) fails here.
    if let Err(error) = &result
        && format!("{error:?}").contains("opengl")
    {
        eprintln!("无法创建 OpenGL 上下文：显卡驱动或当前显示输出不支持 OpenGL 2.0 以上。\n");
        eprintln!("可以尝试：改用独立显卡输出；重新插拔/切换显示器；重启后稍等片刻再打开。");
    }
    result
}
#[cfg(test)]
#[path = "key_tests.rs"]
mod key_tests;
