use super::*;
use crate::contracts::settings::colour_key;
use crate::frontend::settings::place;
use crate::frontend::settings::places::drawn;
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source as source, plain};
use crate::frontend::settings::{Parked, Slot, search_settings};

fn sections(cfg: &dyn SettingsSource) -> Vec<Section> {
    crate::i18n::with_language("en-US", || source(cfg).place(place::WALLPAPERS).sections)
}

fn section(cfg: &dyn SettingsSource, key: &str) -> Section {
    sections(cfg).into_iter().find(|section| section.id.key == key).expect("section")
}

fn said(cfg: &dyn SettingsSource, key: &str) -> String {
    plain(&section(cfg, key).say.text)
}

fn found(
    cfg: &dyn SettingsSource,
    query: &str,
) -> Vec<crate::frontend::settings::SettingsSearchResult> {
    crate::i18n::with_language("en-US", || search_settings(query, &source(cfg)))
}

fn keys_of(cfg: &dyn SettingsSource) -> Vec<&'static str> {
    sections(cfg).iter().map(|section| section.id.key).collect()
}

fn sleepers(cfg: &dyn SettingsSource) -> Vec<Asleep> {
    let source = source(cfg);
    source.asleep(place::WALLPAPERS, &source.place(place::WALLPAPERS).sections)
}

fn lands(row: &Row, wakes: &str) -> bool {
    match &row.control {
        Control::ActionBtn { id: ActionId::OpenStudio(path), .. } => path == wakes,
        control => control.path() == Some(wakes),
    }
}

fn studio_row(cfg: &dyn SettingsSource, path: &str) -> Row {
    let source = source(cfg);
    let cards = crate::frontend::settings::studio_motion::motion_cards(&source);
    let found = cards.into_iter().flat_map(|card| card.settings).map(|setting| setting.row);
    found.into_iter().find(|row| row.control.path() == Some(path)).expect("studio row")
}

fn plays(shader: &str) -> String {
    crate::i18n::with_language("en-US", || format!("Changes play {}.", transition_name(shader)))
}

fn default() -> FakeSettingsSource {
    FakeSettingsSource::default()
}

#[test]
fn board_sections_only() {
    assert_eq!(
        keys_of(&default()),
        [DISPLAY_LIST, PLAY, MOTION, PREPARATION, PREPARING, SOUND, PAUSE, PLASMA]
    );
    let both = default().with_text(paper::ENGINE, "awww").with_niri(true);
    assert_eq!(
        keys_of(&both),
        [DISPLAY_LIST, PLAY, MOTION, AWWW, PREPARATION, PREPARING, SOUND, PAUSE, PLASMA, NIRI]
    );
}

#[test]
fn head_rows_drawn() {
    for cfg in [
        default(),
        default().with_text(paper::ENGINE, "awww").with_text(paper::AWWW_TRANSITION_TYPE, "none"),
        default().with_flag(transition::ENABLED, false),
        default().with_flag(keys::wallpaper::MUTE, true),
        default().with_flag(playback::FULLSCREEN, false),
        default().with_text(transition::SHADER, transitions::DRAWING),
        default()
            .with_text(transition::SHADER, transitions::DRAWING)
            .with_flag(transition::ENABLED, false),
        default().with_text(keys::plasma::LOCK_SCREEN_MODE, "static"),
        default().with_niri(true).with_flag(keys::niri::OVERVIEW_BACKDROP, false),
    ] {
        let composed = crate::i18n::with_language("en-US", || compose(&source(&cfg)));
        for section in &composed {
            assert!(drawn(section), "{}", section.title);
        }
    }
}

#[test]
fn system_owns_power() {
    let rows = sections(&default());
    let paths: Vec<_> =
        rows.iter().flat_map(Section::rows).filter_map(|row| row.control.path()).collect();
    assert!(!paths.contains(&paper::IDLE_PAUSE_SECONDS));
    assert!(!paths.contains(&paper::PERFORMANCE_MODE));
    assert!(paths.contains(&keys::performance::GPU_DEVICE));
    assert!(paths.contains(&paper::VIDEO_MULTI_PROCESS));
    assert!(paths.contains(&paper::SOFTWARE_VIDEO_DECODE));
}

#[test]
fn transition_sentence_states() {
    let shader = |name| default().with_text(transition::SHADER, name);
    assert_eq!(said(&shader("crossfade"), MOTION), plays("crossfade"));
    assert_eq!(said(&shader("random"), MOTION), "Each change picks a random effect.");
    assert_eq!(said(&shader("photo-cutout"), MOTION), plays("photo-cutout"));
    let off = default().with_flag(transition::ENABLED, false);
    assert_eq!(
        said(&off, MOTION),
        "Off. Wallpapers cut straight to the next, unless their card sets a transition."
    );
}

fn layer_phrase(cfg: &dyn SettingsSource) -> Option<String> {
    section(cfg, PLAY).say.tokens.into_iter().find_map(|slot| match slot {
        Slot::Value { blank, .. } => blank,
        Slot::Checks { .. } => None,
    })
}

#[test]
fn layer_sentence_states() {
    let layer = |name| default().with_text(paper::WALLPAPER_LAYER, name);
    assert_eq!(layer_phrase(&default()).as_deref(), Some("Background"));
    assert_eq!(layer_phrase(&layer("background")).as_deref(), Some("Background"));
    assert_eq!(layer_phrase(&layer("bottom")), None);
}

#[test]
fn off_parks_transitions() {
    let off = default().with_flag(transition::ENABLED, false);
    let motion = section(&off, MOTION);
    assert!(motion.groups.is_empty());
    assert_eq!(motion.foot.as_deref(), Some(tr(MOTION_OFF_FOOT)));
    assert!(motion.has_body());
    assert_eq!(motion.say.parked.len(), motion.head.len());
    let hits = found(&off, "Frames per second");
    assert!(
        hits.iter().any(|hit| hit.title == "Frames per second" && hit.studio.is_some()),
        "{hits:?}"
    );
}

#[test]
fn parked_found_as_self() {
    let muted = default().with_flag(keys::wallpaper::MUTE, true);
    let at = keys_of(&muted).iter().position(|key| *key == SOUND).expect("sound");
    let audio = section(&muted, SOUND);
    let list: Vec<Row> = audio.rows().cloned().collect();
    let row = list.iter().position(|row| row.control.path() == Some(keys::wallpaper::VOLUME));
    let cause = list.iter().position(|row| row.control.path() == Some(keys::wallpaper::MUTE));
    assert_eq!(audio.say.parked, [Parked { row: row.unwrap(), cause: cause.unwrap() }]);
    let hits = found(&muted, "Wallpaper volume");
    let _ = (at, row);
    assert!(
        hits.iter().any(|hit| hit.tab == "wallpapers-sound" && hit.title == "Wallpaper volume"),
        "{hits:?}"
    );
}

