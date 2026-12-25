use super::*;

/// A profile on disk, as the reader would have put it there.
fn write_profile(name: &str, body: &str) -> PathBuf {
    let (dir, _) = dirs().into_iter().next().expect("a profile directory");
    std::fs::create_dir_all(&dir).expect("the profile directory");
    let path = dir.join(format!("{name}.conf"));
    std::fs::write(&path, body).expect("a profile");
    path
}

/// Settings with `names` mounted, over a reader's file that says `own`.
fn mounted(own: &str, names: &[&str]) -> Settings {
    let mut settings = Settings::parse(own);
    settings.mount = names.iter().map(|name| (*name).to_owned()).collect();
    apply(&mut settings);
    settings
}

#[test]
fn a_profile_is_read_as_keys_and_one_line_about_itself() {
    let path = write_profile(
        "readable",
        "# a layer\n\n[window]\nfont_size = 17\n\nabout = a tighter reading face\n",
    );
    let profile = Profile::read(&path, false).expect("the profile reads");
    assert_eq!(profile.name, "readable");
    assert_eq!(profile.about, "a tighter reading face");
    assert_eq!(profile.keys.len(), 2, "font_size and about, and no heading");
    assert!(profile.keys.iter().any(|(key, value)| key == "font_size" && value == "17"));
}

#[test]
fn a_mounted_profile_lays_its_keys_over_the_readers_own() {
    write_profile("tight", "font_size = 16\n");
    let settings = mounted("font_size = 13\nwrap = false\n", &["tight"]);
    assert_eq!(settings.font_size, 16.0, "the profile wins for the key it names");
    assert!(!settings.wrap, "and leaves every key it does not name alone");
    assert_eq!(settings.sources.get("font_size").map(String::as_str), Some("tight"));
    assert!(!settings.sources.contains_key("wrap"), "the reader's own key has no profile");
}

#[test]
fn the_readers_file_does_not_absorb_a_profiles_keys() {
    write_profile("loose", "wrap = true\n");
    let settings = mounted("font_size = 13\nwrap = false\n", &["loose"]);
    assert!(settings.wrap, "the profile is in force…");
    let wrap = crate::i18n::t("view-wrap");
    assert!(
        !settings.render().contains(&format!("{wrap} = true")),
        "…but the file the reader owns only records their own decision"
    );
    assert!(settings.render().contains("mount = \"loose\""), "the mount list is the reader's");
    assert!(
        settings.render_effective().contains(&format!("{wrap} = true")),
        "the report shows what is in force"
    );
}

#[test]
fn unmounting_puts_the_readers_value_back() {
    write_profile("off-again", "font_size = 22\n");
    let settings = mounted("font_size = 13\n", &[]);
    assert_eq!(settings.font_size, 13.0, "with nothing mounted the reader's size is the size");
    assert!(settings.sources.is_empty(), "and nothing claims a key");
}

#[test]
fn a_later_profile_corrects_an_earlier_one() {
    write_profile("first", "font_size = 15\nwrap = true\n");
    write_profile("second", "font_size = 18\n");
    let settings = mounted("font_size = 13\n", &["first", "second"]);
    assert_eq!(settings.font_size, 18.0, "the later mount speaks last");
    assert!(settings.wrap, "the earlier one still supplies what nobody corrected");
    assert_eq!(settings.sources.get("font_size").map(String::as_str), Some("second"));
    assert_eq!(settings.sources.get("wrap").map(String::as_str), Some("first"));
}

