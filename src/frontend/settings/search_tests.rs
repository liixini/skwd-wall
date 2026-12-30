use super::*;
use crate::contracts::settings::SettingsSource;
use crate::frontend::settings::test_source::FakeSettingsSource;
use crate::frontend::settings::{RuntimeStatus, place};

fn source<'a>(cfg: &'a dyn SettingsSource, runtime: RuntimeStatus<'a>) -> PlaceSource<'a> {
    PlaceSource {
        cfg,
        themes: &[],
        folders: &[],
        model_task: &crate::contracts::settings::ModelTask::Idle,
        backends: &[],
        runtime,
    }
}

const BROAD: &str = "a";
const ROTATE: &str = "rotate";

fn find(query: &str, cfg: &dyn SettingsSource) -> Vec<SettingsSearchResult> {
    search_settings(query, &source(cfg, RuntimeStatus::default()))
}

#[test]
fn search_aliases_across_tabs() {
    let cfg = FakeSettingsSource::default();
    let battery = find("laptop power", &cfg);
    assert!(!battery.is_empty());
    assert!(battery.iter().any(|result| result.tab.starts_with("system-")));
    let frame_rate = find("frame rate", &cfg);
    assert!(frame_rate.iter().any(|result| result.title.to_lowercase().contains("fps")));
    let engine = find("we workshop", &cfg);
    assert!(engine.iter().any(|result| result.tab.starts_with("wallpapers-")));
}

#[test]
fn page_sections_searchable() {
    let cfg = FakeSettingsSource::default();
    for (query, title) in [
        ("excluded", "Excluded folders"),
        ("folders", "Wallpaper folders"),
        ("profiles", "Profiles"),
    ] {
        let results = find(query, &cfg);
        assert!(
            results.iter().any(|result| {
                result.tab == "library-folders-and-profiles" && result.section_title == title
            }),
            "{query}"
        );
    }
}

#[test]
fn blank_search_empty() {
    let cfg = FakeSettingsSource::default();
    assert!(find("   ", &cfg).is_empty());
}

#[test]
fn search_registered_pack() {
    use crate::contracts::settings::drawing::{PackState, Status};

    let cfg = FakeSettingsSource::default();
    let status = Status {
        pack: PackState::Available,
        pack_path: String::from("/models/manifest.json"),
        ..Status::default()
    };
    let runtime = RuntimeStatus { drawing: Some(&status), ..RuntimeStatus::default() };
    let results = search_settings("Choose processing files", &source(&cfg, runtime));
    let result = results
        .iter()
        .find(|result| {
            result.setting.as_ref().is_some_and(|row| {
                matches!(
                    row.control,
                    Control::ActionBtn { id: super::super::ActionId::ChooseDrawingPack, .. }
                )
            })
        })
        .unwrap();
    let place = source(&cfg, runtime).place(&result.tab);
    assert!(matches!(
        place.sections[result.section].row(result.row).unwrap().control,
        Control::ActionBtn { id: super::super::ActionId::ChooseDrawingPack, .. }
    ));
}

#[test]
fn nested_source_controls_match() {
    let cfg = FakeSettingsSource::default();
    for query in ["show apply button", "SHOW APPLY BUTTON", "Show Apply button"] {
        let results = find(query, &cfg);
        assert_eq!(results.len(), 6, "{query}");
        assert!(results.iter().all(|result| result.tab.starts_with("sources-")));
    }
}

#[test]
fn turkish_search_matches_dotted_and_dotless_i() {
    for (title, query) in [
        ("İndirmeler", "indirmeler"),
        ("Işık", "ışık"),
        ("IŞIK", "ışık"),
        ("İNDİRMELER", "indirmeler"),
    ] {
        assert_eq!(normalized(title), normalized(query), "{title}: {query}");
    }
}

fn hit(title: &str, score: u32, hidden: bool) -> SettingsSearchResult {
    SettingsSearchResult {
        tab: String::new(),
        tab_label: String::new(),
        section: 0,
        section_title: String::new(),
        row: 0,
        title: title.to_string(),
        desc: String::new(),
        value: String::new(),
        setting: None,
        home: None,
        studio: None,
        elsewhere: false,
        score,
        hidden,
    }
}

#[test]
fn hidden_ranks_after_visible() {
    let mut results = vec![hit("Aaa", 2, true), hit("Zzz", 2, false), hit("Mmm", 1, true)];
    rank(&mut results);
    let order: Vec<_> = results.iter().map(|result| result.title.as_str()).collect();
    assert_eq!(order, ["Mmm", "Zzz", "Aaa"]);
}