#[test]
fn hidden_found_as_self() {
    let cfg =
        default().with_flag(transition::PREVIEW, false).with_flag(keys::features::STEAM, false);
    for (query, wakes) in
        [("Wave width", paper::ENGINE), ("Preview frame rate", transition::PREVIEW)]
    {
        let hits = found(&cfg, query);
        let hit = hits.iter().find(|hit| hit.title == query).expect(query);
        let landed = crate::i18n::with_language("en-US", || source(&cfg).place(&hit.tab));
        let crumb = crate::i18n::with_language("en-US", || {
            crate::frontend::settings::place_crumb(&hit.tab)
        });
        assert_eq!(hit.tab_label, crumb, "{query}");
        assert_eq!(hit.section_title, landed.sections[hit.section].title, "{query}");
        let at = landed.sections[hit.section].rows().position(|row| row.title == query);
        assert_eq!(Some(hit.row), at, "{query} {wakes}");
    }
}

#[test]
fn hidden_lands_on_cause() {
    let hits = found(&default(), "Wave width");
    let hit = hits.iter().find(|hit| hit.title == "Wave width").expect("hit");
    let play = sections(&default());
    assert_eq!(play[hit.section].id.key, PLAY);
    assert_eq!(
        play[hit.section].row(hit.row).and_then(|row| row.control.path()),
        Some(paper::ENGINE)
    );
}

#[test]
fn sleepers_stay_out() {
    let asleep = crate::i18n::with_language("en-US", || sleepers(&default()));
    let paths: Vec<_> = asleep.iter().filter_map(|sleeper| sleeper.row.control.path()).collect();
    assert!(paths.contains(&paper::AWWW_TRANSITION_ANGLE));
    assert!(!paths.contains(&transition::DURATION_MS));
    let mut unique = paths.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), paths.len());
}

#[test]
fn awww_only_when_chosen() {
    assert!(!keys_of(&default()).contains(&AWWW));
    let awww = default().with_text(paper::ENGINE, "awww");
    assert!(keys_of(&awww).contains(&AWWW));
    assert_eq!(said(&awww, AWWW), "Images play [0] with the [1] filter, over [2].");
    let none = awww.with_text(paper::AWWW_TRANSITION_TYPE, "none");
    assert_eq!(said(&none, AWWW), "Images change with [0].");
}

fn with_runtime(cfg: &dyn SettingsSource, runtime: RuntimeStatus<'_>, key: &str) -> Section {
    let place = crate::i18n::with_language("en-US", || {
        PlaceSource { runtime, ..source(cfg) }.place(place::WALLPAPERS)
    });
    place.sections.into_iter().find(|section| section.id.key == key).expect("section")
}

#[test]
fn fallback_sentence_states() {
    let drawing = default().with_text(transition::SHADER, transitions::DRAWING);
    assert_eq!(said(&drawing, MOTION), plays(transitions::DRAWING));
    let motion = section(&drawing, MOTION);
    assert!(motion.say.tokens.is_empty());
    for moved in [
        transition::FPS,
        transition::OTHERWISE,
        transition::DURATION_MS,
        transition::SHADER,
        draw::DURATION_MS,
    ] {
        assert!(!motion.rows().any(|row| row.control.path() == Some(moved)), "{moved}");
    }
}

#[test]
fn preset_fallback_sentence() {
    let cfg = default().with_text(transition::SHADER, "topo-lines");
    assert_eq!(said(&cfg, MOTION), plays("topo-lines"));
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            let motion = source(&cfg).place(place::WALLPAPERS).sections;
            assert!(motion.iter().all(|section| !section.say.text.is_empty()), "{}", language.tag);
        });
    }
}

#[test]
fn motion_points_studio() {
    for shader in ["crossfade", "random", transitions::DRAWING] {
        let motion = section(&default().with_text(transition::SHADER, shader), MOTION);
        assert!(motion.head.iter().any(|row| lands(row, SHADER_FAMILY_KEY)), "{shader}");
        assert!(!motion.rows().any(|row| row.control.path() == Some(transition::OTHERWISE)));
    }
}

#[test]
fn drawing_look_in_studio() {
    let look = [draw::PAPER_COLOR, draw::INK_COLOR, draw::INK, draw::DURATION_MS];
    let plain = || default().with_text(transition::SHADER, "crossfade");
    let status = drawing::Status { pinned: 3, ..Default::default() };
    let runtime = RuntimeStatus { drawing: Some(&status), ..Default::default() };
    let drawn = default().with_text(transition::SHADER, transitions::DRAWING);
    let off = plain().with_flag(transition::ENABLED, false);
    let plain = plain();
    for (cfg, runtime) in [(&plain, runtime), (&drawn, RuntimeStatus::default()), (&off, runtime)] {
        let motion = with_runtime(cfg, runtime, MOTION);
        assert!(look.iter().all(|path| !motion.rows().any(|row| row.control.path() == Some(path))));
    }
    for path in look {
        assert_eq!(studio_row(&plain, path).control.path(), Some(path));
    }
}

#[test]
fn plan_line_on_fallback() {
    use crate::contracts::settings::transitions::{Plan, Played, Reason};
    let plan = |played: &str, reason| Plan {
        pin: None,
        played: Played {
            wanted: String::from("drawing"),
            played: played.to_string(),
            reason,
            side: None,
        },
    };
    let note = |plan: &Plan| {
        let runtime = RuntimeStatus { plan: Some(plan), ..Default::default() };
        with_runtime(&default(), runtime, MOTION).say.notes.join(" ")
    };
    let fell = plan("crossfade", Reason::NotPrepared);
    assert!(note(&fell).contains("This wallpaper isn't prepared, so it plays Crossfade."));
    let cut = plan("none", Reason::Stale);
    assert!(note(&cut).contains("drawing is out of date, so it cuts straight in."));
    let chosen = plan("drawing", Reason::Chosen);
    assert!(!note(&chosen).contains("This wallpaper"));
}

#[test]
fn preview_says_stand_in() {
    let preview_note = |cfg: &FakeSettingsSource| section(cfg, MOTION).groups[0].note.clone();
    let drawing = default().with_text(transition::SHADER, transitions::DRAWING);
    let note = preview_note(&drawing).expect("stand-in");
    assert_eq!(note, "The preview can't play Drawing, so it loops Crossfade.");
    assert!(!section(&drawing, MOTION).say.notes.join(" ").contains("preview"));
    let none = drawing.with_text(transition::OTHERWISE, transitions::NONE);
    assert!(preview_note(&none).is_some_and(|note| note.contains("Otherwise is None")));
    let plain = default().with_text(transition::SHADER, "crossfade");
    assert_eq!(preview_note(&plain), None);
}

