//! The picture dialog opens on the picture itself, with what it says and where it reads from.

use super::flow::Drawn;
use super::page::picture_ask;
use std::ops::Range;

/// One drawn picture: the block picture keeps its whole construct as the run's source.
fn picture(span: Range<usize>) -> Drawn {
    Drawn {
        run: super::map::Run {
            text: String::new(),
            source: span.clone(),
            style: super::map::Style::Plain,
            url: Some("data:image/png;base64,AAAA".to_owned()),
            picture: Some(span),
        },
        rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(40.0, 30.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

/// One drawn word, which is text and not a picture.
fn word(span: Range<usize>) -> Drawn {
    Drawn {
        run: super::map::Run {
            text: String::new(),
            source: span,
            style: super::map::Style::Plain,
            url: None,
            picture: None,
        },
        rect: egui::Rect::from_min_size(egui::pos2(50.0, 0.0), egui::vec2(20.0, 10.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn a_picture_answers_with_its_description_and_address() {
    let source = "![旧说明](data:image/png;base64,AAAA)";
    let runs = vec![picture(0..source.len())];
    let point = egui::pos2(10.0, 10.0);
    let (span, alt, url) =
        picture_ask(&runs, source, point).expect("the picture is under the point");
    assert_eq!(span, 0..source.len());
    assert_eq!(alt, "旧说明", "the description is the part between the brackets");
    assert_eq!(url, "data:image/png;base64,AAAA");
}

#[test]
fn a_picture_is_not_asked_about_off_its_own_rectangle() {
    let source = "![说明](x.png) 后话";
    let runs = vec![picture(0..12), word(13..15)];
    assert!(picture_ask(&runs, source, egui::pos2(10.0, 10.0)).is_some());
    assert!(
        picture_ask(&runs, source, egui::pos2(60.0, 5.0)).is_none(),
        "the word beside the picture is not the picture"
    );
}

#[test]
fn a_word_never_opens_the_picture_dialog() {
    let source = "普通文字";
    let runs = vec![word(0..source.len())];
    assert!(picture_ask(&runs, source, egui::pos2(55.0, 5.0)).is_none());
}