#[test]
fn results_capped_counted() {
    let cfg = FakeSettingsSource::default();
    let shown = source(&cfg, RuntimeStatus::default());
    let hits = search_hits(BROAD, &search_index(&shown), &shown);
    assert_eq!(hits.shown.len(), RESULT_LIMIT);
    assert!(hits.total > RESULT_LIMIT);
}

#[test]
fn niri_only_on_niri() {
    use crate::contracts::settings::keys;

    let title = |cfg: &FakeSettingsSource| {
        let src = source(cfg, RuntimeStatus::default());
        let places = src.places();
        let found = scan("overview", &places);
        let _ = keys::niri::OVERVIEW_MODE;
        found.iter().any(|hit| hit.title == "Overview mode")
    };
    crate::i18n::with_language("en-US", || {
        assert!(title(&FakeSettingsSource::default().with_niri(true)));
        assert!(!title(&FakeSettingsSource::default().with_niri(false)));
    });
}

#[test]
fn flags_elsewhere_matches() {
    let cfg = FakeSettingsSource::default();
    crate::i18n::with_language("en-US", || {
        let named = find("Max FPS", &cfg);
        assert!(!named[0].elsewhere);
        let alias = find("frame rate", &cfg);
        assert!(alias.iter().any(|hit| hit.title.contains("FPS") && hit.elsewhere));
    });
}

#[test]
fn reread_keeps_order() {
    use crate::contracts::settings::keys;

    let on = FakeSettingsSource::default().with_flag(keys::general::RANDOM_ROTATE, true);
    let off = FakeSettingsSource::default().with_flag(keys::general::RANDOM_ROTATE, false);
    let mut results = search_settings(ROTATE, &source(&on, RuntimeStatus::default()));
    let order: Vec<_> = results.iter().map(|hit| hit.title.clone()).collect();
    assert!(!order.is_empty());
    assert!(reread_settings(&mut results, &source(&off, RuntimeStatus::default())));
    let after: Vec<_> = results.iter().map(|hit| hit.title.clone()).collect();
    assert_eq!(order, after);
    let flipped = results.iter().any(|hit| {
        matches!(
            hit.setting.as_ref().map(|row| &row.control),
            Some(Control::Toggle { path, value: false }) if path == keys::general::RANDOM_ROTATE
        )
    });
    assert!(flipped);
}

#[test]
fn places_feed_results() {
    let cfg = FakeSettingsSource::default().with_niri(true);
    crate::i18n::with_language("en-US", || {
        let src = source(&cfg, RuntimeStatus::default());
        for place in src.places() {
            for section in &place.sections {
                if section.rows().next().is_none() {
                    let hits = find(&section.title, &cfg);
                    assert!(hits.iter().any(|hit| hit.title == section.title), "{}", section.title);
                }
            }
        }
    });
}

fn mode_cfg(mode: &str) -> FakeSettingsSource {
    FakeSettingsSource::default()
        .with_text(crate::contracts::settings::keys::selector::DISPLAY_MODE, mode)
}

#[test]
fn lighthouse_rows_searchable() {
    use crate::contracts::settings::keys::selector as sel;

    crate::i18n::with_language("en-US", || {
        for (query, path) in [
            ("screen edge", sel::LIGHTHOUSE_EDGE),
            ("wide pick", sel::LIGHTHOUSE_SLICES),
            ("coast", sel::LIGHTHOUSE_SCROLL),
            ("cascade", sel::LIGHTHOUSE_LOOK),
            ("turn the page", sel::LIGHTHOUSE_SWAP),
            ("everything in view", sel::LIGHTHOUSE_PREVIEW),
        ] {
            let hit = find(query, &mode_cfg("lighthouse"))
                .into_iter()
                .find(|hit| hit.studio.as_deref() == Some(path))
                .expect(query);
            let opens = matches!(hit.open(), SettingsMsg::FindInStudio(found) if found == path);
            assert!(opens, "{query}");
            assert!(hit.live().is_none(), "{query}");
        }
    });
}

#[test]
fn moved_rows_open_studio() {
    use crate::contracts::settings::keys::filter_bar as bar;

    crate::i18n::with_language("en-US", || {
        let found = find("shape filter", &FakeSettingsSource::default());
        let hit = found.iter().find(|hit| hit.studio.is_some()).expect("studio hit");
        assert_eq!(hit.studio.as_deref(), Some(bar::SHOW_ORIENT));
        assert_eq!(hit.tab_label, "Layout");
        assert_eq!(hit.section_title, "Buttons");
        assert!(!found.iter().any(|hit| hit.studio.is_none() && hit.title == "Shape filter"));
    });
}