#[test]
fn preparation_reports_coverage() {
    let group = section(&default(), PREPARATION);
    assert!(group.master.is_none());
    assert_eq!(said(&default(), PREPARATION), "Counting prepared wallpapers.");
    let said_with = |coverage| {
        let counted = Counted::Known(coverage);
        let runtime = RuntimeStatus { coverage: Some(&counted), ..Default::default() };
        plain(&with_runtime(&default(), runtime, PREPARATION).say.text)
    };
    let ready = drawing::Coverage { ready: 2140, total: 3403, stale: 0 };
    assert_eq!(
        said_with(ready),
        "2140 of 3403 wallpapers are ready for Drawing and Subject first."
    );
    let stale = drawing::Coverage { ready: 0, total: 3403, stale: 3000 };
    assert_eq!(
        said_with(stale),
        "0 of 3403 wallpapers are ready for Drawing and Subject first. 3000 need preparing again after a model change."
    );
    let empty = drawing::Coverage::default();
    assert_eq!(said_with(empty), "No wallpapers can be prepared yet.");
}

#[test]
fn coverage_failure_said() {
    let runtime = RuntimeStatus { coverage: Some(&Counted::Unavailable), ..Default::default() };
    let section = with_runtime(&default(), runtime, PREPARATION);
    assert_eq!(plain(&section.say.text), "Couldn't count prepared wallpapers.");
}

#[test]
fn transitions_show_coverage() {
    let counted = Counted::Known(drawing::Coverage { ready: 2140, total: 3403, stale: 12 });
    let runtime = RuntimeStatus { coverage: Some(&counted), ..Default::default() };
    let line = "2140 of 3403 wallpapers are ready for Drawing and Subject first. 12 need preparing again after a model change.";
    let drawing = default().with_text(transition::SHADER, transitions::DRAWING);
    let notes = with_runtime(&drawing, runtime, MOTION).say.notes.join(" ");
    assert!(notes.contains(line), "{notes}");
    let plain = default().with_text(transition::SHADER, "crossfade");
    let notes = with_runtime(&plain, runtime, MOTION).say.notes.join(" ");
    assert!(!notes.contains("wallpapers are ready"), "{notes}");
}

#[test]
fn preparation_blocked_when_used() {
    let drawing = default().with_text(transition::SHADER, transitions::DRAWING);
    let notes = section(&drawing, PREPARATION).say.notes.join(" ");
    assert!(notes.starts_with("Drawing is unavailable. Choose processing files first."), "{notes}");
    let group = section(&default(), PREPARATION);
    assert!(group.rows().any(|row| {
        matches!(row.control, Control::ActionBtn { id: ActionId::ChooseDrawingPack, .. })
    }));
}

#[test]
fn played_colours_studio() {
    use paper_control::transitions::PHOTO_CUTOUT;

    let source = crate::contracts::settings::colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE);
    let slots = ["backdrop", "panel", "second-panel"]
        .map(|slot| crate::contracts::settings::colour_key(PHOTO_CUTOUT, slot));
    let played = default().with_text(transition::SHADER, PHOTO_CUTOUT).with_text(&source, "custom");
    let fallback = default()
        .with_text(transition::SHADER, transitions::DRAWING)
        .with_text(transition::OTHERWISE, PHOTO_CUTOUT)
        .with_text(&source, "custom");
    for cfg in [played, fallback] {
        let motion = section(&cfg, MOTION);
        for path in std::iter::once(&source).chain(&slots) {
            assert!(!motion.rows().any(|row| row.control.path() == Some(path.as_str())), "{path}");
            assert_eq!(studio_row(&cfg, path).control.path(), Some(path.as_str()));
        }
    }
}

fn preparing_menu(cfg: &dyn SettingsSource, wanted: &str) -> (Vec<(String, String)>, String) {
    let group = section(cfg, PREPARATION);
    group.groups[0]
        .rows
        .iter()
        .find_map(|row| match &row.control {
            Control::Dropdown { path, options, current, .. } if path == wanted => {
                Some((options.clone(), current.clone()))
            }
            _ => None,
        })
        .expect("preparing menu")
}

#[test]
fn device_menu_falls_back() {
    let (options, current) = preparing_menu(&default(), draw::DEVICE);
    let values: Vec<_> = options.iter().map(|(value, _)| value.as_str()).collect();
    assert_eq!(values, ["auto", "cuda", "webgpu", "cpu"]);
    assert_eq!(current, "auto");
    let unknown = default().with_text(draw::DEVICE, "rocm");
    assert_eq!(preparing_menu(&unknown, draw::DEVICE).1, "auto");
    let cuda = default().with_text(draw::DEVICE, "cuda");
    assert_eq!(preparing_menu(&cuda, draw::DEVICE).1, "cuda");
}

#[test]
fn memory_menu_keeps_saved() {
    let menu = |cfg: &FakeSettingsSource| match studio_row(cfg, draw::MEMORY_LIMIT_MIB).control {
        Control::Dropdown { options, current, .. } => (options, current),
        _ => panic!("memory menu"),
    };
    let (options, current) = menu(&default());
    assert_eq!(current, draw::MEMORY_LIMIT_AUTO);
    assert_eq!(options[0].1, "Automatic (6 GiB)");
    assert!(options.contains(&(String::from("8192"), String::from("8 GiB"))));
    let preset = default().with_text(draw::MEMORY_LIMIT_MIB, "8192");
    let (kept, current) = menu(&preset);
    assert_eq!((kept.len(), current.as_str()), (options.len(), "8192"));
    let odd = default().with_text(draw::MEMORY_LIMIT_MIB, "3000");
    let (saved, current) = menu(&odd);
    assert_eq!(current, "3000");
    assert_eq!(saved.last(), Some(&(String::from("3000"), String::from("3000 MiB"))));
    let junk = default().with_text(draw::MEMORY_LIMIT_MIB, "lots");
    assert_eq!(menu(&junk).1, draw::MEMORY_LIMIT_AUTO);
}

#[test]
fn sound_sentences() {
    let audible = || default().with_flag(keys::wallpaper::MUTE, false);
    let quiet = audible().with_flag(playback::MUTE_ON_OTHER_AUDIO, false);
    assert_eq!(said(&quiet, SOUND), "Wallpaper audio plays at [0].");
    let duck = audible().with_flag(playback::MUTE_ON_OTHER_AUDIO, true);
    assert_eq!(
        said(&duck, SOUND),
        "Wallpaper audio plays at [0] and pauses while other apps play sound."
    );
    let muted = default().with_flag(keys::wallpaper::MUTE, true);
    assert_eq!(said(&muted, SOUND), "Wallpaper audio is muted.");
}

