use super::*;
use crate::contracts::settings::transitions::{DRAWING, NONE, RANDOM};
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source};
use paper_control::transitions::PHOTO_CUTOUT;

const UNFOLLOWED_NOTE: &str = "No theme colours yet, so the originals play";

fn default() -> FakeSettingsSource {
    FakeSettingsSource::default()
}

fn built(cfg: &FakeSettingsSource, palette: Option<&serde_json::Value>) -> Vec<Card> {
    let runtime = RuntimeStatus { palette, ..RuntimeStatus::default() };
    let source = PlaceSource { runtime, ..place_source(cfg) };
    crate::i18n::with_language("en-US", || motion_cards(&source))
}

fn titled(cfg: &FakeSettingsSource, title: &str) -> Card {
    let cards = built(cfg, None);
    cards.into_iter().find(|card| card.title == title).expect("card")
}

fn every_of(cfg: &FakeSettingsSource) -> Card {
    titled(cfg, "Effect colours of every transition")
}

fn sources(card: &Card) -> Vec<(String, String, String)> {
    card.settings
        .iter()
        .filter_map(|setting| match &setting.row.control {
            Control::Dropdown { path, current, .. } => {
                Some((path.clone(), current.clone(), setting.row.title.clone()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn cards_in_order() {
    let titles: Vec<String> = built(&default(), None).into_iter().map(|card| card.title).collect();
    assert_eq!(
        titles,
        [
            "Change effect",
            "Getting wallpapers ready",
            "Drawing",
            "Effect colours of every transition",
            "Screens",
            "Advanced"
        ]
    );
}

#[test]
fn list_follows_catalogue() {
    let source_key = |id: &str| colour_key(id, transition::COLOR_SOURCE);
    let every: Vec<_> = COLOURABLE_TRANSITIONS.iter().map(|item| source_key(item.id)).collect();
    let paths = |cfg: &FakeSettingsSource| {
        sources(&every_of(cfg)).into_iter().map(|(path, ..)| path).collect::<Vec<_>>()
    };
    for shader in [RANDOM, NONE, "crossfade", DRAWING] {
        assert_eq!(paths(&default().with_text(transition::SHADER, shader)), every, "{shader}");
    }
    let cutout = default().with_text(transition::SHADER, PHOTO_CUTOUT);
    let others = every.iter().filter(|path| **path != source_key(PHOTO_CUTOUT)).cloned();
    assert_eq!(paths(&cutout), others.collect::<Vec<_>>());
}

#[test]
fn list_defaults_shown() {
    let shown: Vec<_> = sources(&every_of(&default()))
        .into_iter()
        .map(|(_, current, head)| (head, current))
        .collect();
    let expected = [
        ("Photo cutout", "original"),
        ("Spinning photo slats", "original"),
        ("Sunlit arcade", "palette"),
        ("Framed paper heart", "original"),
        ("Circle Crop", "original"),
        ("Fadecolor", "original"),
        ("Ink Splash", "original"),
        ("Directional Scaled", "original"),
        ("Puzzle Right", "original"),
    ]
    .map(|(title, current)| (title.to_string(), current.to_string()));
    assert_eq!(shown, expected);
}

#[test]
fn list_slots_named() {
    let cfg = default().with_text(&colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE), "custom");
    let card = every_of(&cfg);
    let named: Vec<_> = card
        .settings
        .iter()
        .take(4)
        .map(|setting| (setting.row.title.as_str(), setting.hint.as_deref().unwrap_or_default()))
        .collect();
    assert_eq!(
        named,
        [
            ("Photo cutout", ""),
            ("Backdrop", "The Backdrop colour of Photo cutout"),
            ("Panel", "The Panel colour of Photo cutout"),
            ("Second panel", "The Second panel colour of Photo cutout"),
        ]
    );
    assert!(card.settings.iter().take(4).all(|setting| setting.reason.is_none()));
    assert_eq!(
        card.hint,
        "Each transition uses these colours whenever it plays, also with Random or when it is pinned on a card."
    );
}

#[test]
fn slots_wait_for_custom() {
    let card = every_of(&default());
    let slot = &card.settings[1];
    assert_eq!(slot.row.title, "Backdrop");
    assert_eq!(slot.reason.as_deref(), Some("pick Custom effect colours"));
}

fn palette() -> serde_json::Value {
    serde_json::json!({
        "primary": "#a0a1a2",
        "primaryText": "#000000",
        "tertiary": "#b0b1b2",
        "surface": "#101112",
        "surfaceText": "#ffffff",
        "surfaceVariant": "#202122",
        "surfaceContainer": "#404142",
        "background": "#050505",
        "outline": "#808080",
        "primaryContainer": "#303132"
    })
}

fn notes_with(cfg: &FakeSettingsSource, palette: Option<&serde_json::Value>) -> Vec<String> {
    let cards = built(cfg, palette);
    let every = cards.iter().find(|card| card.title == "Effect colours of every transition");
    let hints = every.into_iter().flat_map(|card| &card.settings).filter_map(|s| s.hint.clone());
    hints.filter(|hint| hint.contains(UNFOLLOWED_NOTE)).collect()
}

#[test]
fn unfollowed_without_palette() {
    let note = format!("From the theme or your own · {UNFOLLOWED_NOTE}");
    assert_eq!(notes_with(&default(), None), std::slice::from_ref(&note));
    let mut thin = palette();
    thin.as_object_mut().expect("palette").remove("tertiary");
    let cutout = default().with_text("transition.colors.photo-cutout.source", "palette");
    assert_eq!(notes_with(&cutout, Some(&thin)), [note.clone(), note]);
    assert!(notes_with(&cutout, Some(&palette())).is_empty());
    let playing = default().with_text(transition::SHADER, "sunlit-arcade");
    assert!(notes_with(&playing, None).is_empty());
    let change = &built(&playing, None)[0];
    let lead = change.settings.iter().find(|setting| setting.row.title == "Effect colours");
    let lead = lead.and_then(|setting| setting.hint.clone()).expect("played colours");
    assert_eq!(lead, format!("From the theme or your own · {UNFOLLOWED_NOTE}"));
}

#[test]
fn unfollowed_only_palette() {
    for source in ["original", "custom"] {
        let cfg = default().with_text("transition.colors.sunlit-arcade.source", source);
        assert!(notes_with(&cfg, None).is_empty(), "{source}");
    }
}

#[test]
fn fallback_colours_named() {
    let hint = |cfg: &FakeSettingsSource| {
        let change = &built(cfg, None)[0];
        let lead = change.settings.iter().find(|setting| setting.row.title == "Effect colours");
        lead.and_then(|setting| setting.hint.clone()).unwrap_or_default()
    };
    let drawing = default()
        .with_text(transition::SHADER, DRAWING)
        .with_text(transition::OTHERWISE, PHOTO_CUTOUT);
    assert_eq!(hint(&drawing), "For Photo cutout");
    let plain = default().with_text(transition::SHADER, PHOTO_CUTOUT);
    assert_eq!(hint(&plain), "From the theme or your own");
}

fn scope(name: &str) -> String {
    format!("{}.{name}", transition::SHADER_SCOPES)
}

#[test]
fn random_screens_own_row() {
    let card = titled(&default().with_text(transition::SHADER, RANDOM), "Screens");
    let [only, note] = &card.settings[..] else { panic!("one row") };
    assert_eq!(only.row.control.path(), Some(scope(RANDOM).as_str()));
    assert!(matches!(note.row.control, Control::Static));
}

#[test]
fn screens_list_family() {
    let fade = || default().with_text(transition::SHADER, "crossfade");
    let total = shaders_in_family("fade")
        .into_iter()
        .filter(|shader| transitions::needs_of(shader) == transitions::Needs::Nothing)
        .count();
    let card = titled(&fade(), "Screens");
    assert_eq!(card.settings.len(), total + 1);
    let note = card.settings.last().expect("note");
    assert!(
        note.row.title.starts_with("All monitors animates on every screen."),
        "{}",
        note.row.title
    );
    assert!(card.settings.iter().all(|setting| setting.hint.is_none()));
}

#[test]
fn drawing_rows_described() {
    let card = titled(&default(), "Drawing");
    let paths: Vec<_> =
        card.settings.iter().filter_map(|setting| setting.row.control.path()).collect();
    assert_eq!(
        paths,
        [drawing::PAPER_COLOR, drawing::INK_COLOR, drawing::INK, drawing::DURATION_MS]
    );
    for setting in &card.settings {
        assert!(
            setting.hint.as_deref().is_some_and(|hint| !hint.is_empty()),
            "{}",
            setting.row.title
        );
    }
}

#[test]
fn sharpen_with_quality() {
    let card = titled(&default(), "Advanced");
    let paths: Vec<_> =
        card.settings.iter().filter_map(|setting| setting.row.control.path()).collect();
    let sharp = paths.iter().position(|path| *path == transition::SAND_SHARP).expect("sharpen");
    assert_eq!(paths[sharp - 1], transition::SAND_QUALITY);
    assert!(card.settings[sharp].hint.is_some());
}

#[test]
fn looks_owned() {
    for path in [
        drawing::PAPER_COLOR,
        drawing::INK_COLOR,
        drawing::INK,
        drawing::DURATION_MS,
        transition::SAND_SHARP,
    ] {
        assert!(owns(path), "{path}");
    }
    assert!(owns(&scope("crossfade")));
    assert!(owns(&colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE)));
    assert!(!owns(transition::PREVIEW_FPS));
    assert!(!owns(transition::PREVIEW));
}

#[test]
fn change_card_switches() {
    let off = default().with_flag(transition::ENABLED, false);
    let mut change = titled(&off, "Change effect");
    let switch = change.setting(transition::ENABLED).expect("on/off row");
    assert_eq!(switch.row.control.switched_on(), Some(false));
    assert_eq!(switch.hint.as_deref(), Some("Off cuts straight to the new wallpaper."));
    let timed = change.setting_at(transition::DURATION_MS).expect("time row");
    assert_eq!(change.setting_at(transition::ENABLED), Some(timed + 1));
}

#[test]
fn drawn_menus_kept() {
    let cards = built(&default().with_text(transition::SHADER, "polka-dots-curtain"), None);
    let rows: Vec<&Setting> = cards.iter().flat_map(|card| &card.settings).collect();
    let shape = |path: &str| {
        rows.iter().find(|row| row.row.control.path() == Some(path)).map(|row| row.shape)
    };
    for path in [transition::FPS, transition::SAND_QUALITY, drawing::SCOPE] {
        assert_eq!(shape(path), Some(Shape::Menu), "{path}");
    }
    let screens = titled(&default().with_text(transition::SHADER, "polka-dots-curtain"), "Screens");
    let picks = screens.settings.iter().filter(|row| row.row.control.path().is_some());
    assert!(picks.clone().count() > 1);
    assert!(picks.into_iter().all(|row| row.shape == Shape::Menu));
}
