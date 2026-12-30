#![cfg(test)]

use super::{shader_scope, shader_scope_path};
use crate::contracts::settings::{keys, transitions};
use crate::frontend::settings::tables::{
    PRESET_LABELS, SHADER_FAMILIES, SHADERS, family_default, shader_family, shaders_in_family,
    transition_name as pretty,
};
use crate::frontend::settings::test_source::FakeSettingsSource;

#[test]
fn shaders_match_transition_catalog() {
    use std::collections::HashSet;
    let gui: HashSet<&str> = SHADERS.iter().copied().collect();
    let catalog: HashSet<&str> = transitions::TRANSITIONS.iter().map(|spec| spec.key).collect();
    assert_eq!(gui, catalog);
}

#[test]
fn shader_family_coverage() {
    let keys: Vec<&str> = SHADER_FAMILIES.iter().map(|(key, _, _)| *key).collect();
    for shader in SHADERS {
        let family = shader_family(shader);
        assert!(keys.contains(&family), "{shader} -> {family}");
    }
    let total: usize = keys.iter().map(|key| shaders_in_family(key).len()).sum();
    assert_eq!(total, SHADERS.len());
}

#[test]
fn family_sizes_balanced() {
    for (key, label, _) in SHADER_FAMILIES {
        let count = shaders_in_family(key).len();
        assert!(count > 0, "{label}");
        assert!(count < SHADERS.len() / 2, "{label} holds {count}");
    }
}

#[test]
fn family_default_keeps_fit() {
    assert_eq!(family_default("sand-helix", "sand"), "sand-helix");
    assert_eq!(family_default("random", "random"), "random");
    let moved = family_default("sand-helix", "warp");
    assert_eq!(shader_family(&moved), "warp");
    assert!(SHADERS.contains(&moved.as_str()), "{moved}");
}

#[test]
fn shader_names_read_as_words() {
    assert_eq!(pretty("sand-helix"), "Sand Helix");
    assert_eq!(pretty("polka-dots-curtain"), "Polka Dots Curtain");
    assert_eq!(pretty("iris"), "Iris");
}

#[test]
fn shader_order_pins_random_first() {
    assert_eq!(SHADERS[0], "random");
    assert!(SHADERS.contains(&"sand-tornado"));
}

#[test]
fn studio_lists_kept_presets() {
    let mut studio = shaders_in_family("studio");
    let mut expected: Vec<&str> = PRESET_LABELS.iter().map(|(id, _)| *id).collect();
    studio.sort_unstable();
    expected.sort_unstable();
    assert_eq!(studio, expected);
    assert!(studio.iter().all(|shader| transitions::preset_duration_ms(shader).is_some()));
    for (id, label) in PRESET_LABELS {
        assert_eq!(pretty(id), crate::i18n::tr(label));
        assert_ne!(crate::i18n::tr(label), label);
    }
}

#[test]
fn drawn_is_not_offered() {
    assert!(SHADERS.iter().all(|shader| !shader.starts_with("drawn")));
}

#[test]
fn preset_timing_controls_duration() {
    for custom in [false, true] {
        let config = FakeSettingsSource::default()
            .with_text(keys::transition::SHADER, paper_control::transitions::PHOTO_CUTOUT)
            .with_flag(keys::transition::PRESET_TIMING, !custom);
        let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
        super::tab_transitions(&mut builder);
        let controls: Vec<&super::Control> = builder
            .cards
            .iter()
            .flat_map(|(_, rows)| rows.iter().map(|row| &row.control))
            .collect();
        assert!(controls.iter().any(|control| matches!(
            control, super::Control::Toggle { path, .. }
                if path == keys::transition::PRESET_TIMING
        )));
        assert_eq!(
            controls.iter().any(|control| matches!(
                control, super::Control::Number { path, .. }
                    if path == keys::transition::DURATION_MS
            )),
            custom
        );
    }
}

#[test]
fn shader_scope_paths_distinct() {
    assert_eq!(shader_scope_path("fade"), "transition.shaderScopes.fade");
    assert_ne!(shader_scope_path("fade"), shader_scope_path("glitch"));
}

#[test]
fn shader_scope_migration() {
    let config = FakeSettingsSource::default()
        .with_text(keys::transition::SAND_SCOPE, "primary")
        .with_text(&shader_scope_path("sand-donut"), "all")
        .with_text(&shader_scope_path("fade"), "primary");

    assert_eq!(shader_scope(&config, "sand-helix"), "primary");
    assert_eq!(shader_scope(&config, "sand-donut"), "all");
    assert_eq!(shader_scope(&config, "fade"), "primary");
    assert_eq!(shader_scope(&config, "glitch"), "all");
}

