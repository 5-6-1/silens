use super::emphasis_names;

#[test]
fn a_windows_family_names_its_emphases_after_itself() {
    assert_eq!(emphasis_names("segoeui.ttf", "bold")[0], "segoeuib.ttf");
    assert_eq!(emphasis_names("segoeui.ttf", "italic")[0], "segoeuii.ttf");
    assert_eq!(emphasis_names("segoeui.ttf", "bolditalic")[0], "segoeuiz.ttf");
}

#[test]
fn a_free_family_can_spell_the_suffix_out() {
    let names = emphasis_names("LXGWWenKai-Regular.ttf", "bold");
    assert!(names.contains(&"LXGWWenKai-Regular-Bold.ttf".to_owned()), "{names:?}");
}

#[test]
fn an_emoji_face_keeps_its_own_extension() {
    assert_eq!(emphasis_names("font.otf", "italic")[0], "fonti.otf");
}

#[test]
fn a_family_beside_the_upright_face_answers_with_its_own_bold() {
    let face = std::path::Path::new("C:/Windows/Fonts/georgia.ttf");
    if !face.is_file() {
        return;
    }
    let bold = super::sibling(face, "bold").expect("Georgia ships a bold face");
    assert!(bold.is_file(), "{bold:?}");
    assert_ne!(bold, face.to_path_buf());
}