#[test]
fn volume_echoed_once() {
    let audio = section(&default(), SOUND);
    let heads = audio.rows().filter(|row| row.control.path() == Some(keys::wallpaper::VOLUME));
    assert_eq!(heads.count(), 1);
    let echoes: Vec<_> = audio.groups.iter().flat_map(|group| &group.echoes).collect();
    assert_eq!(echoes.len(), 1);
    assert_eq!(echoes[0].1.control.path(), Some(keys::wallpaper::VOLUME));
}

#[test]
fn pause_sentences() {
    let none = default().with_flag(playback::FULLSCREEN, false);
    assert_eq!(said(&none, PAUSE), "No pause rule is on.");
    let apps = none.with_flag(playback::PROCESS_ENABLED, true);
    assert_eq!(said(&apps, PAUSE), "Pauses while listed applications run.");
    let full = default().with_flag(playback::FULLSCREEN, true);
    assert_eq!(said(&full, PAUSE), "Pauses on fullscreen windows on [0].");
    let two = full.with_flag(playback::MAXIMIZED, true).with_flag(playback::PROCESS_ENABLED, true);
    assert_eq!(said(&two, PAUSE), "Pauses on 2 window rules on [0], and for listed applications.");
}

#[test]
fn undetected_pause_warns() {
    let cfg = default().with_flag(playback::FULLSCREEN, true);
    for supported in [false, true] {
        let status = crate::contracts::daemon::PlaybackStatus {
            fullscreen_supported: supported,
            ..Default::default()
        };
        let runtime = RuntimeStatus { playback: Some(&status), ..RuntimeStatus::default() };
        assert_eq!(with_runtime(&cfg, runtime, PAUSE).say.warns, !supported);
    }
}

#[test]
fn plasma_moved_here() {
    let colours = crate::i18n::with_language("en-US", || source(&default()).place(place::COLOURS));
    let paths: Vec<_> = colours
        .sections
        .iter()
        .flat_map(Section::rows)
        .filter_map(|row| row.control.path())
        .collect();
    assert!(!paths.contains(&keys::plasma::LOCK_SCREEN_MODE));
    let plasma = section(&default(), PLASMA);
    assert!(plasma.rows().any(|row| {
        matches!(row.control, Control::ActionBtn { id: ActionId::SetLockScreen(..), .. })
    }));
    let follow = default().with_text(keys::plasma::LOCK_SCREEN_MODE, "follow");
    assert_eq!(said(&follow, PLASMA), "The lock screen [0], scenes as a poster frame.");
    let still = default().with_text(keys::plasma::LOCK_SCREEN_MODE, "static");
    assert_eq!(said(&still, PLASMA), "The lock screen [0]: [1].");
}

#[test]
fn niri_sentences() {
    let niri = default()
        .with_niri(true)
        .with_flag(keys::niri::OVERVIEW_BACKDROP, true)
        .with_flag(keys::niri::BACKDROP_BLUR_STATIC, false);
    assert_eq!(said(&niri, NIRI), "Shows the current wallpaper, dimmed [0].");
    let blur = niri.with_flag(keys::niri::BACKDROP_BLUR_STATIC, true);
    assert_eq!(said(&blur, NIRI), "Shows the current wallpaper, blurred, dimmed [0].");
    let off = blur.with_flag(keys::niri::OVERVIEW_BACKDROP, false);
    assert_eq!(said(&off, NIRI), "Off. The overview keeps niri's own backdrop.");
    let group = section(&off, NIRI);
    assert!(group.head.iter().any(|row| matches!(row.control, Control::Code { .. })));
}

fn kinds(table: &Group) -> Vec<&'static str> {
    table
        .rows
        .iter()
        .map(|row| match &row.control {
            Control::Screen(_) => "screen",
            Control::Chips { .. } => "placement",
            Control::Display(_) => "more",
            Control::Toggle { .. } => "lock",
            Control::ActionBtn { id: ActionId::ForgetMonitor(_), .. } => "forget",
            _ => "other",
        })
        .collect()
}

fn remembered() -> Vec<crate::contracts::daemon::OutputStatus> {
    use crate::contracts::daemon::OutputStatus;
    vec![
        OutputStatus {
            name: "DP-3".into(),
            monitor: "AOC 2590G4 @ DP-3".into(),
            target: "@monitor:AOC 2590G4 @ DP-3".into(),
            connected: false,
            ..Default::default()
        },
        OutputStatus { name: "DP-3".into(), ..Default::default() },
        OutputStatus { name: "DP-1".into(), ..Default::default() },
    ]
}

#[test]
fn offline_rows_last() {
    let statuses = remembered();
    let runtime =
        crate::frontend::settings::RuntimeStatus { statuses: &statuses, ..Default::default() };
    let composed = crate::i18n::with_language("en-US", || {
        displays(&PlaceSource { runtime, ..source(&default()) })
    });
    let table = &composed.groups[0];
    let mut expected = ["screen", "placement", "more", "lock"].repeat(2);
    expected.extend(["screen", "forget"]);
    assert_eq!(kinds(table), expected);
    assert_eq!(table.rows[8].title, "AOC 2590G4");
    assert_eq!(table.rows[8].desc, "Last on DP-3 · 0 × 0");
}

#[test]
fn menus_one_per_row() {
    let statuses = remembered();
    let runtime =
        crate::frontend::settings::RuntimeStatus { statuses: &statuses, ..Default::default() };
    let composed = displays(&PlaceSource { runtime, ..source(&default()) });
    let menus: Vec<_> = composed.groups[0]
        .rows
        .iter()
        .filter_map(|row| match &row.control {
            Control::Chips { path, background: Some(background), .. } => {
                Some((path.clone(), background.output.clone()))
            }
            _ => None,
        })
        .collect();
    let unique: HashSet<_> = menus.iter().collect();
    assert_eq!(menus.len(), 2);
    assert_eq!(unique.len(), menus.len());
}

