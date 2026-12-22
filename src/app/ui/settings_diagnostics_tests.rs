//! A refused reload draws its diagnostics, and a good reload removes them.

use crate::i18n::Locale;

fn texts(app: &mut crate::App) -> Vec<String> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 1600.0))),
        focused: true,
        ..Default::default()
    };
    let output = crate::test_frame::run(&ctx, input, |ui| app.frame_body(ui));
    let mut labels = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut labels);
    }
    labels
}

fn gather(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
    match shape {
        egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_owned()),
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                gather(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn refused_reload_draws_line_errors_and_a_good_one_clears_them() {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("diagnostics-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.conf");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::gui::harness::app_with("some text");
            app.settings.save();
            let broken = "# silens settings v2\n[Window]\nfont_size = 23\nwrap = 12\nmica = 4\n";
            std::fs::write(&path, broken).unwrap();
            assert!(!app.reload_settings());
            app.open_settings();
            let labels = texts(&mut app);
            for key in ["wrap", "mica"] {
                assert!(
                    labels.iter().any(|label| label.contains("Line ") && label.contains(key)),
                    "missing error for {key}: {labels:?}"
                );
            }
            assert!(
                labels.iter().any(|label| label.contains("Line 4:") && label.contains("switch"))
            );
            assert!(labels.iter().any(|label| label.contains("Line 5:") && label.contains("mica")));
            let good = app.settings.render();
            std::fs::write(&path, &good).unwrap();
            assert!(app.reload_settings());
            let labels = texts(&mut app);
            assert!(!labels.iter().any(|label| label.contains("Line 4:")));
            assert_eq!(std::fs::read_to_string(&path).unwrap(), good);
        });
    });
}
