//! The guards that keep the cards with the plain configuration.

/// The shell must not draw a card: the prefix list, the register list, the command line, the picker
/// and the jump notice all belong to the body that opens them.
#[test]
fn the_shell_draws_no_card() {
    let shell = [
        ("ui/frame.rs", include_str!("../../../app/ui/chrome/frame.rs")),
        ("ui/menu.rs", include_str!("../../../app/ui/menus/menu.rs")),
        ("ui/overlays.rs", include_str!("../../../app/ui/chrome/overlays.rs")),
    ];
    for (name, source) in shell {
        for line in source.lines() {
            assert!(
                !line.contains("helix_menu::") && !line.contains("helix_picker::"),
                "{name} still draws a card: {line}"
            );
        }
    }
}

/// And the cards are drawn by the configuration that owns them.
#[test]
fn the_plain_configuration_draws_the_cards() {
    let body = include_str!("../../../app/view/render/body_dispatch.rs");
    assert!(
        body.contains("plain::overlays::draw(ui, session, &facts)"),
        "the body has to hand the cards to the overlays module with the tab's own session"
    );
    assert!(
        body.contains("plain::overlays::carry_out(self, request, ui.ctx())"),
        "the body carries out what the cards asked the window to do"
    );
    assert!(
        include_str!("overlays.rs").contains("helix_menu::show"),
        "the prefix card is drawn in overlays.rs"
    );
}