#[test]
fn every_shader_family_has_one_transition_rate_beside_duration() {
    for shader in ["random", "crossfade", "sand-helix", "glitch"] {
        let config = FakeSettingsSource::default().with_text(keys::transition::SHADER, shader);
        let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
        super::tab_transitions(&mut builder);
        let paths: Vec<&str> = builder
            .cards
            .iter()
            .flat_map(|(_, rows)| rows.iter())
            .filter_map(|row| {
                if let super::Control::Number { path, .. } = &row.control {
                    Some(path.as_str())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(paths.iter().filter(|&&path| path == keys::transition::FPS).count(), 1);
        let duration =
            paths.iter().position(|&path| path == keys::transition::DURATION_MS).unwrap();
        assert_eq!(paths[duration + 1], keys::transition::FPS);
        assert!(!paths.contains(&keys::transition::SAND_FPS));
    }
}

fn still(key: &str) -> crate::domain::library::catalog::Wallpaper {
    crate::domain::library::catalog::Wallpaper {
        key: key.to_string(),
        name: key.to_string(),
        ..Default::default()
    }
}

fn transition_paths(config: &FakeSettingsSource) -> Vec<String> {
    let mut builder = super::Builder { cfg: config, cards: Vec::new() };
    super::tab_transitions(&mut builder);
    builder
        .cards
        .iter()
        .flat_map(|(_, rows)| rows.iter().filter_map(|row| row.control.path().map(str::to_string)))
        .collect()
}

#[test]
fn otherwise_only_when_needed() {
    let plain = FakeSettingsSource::default().with_text(keys::transition::SHADER, "crossfade");
    assert!(!transition_paths(&plain).iter().any(|path| path == keys::transition::OTHERWISE));
    let drawing =
        FakeSettingsSource::default().with_text(keys::transition::SHADER, transitions::DRAWING);
    assert!(transition_paths(&drawing).iter().any(|path| path == keys::transition::OTHERWISE));
}

#[test]
fn otherwise_lists_valid_values() {
    let drawing =
        FakeSettingsSource::default().with_text(keys::transition::SHADER, transitions::DRAWING);
    let mut builder = super::Builder { cfg: &drawing, cards: Vec::new() };
    super::tab_transitions(&mut builder);
    let options = builder
        .cards
        .iter()
        .flat_map(|(_, rows)| rows)
        .find_map(|row| match &row.control {
            super::Control::Dropdown { path, options, .. }
                if path == keys::transition::OTHERWISE =>
            {
                Some(options.clone())
            }
            _ => None,
        })
        .unwrap();
    let values: Vec<&str> = options.iter().map(|(value, _)| value.as_str()).collect();
    assert_eq!(values.first(), Some(&transitions::RANDOM));
    assert_eq!(values.last(), Some(&transitions::NONE));
    assert!(values.iter().all(|value| transitions::valid_otherwise(value)));
    assert!(!values.contains(&transitions::DRAWING));
    let valid = SHADERS.iter().filter(|shader| transitions::valid_otherwise(shader)).count();
    assert_eq!(values.len(), valid + 1);
}

#[test]
fn colours_follow_otherwise() {
    use paper_control::transitions::PHOTO_CUTOUT;

    let source =
        crate::contracts::settings::colour_key(PHOTO_CUTOUT, keys::transition::COLOR_SOURCE);
    let title = |config: &FakeSettingsSource| {
        let mut builder = super::Builder { cfg: config, cards: Vec::new() };
        super::tab_transitions(&mut builder);
        let rows = builder.cards.into_iter().flat_map(|(_, rows)| rows);
        rows.filter(|row| row.control.path() == Some(&source))
            .map(|row| row.title)
            .collect::<Vec<_>>()
    };
    let block = || vec![String::from(crate::i18n::tr("settings-transitions-colours-label"))];
    let listed = || vec![pretty(PHOTO_CUTOUT)];
    let drawing =
        FakeSettingsSource::default().with_text(keys::transition::SHADER, transitions::DRAWING);
    assert_eq!(title(&drawing), listed());
    let cutout = drawing.with_text(keys::transition::OTHERWISE, PHOTO_CUTOUT);
    assert_eq!(title(&cutout), block());
    let plain = FakeSettingsSource::default()
        .with_text(keys::transition::SHADER, "crossfade")
        .with_text(keys::transition::OTHERWISE, PHOTO_CUTOUT);
    assert_eq!(title(&plain), listed());
}

#[test]
fn drawing_look_always_built() {
    let look = [keys::drawing::PAPER_COLOR, keys::drawing::INK_COLOR, keys::drawing::INK];
    for shader in ["crossfade", transitions::DRAWING] {
        let config = FakeSettingsSource::default().with_text(keys::transition::SHADER, shader);
        let paths = transition_paths(&config);
        assert!(look.iter().all(|key| paths.iter().any(|path| path == key)), "{shader}");
        let durations =
            paths.iter().filter(|path| path.as_str() == keys::drawing::DURATION_MS).count();
        assert_eq!(durations, 1, "{shader}");
    }
}

#[test]
fn drawing_has_no_scope() {
    let drawing =
        FakeSettingsSource::default().with_text(keys::transition::SHADER, transitions::DRAWING);
    let scoped = shader_scope_path(transitions::DRAWING);
    assert!(!transition_paths(&drawing).contains(&scoped));
}

#[test]
fn preparation_has_no_toggle() {
    let config = FakeSettingsSource::default();
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, None, None, 0, false);
    let toggles: Vec<_> = builder.cards[0]
        .1
        .iter()
        .filter(|row| matches!(row.control, super::Control::Toggle { .. }))
        .filter_map(|row| row.control.path())
        .collect();
    assert_eq!(toggles, [keys::drawing::ON_BATTERY, keys::drawing::AUTO_PREPARE]);
}

#[test]
fn drawing_preparation_states() {
    use crate::contracts::settings::drawing::{PackState, Phase, Status};

    let config = FakeSettingsSource::default();
    let mut status =
        Status { pack: PackState::Available, key: String::from("still:one"), ..Status::default() };
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:one")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PrepareDrawing, .. }
    )));
    assert!(!rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PreviewDrawing, .. }
    )));

    status.phase = Phase::Checking;
    status.pack = PackState::Missing;
    builder.cards.clear();
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:one")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| row.desc == crate::i18n::tr("settings-drawing-pack-checking")));
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::CancelDrawing, .. }
    )));
    assert!(!rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PauseDrawing, .. }
    )));

    status.phase = Phase::Preparing;
    status.pack = PackState::Available;
    builder.cards.clear();
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:one")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::CancelDrawing, .. }
    )));
    assert!(!rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PrepareDrawing, .. }
    )));

    status.phase = Phase::Paused;
    builder.cards.clear();
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:one")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::ResumeDrawing, .. }
    )));

    status.phase = Phase::Ready;
    status.prepared = true;
    status.preview_path = Some(String::from("/cache/ink.png"));
    builder.cards.clear();
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:one")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PreviewDrawing, .. }
    )));
    assert!(rows.iter().any(|row| matches!(&row.control, super::Control::StackBar { preview: Some(path), .. } if path == "/cache/ink.png")));
}

