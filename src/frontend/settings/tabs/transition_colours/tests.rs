#![cfg(test)]

use paper_control::transitions::{COLOURABLE_TRANSITIONS, ColourSource, PHOTO_CUTOUT};

use super::{Builder, SLOT_LABELS, SOURCES, catalogue_default, colours, slot_original};
use crate::contracts::settings::{colour_key, keys};
use crate::frontend::settings::Control;
use crate::frontend::settings::test_source::FakeSettingsSource;

fn controls(shader: &str, source: Option<&str>) -> Vec<Control> {
    let mut cfg = FakeSettingsSource::default().with_text(keys::transition::SHADER, shader);
    if let Some(source) = source {
        cfg = cfg.with_text(&colour_key(shader, keys::transition::COLOR_SOURCE), source);
    }
    let mut builder = Builder { cfg: &cfg, cards: Vec::new() };
    builder.card(crate::i18n::text("settings-transitions-transitions-card"), "");
    colours(&mut builder, shader, false);
    builder.cards.remove(0).1.into_iter().map(|row| row.control).collect()
}

#[test]
fn colourable_only() {
    for shader in ["random", "studio", "crossfade", "crop-relay"] {
        assert!(controls(shader, None).is_empty(), "{shader}");
    }
    assert_eq!(controls(PHOTO_CUTOUT, None).len(), 1);
}

#[test]
fn source_defaults_from_catalogue() {
    for transition in COLOURABLE_TRANSITIONS {
        let shown = controls(transition.id, None);
        let [Control::Dropdown { current, .. }] = shown.as_slice() else {
            panic!("{}", transition.id);
        };
        let default = SOURCES.iter().find(|row| row.0 == transition.source).unwrap();
        assert_eq!(current, default.1);
    }
}

#[test]
fn custom_rows_per_slot() {
    let transition = &COLOURABLE_TRANSITIONS[0];
    let picked = colour_key(transition.id, transition.slots[1].key);
    let cfg = FakeSettingsSource::default()
        .with_text(keys::transition::SHADER, transition.id)
        .with_text(&colour_key(transition.id, keys::transition::COLOR_SOURCE), "custom")
        .with_text(&picked, "#102030");
    let mut builder = Builder { cfg: &cfg, cards: Vec::new() };
    builder.card(crate::i18n::text("settings-transitions-transitions-card"), "");
    colours(&mut builder, transition.id, false);
    let rows: Vec<(String, String)> = builder.cards[0]
        .1
        .iter()
        .filter_map(|row| match &row.control {
            Control::Colour { path, hex } => Some((path.clone(), hex.clone())),
            _ => None,
        })
        .collect();
    let expected: Vec<(String, String)> = transition
        .slots
        .iter()
        .map(|slot| {
            let path = colour_key(transition.id, slot.key);
            let hex =
                if path == picked { String::from("#102030") } else { super::hex(slot.original) };
            (path, hex)
        })
        .collect();
    assert_eq!(rows, expected);
}

#[test]
fn custom_only_shows_slots() {
    for source in ["original", "palette"] {
        assert_eq!(controls(PHOTO_CUTOUT, Some(source)).len(), 1, "{source}");
    }
}

#[test]
fn sources_match_wire() {
    for (source, value, label) in SOURCES {
        assert_eq!(
            serde_json::from_value::<ColourSource>(serde_json::json!(value)).unwrap(),
            source
        );
        assert_ne!(crate::i18n::tr(label), label);
    }
}

#[test]
fn labels_match_catalogue() {
    let slots: std::collections::BTreeSet<_> = COLOURABLE_TRANSITIONS
        .iter()
        .flat_map(|transition| transition.slots.iter().map(|slot| slot.key))
        .collect();
    let labelled: std::collections::BTreeSet<_> = SLOT_LABELS.iter().map(|row| row.0).collect();
    assert_eq!(slots, labelled);
    for (_, label) in SLOT_LABELS {
        assert_ne!(crate::i18n::tr(label), label);
    }
}

#[test]
fn defaults_by_path() {
    let transition = &COLOURABLE_TRANSITIONS[0];
    let source = colour_key(transition.id, keys::transition::COLOR_SOURCE);
    assert_eq!(catalogue_default(&source).as_deref(), Some("original"));
    assert_eq!(catalogue_default(keys::drawing::INK_COLOR), None);
}

#[test]
fn originals_by_path() {
    let transition = &COLOURABLE_TRANSITIONS[0];
    let slot = transition.slots[0];
    assert_eq!(
        slot_original(&colour_key(transition.id, slot.key)),
        Some(super::hex(slot.original))
    );
    assert_eq!(slot_original(keys::drawing::PAPER_COLOR), None);
}

#[test]
fn labels_distinct() {
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            for transition in COLOURABLE_TRANSITIONS {
                let mut labels = vec![crate::i18n::tr("settings-transitions-colours-label")];
                labels.extend(transition.slots.iter().map(|slot| super::slot_label(slot.key)));
                let unique: std::collections::BTreeSet<_> = labels.iter().collect();
                assert_eq!(unique.len(), labels.len(), "{} {}", language.tag, transition.id);
            }
        });
    }
}
