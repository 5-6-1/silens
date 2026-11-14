//! What a binary file shows where the text would be.
//!
//! Any file opens. A PNG opens under the image configuration and renders; a ZIP under the
//! default configuration says what it is instead of painting its bytes as replacement
//! characters. The notice sits in the middle of the body, which is where the reader looks for
//! content, and it names the one thing worth trying: a configuration that can render it.

use crate::theme;

/// The body of a tab whose file is not text: what it is, how big, and what could show it.
pub(crate) fn binary_body(ui: &mut egui::Ui, path: Option<&std::path::Path>, size: u64) {
    ui.vertical_centered(|ui| {
        // A third of the way down, like the empty workspace: centred on the eye line rather
        // than the exact middle of a window that may be very tall.
        ui.add_space(ui.available_height() * 0.34);
        ui.label(
            egui::RichText::new("这个文件看起来是二进制文件").size(17.0).color(theme::text2()),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!("{}  ·  {}", name(path), size_text(size)))
                .size(12.0)
                .color(theme::text3()),
        );
        ui.add_space(14.0);
        ui.label(
            egui::RichText::new("它的字节不是文字，所以这里没有可以编辑的内容。")
                .size(12.5)
                .color(theme::text3()),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("如果有能渲染它的配置（比如图片），在「视图 → 配置」里换过去。")
                .size(12.5)
                .color(theme::text3()),
        );
    });
}

fn name(path: Option<&std::path::Path>) -> String {
    path.and_then(|path| path.file_name())
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Bytes as a reader reads them: megabytes past a megabyte, kilobytes below it.
fn size_text(size: u64) -> String {
    if size >= 1_048_576 {
        format!("{:.1} MB", size as f64 / 1_048_576.0)
    } else if size >= 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{size} B")
    }
}

#[cfg(test)]
mod tests {
    use super::size_text;

    #[test]
    fn a_size_reads_in_the_unit_a_person_would_use() {
        assert_eq!(size_text(512), "512 B");
        assert_eq!(size_text(2048), "2.0 KB");
        assert_eq!(size_text(3 * 1_048_576), "3.0 MB");
    }
}
