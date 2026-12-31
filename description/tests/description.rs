//! `effect.json` as OpenRecord reads it.

use std::path::Path;

use openrecord_domain::plugin::settings::SettingValues;
use openrecord_plugins::card_effect::CardEffect;

fn effect() -> CardEffect {
    let plugin = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let file = |name: &str| std::fs::read(plugin.join(name)).ok();
    let description = file("effect.json").unwrap();
    CardEffect::read(&description, file).expect("effect.json breaks a rule of OpenRecord")
}

fn values(pairs: &[(&str, &str)]) -> SettingValues {
    let pairs = pairs.iter();
    pairs.map(|(k, v)| ((*k).into(), (*v).into())).collect()
}

#[test]
fn each_type_of_blur_runs_its_own_passes() {
    let effect = effect();
    let description = &effect.description;
    let left_out = |kind| description.left_out(&values(&[("type", kind)]));
    assert_eq!(description.passes.len(), 12);
    assert_eq!(left_out("soft"), 1 << 10, "without the motion pass");
    assert_eq!(left_out("motion"), (1 << 10) - 1, "without the ten others");
}

#[test]
fn each_type_of_blur_shows_its_own_settings() {
    let effect = effect();
    let shown = |pairs: &[(&str, &str)]| -> Vec<String> {
        let shown = effect.description.shown(&values(pairs));
        shown.iter().map(|setting| setting.key.clone()).collect()
    };
    let first = shown(&[]);
    for key in [
        "type", "soft", "strength", "area", "x", "y", "mask", "margin", "tint",
    ] {
        assert!(first.contains(&key.to_owned()), "{key}");
    }
    for key in ["motion", "angle", "width", "feather"] {
        assert!(!first.contains(&key.to_owned()), "{key}");
    }
    assert!(shown(&[("type", "motion")]).contains(&"angle".to_owned()));
    assert!(shown(&[("area", "true")]).contains(&"feather".to_owned()));
}

#[test]
fn a_preset_gives_values_the_settings_take() {
    let effect = effect();
    for preset in &effect.description.presets {
        for (key, value) in &preset.values {
            let settings = &effect.description.settings;
            let setting = settings.iter().find(|s| s.key == *key).unwrap();
            assert_eq!(setting.value_in(&preset.values), *value, "{key}");
        }
    }
}

#[test]
fn the_margin_is_the_room_around_the_source() {
    let effect = effect();
    let grow = |margin| effect.description.grow_in(&values(&[("margin", margin)]));
    assert_eq!((grow("0"), grow("40"), grow("9000")), (0, 40, 512));
}

#[test]
fn a_source_is_hidden_rather_than_shown_sharp() {
    let description = effect().description;
    assert!(description.hides_in(&values(&[])));
}
