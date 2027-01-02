use super::*;
use crate::configure::{Cache, Command, ParameterValues};

fn rows_for(value: &serde_json::Value, open: &HashSet<String>) -> Vec<Row> {
    let mut rows = Vec::new();
    let palette = crate::theme::active();
    collect(value, "$", None, 0, open, palette, &mut rows);
    rows
}

#[test]
fn defaults_open_shallow_containers_only() {
    let value: serde_json::Value =
        serde_json::from_str(r#"{"deep":{"deeper":{"x":1}},"list":[1,2]}"#).unwrap();
    let mut open = HashSet::new();
    seed_open(&value, "$", 0, &mut open);
    assert!(open.contains("$"));
    assert!(open.contains("$.deep"));
    assert!(open.contains("$.list"));
    assert!(!open.contains("$.deep.deeper"), "third level starts collapsed");

    let rows = rows_for(&value, &open);
    let names: Vec<_> = rows.iter().map(|row| row.name.as_deref()).collect();
    assert_eq!(
        names,
        vec![None, Some("deep"), Some("deeper"), Some("list"), Some("[0]"), Some("[1]")]
    );
}

#[test]
fn closing_a_container_hides_its_children() {
    let value: serde_json::Value = serde_json::from_str(r#"{"a":{"b":1}}"#).unwrap();
    let mut open = HashSet::new();
    seed_open(&value, "$", 0, &mut open);
    assert_eq!(rows_for(&value, &open).len(), 3);
    open.remove("$.a");
    let rows = rows_for(&value, &open);
    assert_eq!(rows.len(), 2);
    assert!(matches!(rows[1].kind, RowKind::Container { open: false, .. }));
}

#[test]
fn oversized_containers_announce_the_hidden_children() {
    let items: Vec<usize> = (0..=MAX_CHILDREN).collect();
    let value = serde_json::json!(items);
    let mut open = HashSet::new();
    seed_open(&value, "$", 0, &mut open);
    assert!(!open.contains("$"), "an oversized root stays collapsed");
    open.insert("$".to_owned());
    let rows = rows_for(&value, &open);
    assert_eq!(rows.len(), MAX_CHILDREN + 2);
    assert!(matches!(rows.last().map(|row| &row.kind), Some(RowKind::More { hidden: 1 })));
}

struct Harness {
    render: JsonCpuiRender,
    doc: Document,
    params: ParameterValues,
    source: String,
    cache: Cache,
    palette: &'static Palette,
    commands: Vec<Command>,
    scroll_offset: f32,
    scroll_pending: bool,
}

impl cpui::App for Harness {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let Self {
            render,
            doc,
            params,
            source,
            cache,
            palette,
            commands,
            scroll_offset,
            scroll_pending,
        } = self;
        let mut view = CpuiView {
            doc,
            width: 800.0,
            scroll_offset: *scroll_offset,
            scroll_pending: *scroll_pending,
            reached_end: false,
            edited: false,
            editable: false,
            params,
            font_size: SIZE_BASE,
            source: Some(source.as_str()),
            find_advance: (0, 0),
            query: String::new(),
            cache,
            palette,
            caret: 0,
            selection: None,
            commands,
        };
        render.draw(ui, &mut view);
        *scroll_offset = view.scroll_offset;
        *scroll_pending = false;
    }
}

fn harness(source: &str) -> Harness {
    Harness {
        render: JsonCpuiRender::new(),
        doc: Document::untitled(),
        params: ParameterValues::default(),
        source: source.to_owned(),
        cache: Cache::default(),
        palette: crate::theme::active(),
        commands: Vec::new(),
        scroll_offset: 0.0,
        scroll_pending: false,
    }
}

fn draw_frames(source: &str) -> Vec<u32> {
    let mut ctx = cpui::Context::new(cpui::Theme::dark());
    let mut offscreen = cpui::Offscreen::new(640.0, 400.0, 1.0).expect("offscreen");
    let mut app = harness(source);
    for _ in 0..3 {
        let _ = ctx.frame(&mut offscreen, &mut app);
    }
    offscreen.snapshot().pixels.clone()
}

#[test]
fn cpui_renderer_is_offered_for_json() {
    use crate::configure::RenderConfigure;
    let doc = Document::untitled();
    assert!(super::super::JsonConfigure.cpui_render(&doc).is_some());
}

#[test]
fn cpui_tree_paints_and_survives_bad_input() {
    let painted = draw_frames(r#"{"name":"silens","count":3,"tags":["a","b"],"ok":true}"#);
    assert!(!painted.is_empty());
    let background = painted[0];
    let changed = painted.iter().filter(|&&pixel| pixel != background).count();
    assert!(changed > 200, "the tree should paint glyphs, only {changed} pixels changed");

    let broken = draw_frames("{\n  \"a\": 1,\n  \"b\" 2\n}");
    assert!(!broken.is_empty());
}
