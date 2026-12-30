use super::*;
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source};

fn changed_cfg() -> FakeSettingsSource {
    FakeSettingsSource::default()
        .with_text(keys::wallpaper::VOLUME, "40")
        .with_flag(keys::general::RANDOM_ROTATE, true)
}

#[test]
fn defaults_change_nothing() {
    let cfg = FakeSettingsSource::default();
    let found = overview(&place_source(&cfg));
    let paths: Vec<_> = found.changes.iter().map(|change| change.path.as_str()).collect();
    assert!(paths.is_empty(), "{paths:?}");
}

#[test]
fn changes_name_owner() {
    crate::i18n::with_language("en-US", || {
        let cfg = changed_cfg();
        let found = overview(&place_source(&cfg));
        let volume = found
            .changes
            .iter()
            .find(|change| change.path == keys::wallpaper::VOLUME)
            .expect("volume");
        assert_eq!(volume.place, key::WALLPAPERS_SOUND);
        assert_eq!(volume.spot, "Wallpapers › Sound · Volume");
        assert_eq!((volume.was.as_str(), volume.now.as_str()), ("100 %", "40 %"));
    });
}

#[test]
fn undo_matches_control() {
    let cfg = changed_cfg();
    let found = overview(&place_source(&cfg));
    let undo = |path: &str| {
        found.changes.iter().find(|change| change.path == path).map(|change| change.undo.clone())
    };
    assert_eq!(undo(keys::general::RANDOM_ROTATE), Some(Undo::Toggle(false)));
    assert_eq!(
        undo(keys::wallpaper::VOLUME),
        Some(Undo::Input { key: keys::wallpaper::VOLUME.to_string(), raw: "100".to_string() })
    );
}

#[test]
fn overview_lists_changes() {
    crate::i18n::with_language("en-US", || {
        let home = compose(&place_source(&changed_cfg()));
        assert_eq!(home[0].id.key, CHANGED);
        assert_eq!(
            home[0].desc,
            "Wallpaper volume is 40 % (default 100 %), Rotate automatically is On (default Off)."
        );
        let quiet = compose(&place_source(&FakeSettingsSource::default()));
        assert_eq!(quiet[0].desc, tr(CHANGED_NONE));
    });
}

#[test]
fn shortcuts_open_rows() {
    let home = compose(&place_source(&FakeSettingsSource::default()));
    let opens: Vec<_> = home[1]
        .head
        .iter()
        .map(|row| match &row.control {
            Control::ActionBtn { id: ActionId::OpenPlace { place, setting }, .. } => {
                (*place, *setting)
            }
            Control::ActionBtn { id: ActionId::OpenStudio(path), .. } => (
                "studio",
                Some(if path == keys::general::UI_SCALE { keys::general::UI_SCALE } else { "" }),
            ),
            _ => ("", None),
        })
        .collect();
    assert_eq!(
        opens,
        [
            (key::WALLPAPERS_SOUND, Some(keys::wallpaper::MUTE)),
            (key::SYSTEM_BATTERY, Some(keys::performance::BATTERY_SAVER)),
            (key::COLOURS_APP_THEMES, None),
            (key::AUTOMATION_ROTATION_AND_SCHEDULE, Some(keys::general::RANDOM_ROTATE)),
            (key::LIBRARY_FOLDERS_AND_PROFILES, Some(keys::library::FOLDERS)),
            (key::DESKTOP_LOCK_SCREENS, Some(keys::plasma::LOCK_SCREEN_MODE)),
            ("studio", Some(keys::general::UI_SCALE)),
            (key::SYSTEM_GENERAL, Some(keys::general::LANGUAGE)),
        ]
    );
}

#[test]
fn places_skip_home() {
    let cfg = FakeSettingsSource::default();
    let places = place_source(&cfg).places();
    assert!(places.iter().all(|place| place.key != place::HOME));
}

#[test]
fn no_blank_values() {
    let row = |control| Row::of(String::from("Title"), String::new(), control);
    let field = row(Control::TextField {
        key: String::from("x"),
        path: String::from("x"),
        placeholder: "",
        secret: false,
    });
    crate::i18n::with_language("en-US", || {
        assert_eq!(blank_word(&field), tr(NO_VALUE));
        assert_eq!(text_word(&field, ""), tr(NO_VALUE));
    });
}

#[test]
fn every_change_has_words() {
    let cfg = FakeSettingsSource::default()
        .with_text(keys::general::RANDOM_INTERVAL, "90")
        .with_flag(keys::wallpaper::MUTE, true);
    for change in &overview(&place_source(&cfg)).changes {
        assert!(!change.title.is_empty(), "{}", change.path);
        assert!(!change.was.is_empty(), "{}", change.path);
        assert!(!change.now.is_empty(), "{}", change.path);
    }
}

#[test]
fn memo_follows_language() {
    let cfg = FakeSettingsSource::default().with_text(keys::wallpaper::VOLUME, "40");
    let title = |tag| {
        crate::i18n::with_language(tag, || {
            let source = place_source(&cfg);
            let found = overview(&source);
            found
                .changes
                .iter()
                .find(|change| change.path == keys::wallpaper::VOLUME)
                .map(|change| change.title.clone())
        })
    };
    assert_ne!(title("en-US"), title("fr-FR"));
}