#[test]
fn drawing_cache_keeps_pack() {
    use crate::contracts::settings::drawing::{PackState, Status};

    let config = FakeSettingsSource::default();
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, Some(&Status::default()), None, 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::ChooseDrawingPack, .. }
    )));
    assert!(!rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::DetachDrawingPack, .. }
    )));

    builder.cards.clear();
    let status = Status { pack: PackState::Available, cache_bytes: 1024, ..Status::default() };
    super::tab_drawing(&mut builder, Some(&status), None, 0, false);
    let rows = &builder.cards[0].1;
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::DetachDrawingPack, .. }
    )));
    assert!(rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::ClearDrawingCache, .. }
    )));
}

#[test]
fn drawing_setup_first() {
    let config = FakeSettingsSource::default();
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(
        &mut builder,
        Some(&crate::contracts::settings::drawing::Status::default()),
        None,
        0,
        false,
    );
    let rows = &builder.cards[0].1;
    assert_eq!(rows[0].title, crate::i18n::tr("settings-drawing-pack-label"));
    let choose = rows
        .iter()
        .position(|row| {
            matches!(
                row.control,
                super::Control::ActionBtn { id: super::ActionId::ChooseDrawingPack, .. }
            )
        })
        .unwrap();
    let battery =
        rows.iter().position(|row| row.control.path() == Some(keys::drawing::ON_BATTERY)).unwrap();
    assert!(choose < battery);
}

