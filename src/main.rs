use configure::{CONFIGURES, Mode, PLAIN_CONFIG, Render};
mod app;
use app::QuickOpen;
use app::sidebar::Sidebar;
use app::text_util::{byte_of_char, describe, text_hash, type_colour};
mod configure;
pub(crate) mod highlight;
mod settings;
pub(crate) mod theme;

use just_open::types::document::{Data, Document, Source, Ty};
use just_open::types::kind::Kind;
use std::path::PathBuf;

/// First window size, overridable with JUST_OPEN_WINDOW for testing/tuning.
/// Bytes loaded per window. One layout of this much text costs ~50 ms, which
/// keeps typing responsive; larger buffers are loaded window by window.
const WINDOW_BYTES: usize = 64 * 1024;

/// How long the pointer must rest on a tab before the full path appears.
const TOOLTIP_DELAY: f32 = 0.6;

/// Height of the find / replace row when it is open.
const FIND_H: f32 = 40.0;
/// Bytes added each time the reader scrolls past the end of a huge file.
const CHUNK_BYTES: usize = 4 * 1024 * 1024;
/// Above this, editing is disabled (a full-buffer text edit is not viable).
/// Editing is allowed at any size; above this the editor is slow enough that the
/// status bar says so (windowed editing is the real fix).
const MAX_EDIT_BYTES: usize = 8 * 1024 * 1024;
/// Above this the editor stops syntax-highlighting so typing stays responsive.
/// Hard cap on how much of one file is kept in memory.
const MAX_LOADED_BYTES: u64 = 128 * 1024 * 1024;
/// Above this a file opens read-only. Measured: loading a file whole costs 49 ms at 32 MB,
/// 97 ms at 64 MB and 206 ms at 128 MB, while the cost of an edit does not grow with the file.
/// The threshold is where opening stops feeling instant (`docs/bench-baseline.md`).
pub(crate) const READ_ONLY_BYTES: u64 = 32 * 1024 * 1024;

/// A close that needs the unsaved-changes answer first.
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
    SelectAll,
    Wrap,
    Shortcuts,
    About,
    Find,
    Goto,
}

/// State of the find/replace bar.
#[derive(Default)]
struct FindState {
    open: bool,
    query: String,
    replace: String,
    case: bool,
    /// Index into the current match list.
    current: usize,
    focus_query: bool,
    /// Search the whole document (after Enter) instead of the first few MB.
    deep: bool,
    /// The matches of the last search, as byte ranges, so a frame never rescans.
    matches: Vec<(usize, usize)>,
    /// What that list was computed from; a change means it must be recomputed.
    searched: (usize, String, bool, bool, u64),
    /// When the query last changed, so typing does not search on every keystroke.
    pub(crate) pending: Option<std::time::Instant>,
}

#[derive(Default)]
struct TabState {
    cursor: usize,
    dirty: bool,
    caret: (usize, usize),
    /// The mapped file behind a read-only tab. Mapping makes opening a huge file cheap, and
    /// the index it carries is the whole file's, so the scroll bar can cover all of it.
    pub(crate) mapped: Option<crate::app::mapped::Mapped>,
    /// No file behind this tab yet ("未命名"); saving asks for a path.
    untitled: bool,
    /// Last known scroll positions, plus "apply it next frame" flags. The offset
    /// is only pushed into the scroll area when we ask for it: forcing it every
    /// frame made an undo (shorter buffer) snap the view to the bottom.
    edit_offset: f32,
    /// Horizontal scroll of the edit view, in points: a long line needs somewhere to go.
    pub(crate) x_offset: f32,
    /// The caret this tab last scrolled into view, so the wheel can move away from it.
    pub(crate) followed_caret: usize,
    render_offset: f32,
    edit_pending: bool,
    render_pending: bool,
    /// Generation of the document in this tab: part of the editor id so a new
    /// file never inherits the previous document's undo history.
    generation: u64,
    /// Hash of the text as loaded / last saved, so undo back to the original
    /// state clears the modified mark.
    baseline: u64,
    /// Char index the caret/lines were last computed for.
    caret_char: usize,
    /// Modification time when the buffer was loaded.
    mtime: Option<std::time::SystemTime>,
    /// Measured row height of the editor galley (0 = not measured yet).
    row_height: f32,
    /// Pending "scroll to this byte" request, resolved once the row height is known.
    reveal: Option<usize>,
    /// Whether the caret was placed at the start of this document version.
    caret_placed: bool,
    /// Set on the first click or edit: editing cues appear only after that.
    /// Length of the baseline buffer, so a normal edit needs no hashing.
    baseline_len: usize,
    /// Configuration picked by hand for this tab; `None` = automatic by suffix.
    /// The configuration chosen on the render side, if any.
    view_config: Option<usize>,
    /// The configuration chosen on the edit side, if any.
    edit_config: Option<usize>,
    mode: Mode,
    /// The viewer's document for this tab: caret, selection, undo history.
    pub(crate) editor: Option<crate::app::doc::Doc>,
    /// Shaped rows of this document, so typing re-shapes one row.
    pub(crate) rows: crate::app::viewer_cache::RowCache,
    /// Visual-line map for soft wrap, built once per width/font/document version.
    pub(crate) wrap_cache: Option<crate::app::wrap_map::WrapMap>,
    /// Which appearance the cached rows were shaped for.
    pub(crate) cached_dark: bool,
}

