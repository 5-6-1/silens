use super::{Parameter, ParameterKind, ParameterValue, ParameterValues};

#[test]
fn switches_and_ranges_declare_their_kind_and_typed_default() {
    let readonly = Parameter::switch("readonly", "只读", false);
    assert!(readonly.is_switch());
    assert_eq!(readonly.kind, ParameterKind::Switch);
    assert_eq!((readonly.step(), readonly.decimals()), (1.0, 0));
    assert_eq!(
        (readonly.min, readonly.max, readonly.default),
        (0.0, 1.0, ParameterValue::Switch(false))
    );

    let outline = Parameter::switch("outline", "config-outline", true);
    assert_eq!(outline.default, ParameterValue::Switch(true));

    let zoom = Parameter::range("zoom", "zoom-label", 10.0, 400.0, 100.0);
    assert!(!zoom.is_switch());
    assert_eq!(zoom.kind, ParameterKind::Range { step: 1.0, decimals: 0 });
    assert_eq!((zoom.step(), zoom.decimals()), (1.0, 0));
    assert_eq!(zoom.number_default(), Some(100.0));
    assert_eq!(zoom.default, ParameterValue::Number(100.0));
}

#[test]
fn text_and_choice_parameters_validate_their_own_types() {
    let label = Parameter::text("label", "label", "initial");
    assert_eq!(label.default, ParameterValue::Text("initial".to_owned()));
    assert_eq!(
        label.validate(ParameterValue::Text("changed".to_owned())),
        Some(ParameterValue::Text("changed".to_owned()))
    );
    assert_eq!(label.validate(ParameterValue::Number(3.0)), None);
    assert_eq!(label.number_default(), None);

    let mode = Parameter::choice("mode", "mode", &["normal", "helix"], "normal");
    assert_eq!(
        mode.validate(ParameterValue::Choice("helix")),
        Some(ParameterValue::Choice("helix"))
    );
    assert_eq!(mode.validate(ParameterValue::Choice("unknown")), None);
    assert_eq!(mode.validate(ParameterValue::Switch(true)), None);
}

#[test]
fn ranges_reject_non_finite_numbers_and_clamp_finite_ones() {
    let zoom = Parameter::range("zoom", "zoom", 10.0, 400.0, 100.0);
    assert_eq!(zoom.validate(ParameterValue::Number(500.0)), Some(ParameterValue::Number(400.0)));
    assert_eq!(zoom.validate(ParameterValue::Number(1.0)), Some(ParameterValue::Number(10.0)));
    assert_eq!(zoom.validate(ParameterValue::Number(f32::NAN)), None);
    assert_eq!(zoom.validate(ParameterValue::Switch(true)), None);
    assert_eq!(readonly_never_accepts_number(), None);
}

fn readonly_never_accepts_number() -> Option<ParameterValue> {
    Parameter::switch("readonly", "readonly", false).validate(ParameterValue::Number(1.0))
}

#[test]
fn numeric_entries_decode_switches_and_ranges_but_not_text() {
    let outline = Parameter::switch("outline", "outline", true);
    assert_eq!(outline.decode_number(0.0), Some(ParameterValue::Switch(false)));
    assert_eq!(outline.decode_number(2.0), Some(ParameterValue::Switch(true)));
    let zoom = Parameter::range("zoom", "zoom", 10.0, 400.0, 100.0);
    assert_eq!(zoom.decode_number(1.0), Some(ParameterValue::Number(10.0)));
    assert_eq!(zoom.decode_number(f32::NAN), None);
    assert_eq!(Parameter::text("label", "label", "x").decode_number(1.0), None);
}

#[test]
fn tables_keep_types_and_provide_numeric_views() {
    let mut values = ParameterValues::new();
    values.insert("outline", true);
    values.insert("zoom", 125.0_f32);
    values.insert("label", String::from("hello"));
    values.insert("mode", ParameterValue::Choice("helix"));
    assert_eq!(values.switch("outline"), Some(true));
    assert_eq!(values.number("outline"), Some(1.0));
    assert_eq!(values.number("zoom"), Some(125.0));
    assert_eq!(values.number("label"), None);
    assert_eq!(values.get("label").and_then(ParameterValue::as_text), Some("hello"));
    assert_eq!(values.keys().count(), 4);
    assert_eq!(values.iter().count(), 4);
    let borrowed = &values;
    assert_eq!(borrowed.into_iter().count(), 4);
    assert!(values.remove("zoom").is_some());
    assert!(!values.contains_key("zoom"));
}
