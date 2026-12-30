use std::collections::BTreeMap;

use super::*;
use crate::contracts::daemon::{
    LibraryWatchMode, LibraryWatchStatus, PlaybackStatus, WeatherSource, WeatherState,
    WeatherStatus,
};
use crate::contracts::settings::drawing::{
    CpuTimeout, PackIssue, PackPolicy, PackState, Phase, SlowCause, Status,
};
use crate::contracts::settings::{ModelTask, ModelWork};
use crate::contracts::settings::{SettingsSource, keys};
use crate::frontend::settings::page_key as key;
use crate::frontend::settings::test_source::{
    FakeSettingsSource, place_source, plain, weather_status,
};
use crate::frontend::settings::{
    Control, Row, RuntimeStatus, control_id, place_crumb, place_title,
};

const OLD_PLACES: [&str; 9] = [
    place::LAYOUT,
    place::BAR,
    place::WALLPAPERS,
    place::COLOURS,
    place::LIBRARY,
    place::SOURCES,
    place::AUTOMATION,
    place::KEYBINDS,
    place::SYSTEM,
];

const DROPPED: [&str; 3] = ["open-studio", "preview", "code"];
const NIRI_ROWS: &str = "niri.";
const EITHER: [(&str, &str); 1] = [(keys::theme::SCHEME, keys::matugen::SCHEME_TYPE)];
const DROPPED_TITLES: [&str; 2] =
    ["settings-wallpapers-plasma-off-row", "settings-wallpapers-blur"];

fn fixtures() -> Vec<FakeSettingsSource> {
    vec![
        FakeSettingsSource::default(),
        FakeSettingsSource::default().with_niri(true),
        FakeSettingsSource::default()
            .with_text(keys::paper::ENGINE, "awww")
            .with_text(keys::theme::ENGINE, "matugen")
            .with_text(keys::lock_screens::MODE, "static")
            .with_text(keys::plasma::LOCK_SCREEN_MODE, "static"),
    ]
}

fn identity(row: &Row) -> String {
    match &row.control {
        Control::Preview => String::from("preview"),
        Control::Code { .. } => String::from("code"),
        Control::Static if row.title == tr(STATUS) => format!("{} {}", row.title, row.desc),
        control => control_id::tag(control).map_or_else(|| row.title.clone(), |tag| tag.function),
    }
}

fn dropped(name: &str) -> bool {
    DROPPED.iter().any(|gone| name.starts_with(gone))
        || DROPPED_TITLES.iter().any(|gone| name == tr(gone))
}

fn tally(rows: impl Iterator<Item = Row>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for row in rows {
        *counts.entry(identity(&row)).or_insert(0) += 1;
    }
    counts
}

#[test]
fn nine_categories() {
    let pages: Vec<_> = page_keys().collect();
    assert_eq!(CATEGORIES.len(), 9);
    assert_eq!(pages.len(), 36);
    let unique: std::collections::BTreeSet<_> = pages.iter().collect();
    assert_eq!(unique.len(), pages.len());
}

#[test]
fn rows_owned_once() {
    for cfg in fixtures() {
        let source = place_source(&cfg);
        let old = OLD_PLACES.iter().flat_map(|key| {
            let place = source.old_place(key);
            let asleep = source.asleep(key, &place.sections).into_iter().map(|asleep| asleep.row);
            place
                .sections
                .into_iter()
                .flat_map(Section::into_rows)
                .chain(asleep)
                .collect::<Vec<_>>()
        });
        let niri_only = |row: &Row| {
            !cfg.is_niri() && row.control.path().is_some_and(|path| path.starts_with(NIRI_ROWS))
        };
        let wanted = tally(old.filter(|row| !dropped(&identity(row)) && !niri_only(row)));
        let shown = tally(source.places().into_iter().flat_map(|place| {
            place
                .sections
                .into_iter()
                .filter(|section| section.id.key != POINTER)
                .flat_map(Section::into_rows)
                .filter(|row| !matches!(row.control, Control::Fold { .. }))
        }));
        let partner = |name: &str| {
            EITHER.iter().find_map(|(first, second)| match name {
                _ if name == *first => Some(*second),
                _ if name == *second => Some(*first),
                _ => None,
            })
        };
        let missing: Vec<_> = wanted
            .keys()
            .filter(|name| !shown.contains_key(*name))
            .filter(|name| partner(name).is_none_or(|other| !shown.contains_key(other)))
            .collect();
        let twice: Vec<_> = shown
            .iter()
            .filter(|(name, count)| **count > wanted.get(*name).copied().unwrap_or(1))
            .collect();
        assert!(missing.is_empty(), "missing {missing:?}");
        assert!(twice.is_empty(), "twice {twice:?}");
    }
}

#[test]
fn studio_rows_absent() {
    for cfg in fixtures() {
        for place in place_source(&cfg).places() {
            for row in place.sections.iter().flat_map(Section::rows) {
                let path = row.control.path().unwrap_or_default();
                assert!(
                    !crate::frontend::settings::studio_owns(&cfg, path),
                    "{} {path}",
                    place.key
                );
            }
        }
    }
}