#[test]
fn displays_list_locks() {
    use crate::contracts::daemon::OutputStatus;
    let statuses = [
        OutputStatus { name: "DP-1".into(), ..Default::default() },
        OutputStatus { name: "DP-3".into(), ..Default::default() },
    ];
    let locked = format!("{}.DP-1", keys::display::OUTPUT_LOCKS);
    let cfg = default().with_flag(&locked, true);
    let runtime =
        crate::frontend::settings::RuntimeStatus { statuses: &statuses, ..Default::default() };
    let composed =
        crate::i18n::with_language("en-US", || displays(&PlaceSource { runtime, ..source(&cfg) }));
    assert_eq!(
        plain(&composed.say.text),
        "DP-1 is locked. Displays without their own placement use [0]."
    );
    let [table] = &composed.groups[..] else { panic!("one table") };
    assert_eq!(table.kind, GroupKind::Displays);
    assert_eq!(kinds(table), ["screen", "placement", "more", "lock"].repeat(2));
    assert_eq!(table.rows[3].title, "Lock DP-1");
    assert_eq!(composed.span, Span::Full);
    assert_eq!(
        table.note.as_deref(),
        Some("A locked display only changes through the multipicker.")
    );
    let empty = said(&default(), DISPLAY_LIST);
    assert_eq!(empty, "Detecting displays. Displays without their own placement use [0].");
}

#[test]
fn stage_stays_last() {
    let motion = section(&default().with_text(transition::SHADER, "crossfade"), MOTION);
    let last = motion.rows().last().expect("row");
    assert!(matches!(last.control, Control::Preview));
}

#[test]
fn stage_after_colours() {
    let cutout = || default().with_text(transition::SHADER, "photo-cutout");
    for cfg in [
        default(),
        cutout().with_text("transition.colors.photo-cutout.source", "custom"),
        default().with_colour_sources("custom"),
    ] {
        let motion = section(&cfg, MOTION);
        let last = motion.rows().last().expect("row");
        assert!(matches!(last.control, Control::Preview));
    }
}

#[test]
fn locale_keys_complete() {
    let on = default()
        .with_text(paper::ENGINE, "awww")
        .with_text(keys::plasma::LOCK_SCREEN_MODE, "follow")
        .with_niri(true)
        .with_flag(keys::niri::OVERVIEW_BACKDROP, true);
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            for section in source(&on).place(place::WALLPAPERS).sections {
                assert!(!section.title.is_empty(), "{}", language.tag);
                assert!(drawn(&section), "{} {}", language.tag, section.id.key);
                assert!(!section.say.text.is_empty(), "{} {}", language.tag, section.id.key);
            }
        });
    }
}

#[test]
fn image_echo_opens() {
    let still = section(&default().with_text(keys::plasma::LOCK_SCREEN_MODE, "static"), PLASMA);
    assert!(still.body().next().is_none());
    assert!(still.has_body());
}

#[test]
fn every_sleeper_lands() {
    for cfg in [
        default(),
        default().with_niri(true),
        default().with_text(paper::ENGINE, "awww"),
        default().with_flag(keys::features::STEAM, false),
        default().with_text(keys::plasma::LOCK_SCREEN_MODE, "static"),
        default().with_text(keys::plasma::LOCK_SCREEN_MODE, "off"),
    ] {
        let src = source(&cfg);
        let places = crate::i18n::with_language("en-US", || src.places());
        let shown: HashSet<_> = places
            .iter()
            .flat_map(|place| &place.sections)
            .flat_map(Section::rows)
            .filter_map(|row| match &row.control {
                Control::ActionBtn { id: ActionId::OpenStudio(path), .. } => Some(path.as_str()),
                control => control.path(),
            })
            .collect();
        let mut owed: Vec<_> = crate::i18n::with_language("en-US", || asleep_rows(&cfg, &[]))
            .into_iter()
            .filter_map(|row| crate::frontend::settings::studio::outside(row, &cfg))
            .filter_map(|row| row.control.path().map(str::to_string))
            .filter(|path| !shown.contains(path.as_str()))
            .collect();
        owed.sort_unstable();
        owed.dedup();
        let mut reached: Vec<_> = sleepers(&cfg)
            .into_iter()
            .filter_map(|sleeper| sleeper.row.control.path().map(str::to_string))
            .collect();
        reached.sort_unstable();
        owed.retain(|path| cfg.is_niri() || !path.starts_with(NIRI_PREFIX));
        assert!(owed.is_empty(), "{owed:?}");
        assert!(!reached.is_empty());
    }
}

#[test]
fn scene_rows_found_asleep() {
    let cfg = default().with_flag(keys::features::STEAM, false);
    let hits = found(&cfg, "Scenes");
    assert!(!hits.is_empty());
    for hit in hits {
        let landed = crate::i18n::with_language("en-US", || source(&cfg).place(&hit.tab));
        assert_eq!(hit.section_title, landed.sections[hit.section].title);
        assert!(landed.sections[hit.section].row(hit.row).is_some());
    }
}

#[test]
fn no_sleeper_dropped() {
    for cfg in [default(), default().with_niri(true), default().with_text(paper::ENGINE, "awww")] {
        let sections = sections(&cfg);
        let shown: HashSet<_> =
            sections.iter().flat_map(Section::rows).filter_map(|row| row.control.path()).collect();
        let mut asleep: Vec<_> = crate::i18n::with_language("en-US", || asleep_rows(&cfg, &[]))
            .into_iter()
            .filter_map(|row| crate::frontend::settings::studio::outside(row, &cfg))
            .filter_map(|row| row.control.path().map(str::to_string))
            .filter(|path| !shown.contains(path.as_str()))
            .collect();
        asleep.sort_unstable();
        asleep.dedup();
        assert_eq!(asleep.len(), sleepers(&cfg).len());
    }
}

#[test]
fn displays_without_outputs() {
    use crate::frontend::settings::RuntimeStatus;
    let cfg = default();
    let said = |connected| {
        let runtime = RuntimeStatus { connected, ..RuntimeStatus::default() };
        let section = crate::i18n::with_language("en-US", || {
            displays(&PlaceSource { runtime, ..source(&cfg) })
        });
        plain(&section.say.text)
    };
    assert_eq!(said(false), "Detecting displays. Displays without their own placement use [0].");
    assert_eq!(said(true), "No display is locked. Displays without their own placement use [0].");
}

fn prepared_status() -> drawing::Status {
    drawing::Status {
        pack: drawing::PackState::Available,
        pack_path: String::from("/models/drawing/manifest.json"),
        pack_bytes: 1_400_000_000,
        key: String::from("still:one"),
        ..Default::default()
    }
}

fn still_one() -> crate::domain::library::catalog::Wallpaper {
    crate::domain::library::catalog::Wallpaper {
        key: String::from("still:one"),
        name: String::from("Shots/Still one.png"),
        ..Default::default()
    }
}

