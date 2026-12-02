use super::*;

fn offers(mounted: &[&str]) -> Vec<Offer> {
    ["alpha", "beta", "gamma"]
        .iter()
        .map(|name| Offer {
            name: (*name).to_owned(),
            about: String::new(),
            shipped: true,
            mounted: mounted.contains(name),
        })
        .collect()
}

fn settings_with(mount: &[&str]) -> Settings {
    Settings { mount: mount.iter().map(|name| (*name).to_owned()).collect(), ..Default::default() }
}

#[test]
fn what_was_mounted_keeps_its_place_in_the_order() {
    let settings = settings_with(&["gamma", "alpha"]);
    let list = mount_list(&settings, &offers(&["alpha", "gamma"]));
    assert_eq!(list, vec!["gamma".to_owned(), "alpha".to_owned()], "order decides who wins");
}

#[test]
fn a_new_tick_goes_on_the_end_so_it_wins() {
    let settings = settings_with(&["gamma"]);
    let list = mount_list(&settings, &offers(&["gamma", "alpha"]));
    assert_eq!(list, vec!["gamma".to_owned(), "alpha".to_owned()]);
}

#[test]
fn an_unticked_pack_leaves_the_list() {
    let settings = settings_with(&["alpha", "gamma"]);
    let list = mount_list(&settings, &offers(&["gamma"]));
    assert_eq!(list, vec!["gamma".to_owned()], "only what is ticked survives");
}

#[test]
fn unmounting_everything_leaves_an_empty_list() {
    let settings = settings_with(&["alpha"]);
    assert!(mount_list(&settings, &offers(&[])).is_empty());
}

#[test]
fn a_mount_line_naming_a_file_that_is_gone_is_dropped() {
    let settings = settings_with(&["deleted"]);
    assert!(mount_list(&settings, &offers(&[])).is_empty(), "the file is not there to mount");
    assert_eq!(
        mount_list(&settings, &offers(&["alpha"])),
        vec!["alpha".to_owned()],
        "and what is there, and ticked, is what gets mounted"
    );
}

/// Pressing 保存 writes the ticks even when they happen to be the ones already stored — the old
/// code compared and then returned, so a reader who had ticked nothing new saw nothing happen.
#[test]
fn saving_writes_the_ticks_that_were_already_there() {
    let mut window = Window {
        offers: offers(&["alpha", "gamma"]),
        settings: settings_with(&["alpha"]),
        wrote: false,
    };
    window.write();
    assert!(window.wrote);
    assert_eq!(window.settings.mount, vec!["alpha".to_owned(), "gamma".to_owned()]);
}