#[test]
fn routes_land_pages() {
    for (route, page) in [
        ("home", place::HOME),
        ("layout", key::PICKER_BEHAVIOUR),
        ("bar", key::PICKER_BEHAVIOUR),
        ("picker", key::PICKER_BEHAVIOUR),
        ("search", key::PICKER_FIND_BY_DESCRIPTION),
        ("filter", key::PICKER_BEHAVIOUR),
        ("position", key::PICKER_BEHAVIOUR),
        ("motion", key::PICKER_BEHAVIOUR),
        ("wallpapers", key::WALLPAPERS_DISPLAYS),
        ("displays", key::WALLPAPERS_DISPLAYS),
        ("playback", key::WALLPAPERS_PLAYBACK),
        ("transitions", key::WALLPAPERS_PLAYBACK),
        ("colours", key::COLOURS_PALETTE_SOURCE),
        ("theme", key::COLOURS_PALETTE_SOURCE),
        ("integrations", key::COLOURS_SHELLS),
        ("desktop", key::DESKTOP_LOCK_SCREENS),
        ("library", key::LIBRARY_FOLDERS_AND_PROFILES),
        ("sources", key::SOURCES_WALLHAVEN),
        ("automation", key::AUTOMATION_ROTATION_AND_SCHEDULE),
        ("keybinds", key::KEYBINDS_ALL_KEYS),
        ("system", key::SYSTEM_GENERAL),
        ("app", key::SYSTEM_GENERAL),
        ("performance", key::SYSTEM_PERFORMANCE),
        ("language", key::SYSTEM_GENERAL),
        ("power", key::SYSTEM_BATTERY),
        ("tagging", key::PICKER_FIND_BY_DESCRIPTION),
        (key::SYSTEM_BATTERY, key::SYSTEM_BATTERY),
    ] {
        assert_eq!(landing(route), Some(page), "{route}");
    }
    assert_eq!(landing("editorial"), None);
}

#[test]
fn old_sections_land() {
    let cfg = FakeSettingsSource::default().with_niri(true);
    let source = place_source(&cfg);
    for key in OLD_PLACES {
        for section in source.old_place(key).sections {
            let Some(page) = section_page(section.id.key) else {
                panic!("{} has no page", section.id.key);
            };
            let landed = source.place(page);
            let kept_id = landed.sections.iter().any(|candidate| candidate.id == section.id);
            let held: Vec<String> =
                landed.sections.iter().flat_map(Section::rows).map(identity).collect();
            let kept: Vec<String> =
                section.rows().map(identity).filter(|name| !dropped(name)).collect();
            assert!(
                kept_id || kept.is_empty() || kept.iter().any(|name| held.contains(name)),
                "{} -> {page}",
                section.id.key
            );
        }
    }
}

#[test]
fn crumbs_name_pages() {
    crate::i18n::with_language("en-US", || {
        assert_eq!(place_crumb(key::WALLPAPERS_SOUND), "Wallpapers › Sound");
        assert_eq!(place_crumb(key::DESKTOP_NIRI_BACKDROP_LOOK), "Desktop › Niri backdrop look");
        assert_eq!(place_crumb(key::KEYBINDS_ALL_KEYS), "Keybinds › All keys");
        assert_eq!(place_title(key::KEYBINDS_ALL_KEYS), "All keys");
    });
}

#[test]
fn every_page_speaks() {
    crate::i18n::with_language("en-US", || {
        for cfg in fixtures() {
            for place in place_source(&cfg).places() {
                if place.sections.iter().all(|section| section.rows().next().is_none()) {
                    continue;
                }
                let said = place.lead.map(|lead| lead.say.text).unwrap_or_default();
                assert!(!said.trim().is_empty(), "{}", place.key);
                assert!(!said.contains('{'), "{} {said}", place.key);
            }
        }
    });
}

#[test]
fn pages_follow_design() {
    crate::i18n::with_language("en-US", || {
        let cfg = FakeSettingsSource::default();
        let sound = place_source(&cfg).place(key::WALLPAPERS_SOUND);
        let groups: Vec<_> = sound.sections.iter().map(|section| section.title.as_str()).collect();
        assert_eq!(groups, ["Volume", "Other apps"]);
        let rows: Vec<_> =
            sound.sections.iter().flat_map(Section::rows).map(|row| row.title.as_str()).collect();
        assert_eq!(
            rows,
            [
                "Wallpaper volume",
                "Mute wallpaper audio",
                "Pause wallpaper audio while other apps play sound"
            ]
        );
        let descs: Vec<_> = sound.sections.iter().flat_map(Section::rows).map(Row::hint).collect();
        assert_eq!(
            descs,
            [
                "Volume of video and scene audio.",
                "Silence every wallpaper.",
                "Bring it back about a second after they stop."
            ]
        );
    });
}

