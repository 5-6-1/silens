use super::*;

/// A pack that carries one profile and one grammar, named after `tag` so two tests never touch
/// the same files (they share one settings folder on purpose: that is where a reader's own files
/// live).
fn sample(name: &str, tag: &str) -> String {
    super::text(&Pack {
        name: name.to_owned(),
        about: "for the tests".to_owned(),
        profiles: BTreeMap::from([(format!("{tag}.conf"), "font_size = 19\n".to_owned())]),
        syntaxes: BTreeMap::from([(
            format!("{tag}.sublime-syntax"),
            format!(
                "name: TinyTest\nscope: source.tinytest\nfile_extensions: [{tag}]\ncontexts:\n  main:\n    - match: '#'\n      scope: comment.line.number-sign.tinytest\n"
            ),
        )]),
    })
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("just-open-pack-tests");
    std::fs::create_dir_all(&dir).expect("a place to work");
    let path = dir.join(format!("{name}-{}.justopen-pack", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn a_pack_keeps_what_it_carries() {
    let text = sample("sample", "sampletag");
    let pack = parse(&text).expect("a pack reads back");
    assert_eq!(pack.name, "sample");
    assert_eq!(pack.about, "for the tests");
    assert!(pack.profiles.contains_key("sampletag.conf"));
    assert_eq!(super::text(&pack), text, "writing it out gives the same file back");
}

#[test]
fn a_pack_without_a_name_is_refused() {
    assert!(parse("{}").is_err());
    assert!(parse("not json at all").is_err());
    assert!(parse(r#"{"name":"x","profiles":{"a.conf":12}}"#).is_err());
}

#[test]
fn importing_writes_the_files_and_removing_takes_them_away() {
    let from = temp("import");
    std::fs::write(&from, sample("import-me", "importtag")).expect("the pack file");
    let answer = import(&from).expect("the import");
    assert_eq!(
        crate::i18n::render_in(
            crate::i18n::Locale::ZhHans,
            "pack-imported",
            &[
                ("name", crate::i18n::Val::Str("import-me".into())),
                ("presets", crate::i18n::Val::Num(1.0)),
                ("syntaxes", crate::i18n::Val::Num(1.0))
            ]
        )
        .as_deref(),
        Some("已导入 import-me：1 个预设，1 个语法")
    );
    assert!(answer.contains("import-me"), "{answer}");

    let root = root().expect("a settings folder");
    let profile = root.join("profiles").join("importtag.conf");
    let grammar = root.join("syntaxes").join("importtag.sublime-syntax");
    assert_eq!(std::fs::read_to_string(&profile).expect("the profile"), "font_size = 19\n");
    assert!(grammar.exists(), "the grammar landed beside the profiles");
    assert!(installed().iter().any(|pack| pack.name == "import-me"), "and the pack is remembered");

    let answer = export("import-me", &from).expect("the export");
    assert!(answer.starts_with("exported import-me to "));
    assert_eq!(
        std::fs::read_to_string(&from).expect("the pack back"),
        sample("import-me", "importtag")
    );

    let answer = remove("import-me").expect("the removal");
    assert_eq!(answer, "removed import-me");
    assert!(!profile.exists(), "the profile the pack wrote is gone");
    assert!(!grammar.exists(), "and so is its grammar");
    assert!(
        !installed().iter().any(|pack| pack.name == "import-me"),
        "nothing is left to remember"
    );
    std::fs::remove_file(&from).ok();
}

#[test]
fn removing_a_pack_leaves_files_it_did_not_write() {
    let from = temp("keep");
    std::fs::write(&from, sample("keep-me", "keeptag")).expect("the pack file");
    import(&from).expect("the import");

    let root = root().expect("a settings folder");
    let mine = root.join("profiles").join("keeptag.conf");
    let other = root.join("profiles").join("not-the-packs.conf");
    std::fs::write(&other, "font_size = 11\n").expect("somebody else's profile");

    remove("keep-me").expect("the removal");
    assert!(!mine.exists());
    assert!(other.exists(), "a file the pack did not name is not the pack's to delete");
    std::fs::remove_file(&other).ok();
    std::fs::remove_file(&from).ok();
}

#[test]
fn a_pack_that_is_not_there_says_so() {
    assert!(export("nobody", &temp("nothing")).is_err());
    assert!(remove("nobody").is_err());
    assert!(import(&temp("missing")).is_err());
}