fn prepared_section(key: &str, running: bool) -> Section {
    let status = prepared_status();
    let still = still_one();
    let runtime = crate::frontend::settings::RuntimeStatus {
        drawing: Some(&status),
        drawing_selection: Some(&still),
        drawing_view_count: 7,
        drawing_job: crate::frontend::settings::DrawingJob { running },
        ..Default::default()
    };
    let cfg = default();
    let place = crate::i18n::with_language("en-US", || {
        PlaceSource { runtime, ..source(&cfg) }.place(place::WALLPAPERS)
    });
    place.sections.into_iter().find(|section| section.id.key == key).expect("drawing")
}

fn live_button(section: &Section) -> Option<ActionId> {
    let body = section.header_rows();
    section.rows().enumerate().skip(body).find_map(|(at, row)| match &row.control {
        Control::ActionBtn {
            id: id @ (ActionId::PrepareDrawing | ActionId::PrepareAllDrawings),
            ..
        } if section.say.parks(at).is_none() => Some(id.clone()),
        _ => None,
    })
}

#[test]
fn prepare_button_scoped() {
    let section = prepared_section(PREPARING, false);
    assert!(!section.rows().any(|row| row.control.path() == Some(draw::SCOPE)));
    let prepare = section
        .rows()
        .find(|row| matches!(row.control, Control::ActionBtn { id: ActionId::PrepareDrawing, .. }));
    let prepare = prepare.expect("prepare button");
    assert_eq!((prepare.title.as_str(), prepare.hint()), ("Prepare now", "the selected wallpaper"));
    assert_eq!(live_button(&section), Some(ActionId::PrepareDrawing));
    assert!(
        !prepared_section(PREPARING, true).rows().any(|row| matches!(
            row.control,
            Control::ActionBtn { id: ActionId::PrepareDrawing, .. }
        ))
    );
}

#[test]
fn drawing_notes_wrap() {
    let section = prepared_section(PREPARATION, false);
    let hint = section
        .groups
        .iter()
        .flat_map(|group| &group.rows)
        .find_map(|row| match &row.look.note {
            Note::Own(text) if text.contains("manifest.json") => Some(text.clone()),
            _ => None,
        })
        .expect("pack hint");
    assert!(hint.ends_with("Model files: 1335 MiB · Lighter files, run anywhere"), "{hint}");
    let note = section.say.notes.join(" ");
    assert!(note.contains("not prepared"), "{note}");
}

#[test]
fn selection_named_not_keyed() {
    let note = prepared_section(PREPARATION, false).say.notes.join(" ");
    assert!(note.contains("Still one"), "{note}");
    assert!(!note.contains("still:one"), "{note}");
}

#[test]
fn missing_pack_install_hint() {
    let cfg = default();
    for (phase, hint) in [
        (Phase::Idle, crate::frontend::settings::DRAWING_PACK_INSTALL),
        (Phase::Checking, PACK_BLANK),
    ] {
        let status = drawing::Status { phase, ..Default::default() };
        let runtime = crate::frontend::settings::RuntimeStatus {
            drawing: Some(&status),
            ..Default::default()
        };
        let note = crate::i18n::with_language("en-US", || {
            let place = PlaceSource { runtime, ..source(&cfg) }.place(place::WALLPAPERS);
            let section = place.sections.into_iter().find(|section| section.id.key == PREPARATION);
            section.expect("drawing").rows().find_map(|row| match row.control {
                Control::ActionBtn { id: ActionId::ChooseDrawingPack, .. } => {
                    Some(row.look.note.clone())
                }
                _ => None,
            })
        });
        let expected = crate::i18n::with_language("en-US", || tr(hint).to_string());
        assert_eq!(note, Some(Note::Own(expected)), "{phase:?}");
    }
}

#[test]
fn list_found_by_name() {
    use paper_control::transitions::PHOTO_CUTOUT;

    let cfg = default().with_text(&colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE), "custom");
    let backdrop = colour_key(PHOTO_CUTOUT, "backdrop");
    let hits = found(&cfg, "backdrop");
    let hit = hits.iter().find(|hit| hit.studio.as_deref() == Some(backdrop.as_str()));
    let hit = hit.expect("backdrop colour");
    assert_eq!(hit.title, "Backdrop");
    let note = hit.setting.as_ref().map(|row| row.hint().to_owned());
    assert_eq!(note.as_deref(), Some("The Backdrop colour of Photo cutout"));
}

#[test]
fn prepared_preview_note() {
    for take in paper_control::transitions::TAKES {
        let cfg = default().with_text(transition::SHADER, take.id);
        assert_eq!(
            section(&cfg, MOTION).groups[0].note.as_deref(),
            Some("The preview uses two prepared sample images.")
        );
    }
}

fn pack_with(issue: bool, gpu_first: bool) -> drawing::Status {
    drawing::Status {
        pack: if issue { drawing::PackState::Invalid } else { drawing::PackState::Available },
        policy: drawing::PackPolicy {
            issue: issue.then_some(drawing::PackIssue::GpuRequired),
            gpu_first,
            light_fallback: false,
        },
        ..prepared_status()
    }
}

fn preparation_in(cfg: &dyn SettingsSource, status: &drawing::Status) -> Section {
    let runtime =
        crate::frontend::settings::RuntimeStatus { drawing: Some(status), ..Default::default() };
    let place = crate::i18n::with_language("en-US", || {
        PlaceSource { runtime, ..source(cfg) }.place(place::WALLPAPERS)
    });
    place.sections.into_iter().find(|section| section.id.key == PREPARATION).expect("drawing")
}

fn on_processor() -> FakeSettingsSource {
    default().with_flag(draw::CPU_CONFIRMED, true).with_text(draw::DEVICE, "cpu")
}

#[test]
fn readiness_picks_state() {
    let plain = default();
    let processor = on_processor();
    let automatic = default().with_flag(draw::CPU_CONFIRMED, true);
    let (gpu, missing, light) =
        (pack_with(false, true), pack_with(true, true), pack_with(false, false));
    let refused = drawing::Status { pack: drawing::PackState::Invalid, ..pack_with(false, true) };
    let checking = drawing::Status { phase: Phase::Checking, ..refused.clone() };
    let cases: [(Option<&drawing::Status>, &FakeSettingsSource, Readiness); 9] = [
        (None, &plain, Readiness::Unknown),
        (Some(&gpu), &plain, Readiness::Gpu),
        (Some(&missing), &plain, Readiness::NoGpu),
        (Some(&gpu), &processor, Readiness::Processor),
        (Some(&gpu), &automatic, Readiness::Gpu),
        (Some(&missing), &processor, Readiness::Unknown),
        (Some(&light), &plain, Readiness::Light),
        (Some(&refused), &plain, Readiness::Broken),
        (Some(&checking), &plain, Readiness::Unknown),
    ];
    for (status, cfg, wanted) in cases {
        assert_eq!(readiness(status, cfg), wanted);
    }
}