#[test]
fn search_composes_once() {
    use crate::frontend::settings::places::OLD_PLACES;
    let cfg = FakeSettingsSource::default();
    let froms = super::super::pages::CATEGORIES.iter().flat_map(|category| category.pages);
    let olds: std::collections::HashSet<_> = froms.flat_map(|page| page.from).collect();
    let before = OLD_PLACES.with(std::cell::Cell::get);
    let _ = find("mute", &cfg);
    assert_eq!(OLD_PLACES.with(std::cell::Cell::get) - before, olds.len());
}

fn landed(hit: &SettingsSearchResult, places: &[Place]) -> Option<String> {
    let place = places.iter().find(|place| place.key == hit.tab)?;
    let row = place.sections.get(hit.section)?.row(hit.row)?;
    row.control.path().map(str::to_string)
}

fn page_title(places: &[Place], path: &str) -> Option<String> {
    let rows = places.iter().flat_map(|place| &place.sections).flat_map(Section::rows);
    rows.into_iter().find(|row| row.control.path() == Some(path)).map(|row| row.title.clone())
}

#[test]
fn sleepers_found_on_pages() {
    use crate::contracts::settings::keys;

    let configs = [
        FakeSettingsSource::default(),
        FakeSettingsSource::default().with_niri(true),
        FakeSettingsSource::default().with_flag(keys::transition::PREVIEW, false),
        FakeSettingsSource::default().with_flag(keys::wallpaper::MUTE, true),
    ];
    crate::i18n::with_language("en-US", || {
        for cfg in &configs {
            let src = source(cfg, RuntimeStatus::default());
            let places = src.places();
            for old in [place::LAYOUT, place::WALLPAPERS, place::COLOURS] {
                for sleeper in src.asleep(old, &src.old_place(old).sections) {
                    let path = sleeper.row.control.path().expect("path");
                    let off_niri = path.starts_with("niri.") && !cfg.is_niri();
                    if off_niri || path == keys::matugen::SCHEME_TYPE {
                        continue;
                    }
                    let title = page_title(&places, path).expect(path);
                    let hits = scan(&title, &places);
                    let own = hits.iter().find(|hit| landed(hit, &places).as_deref() == Some(path));
                    assert!(own.is_some_and(|hit| !hit.hidden), "{path}");
                }
            }
        }
    });
}

fn previewing(on: bool) -> FakeSettingsSource {
    FakeSettingsSource::default()
        .with_flag(crate::contracts::settings::keys::transition::PREVIEW, on)
}

fn preview_hits(cfg: &FakeSettingsSource) -> Vec<SettingsSearchResult> {
    crate::i18n::with_language("en-US", || find("preview frame rate", cfg))
}

fn preview_fps(results: &[SettingsSearchResult]) -> Option<&SettingsSearchResult> {
    use crate::contracts::settings::keys::transition::PREVIEW_FPS;
    results.iter().find(|hit| hit.live().and_then(|row| row.control.path()) == Some(PREVIEW_FPS))
}

#[test]
fn preview_off_stays_live() {
    let mut results = preview_hits(&previewing(false));
    let before = results.len();
    assert!(preview_fps(&results).is_some());
    let on = previewing(true);
    assert!(reread_settings(&mut results, &source(&on, RuntimeStatus::default())));
    assert_eq!(results.len(), before);
    assert!(preview_fps(&results).is_some());
}

#[test]
fn preview_value_refreshes() {
    use crate::contracts::settings::keys::transition::PREVIEW_FPS;

    let first = previewing(false).with_text(PREVIEW_FPS, "24");
    let second = previewing(false).with_text(PREVIEW_FPS, "48");
    let mut results = preview_hits(&first);
    let before = preview_fps(&results).expect("fps").value.clone();
    reread_settings(&mut results, &source(&second, RuntimeStatus::default()));
    assert_ne!(preview_fps(&results).expect("fps").value, before);
}

#[test]
fn muted_volume_editable() {
    use crate::contracts::settings::keys;

    let muted = FakeSettingsSource::default().with_flag(keys::wallpaper::MUTE, true);
    let found = crate::i18n::with_language("en-US", || find("Wallpaper volume", &muted));
    let volume = found.iter().find(|hit| hit.title == "Wallpaper volume").expect("volume");
    assert_eq!(volume.tab, "wallpapers-sound");
    assert!(volume.live().is_some());
}

#[test]
fn key_hit_label() {
    use crate::contracts::settings::keys::keybind;
    let cfg = FakeSettingsSource::default().with_text(keybind::LAYOUT_STUDIO, "shift+l");
    let hits = find("open layout", &cfg);
    let hit = hits.iter().find(|hit| hit.title == "Open Layout").expect("key hit");
    assert_eq!(hit.value, "Shift+L");
    let unset = find("open layout", &FakeSettingsSource::default());
    assert!(unset.iter().any(|hit| hit.value == "Shift+L"));
}