#[test]
fn unschemaed_count() {
    let cfg = FakeSettingsSource::default()
        .with_flag("filterBar.show.sort.pop", false)
        .with_text("transition.shaderScopes.iris", "primary");
    let found = overview(&place_source(&cfg));
    for path in ["filterBar.show.sort.pop", "transition.shaderScopes.iris"] {
        assert!(found.changes.iter().any(|change| change.path == path), "{path}");
    }
}

#[test]
fn personal_classes() {
    let cfg = FakeSettingsSource::default()
        .with_text(keys::sources::PEXELS_API_KEY, "abcdefghij")
        .with_text(keys::general::LOCALE, "Stockholm")
        .with_text(keys::paths::STEAM_WORKSHOP, "/somewhere");
    let found = overview(&place_source(&cfg));
    for path in [keys::sources::PEXELS_API_KEY, keys::general::LOCALE, keys::paths::STEAM_WORKSHOP]
    {
        let change = found.changes.iter().find(|change| change.path == path).expect(path);
        assert!(change.spared, "{path}");
    }
    let key = found.changes.iter().find(|change| change.path == keys::sources::PEXELS_API_KEY);
    assert!(!key.expect("key").now.contains("abcdefghij"));
}

#[test]
fn stamp_tracks_runtime() {
    let cfg = FakeSettingsSource::default();
    let source = place_source(&cfg);
    let calm = stamp(&source);
    let first = overview(&source);
    assert!(Arc::ptr_eq(&first, &overview(&source)), "memo hit");
    cfg.set_niri(true);
    assert_ne!(stamp(&source), calm);
    let second = overview(&source);
    assert!(!Arc::ptr_eq(&first, &second), "rescanned");
    cfg.set_niri(false);
    assert_eq!(stamp(&source), calm);
}

#[test]
fn colour_spelling_same() {
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};
    let slot = colourable(PHOTO_CUTOUT).unwrap().slots[0];
    let path = crate::contracts::settings::colour_key(PHOTO_CUTOUT, slot.key);
    let source =
        crate::contracts::settings::colour_key(PHOTO_CUTOUT, keys::transition::COLOR_SOURCE);
    let shown = super::super::colour::hex(slot.original);
    for stored in [shown.to_uppercase(), shown.trim_start_matches('#').to_owned()] {
        let cfg = FakeSettingsSource::default()
            .with_text(keys::transition::SHADER, PHOTO_CUTOUT)
            .with_text(&source, "custom")
            .with_text(&path, &stored);
        let found = overview(&place_source(&cfg));
        assert!(found.changes.iter().all(|change| change.path != path), "{stored}");
    }
}

#[test]
fn colour_keys_forget() {
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};
    crate::i18n::with_language("en-US", || {
        let slot = colourable(PHOTO_CUTOUT).unwrap().slots[0];
        let source =
            crate::contracts::settings::colour_key(PHOTO_CUTOUT, keys::transition::COLOR_SOURCE);
        let path = crate::contracts::settings::colour_key(PHOTO_CUTOUT, slot.key);
        let cfg = FakeSettingsSource::default()
            .with_text(keys::transition::SHADER, PHOTO_CUTOUT)
            .with_text(&source, "custom")
            .with_text(&path, "#102030");
        let found = overview(&place_source(&cfg));
        let find = |wanted: &str| {
            found.changes.iter().find(|change| change.path == wanted).expect("colour change")
        };
        assert_eq!(find(&source).was, "Original");
        assert_eq!(find(&path).was, super::super::colour::hex(slot.original));
        assert_eq!(find(&source).undo, Undo::Forget);
        assert_eq!(find(&path).undo, Undo::Forget);
    });
}

#[test]
fn listed_colours_named() {
    use paper_control::transitions::{PHOTO_CUTOUT, SUNLIT_ARCADE};
    let key = crate::contracts::settings::colour_key;
    crate::i18n::with_language("en-US", || {
        let source = key(PHOTO_CUTOUT, keys::transition::COLOR_SOURCE);
        let backdrop = key(PHOTO_CUTOUT, "backdrop");
        let cfg = FakeSettingsSource::default()
            .with_text(&source, "custom")
            .with_text(&backdrop, "#102030")
            .with_text(&key(SUNLIT_ARCADE, keys::transition::COLOR_SOURCE), "palette");
        let found = overview(&place_source(&cfg));
        let shown: Vec<_> = found
            .changes
            .iter()
            .filter(|change| change.path.starts_with(keys::transition::COLORS))
            .map(|change| {
                let forget = change.undo == Undo::Forget;
                (change.spot.as_str(), change.title.as_str(), change.was.as_str(), forget)
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("Layout", "Photo cutout", "Original", true),
                ("Layout", "Photo cutout: Backdrop", "#f1ebdc", true),
            ]
        );
    });
}