fn notice_rows(section: &Section) -> Vec<(String, String, Option<ActionId>)> {
    section
        .rows()
        .filter(|row| row.look.notice.is_some())
        .map(|row| {
            let id = match &row.control {
                Control::ActionBtn { id, .. } => Some(id.clone()),
                _ => None,
            };
            (row.title.clone(), row.desc.clone(), id)
        })
        .collect()
}

#[test]
fn no_gpu_offers_ways() {
    let section = preparation_in(&default(), &pack_with(true, true));
    assert_eq!(
        plain(&section.say.text),
        "Wallpapers are not prepared: no graphics card can run these processing files."
    );
    assert_eq!(
        section.say.notes,
        ["CUDA and WebGPU found no usable device.", "Choose one of the two ways below."]
    );
    let processor =
        "Same results. Needs up to 7 GB of free memory and up to 30 seconds per wallpaper.";
    let light =
        "Install skwd-drawing-model-light. Rougher subject outlines, up to 3.5 GB of memory.";
    assert_eq!(
        notice_rows(&section),
        [
            (
                "No graphics card can prepare wallpapers with these files".into(),
                String::new(),
                None
            ),
            ("Use the processor".into(), processor.into(), Some(ActionId::UseProcessor)),
            ("Lighter processing files".into(), light.into(), Some(ActionId::ChooseLighterPack)),
        ]
    );
}

#[test]
fn installed_light_switches() {
    let status = drawing::Status {
        light_path: Some("/usr/share/skwd-deck/models/drawing-light/pack.json".into()),
        ..pack_with(true, true)
    };
    let section = preparation_in(&default(), &status);
    let light = "Switches to the installed skwd-drawing-model-light and prepares your wallpapers with it. Rougher subject outlines, up to 3.5 GB of memory.";
    let row = notice_rows(&section).pop().expect("light row");
    assert_eq!(
        row,
        ("Lighter processing files".into(), light.into(), Some(ActionId::ChooseLighterPack))
    );
    let label = section.rows().find_map(|row| match &row.control {
        Control::ActionBtn { id: ActionId::ChooseLighterPack, label } => Some(label.clone()),
        _ => None,
    });
    assert_eq!(label.as_deref(), Some("Switch"));
}

#[test]
fn slow_cpu_explains() {
    let slow = |cause| drawing::Status {
        phase: Phase::Failed,
        cpu_timeout: Some(drawing::CpuTimeout { limit_seconds: 300, cause }),
        ..pack_with(false, true)
    };
    let close = "Use a graphics card if this computer has one. Otherwise close other programs and try again.";
    let card = "Use a graphics card if this computer has one.";
    let again = "Use a graphics card if this computer has one. Otherwise trying again may help.";
    let contact =
        "If it keeps failing, ask the developer on Discord: https://discord.gg/cgxy8EEVmz";
    let cases = [
        (
            drawing::SlowCause::LowMemory { free_mib: 3100, check_mib: 4096, as_v101: None },
            "Likely cause: only 3 GB of memory was free for this check, which needs about 4 GB on the processor.",
            close,
        ),
        (
            drawing::SlowCause::LowMemory { free_mib: 3000, check_mib: 4096, as_v101: None },
            "Likely cause: only 2.9 GB of memory was free for this check, which needs about 4 GB on the processor.",
            close,
        ),
        (
            drawing::SlowCause::FewCores { cores: 2 },
            "Likely cause: this processor has 2 cores, and these files need 4 or more to finish in time.",
            card,
        ),
        (drawing::SlowCause::TimeLimit, "Nothing measured on this computer explains why.", again),
    ];
    for (cause, line, fix) in cases {
        let section = preparation_in(&on_processor(), &slow(cause));
        assert_eq!(
            plain(&section.say.text),
            "The processing files are fine, but this processor took longer than 300 seconds to check them."
        );
        assert_eq!(section.say.notes, [line, fix, contact]);
    }
}

#[test]
fn short_memory_rounds_apart() {
    for (free, needed, shown) in [
        (3100, 4096, [3.0, 4.0]),
        (3000, 4096, [2.9, 4.0]),
        (4095, 4096, [3.9, 4.0]),
        (3583, 3584, [3.4, 3.5]),
        (4099, 4100, [4.0, 4.1]),
        (0, 4096, [0.0, 4.0]),
    ] {
        assert_eq!(short_memory_gb(free, needed), shown, "{free} {needed}");
    }
}

#[test]
fn hints_follow_pack() {
    let hint = |section: &Section, wanted: &dyn Fn(&Row) -> bool| {
        section.rows().find(|row| wanted(row)).map(|row| row.hint().to_string()).expect("row")
    };
    let cases = [
        (
            pack_with(false, true),
            default(),
            "Needs a graphics card",
            "Automatic tries CUDA, then WebGPU",
            "Over the limit, preparation stops for that wallpaper · Integrated graphics need up to 7 GB of free memory",
        ),
        (
            pack_with(false, true),
            on_processor(),
            "Model files: 1335 MiB",
            "You confirmed the memory cost. Automatic would use a graphics card if one appears",
            "Raised for the processor; over the limit, preparation stops for that wallpaper",
        ),
        (
            pack_with(false, false),
            default(),
            "Lighter files, run anywhere",
            "Automatic tries CUDA, WebGPU, then the processor",
            "Over the limit, Automatic retries on the processor",
        ),
    ];
    for (status, cfg, files, device, memory) in cases {
        let section = preparation_in(&cfg, &status);
        let path_is = |path: &'static str| move |row: &Row| row.control.path() == Some(path);
        assert!(hint(&section, &|row| row.title == "Processing files").ends_with(files));
        assert_eq!(hint(&section, &path_is(draw::DEVICE)), device);
        assert!(!section.rows().any(path_is(draw::MEMORY_LIMIT_MIB)));
        assert_eq!(memory_hint_in(&cfg, &status), memory);
    }
}

fn memory_hint_in(cfg: &dyn SettingsSource, status: &drawing::Status) -> String {
    let runtime = RuntimeStatus { drawing: Some(status), ..Default::default() };
    let cards = crate::i18n::with_language("en-US", || {
        crate::frontend::settings::studio_motion::motion_cards(&PlaceSource {
            runtime,
            ..source(cfg)
        })
    });
    let mut settings = cards.into_iter().flat_map(|card| card.settings);
    let memory =
        settings.find(|setting| setting.row.control.path() == Some(draw::MEMORY_LIMIT_MIB));
    memory.and_then(|setting| setting.hint).expect("memory hint")
}

