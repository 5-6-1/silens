//! Opt-in memory diagnostics for the CPU-painted shell.
//!
//! Set `SILENS_MEM_FACTS` to a file path (or `1` for stderr) to append one line per
//! sampled stage: process Private/Working Set, GDI/USER handles, font bytes, the
//! software texture store and the shell's pixel buffers. With the variable unset
//! every hook is a single cached-bool check, so the normal path pays nothing.

use std::collections::HashMap;
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static ENABLED: OnceLock<bool> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();
static TEXTURES: OnceLock<Mutex<HashMap<egui::TextureId, u64>>> = OnceLock::new();

/// Whether the diagnostic log was asked for.
pub(crate) fn enabled() -> bool {
    *ENABLED
        .get_or_init(|| std::env::var_os("SILENS_MEM_FACTS").is_some_and(|value| !value.is_empty()))
}

/// Append one sample line. `fields` are raw byte or count values; the reader scales them.
pub(crate) fn report(tag: &str, fields: &[(&str, u64)]) {
    if !enabled() {
        return;
    }
    let start = START.get_or_init(Instant::now);
    let mut line = format!("[mem] t={}ms {tag}", start.elapsed().as_millis());
    if let Some((private, ws, peak)) = process_memory() {
        line.push_str(&format!(" private={private} ws={ws} peak_ws={peak}"));
    }
    if let Some((gdi, user)) = gui_resources() {
        line.push_str(&format!(" gdi={gdi} user={user}"));
    }
    for (key, value) in fields {
        line.push_str(&format!(" {key}={value}"));
    }
    let target = std::env::var("SILENS_MEM_FACTS").unwrap_or_default();
    if target == "1" {
        eprintln!("{line}");
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&target) {
        let _ = writeln!(file, "{line}");
    }
}

/// Account for egui's texture store: whole deltas set the texture's size, patches keep it,
/// frees drop it. The software backend stores one RGBA u32 per texel, i.e. four bytes.
pub(crate) fn note_textures(delta: &egui::TexturesDelta) {
    if !enabled() {
        return;
    }
    let mut live = TEXTURES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    apply_texture_delta(&mut live, delta);
}

/// Current software texture bytes (sum of whole-texture allocations).
pub(crate) fn texture_bytes() -> u64 {
    let Some(live) = TEXTURES.get() else {
        return 0;
    };
    let live = live.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    live.values().sum()
}

/// Number of live software textures.
pub(crate) fn texture_count() -> usize {
    let Some(live) = TEXTURES.get() else {
        return 0;
    };
    live.lock().map_or(0, |live| live.len())
}

/// Report the shaped frame's transient vertex/index counts and the CPU pixel target.
pub(crate) fn shell_frame(
    primitives: &[egui::ClippedPrimitive], pixels_len: usize, width: u32, height: u32,
) {
    if !enabled() {
        return;
    }
    let mut vertices = 0u64;
    let mut indices = 0u64;
    for clipped in primitives {
        if let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive {
            vertices += mesh.vertices.len() as u64;
            indices += mesh.indices.len() as u64;
        }
    }
    report(
        "frame_paint",
        &[
            ("pixels_bytes", pixels_len as u64 * 4),
            ("width", u64::from(width)),
            ("height", u64::from(height)),
            ("primitives", primitives.len() as u64),
            ("vertices", vertices),
            ("indices", indices),
        ],
    );
}

/// Account for this frame's texture deltas and report the live texture total.
pub(crate) fn shell_textures(delta: &egui::TexturesDelta) {
    if !enabled() {
        return;
    }
    note_textures(delta);
    report(
        "frame_textures",
        &[("texture_count", texture_count() as u64), ("texture_bytes", texture_bytes())],
    );
}

/// Report the font bytes handed to egui, per face and in total.
pub(crate) fn fonts(fonts: &egui::FontDefinitions) {
    if !enabled() {
        return;
    }
    let total: u64 = fonts.font_data.values().map(|data| data.bytes().len() as u64).sum();
    let per_face: Vec<(&str, u64)> = fonts
        .font_data
        .iter()
        .map(|(key, data)| (key.as_str(), data.bytes().len() as u64))
        .collect();
    report("fonts", &per_face);
    report("fonts_total", &[("bytes", total), ("faces", fonts.font_data.len() as u64)]);
}

