use super::*;
use crate::contracts::settings::{ModelTask, ModelWork};
use crate::frontend::settings::place;
use crate::frontend::settings::places::drawn;
use crate::frontend::settings::test_source::{
    FakeSettingsSource, place_source as source, plain as shown, render,
};
use crate::frontend::ui::calm::sentinel;

const ARGS: [&str; 4] = ["val", "end", "folder", "model"];

fn filled<'a>(
    slot: &str,
    mark: &'a str,
    choices: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    let mut pairs: Vec<(&str, &str)> =
        ARGS.iter().map(|arg| (*arg, if *arg == slot { mark } else { "" })).collect();
    pairs.extend(choices);
    pairs
}

fn sections(cfg: &dyn SettingsSource) -> Vec<Section> {
    crate::i18n::with_language("en-US", || source(cfg).place(place::BAR).sections)
}

fn section(cfg: &dyn SettingsSource, key: &str) -> Section {
    sections(cfg).into_iter().find(|section| section.id.key == key).expect("section")
}

fn paths(rows: &[Row]) -> Vec<&str> {
    rows.iter().filter_map(|row| row.control.path()).collect()
}

fn actions(rows: &[Row]) -> Vec<ActionId> {
    rows.iter()
        .filter_map(|row| match &row.control {
            Control::ActionBtn { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect()
}

fn models(active: usize) -> FakeSettingsSource {
    let manifest = |at: usize| format!("/models/{at}/semantic-pack.json");
    FakeSettingsSource::default()
        .with_array_len(semantic::MODELS, 2)
        .with_text("semantic.models.0.manifest", &manifest(0))
        .with_text("semantic.models.1.manifest", &manifest(1))
        .with_text(semantic::MANIFEST, &manifest(active))
}

#[test]
fn board_sections_only() {
    let keys: Vec<_> =
        sections(&FakeSettingsSource::default()).iter().map(|section| section.id.key).collect();
    assert_eq!(keys, [FILTER, START, SEARCH]);
}

#[test]
fn filter_points_studio() {
    let filter = section(&FakeSettingsSource::default(), FILTER);
    assert_eq!(actions(&filter.head), [ActionId::OpenStudio(bar::VISUAL_STYLE.to_owned())]);
    assert!(filter.groups.is_empty());
    assert!(shown(&filter.say.text).ends_with("in Layout."));
}

#[test]
fn moved_rows_left() {
    let cfg = FakeSettingsSource::default().with_array_len(bar::RESOLUTION_PRESETS, 2);
    for section in sections(&cfg) {
        for row in section.rows() {
            let moved = row.control.path().is_some_and(super::super::studio::owns);
            assert!(!moved, "{:?}", row.control.path());
            assert!(!matches!(row.control, Control::ActionChips { .. }), "{}", row.title);
        }
    }
}

#[test]
fn search_sentence_states() {
    let off = FakeSettingsSource::default().with_flag(semantic::ENABLED, false);
    for (cfg, expected) in [
        (FakeSettingsSource::default(), "Describe search uses [0]."),
        (
            off,
            "Describe search is off, so [0] does not load and nothing is indexed. Tags keep working.",
        ),
    ] {
        let search = section(&cfg, SEARCH);
        assert_eq!(shown(&search.say.text), expected);
        assert!(search.master.is_none());
    }
}

#[test]
fn active_model_first() {
    let search = section(&models(1), SEARCH);
    let [searching, chosen] = &search.groups[..] else { panic!("two columns") };
    assert!(paths(&searching.rows).is_empty());
    assert_eq!(
        actions(&searching.rows),
        [ActionId::ImportSemanticModel, ActionId::AddSemanticModel]
    );
    assert_eq!(paths(&chosen.rows), ["semantic.models.1.name", "semantic.models.1.manifest"]);
    assert_eq!(
        actions(&chosen.rows),
        [
            ActionId::RemoveSemanticModel(1),
            ActionId::DeleteActiveSemanticModel,
            ActionId::DeleteSemanticModel(0),
            ActionId::RemoveSemanticModel(0)
        ]
    );
    assert_eq!(chosen.rows[0].hint(), "Shown in the active-model list");
    let other = &chosen.rows[4];
    assert_eq!((other.title.as_str(), other.hint()), ("Model 1", "Not in use"));
    assert_eq!(chosen.rows[5].look.cell, Cell::Joined);
    assert!(search.foot.as_deref().is_some_and(|foot| foot.starts_with("Lens builds")));
}

#[test]
fn head_rows_drawn() {
    for cfg in [
        FakeSettingsSource::default(),
        models(0),
        FakeSettingsSource::default().with_flag(semantic::ENABLED, false),
    ] {
        let composed = crate::i18n::with_language("en-US", || compose(&source(&cfg)));
        assert!(composed.iter().all(drawn));
        assert_eq!(composed.len(), 3);
    }
}

#[test]
fn sentences_keep_slots() {
    let mark = sentinel(0).expect("slot").to_string();
    let says = [(START_SAY, "folder", STICKY), (SEARCH_SAY, "model", DESCRIBING)];
    for language in crate::i18n::LANGUAGES {
        for (key, slot, choice) in &says {
            for on in [false, true] {
                let text = render(language.tag, key, &filled(slot, &mark, &[choice.pick(on)]));
                assert_eq!(text.matches(mark.as_str()).count(), 1, "{} {key} {text}", language.tag);
            }
        }
    }
}

#[test]
fn selectors_change_text() {
    for language in crate::i18n::LANGUAGES {
        for (key, choice) in [(START_SAY, STICKY), (SEARCH_SAY, DESCRIBING)] {
            let say = |on: bool| render(language.tag, key, &filled("", "", &[choice.pick(on)]));
            assert_ne!(say(true), say(false), "{} {key}", language.tag);
        }
    }
}

#[test]
fn start_sentence_states() {
    for (sticky, expected) in [
        (true, "The picker opens on [0] and keeps your filters after it closes."),
        (false, "The picker opens on [0] and resets your filters each time it opens."),
    ] {
        let cfg = FakeSettingsSource::default().with_flag(bar::STICKY, sticky);
        let start = section(&cfg, START);
        assert_eq!(shown(&start.say.text), expected);
        assert_eq!(paths(&start.head), [bar::DEFAULT_FOLDER]);
        assert_eq!(start.groups[0].rows[0].control.path(), Some(bar::STICKY));
    }
}

#[test]
fn model_status_spoken() {
    let cfg = FakeSettingsSource::default();
    let task = ModelTask::Running(ModelWork::Import);
    let status = PlaceSource { model_task: &task, ..source(&cfg) };
    let search = crate::i18n::with_language("en-US", || compose(&status)).pop().expect("search");
    let row = &search.groups[0].rows[0];
    assert_eq!(row.title, "Model status");
    assert!(row.desc.starts_with("Importing the model pack"), "{}", row.desc);
}

#[test]
fn unnamed_model_numbered() {
    let chosen = section(&models(1), SEARCH).groups.swap_remove(1).rows;
    let named = labels(&chosen);
    assert_eq!(named[2..], ["Delete Model 1", "Forget Model 1"]);
}

#[test]
fn long_name_whole() {
    let long = "A very long semantic model name that nobody should have to read in a button";
    let cfg = models(1).with_text("semantic.models.0.name", long);
    let chosen = section(&cfg, SEARCH).groups.swap_remove(1).rows;
    let named = labels(&chosen);
    assert_eq!(named[2], format!("Delete {long}"));
    assert_eq!(named[3], format!("Forget {long}"));
    assert_eq!(chosen[4].title, long);
}

#[test]
fn every_locale_names() {
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            for key in [DELETE_NAMED, FORGET_NAMED] {
                assert!(tr_args!(key, name => "PE-Core").contains("PE-Core"), "{}", language.tag);
            }
        });
    }
}

#[test]
fn start_position_stays_layout() {
    let cfg = FakeSettingsSource::default();
    let results = crate::i18n::with_language("en-US", || {
        crate::frontend::settings::search_settings("Start position", &source(&cfg))
    });
    assert_eq!(results.first().map(|result| result.tab.as_str()), Some("picker-behaviour"));
}

fn labels(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .filter_map(|row| match &row.control {
            Control::ActionBtn { label, .. } => Some(label.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn removals_name_model() {
    let cfg = models(1)
        .with_text("semantic.models.0.name", "SigLIP2 B/16 large")
        .with_text("semantic.models.1.name", "PE-Core L14 336");
    let chosen = section(&cfg, SEARCH).groups.swap_remove(1).rows;
    assert_eq!(
        labels(&chosen),
        ["Forget model", "Delete model", "Delete SigLIP2 B/16 large", "Forget SigLIP2 B/16 large"]
    );
    assert_eq!(chosen[4].title, "SigLIP2 B/16 large");
}