const INTEGRATED: &str = "Integrated graphics need up to 7 GB of free memory";

#[test]
fn integrated_follows_pack() {
    let failed = drawing::Status { pack: drawing::PackState::Invalid, ..pack_with(false, true) };
    let (gpu, missing, light) =
        (pack_with(false, true), pack_with(true, true), pack_with(false, false));
    let cases: [(&str, &drawing::Status, FakeSettingsSource, bool); 6] = [
        ("ready", &gpu, default(), true),
        ("no gpu", &missing, default(), true),
        ("failed check", &failed, default(), true),
        ("processor", &gpu, on_processor(), false),
        ("processor failed", &failed, on_processor(), false),
        ("light", &light, default(), false),
    ];
    for (name, status, cfg, shown) in cases {
        assert_eq!(memory_hint_in(&cfg, status).contains(INTEGRATED), shown, "{name}");
    }
}

#[test]
fn shows_saved_scope() {
    let cfg = default().with_text(draw::SCOPE, draw::SCOPE_VIEW);
    let status = prepared_status();
    let still = still_one();
    let runtime = crate::frontend::settings::RuntimeStatus {
        drawing: Some(&status),
        drawing_selection: Some(&still),
        drawing_view_count: 7,
        ..Default::default()
    };
    let hits = crate::i18n::with_language("en-US", || {
        search_settings("Get ready ahead", &PlaceSource { runtime, ..source(&cfg) })
    });
    let hit = hits.iter().find(|hit| hit.title == "Get ready ahead for").expect("prepare row");
    assert_eq!(hit.value, "Current view · 7");
    assert!(hit.studio.is_some());
}

#[test]
fn processor_raises_memory() {
    let status = pack_with(false, true);
    let label = |cfg: &FakeSettingsSource| {
        let runtime = RuntimeStatus { drawing: Some(&status), ..Default::default() };
        let cards = crate::frontend::settings::studio_motion::motion_cards(&PlaceSource {
            runtime,
            ..source(cfg)
        });
        let mut rows = cards.into_iter().flat_map(|card| card.settings).map(|setting| setting.row);
        let row = rows.find(|row| row.control.path() == Some(draw::MEMORY_LIMIT_MIB));
        row.and_then(|row| row.control.current_label().map(str::to_string)).expect("memory")
    };
    assert_eq!(label(&default()), "Automatic (6 GiB)");
    assert_eq!(label(&on_processor()), "Automatic (8 GiB)");
    let device = preparation_in(&on_processor(), &pack_with(false, true));
    let current = device.rows().find(|row| row.control.path() == Some(draw::DEVICE));
    assert_eq!(current.and_then(|row| row.control.current_label()), Some("Processor"));
}

#[test]
fn preparing_says_choices() {
    let said = |cfg: &FakeSettingsSource| {
        let section = section(cfg, PREPARING);
        assert!(section.say.tokens.is_empty());
        plain(&section.say.text)
    };
    let quiet = "Prepares the selected wallpaper, also on battery; new wallpapers wait until you prepare them.";
    assert_eq!(said(&default()), quiet);
    let plugged = "Prepares the selected wallpaper, not on battery; new wallpapers wait until you prepare them.";
    assert_eq!(said(&default().with_flag(draw::ON_BATTERY, false)), plugged);
    let busy = default()
        .with_flag(draw::ON_BATTERY, true)
        .with_flag(draw::AUTO_PREPARE, true)
        .with_text(draw::SCOPE, draw::SCOPE_VIEW);
    let eager = "Prepares the wallpapers in the current view, also on battery; new wallpapers are prepared automatically.";
    assert_eq!(said(&busy), eager);
}

#[test]
fn box_takes_right_column() {
    let section = preparation_in(&default(), &pack_with(true, true));
    assert_eq!(section.groups.len(), 2);
    assert!(section.groups[1].rows.iter().all(|row| row.look.notice.is_some()));
    let quiet = preparation_in(&default(), &pack_with(false, true));
    assert_eq!(quiet.groups.len(), 1);
    assert!(quiet.groups[0].kind == GroupKind::Spread);
}

#[test]
fn coverage_names_exclusion() {
    let counted = Counted::Known(drawing::Coverage { ready: 300, total: 400, stale: 0 });
    for (exclude, line) in [
        (Some(drawing::CacheSide::Drawing), "300 of 400 wallpapers are ready for Subject first."),
        (Some(drawing::CacheSide::SubjectFirst), "300 of 400 wallpapers are ready for Drawing."),
        (None, "300 of 400 wallpapers are ready for Drawing and Subject first."),
    ] {
        let status = drawing::Status { exclude, ..prepared_status() };
        let runtime = RuntimeStatus {
            coverage: Some(&counted),
            drawing: Some(&status),
            ..Default::default()
        };
        assert_eq!(plain(&with_runtime(&default(), runtime, PREPARATION).say.text), line);
    }
}

#[test]
fn removing_progress_noted() {
    let status = drawing::Status {
        phase: Phase::Preparing,
        stage: drawing::stage::REMOVING.to_string(),
        progress: 0.42,
        completed: 7,
        total: 9,
        ..prepared_status()
    };
    let runtime = RuntimeStatus { drawing: Some(&status), ..Default::default() };
    let preparation = with_runtime(&default(), runtime, PREPARATION);
    let notes = preparation.say.notes.join(" ");
    assert!(notes.contains("Removing cached files · 42%"), "{notes}");
    assert!(!notes.contains("7/9"), "{notes}");
    let preparing = with_runtime(&default(), runtime, PREPARING);
    let labels: Vec<_> = preparing
        .rows()
        .filter_map(|row| match &row.control {
            Control::ActionBtn { id, label } => Some((id.clone(), label.clone())),
            _ => None,
        })
        .collect();
    assert!(!labels.iter().any(|(id, _)| *id == ActionId::PauseDrawing), "{labels:?}");
    assert!(labels.contains(&(ActionId::CancelDrawing, "Stop removing".to_string())), "{labels:?}");
}

#[test]
fn rtl_size_isolated() {
    let portrait = crate::contracts::daemon::OutputStatus {
        name: "DP-2".into(),
        width: 1440,
        height: 2560,
        ..Default::default()
    };
    let statuses = [portrait];
    let runtime =
        crate::frontend::settings::RuntimeStatus { statuses: &statuses, ..Default::default() };
    let composed = crate::i18n::with_language("ar-SA", || {
        displays(&PlaceSource { runtime, ..source(&default()) })
    });
    let desc = &composed.groups[0].rows[0].desc;
    assert!(desc.contains("\u{2066}1440 × 2560\u{2069}"), "{desc}");
}