#[test]
fn folds_open_sections() {
    for cfg in fixtures() {
        for place in place_source(&cfg).places() {
            for row in place.sections.iter().flat_map(Section::rows) {
                let Control::Fold { at, target, .. } = &row.control else { continue };
                let section = &place.sections[*at];
                let aimed = matches!(
                    section.head.first().map(|row| &row.control),
                    Some(Control::Fold { target: own, .. }) if own == target
                );
                assert!(section.fold && aimed, "{} {target}", place.key);
            }
        }
    }
}

#[test]
fn wallhaven_words_settings() {
    crate::i18n::with_language("en-US", || {
        let cfg = FakeSettingsSource::default()
            .with_text(keys::wallhaven::DEFAULT_SORT, "toplist")
            .with_text(keys::wallhaven::DEFAULT_TOP_RANGE, "1M");
        let page = place_source(&cfg).place(key::SOURCES_WALLHAVEN_FILTERS);
        let shown = |path: &str| {
            page.sections
                .iter()
                .flat_map(crate::frontend::settings::Section::rows)
                .find_map(|row| match &row.control {
                    Control::Dropdown { path: own, options, current, .. } if own == path => options
                        .iter()
                        .find(|(value, _)| value == current)
                        .map(|(_, word)| word.clone()),
                    _ => None,
                })
                .expect("dropdown")
        };
        assert_eq!(shown(keys::wallhaven::DEFAULT_SORT), "Toplist");
        assert_eq!(shown(keys::wallhaven::DEFAULT_TOP_RANGE), "1 month");
        assert_eq!(
            tr(crate::frontend::ui::browser_bar::wallhaven_sort_label_key("toplist")),
            "Top"
        );
    });
}

#[test]
fn profiles_open_editor() {
    crate::i18n::with_language("en-US", || {
        let cfg = FakeSettingsSource::default();
        let page = place_source(&cfg).place(key::LIBRARY_FOLDERS_AND_PROFILES);
        let group =
            page.sections.iter().find(|section| section.title == "Profiles").expect("group");
        let rows: Vec<_> = group.rows().collect();
        let titles: Vec<_> = rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, ["Everything", "Show and hide folders", "New profile"]);
        let Control::Fold { at, shown, .. } = &rows[1].control else { panic!("edit fold") };
        assert_eq!(shown, "Edit");
        assert_eq!(page.sections[*at].id, crate::frontend::settings::PROFILES_EDITOR);
        assert!(matches!(rows[2].control, Control::ActionBtn { id: ActionId::NewProfile, .. }));
    });
}

#[test]
fn captures_need_no_clips() {
    crate::i18n::with_language("en-US", || {
        let plain = FakeSettingsSource::default;
        let live = [
            "Live previews",
            "Keep live previews up to date",
            "Take scene thumbnails from live previews",
        ];
        for (cfg, captured) in [
            (plain(), false),
            (plain().with_flag(keys::we_render::CLIP_THUMBNAILS, false), true),
            (plain().with_flag(keys::we_render::SCENE_CLIPS, false), true),
        ] {
            let page = place_source(&cfg).place(key::LIBRARY_THUMBNAILS_AND_REPAIR);
            let titles: Vec<_> = page.sections[0].rows().map(|row| row.title.clone()).collect();
            let mut expected: Vec<_> = live.map(String::from).into();
            if captured {
                expected.push(String::from("Captured frame thumbnails"));
            }
            expected.push(String::from("Clear all cached data"));
            assert_eq!(titles, expected);
        }
    });
}