#[test]
fn drawing_stages_localized() {
    for stage in
        ["checking", "ready", "starting", "source", "lineart", "depth", "subjects", "complete"]
    {
        assert_ne!(super::drawing_stage(stage), stage);
    }
    assert!(!super::drawing_stage("unknown").is_empty());
}

#[test]
fn drawing_other_job_named() {
    use crate::contracts::settings::drawing::{PackState, Phase, Status};

    let config = FakeSettingsSource::default();
    let status = Status {
        pack: PackState::Available,
        key: String::from("still:two"),
        active_key: String::from("still:one"),
        phase: Phase::Preparing,
        ..Status::default()
    };
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, Some(&status), Some(&still("still:two")), 0, false);
    let rows = &builder.cards[0].1;
    assert!(
        rows.iter().any(|row| {
            row.desc == crate::i18n::tr("settings-drawing-selection-other-preparing")
        })
    );
    assert!(!rows.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PrepareDrawing, .. }
    )));
}

#[test]
fn drawing_view_scope_bounded() {
    use crate::contracts::settings::drawing::{PackState, Status};

    let config =
        FakeSettingsSource::default().with_text(keys::drawing::SCOPE, keys::drawing::SCOPE_VIEW);
    let status = Status { pack: PackState::Available, ..Status::default() };
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, Some(&status), None, 3, false);
    assert!(builder.cards[0].1.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PrepareDrawing, .. }
    )));

    builder.cards.clear();
    super::tab_drawing(
        &mut builder,
        Some(&status),
        None,
        crate::contracts::settings::drawing::MAX_PREPARE_KEYS + 1,
        false,
    );
    assert!(!builder.cards[0].1.iter().any(|row| matches!(
        row.control,
        super::Control::ActionBtn { id: super::ActionId::PrepareDrawing, .. }
    )));
}

fn memory_menu(saved: &str) -> (Vec<(String, String)>, String) {
    let config = FakeSettingsSource::default().with_text(keys::drawing::MEMORY_LIMIT_MIB, saved);
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    builder.card(crate::i18n::text("settings-drawing-memory-label"), "");
    super::drawing_runtime(&mut builder, None);
    let row = builder
        .cards
        .iter()
        .flat_map(|card| &card.1)
        .find(|row| row.control.path() == Some(keys::drawing::MEMORY_LIMIT_MIB))
        .unwrap();
    match &row.control {
        super::Control::Dropdown { options, current, .. } => (options.clone(), current.clone()),
        _ => unreachable!(),
    }
}

#[test]
fn memory_parses_like_deck() {
    let (base, _) = memory_menu("8192");
    for saved in [" 8192", "08192", "8192 "] {
        let (options, current) = memory_menu(saved);
        assert_eq!((options.len(), current.as_str()), (base.len(), "8192"));
    }
    let (options, current) = memory_menu("3000");
    assert_eq!(current, "3000");
    assert_eq!(options.len(), base.len() + 1);
    assert_eq!(memory_menu("lots").1, keys::drawing::MEMORY_LIMIT_AUTO);
}

#[test]
fn memory_shows_clamped() {
    let (options, current) = memory_menu("100");
    assert_eq!(current, "512");
    assert_eq!(options.last(), Some(&(String::from("512"), String::from("512 MiB"))));
    assert_eq!(memory_menu("9999999").1, "65536");
}

#[test]
fn drawing_pack_install_hint() {
    use crate::contracts::settings::drawing::{PackState, Phase, Status};

    let config = FakeSettingsSource::default();
    let install = crate::i18n::tr(super::DRAWING_PACK_INSTALL);
    for (status, shown) in [
        (Some(Status::default()), true),
        (Some(Status { phase: Phase::Checking, ..Status::default() }), false),
        (Some(Status { pack: PackState::Invalid, ..Status::default() }), false),
        (None, false),
    ] {
        let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
        super::tab_drawing(&mut builder, status.as_ref(), None, 0, false);
        let pack = &builder.cards[0].1[0];
        assert_eq!(pack.desc == install, shown, "{status:?}");
    }
}