pub(crate) struct App {
    /// The Ctrl+P palette, while it is open.
    pub(crate) quick: Option<QuickOpen>,
    /// When the last crash snapshot was written.
    pub(crate) last_recovery: Option<std::time::Instant>,
    pub(crate) tabs: Vec<Document>,
    pub(crate) state: Vec<TabState>,
    pub(crate) active: usize,
    pub(crate) mode: Mode,
    /// Tab whose mode `mode` currently holds.
    pub(crate) last_active: Option<usize>,
    pub(crate) config_values: Vec<configure::ParameterValues>,
    /// A counter bumped whenever the find bar asks for the next/previous match, with the
    /// direction. The text side scrolls itself; a renderer with its own layout (Markdown)
    /// reads this to move its active match.
    pub(crate) find_advance: (u64, i32),
    /// The user's suffix -> configuration mappings, read once at startup.
    pub(crate) mappings: configure::Mappings,
    pub(crate) render: Option<Box<dyn Render>>,
    pub(crate) focus_editor: bool,
    pub(crate) status: String,
    pub(crate) font_size: f32,
    /// The 排版 sheet is open.
    pub(crate) show_typography: bool,
    /// Set when the panel changed something, so the next frame rebuilds what it cached.
    pub(crate) typography_changed: bool,
    /// The system face the `系统字体` family uses.
    pub(crate) font_file: Option<String>,
    /// Set when the font stack must be rebuilt (a new face was chosen).
    pub(crate) fonts_dirty: bool,
    /// The face picker is open, and what has been typed into its search box.
    pub(crate) show_font_picker: bool,
    pub(crate) font_query: String,
    pub(crate) wrap: bool,
    pub(crate) sidebar_open: bool,
    pub(crate) sidebar_width: f32,
    pub(crate) sidebar: Option<Sidebar>,
    pub(crate) last_extend: Option<(usize, u64)>,
    /// Next document generation id.
    pub(crate) next_gen: u64,
    /// Throttle for the external-change watcher.
    pub(crate) last_watch: Option<std::time::Instant>,
    /// Tabs whose file changed on disk while they had unsaved edits.
    pub(crate) conflicts: std::collections::BTreeSet<usize>,
    /// Tab being renamed in place: (index, buffer).
    pub(crate) renaming: Option<(usize, String)>,
    /// Whether the rename field already grabbed focus (so a click elsewhere
    /// cancels instead of being pulled back).
    pub(crate) rename_focused: bool,
    /// Close that is waiting for the unsaved-changes answer.
    pub(crate) pending: Option<Pending>,
    /// Transient message shown instead of the status text for a few seconds.
    /// Whether the first-frame timing line has been printed.
    pub(crate) timed_first_frame: bool,
    pub(crate) hint: Option<String>,
    pub(crate) show_shortcuts: bool,
    pub(crate) show_about: bool,
    pub(crate) cache: configure::Cache,
    pub(crate) settings: settings::Settings,
    pub(crate) find: FindState,
    pub(crate) goto_open: bool,
    pub(crate) goto_line: String,
    pub(crate) goto_focus: bool,
    /// True when the active renderer does the searching itself (WebView).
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
            status: String::new(),
            font_size: settings.font_size,
            show_typography,
            typography_changed: false,
            font_file: settings.font_file.clone(),
            fonts_dirty: false,
            show_font_picker,
            font_query: String::new(),
            wrap: settings.wrap,
            sidebar_open: settings.sidebar_open,
            sidebar_width: settings.sidebar_width,
            sidebar: None,
            last_extend: None,
            next_gen: 1,
            last_watch: None,
            conflicts: std::collections::BTreeSet::new(),
            renaming: None,
            rename_focused: false,
            pending: None,
            hint: None,
            timed_first_frame: false,
            show_shortcuts: false,
            show_about: false,
            cache: configure::Cache::default(),
            settings,
            find: FindState::default(),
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

/// Milliseconds since [`START`], for an eprintln the reader opts into.
pub(crate) fn millis_since_start() -> f64 {
    START.get().map_or(0.0, |start| start.elapsed().as_secs_f64() * 1000.0)
}

/// Print one timing line when `JUST_OPEN_TIMING` is set.
pub(crate) fn timing(what: &str) {
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        eprintln!("[timing] {what}: {:.1} ms", millis_since_start());
    }
}

fn main() -> eframe::Result {
    // Wall clock from process start, printed by the open path and the first frame when
    // `JUST_OPEN_TIMING` is set: the only way to tell a slow file from a slow start.
    let _ = START.set(std::time::Instant::now());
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
    // A machine without a usable OpenGL context (a virtual display, a driver that
    // has not initialised yet) fails here; explain it instead of printing a
    // renderer path.
    if let Err(error) = &result
        && format!("{error:?}").contains("opengl")
    {
        eprintln!("无法创建 OpenGL 上下文：显卡驱动或当前显示输出不支持 OpenGL 2.0 以上。\n");
        eprintln!("可以尝试：改用独立显卡输出；重新插拔/切换显示器；重启后稍等片刻再打开。");
    }
    result
}