#[test]
fn the_readers_own_profile_wins_over_a_shipped_one() {
    let (own, _) = dirs().into_iter().next().expect("a profile directory");
    let (shipped, _) = dirs().into_iter().nth(1).expect("a shipped directory");
    std::fs::create_dir_all(&own).expect("the profile directory");
    std::fs::create_dir_all(&shipped).expect("the shipped directory");
    std::fs::write(shipped.join("clash.conf"), "font_size = 11\n").expect("a shipped profile");
    std::fs::write(own.join("clash.conf"), "font_size = 20\n").expect("the reader's profile");
    let found = find("clash").expect("one of the two");
    assert_eq!(found.dir, own.join("clash.conf"), "the reader's own file is the one used");
    let settings = mounted("font_size = 13\n", &["clash"]);
    assert_eq!(settings.font_size, 20.0);
    std::fs::remove_file(shipped.join("clash.conf")).ok();
    std::fs::remove_file(own.join("clash.conf")).ok();
}

#[test]
fn a_profile_may_not_mount_another_profile() {
    write_profile("sneaky", "mount = another\nfont_size = 14\n");
    let settings = mounted("font_size = 13\n", &["sneaky"]);
    assert_eq!(settings.mount, vec!["sneaky".to_owned()], "the mount list stays the reader's");
    assert_eq!(settings.font_size, 14.0);
}

#[test]
fn a_key_a_profile_cannot_write_is_left_alone() {
    write_profile("nonsense", "no_such_key = 4\nfont_size = 19\n");
    let settings = mounted("font_size = 13\n", &["nonsense"]);
    assert_eq!(settings.font_size, 19.0, "the key that exists still applies");
    assert!(!settings.sources.contains_key("no_such_key"), "the one that does not is not recorded");
}

#[test]
fn stripping_leaves_comments_and_sections_in_place() {
    let mut sources = std::collections::BTreeMap::new();
    sources.insert("font_size".to_owned(), "tight".to_owned());
    let text = "# silens settings\n\n[window]\nfont_size = 16\nwrap = true\n";
    let kept = strip(text, &sources);
    assert!(!kept.contains("font_size"), "the supplied key is gone");
    assert!(kept.contains("[window]") && kept.contains("wrap = true"), "the rest is intact");
}

/// The four commands, in one test on purpose: they all write the one settings file a test binary
/// owns, so running them side by side would have them overwrite each other.
#[test]
fn the_layer_commands_mount_unmount_and_remove() {
    let path = write_profile("cli-layer", "font_size = 21\nabout = for the command line\n");
    let mut app = crate::App::new();

    let listed = app.profiles_text();
    assert!(listed.contains("cli-layer"), "a profile on disk is on offer: {listed}");
    assert!(!listed.contains("cli-layer\tmounted"), "and starts unmounted");

    assert_eq!(app.attach("cli-layer").trim_end(), "mounted: cli-layer");
    assert_eq!(app.settings.font_size, 21.0, "the window is on the new size at once");
    assert_eq!(app.settings.sources.get("font_size").map(String::as_str), Some("cli-layer"));
    let file = Settings::load().render();
    assert!(file.contains("mount = \"cli-layer\""), "the mount list is saved: {file}");
    let size = crate::i18n::t("view-size");
    assert!(!file.contains(&format!("{size} = 21")), "the profile's value stays out of the file");

    assert_eq!(app.detach("cli-layer").trim_end(), "mounted: none");
    assert_eq!(app.settings.font_size, 13.0, "unmounting brings the reader's own value back");

    assert_eq!(
        app.attach("nothing-of-the-sort").trim_end(),
        "error: no such preset: nothing-of-the-sort"
    );
    let removed = app.remove("cli-layer");
    assert_eq!(removed.trim_end(), "removed cli-layer");
    assert!(!path.exists(), "the file is gone");

    let (shipped, _) = dirs().into_iter().nth(1).expect("a shipped directory");
    std::fs::create_dir_all(&shipped).expect("the shipped directory");
    std::fs::write(shipped.join("comes-with.conf"), "font_size = 12\n").expect("a shipped profile");
    assert!(
        app.remove("comes-with").contains("can be uninstalled but not removed"),
        "a shipped profile is not the reader's to delete"
    );
    std::fs::remove_file(shipped.join("comes-with.conf")).ok();
}