/// Report the window's physical size once it exists.
pub(crate) fn window_ready(window: &winit::window::Window) {
    if !enabled() {
        return;
    }
    let size = window.inner_size();
    report(
        "window_ready",
        &[
            ("width", u64::from(size.width)),
            ("height", u64::from(size.height)),
            ("scale_permille", (window.scale_factor() * 1000.0) as u64),
        ],
    );
}

fn apply_texture_delta(live: &mut HashMap<egui::TextureId, u64>, delta: &egui::TexturesDelta) {
    for (id, images) in &delta.set {
        for image in images {
            // A patch cannot change the texture's size; only a whole image states it.
            if image.is_whole() {
                let [width, height] = image.image.resolution();
                live.insert(*id, (width as u64) * (height as u64) * 4);
            }
        }
    }
    for id in &delta.free {
        live.remove(id);
    }
}

#[cfg(target_os = "windows")]
fn process_memory() -> Option<(u64, u64, u64)> {
    #[repr(C)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
    }
    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut std::ffi::c_void, counters: *mut Counters, cb: u32,
        ) -> i32;
    }
    let mut counters: Counters = unsafe { std::mem::zeroed() };
    counters.cb = std::mem::size_of::<Counters>() as u32;
    // SAFETY: the handle is the current live process and the buffer is ours.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    if ok == 0 {
        return None;
    }
    Some((
        counters.private_usage as u64,
        counters.working_set_size as u64,
        counters.peak_working_set_size as u64,
    ))
}

#[cfg(target_os = "windows")]
fn gui_resources() -> Option<(u64, u64)> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetGuiResources(process: *mut std::ffi::c_void, flags: u32) -> u32;
    }
    // GR_GDIOBJECTS = 0, GR_USEROBJECTS = 1. SAFETY: current process, read-only query.
    let gdi = unsafe { GetGuiResources(GetCurrentProcess(), 0) };
    let user = unsafe { GetGuiResources(GetCurrentProcess(), 1) };
    (gdi != 0 || user != 0).then_some((u64::from(gdi), u64::from(user)))
}

#[cfg(not(target_os = "windows"))]
fn process_memory() -> Option<(u64, u64, u64)> {
    None
}

#[cfg(not(target_os = "windows"))]
fn gui_resources() -> Option<(u64, u64)> {
    None
}

#[cfg(test)]
mod tests {
    use super::apply_texture_delta;
    use egui::epaint::{ColorImage, ImageData};
    use egui::{TextureId, TexturesDelta};
    use std::collections::HashMap;

    #[test]
    fn whole_sets_count_and_patches_keep_the_size() {
        let mut live = HashMap::new();
        let mut delta = TexturesDelta::default();
        let image = ColorImage::new([4, 3], vec![egui::Color32::WHITE; 12]);
        delta.push(
            TextureId::Managed(7),
            egui::epaint::ImageDelta::full(ImageData::Color(image.into()), Default::default()),
        );
        apply_texture_delta(&mut live, &delta);
        delta.clear();
        assert_eq!(live.get(&TextureId::Managed(7)), Some(&48));

        let mut patch = TexturesDelta::default();
        let small = ColorImage::new([1, 1], vec![egui::Color32::WHITE]);
        patch.push(
            TextureId::Managed(7),
            egui::epaint::ImageDelta::partial(
                [1, 1],
                ImageData::Color(small.into()),
                Default::default(),
            ),
        );
        apply_texture_delta(&mut live, &patch);
        patch.clear();
        assert_eq!(live.get(&TextureId::Managed(7)), Some(&48));

        let mut freed = TexturesDelta::default();
        freed.free.insert(TextureId::Managed(7));
        apply_texture_delta(&mut live, &freed);
        freed.clear();
        assert!(live.is_empty());
    }
}