#[test]
fn outputs_keep_removes() {
    let cfg = FakeSettingsSource::default().with_array_len(keys::integrations::LIST, 2);
    let page = place_source(&cfg).place(key::COLOURS_APP_THEMES);
    let list = page
        .sections
        .iter()
        .find(|section| section.id == crate::frontend::settings::OUTPUTS_LIST)
        .expect("outputs");
    let order: Vec<String> = list
        .rows()
        .filter_map(|row| match &row.control {
            Control::ActionBtn { id: ActionId::RemoveIntegration(at), .. } => {
                Some(format!("remove {at}"))
            }
            Control::TextField { path, .. } if path.ends_with(".name") => Some(path.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(order, ["integrations.0.name", "remove 0", "integrations.1.name", "remove 1"]);
}

fn spoken(cfg: &FakeSettingsSource, runtime: RuntimeStatus<'_>, page: &str) -> [Vec<String>; 2] {
    let say = crate::i18n::with_language("en-US", || {
        let lead = PlaceSource { runtime, ..place_source(cfg) }.place(page).lead;
        lead.expect("lead").say
    });
    [vec![plain(&say.text)], say.notes]
}

fn prepared(status: &Status) -> [Vec<String>; 2] {
    let runtime = RuntimeStatus { drawing: Some(status), ..RuntimeStatus::default() };
    spoken(&FakeSettingsSource::default(), runtime, key::WALLPAPERS_PREPARATION)
}

#[test]
fn idle_overview_unnoted() {
    let page = key::DESKTOP_NIRI_OVERVIEW;
    for (shown, noted) in [(false, false), (true, true)] {
        let cfg = FakeSettingsSource::default()
            .with_niri(true)
            .with_text(keys::niri::OVERVIEW_MODE, "stationary")
            .with_flag(keys::niri::OVERVIEW_BACKDROP, shown);
        let status = row_hint(&place_source(&cfg), page, "Status");
        let told = status.iter().any(|hint| hint.contains("default video renderer"));
        assert_eq!(told, noted, "{status:?}");
    }
}

#[test]
fn slow_check_leads() {
    let cases = [
        (
            SlowCause::LowMemory { free_mib: 3102, check_mib: 4096, as_v101: None },
            "Likely cause: only 3 GB of memory was free for this check, which needs about 4 GB on the processor.",
            "Use a graphics card if this computer has one. Otherwise close other programs and try again.",
        ),
        (
            SlowCause::FewCores { cores: 2 },
            "Likely cause: this processor has 2 cores, and these files need 4 or more to finish in time.",
            "Use a graphics card if this computer has one.",
        ),
        (
            SlowCause::TimeLimit,
            "Nothing measured on this computer explains why.",
            "Use a graphics card if this computer has one. Otherwise trying again may help.",
        ),
    ];
    for (cause, line, fix) in cases {
        let status = Status {
            pack: PackState::Available,
            phase: Phase::Failed,
            cpu_timeout: Some(CpuTimeout { limit_seconds: 300, cause }),
            ..Status::default()
        };
        let [lead, notes] = prepared(&status);
        assert_eq!(
            lead,
            [
                "The processing files are fine, but this processor took longer than 300 seconds to check them."
            ]
        );
        let contact =
            "If it keeps failing, ask the developer on Discord: https://discord.gg/cgxy8EEVmz";
        assert_eq!(notes, [line, fix, contact]);
    }
}

#[test]
fn refused_pack_leads() {
    let refused = Status {
        pack: PackState::Invalid,
        phase: Phase::Failed,
        error: Some("manifest.json: missing field `models`".into()),
        ..Status::default()
    };
    let [lead, notes] = prepared(&refused);
    assert_eq!(
        lead,
        [
            "The registered processing files could not be used. Choose a valid Drawing pack manifest."
        ]
    );
    assert_eq!(notes, ["manifest.json: missing field `models`"]);
}

#[test]
fn ready_pack_unchanged() {
    let ready = Status { pack: PackState::Available, phase: Phase::Ready, ..Status::default() };
    let [lead, notes] = prepared(&ready);
    assert_eq!(lead, ["Processing files are ready. New wallpapers wait until you prepare them."]);
    assert!(notes.is_empty());
}

#[test]
fn watch_failure_leads() {
    let cfg = FakeSettingsSource::default()
        .with_array_len(keys::library::FOLDERS, 1)
        .with_flag(keys::library::POLLING_FALLBACK, false);
    let watched = |mode: &str, page: &str| {
        let watch = LibraryWatchStatus { mode: mode.into(), ..LibraryWatchStatus::default() };
        let runtime = RuntimeStatus { library_watch: Some(&watch), ..RuntimeStatus::default() };
        spoken(&cfg, runtime, page)
    };
    let note = "Library watching unavailable: Native file watching failed and polling fallback is off. Enable Polling fallback, then restart skwd-walld.";
    for (page, shown) in
        [(key::LIBRARY_FOLDERS_AND_PROFILES, vec![note]), (key::LIBRARY_WATCHING, Vec::new())]
    {
        let [lead, notes] = watched(LibraryWatchMode::UNAVAILABLE, page);
        assert_eq!(lead, ["Scanning 1 folder. Native watching failed and polling is off."]);
        assert_eq!(notes, shown, "{page}");
    }
    let [lead, notes] = watched(LibraryWatchMode::NATIVE, key::LIBRARY_WATCHING);
    assert_eq!(lead, ["Native watching covers every folder. Polling is off."]);
    assert!(notes.is_empty());
}

fn row_hint(source: &PlaceSource<'_>, page: &str, title: &str) -> Option<String> {
    crate::i18n::with_language("en-US", || {
        let place = source.place(page);
        let row = place.sections.iter().flat_map(Section::rows).find(|row| row.title == title);
        row.map(|row| row.hint().to_string())
    })
}

#[test]
fn selected_reason_shown() {
    use crate::domain::library::catalog::Wallpaper;
    use wall_proto::drawing::SkipReason;
    let harbour = Wallpaper { key: "harbour.jpg".into(), ..Wallpaper::default() };
    let cfg = FakeSettingsSource::default();
    let status = |phase, error: Option<&str>| Status {
        key: harbour.key.clone(),
        pack: PackState::Available,
        phase,
        error: error.map(String::from),
        ..Status::default()
    };
    let fixed = "The wallpaper or view being prepared now.";
    let slow = Status {
        cpu_timeout: Some(CpuTimeout { limit_seconds: 300, cause: SlowCause::TimeLimit }),
        ..status(Phase::Failed, Some("the check took too long"))
    };
    let refused =
        Status { pack: PackState::Invalid, ..status(Phase::Failed, Some("missing field")) };
    let other = Status { key: "moss.jpg".into(), ..status(Phase::Failed, Some("damaged")) };
    let skipped =
        Status { skipped: Some(SkipReason::TimedOut), ..status(Phase::Ready, Some("after 30 s")) };
    for (status, expected) in [
        (status(Phase::Failed, Some("harbour.jpg is damaged")), "harbour.jpg is damaged"),
        (status(Phase::Failed, None), "Preparation failed. See the error and try again."),
        (status(Phase::Ready, None), fixed),
        (status(Phase::Preparing, None), fixed),
        (slow, fixed),
        (refused, fixed),
        (other, fixed),
    ] {
        let runtime = RuntimeStatus {
            drawing: Some(&status),
            drawing_selection: Some(&harbour),
            ..RuntimeStatus::default()
        };
        let source = PlaceSource { runtime, ..place_source(&cfg) };
        let hint = row_hint(&source, key::WALLPAPERS_PREPARATION, "Selected wallpaper");
        assert_eq!(hint.as_deref(), Some(expected), "{:?}", status.phase);
    }
    let runtime = RuntimeStatus {
        drawing: Some(&skipped),
        drawing_selection: Some(&harbour),
        ..RuntimeStatus::default()
    };
    let source = PlaceSource { runtime, ..place_source(&cfg) };
    let hint = row_hint(&source, key::WALLPAPERS_PREPARATION, "Selected wallpaper");
    assert!(hint.is_some_and(|hint| hint.ends_with("after 30 s")));
}

const STILL_SIZE_ROW: &str = "Fullscreen still size";

#[test]
fn still_size_lists_caps() {
    crate::i18n::with_language("en-US", || {
        let cfg = FakeSettingsSource::default();
        let page = place_source(&cfg).place(key::SYSTEM_PERFORMANCE);
        let rows: Vec<_> = page.sections.iter().flat_map(Section::rows).collect();
        let at = rows.iter().position(|row| row.title == STILL_SIZE_ROW).unwrap();
        assert_eq!(rows[at - 1].control.path(), Some(keys::performance::STILL_BLOCKS));
        let Control::Dropdown { path, options, current, .. } = &rows[at].control else {
            panic!("dropdown")
        };
        assert_eq!((path.as_str(), current.as_str()), ("performance.stillSize", "native"));
        let shown: Vec<_> =
            options.iter().map(|(value, label)| (value.as_str(), label.as_str())).collect();
        assert_eq!(
            shown,
            [
                ("native", "Original size"),
                ("2160", "4K (3840)"),
                ("1440", "1440p (2560)"),
                ("1080", "1080p (1920)"),
            ]
        );
    });
}

#[test]
fn still_size_says_unused() {
    let hint = |on| {
        let cfg = FakeSettingsSource::default().with_flag(keys::performance::STILL_BLOCKS, on);
        row_hint(&place_source(&cfg), key::SYSTEM_PERFORMANCE, STILL_SIZE_ROW).unwrap()
    };
    assert!(hint(true).ends_with("Changing it remakes the stills."));
    assert_eq!(hint(false), "Not used while Prepare fullscreen stills is off.");
}

fn weathered(source: &str, located: bool) -> FakeSettingsSource {
    let spot = if located { "Stockholm" } else { "" };
    FakeSettingsSource::default()
        .with_flag(keys::weather::ENABLED, true)
        .with_text(keys::weather::SOURCE, source)
        .with_text(keys::general::LOCALE, spot)
        .with_text(keys::schedule::LATITUDE, "")
        .with_text(keys::schedule::LONGITUDE, "")
}

const WEATHER_PAGE: &str = key::AUTOMATION_LOCATION_AND_WEATHER;

#[test]
fn weather_failure_leads() {
    let stuck = "Wallpapers cannot follow the weather right now.";
    let nowhere = "Skwd does not know where you are, so it cannot check the weather.";
    let set_city = "Set a city or coordinates to get the weather.";
    for (source, located, state, lead, note) in [
        (WeatherSource::Outdoors, false, None, nowhere, set_city),
        (WeatherSource::Playlists, true, Some(WeatherState::NoLocation), nowhere, set_city),
        (
            WeatherSource::Outdoors,
            true,
            Some(WeatherState::Unavailable),
            "Could not get the weather.",
            "Weather is unavailable. Current wallpapers stay on screen.",
        ),
        (
            WeatherSource::Playlists,
            true,
            Some(WeatherState::Missing),
            stuck,
            "The mapped playlist is missing.",
        ),
        (
            WeatherSource::Semantic,
            true,
            Some(WeatherState::SearchUnavailable),
            stuck,
            "Search is unavailable. Set up semantic search and index your wallpapers in Search & tags, then refresh the weather.",
        ),
    ] {
        let cfg = weathered(source_key(source), located);
        let status = state.map(|status| WeatherStatus { status, ..weather_status(source) });
        let runtime = RuntimeStatus { weather: status.as_ref(), ..RuntimeStatus::default() };
        let [said, notes] = spoken(&cfg, runtime, WEATHER_PAGE);
        assert_eq!((said, notes), (vec![lead.to_string()], vec![note.to_string()]), "{state:?}");
        let pending = RuntimeStatus { weather_pending: true, ..runtime };
        let [said, _] = spoken(&cfg, pending, WEATHER_PAGE);
        assert_eq!(said, ["Weather changes use [0]."], "pending {state:?}");
    }
}

fn source_key(source: WeatherSource) -> &'static str {
    match source {
        WeatherSource::Playlists => keys::weather::SOURCE_PLAYLISTS,
        WeatherSource::Semantic => keys::weather::SOURCE_SEMANTIC,
        WeatherSource::Outdoors => keys::weather::SOURCE_OUTDOORS,
    }
}

fn weather_hint(cfg: &FakeSettingsSource, runtime: RuntimeStatus<'_>) -> Option<String> {
    let source = PlaceSource { runtime, ..place_source(cfg) };
    row_hint(&source, WEATHER_PAGE, "Status")
}

#[test]
fn weather_notes_shown() {
    for (source, state, expected) in [
        (WeatherSource::Outdoors, WeatherState::Active, "Matched from your library"),
        (WeatherSource::Outdoors, WeatherState::Paused, "Matched from your library"),
        (WeatherSource::Playlists, WeatherState::Loading, "Updating weather matches."),
        (WeatherSource::Playlists, WeatherState::Unmapped, "No playlist is mapped"),
        (WeatherSource::Playlists, WeatherState::Empty, "The mapped playlist has no"),
    ] {
        let cfg = weathered(source_key(source), true);
        let mut status = WeatherStatus { status: state, ..weather_status(source) };
        if let Some(outdoors) = &mut status.outdoors {
            outdoors.outputs[0].held = true;
        }
        let runtime = RuntimeStatus { weather: Some(&status), ..RuntimeStatus::default() };
        let [said, notes] = spoken(&cfg, runtime, WEATHER_PAGE);
        assert_eq!(said, ["Weather changes use [0]."], "{state:?}");
        assert!(notes.is_empty(), "{notes:?}");
        let shown = weather_hint(&cfg, runtime).expect("status row");
        assert!(shown.starts_with(expected), "{shown}");
        let held = shown.contains("This wallpaper stays until you resume this display.");
        assert_eq!(held, source == WeatherSource::Outdoors, "{shown}");
        assert!(!shown.contains("Status:"), "{shown}");
        let pending = weather_hint(&cfg, RuntimeStatus { weather_pending: true, ..runtime });
        let updating = "Updating the wallpapers on your displays.";
        assert!(pending.is_some_and(|shown| shown.starts_with(updating)));
    }
    assert_eq!(weather_hint(&FakeSettingsSource::default(), RuntimeStatus::default()), None);
}

const MODEL_PAGE: &str = key::PICKER_FIND_BY_DESCRIPTION;

#[test]
fn model_failure_leads() {
    let cfg = FakeSettingsSource::default();
    for (work, lead) in [
        (ModelWork::Import, "The model pack was not imported."),
        (ModelWork::Delete, "The model was not deleted."),
    ] {
        let task = ModelTask::Failed(work, "permission denied".into());
        let source = PlaceSource { model_task: &task, ..place_source(&cfg) };
        let say = crate::i18n::with_language("en-US", || source.place(MODEL_PAGE).lead);
        let say = say.expect("lead").say;
        assert_eq!((say.text.as_str(), say.notes), (lead, vec!["permission denied".to_string()]));
        assert_eq!(row_hint(&source, MODEL_PAGE, "Model status"), None);
    }
}

#[test]
fn model_progress_shown() {
    let cfg = FakeSettingsSource::default();
    for (task, expected) in [
        (
            ModelTask::Running(ModelWork::Import),
            Some(
                "Importing the model pack… Large packs can take a moment to validate and install.",
            ),
        ),
        (ModelTask::Running(ModelWork::Delete), Some("Deleting model…")),
        (ModelTask::Done("Model deleted.".into()), Some("Model deleted.")),
        (ModelTask::Idle, None),
    ] {
        let source = PlaceSource { model_task: &task, ..place_source(&cfg) };
        assert_eq!(row_hint(&source, MODEL_PAGE, "Model status").as_deref(), expected);
        let lead = crate::i18n::with_language("en-US", || source.place(MODEL_PAGE).lead);
        assert!(plain(&lead.expect("lead").say.text).starts_with("Find by description uses"));
    }
}

#[test]
fn undetected_pause_leads() {
    let all =
        "This compositor does not report window states, so window rules cannot pause wallpapers.";
    let some = "This compositor does not report every window state your rules need, so some rules cannot pause wallpapers.";
    let idle = "Nothing is pausing wallpapers right now";
    let partial = PlaybackStatus { fullscreen_supported: true, ..PlaybackStatus::default() };
    for (status, apps, lead) in [
        (PlaybackStatus::default(), true, format!("{all} Listed applications still do.")),
        (
            PlaybackStatus::default(),
            false,
            format!("{all} Pausing for running applications still works, but it is off."),
        ),
        (partial, true, format!("{some} Listed applications still do.")),
    ] {
        let cfg = FakeSettingsSource::default()
            .with_flag(keys::playback::FULLSCREEN, true)
            .with_flag(keys::playback::FOCUSED, true)
            .with_flag(keys::playback::PROCESS_ENABLED, apps);
        let runtime = RuntimeStatus { playback: Some(&status), ..RuntimeStatus::default() };
        let [said, notes] = spoken(&cfg, runtime, key::WALLPAPERS_AUTOMATIC_PAUSE);
        assert_eq!((said, notes), (vec![lead], vec![idle.to_string()]));
    }
}

fn status_rows(cfg: &FakeSettingsSource, runtime: RuntimeStatus<'_>, page: &str) -> Vec<String> {
    crate::i18n::with_language("en-US", || {
        let place = PlaceSource { runtime, ..place_source(cfg) }.place(page);
        let rows = place.sections.iter().flat_map(Section::rows);
        rows.filter(|row| row.title == "Status").map(|row| row.hint().to_string()).collect()
    })
}

#[test]
fn pause_status_rows() {
    let cfg = FakeSettingsSource::default().with_flag(keys::playback::FULLSCREEN, true);
    let seen = PlaybackStatus { fullscreen_supported: true, ..PlaybackStatus::default() };
    let running = PlaybackStatus {
        processes: vec!["steam".into()],
        outputs: vec!["DP-1".into()],
        ..seen.clone()
    };
    let covered =
        PlaybackStatus { automatic_paused: true, outputs: vec!["DP-1".into()], ..seen.clone() };
    for (status, expected) in [
        (seen, vec!["Window state detection available · Nothing is pausing wallpapers right now"]),
        (running, vec!["Window state detection available", "Paused: steam is running · DP-1"]),
        (covered, vec!["Window state detection available · Paused: fullscreen window · DP-1"]),
    ] {
        let runtime = RuntimeStatus { playback: Some(&status), ..RuntimeStatus::default() };
        assert_eq!(status_rows(&cfg, runtime, key::WALLPAPERS_AUTOMATIC_PAUSE), expected);
    }
}

#[test]
fn sound_status_or_lead() {
    let page = key::WALLPAPERS_SOUND;
    let deaf = "Sound server detection unavailable. Check that pactl is installed and PipeWire or PulseAudio is running.";
    for (muted, ducked, supported, status) in [
        (false, true, true, "Wallpaper audio paused: another application is playing sound"),
        (false, false, true, "Listening for sound from other applications"),
        (true, false, false, deaf),
        (false, false, false, ""),
    ] {
        let cfg = FakeSettingsSource::default()
            .with_flag(keys::playback::MUTE_ON_OTHER_AUDIO, true)
            .with_flag(keys::wallpaper::MUTE, muted);
        let playback = PlaybackStatus {
            audio_ducked: ducked,
            other_audio_supported: supported,
            ..PlaybackStatus::default()
        };
        let runtime = RuntimeStatus { playback: Some(&playback), ..RuntimeStatus::default() };
        let leads = status.is_empty();
        let rows: Vec<&str> = if leads { Vec::new() } else { vec![status] };
        assert_eq!(status_rows(&cfg, runtime, page), rows);
        assert_eq!(spoken(&cfg, runtime, page)[0] == [deaf], leads);
    }
}

#[test]
fn transition_status_or_lead() {
    use crate::contracts::settings::transitions::{NONE, Plan, Played, Reason};
    let page = key::WALLPAPERS_PLAYBACK;
    let cfg = FakeSettingsSource::default();
    for (reason, line, leads) in [
        (Reason::NotPrepared, "This wallpaper isn't prepared, so it cuts straight in.", false),
        (
            Reason::SourceUnavailable,
            "This wallpaper's file can't be read, so it cuts straight in.",
            true,
        ),
        (
            Reason::Failed,
            "This wallpaper can't play Drawing right now, so it cuts straight in.",
            true,
        ),
    ] {
        let played = Played { wanted: "drawing".into(), played: NONE.into(), reason, side: None };
        let plan = Plan { pin: None, played };
        let runtime = RuntimeStatus { plan: Some(&plan), ..RuntimeStatus::default() };
        let rows: Vec<&str> = if leads { Vec::new() } else { vec![line] };
        assert_eq!(status_rows(&cfg, runtime, page), rows);
        assert_eq!(spoken(&cfg, runtime, page)[0] == [line], leads, "{reason:?}");
    }
}

#[test]
fn watch_lead_truthful() {
    let lead = |cfg: &FakeSettingsSource, watch: Option<&LibraryWatchStatus>| {
        let runtime = RuntimeStatus { library_watch: watch, ..RuntimeStatus::default() };
        spoken(cfg, runtime, key::LIBRARY_WATCHING)[0].clone()
    };
    let polled = |on| FakeSettingsSource::default().with_flag(keys::library::POLLING_FALLBACK, on);
    let watch = |mode: &str, ok| LibraryWatchStatus {
        ok,
        mode: mode.into(),
        ..LibraryWatchStatus::default()
    };
    let unknown = "Skwd cannot tell whether your folders are being watched. Polling is off.";
    assert_eq!(lead(&polled(false), None), [unknown]);
    for (mode, ok, on, expected) in [
        (
            LibraryWatchMode::NATIVE,
            true,
            false,
            "Native watching covers every folder. Polling is off.",
        ),
        (
            LibraryWatchMode::NATIVE,
            true,
            true,
            "Native watching covers every folder. Polling is on.",
        ),
        (
            LibraryWatchMode::POLLING,
            true,
            true,
            "Polling checks the folders that native watching cannot cover.",
        ),
        (
            LibraryWatchMode::POLLING,
            false,
            true,
            "Polling cannot read one of your library folders.",
        ),
        (
            LibraryWatchMode::RECOVERING,
            true,
            false,
            "Native watching works again, and a full scan is still running. Polling is off.",
        ),
    ] {
        assert_eq!(lead(&polled(on), Some(&watch(mode, ok))), [expected], "{mode}");
    }
    let empty = polled(false).with_array_len(keys::library::FOLDERS, 0);
    assert_eq!(
        lead(&empty, Some(&watch(LibraryWatchMode::UNAVAILABLE, false))),
        ["Native watching does not work right now. Polling is off."]
    );
}

#[test]
fn watch_row_agrees() {
    let cfg = FakeSettingsSource::default();
    let shown = |watch: Option<&LibraryWatchStatus>| {
        let runtime = RuntimeStatus { library_watch: watch, ..RuntimeStatus::default() };
        let page = crate::i18n::with_language("en-US", || {
            PlaceSource { runtime, ..place_source(&cfg) }.place(key::LIBRARY_WATCHING)
        });
        let row = page.sections.iter().flat_map(Section::rows).find(|row| row.look.blank.is_some());
        let row = row.expect("watch row");
        [row.title.clone(), row.look.blank.clone().unwrap_or_default()]
    };
    assert_eq!(shown(None), ["Watcher status unavailable", "Unavailable"]);
    for (mode, ok, expected) in [
        (LibraryWatchMode::NATIVE, true, ["Native file watching", "Active"]),
        (LibraryWatchMode::POLLING, true, ["Polling active", "Polling"]),
        (LibraryWatchMode::POLLING, false, ["Polling cannot read a library folder", "Polling"]),
        (LibraryWatchMode::RECOVERING, true, ["Native watching recovered", "Checking"]),
        (LibraryWatchMode::UNAVAILABLE, false, ["Library watching unavailable", "Unavailable"]),
    ] {
        let watch = LibraryWatchStatus { ok, mode: mode.into(), ..LibraryWatchStatus::default() };
        assert_eq!(shown(Some(&watch)), expected, "{mode}");
    }
}

#[test]
fn ways_keep_names() {
    let policy =
        PackPolicy { issue: Some(PackIssue::GpuRequired), gpu_first: true, light_fallback: false };
    let stuck =
        Status { pack: PackState::Invalid, phase: Phase::Failed, policy, ..Status::default() };
    let runtime = RuntimeStatus { drawing: Some(&stuck), ..RuntimeStatus::default() };
    let cfg = FakeSettingsSource::default();
    let page = crate::i18n::with_language("en-US", || {
        PlaceSource { runtime, ..place_source(&cfg) }.place(key::WALLPAPERS_PREPARATION)
    });
    let files = page.sections.iter().find(|section| section.title == "Processing files");
    let rows: Vec<_> =
        files.expect("files").rows().map(|row| [row.title.as_str(), row.hint()]).collect();
    let rows = &rows[..4];
    assert_eq!(
        rows,
        [
            [
                "Processing files",
                "Select the manifest from a locally installed Drawing processing pack. This does not download files."
            ],
            [
                "Detach processing files",
                "Stop using the registered processing pack. Prepared drawings remain cached and playable."
            ],
            [
                "Use the processor",
                "Same results. Needs up to 7 GB of free memory and up to 30 seconds per wallpaper."
            ],
            [
                "Lighter processing files",
                "Install skwd-drawing-model-light. Rougher subject outlines, up to 3.5 GB of memory."
            ],
        ]
    );
}

#[test]
fn behaviour_says_start() {
    use crate::contracts::picker::Mode;
    let page = key::PICKER_BEHAVIOUR;
    for mode in Mode::ALL {
        for current in [true, false] {
            let cfg = FakeSettingsSource::default()
                .with_text(keys::selector::DISPLAY_MODE, mode.as_key())
                .with_flag(keys::selector::OPEN_ON_CURRENT, current);
            let [said, _] = spoken(&cfg, RuntimeStatus::default(), page);
            let start = if mode.fullscreen() && current {
                "Opens on the current wallpaper,"
            } else {
                "Opens at [0],"
            };
            assert!(said[0].starts_with(start), "{mode:?} {said:?}");
            let closes = said[0].contains("selects with clicks and keys and closes on apply");
            assert_eq!(closes, mode.fullscreen(), "{mode:?} {said:?}");
        }
    }
}