#[test]
fn drawing_ink_choices() {
    for (saved, current) in [("", "plain"), ("rainbow", "rainbow"), ("gold", "plain")] {
        let config = FakeSettingsSource::default()
            .with_text(keys::drawing::INK, saved)
            .with_text(keys::transition::SHADER, transitions::DRAWING);
        let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
        super::tab_transitions(&mut builder);
        let ink = builder.cards[0]
            .1
            .iter()
            .find_map(|row| match &row.control {
                super::Control::Dropdown { path, options, current, .. }
                    if path == keys::drawing::INK =>
                {
                    Some((options.len(), current.clone()))
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(ink, (2, current.to_string()), "{saved}");
    }
}

#[test]
fn drawing_skips_localized() {
    use crate::contracts::settings::drawing::SkipReason;

    let specific = [
        SkipReason::TooLittleInk,
        SkipReason::CaptureFailed,
        SkipReason::TimedOut,
        SkipReason::MemoryLimit,
        SkipReason::FlatReference,
    ];
    let labels: std::collections::HashSet<&str> =
        specific.iter().filter_map(|reason| super::drawing_skip(*reason)).collect();
    assert_eq!(labels.len(), specific.len());
    assert!(labels.iter().all(|label| !label.is_empty() && !label.starts_with("settings-")));
    assert_eq!(super::drawing_skip(SkipReason::Failed), None);
}

fn skipped_row(
    reason: crate::contracts::settings::drawing::SkipReason,
    phase: crate::contracts::settings::drawing::Phase,
    prepared: bool,
    text: &str,
) -> bool {
    use crate::contracts::settings::drawing::{PackState, Status};

    let config = FakeSettingsSource::default();
    let status = Status {
        pack: PackState::Available,
        key: String::from("video:clip.mp4"),
        active_key: String::from("video:clip.mp4"),
        phase,
        prepared,
        error: Some(String::from("drawing has too little ink")),
        skipped: Some(reason),
        ..Status::default()
    };
    let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
    super::tab_drawing(&mut builder, Some(&status), Some(&still("video:clip.mp4")), 0, false);
    builder.cards[0].1.iter().any(|row| row.desc == text)
}

#[test]
fn drawing_skip_replaces_error() {
    use crate::contracts::settings::drawing::{Phase, SkipReason};

    let reason = super::drawing_skip(SkipReason::TooLittleInk).unwrap();
    assert!(skipped_row(SkipReason::TooLittleInk, Phase::Failed, false, reason));
    assert!(!skipped_row(SkipReason::TooLittleInk, Phase::Preparing, false, reason));
    assert!(!skipped_row(SkipReason::TooLittleInk, Phase::Ready, true, reason));
}

#[test]
fn capture_skip_keeps_error() {
    use crate::contracts::settings::drawing::{Phase, SkipReason};

    let label = super::drawing_skip(SkipReason::CaptureFailed).unwrap();
    let text = format!("{label} · drawing has too little ink");
    assert!(skipped_row(SkipReason::CaptureFailed, Phase::Failed, false, &text));
    assert_eq!(
        super::drawing_skip_detail(SkipReason::MemoryLimit, Some("oom")).unwrap(),
        super::drawing_skip(SkipReason::MemoryLimit).unwrap()
    );
}

#[test]
fn failed_reason_keeps_error() {
    use crate::contracts::settings::drawing::{Phase, SkipReason};

    assert!(skipped_row(SkipReason::Failed, Phase::Failed, false, "drawing has too little ink"));
}

#[test]
fn retired_shader_plain() {
    for shader in [
        "splat-storm-polished",
        "splat-storm-dense",
        "splat-storm-drain-first",
        "splat-storm-drain-first-dense",
        "splat-storm-ultra",
        "fog-bank",
        "voxel-city",
    ] {
        let config = FakeSettingsSource::default().with_text(keys::transition::SHADER, shader);
        let mut builder = super::Builder { cfg: &config, cards: Vec::new() };
        super::tab_transitions(&mut builder);
        let controls: Vec<_> = builder
            .cards
            .iter()
            .flat_map(|(_, rows)| rows.iter())
            .map(|row| &row.control)
            .collect();
        let family = controls.iter().find_map(|control| match control {
            super::Control::Chips { path, current, .. }
                if path == crate::frontend::settings::tables::SHADER_FAMILY_KEY =>
            {
                Some(current.as_str())
            }
            _ => None,
        });
        assert_eq!(family, Some(shader_family("future-wipe")), "{shader}");
        let paths: Vec<_> = controls.iter().filter_map(|control| control.path()).collect();
        assert!(!paths.contains(&keys::transition::OTHERWISE), "{shader}");
        assert!(!SHADERS.contains(&shader), "{shader}");
    }
}
