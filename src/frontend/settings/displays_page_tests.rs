use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::frontend::settings::page_key as key;
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source};
use crate::frontend::settings::{ActionId, Control, GroupKind, Section};

fn outputs() -> Vec<OutputStatus> {
    let shown = |name: &str, at: i32| OutputStatus {
        name: name.to_string(),
        kind: MediaKind::Video,
        width: 1920,
        height: 1080,
        position: Some((at, 0)),
        ..Default::default()
    };
    vec![
        shown("DP-3", 1920),
        shown("DP-1", 0),
        OutputStatus {
            name: String::from("HDMI-A-1"),
            target: String::from("@monitor:HDMI-A-1"),
            connected: false,
            ..Default::default()
        },
    ]
}

fn sections(picked: Option<&str>, statuses: &[OutputStatus]) -> Vec<Section> {
    let cfg = FakeSettingsSource::default();
    let mut source = place_source(&cfg);
    source.runtime.statuses = statuses;
    source.runtime.display = picked
        .and_then(|name| statuses.iter().position(|status| status.name == name))
        .and_then(|at| u8::try_from(at).ok());
    crate::i18n::with_language("en-US", || source.place(key::WALLPAPERS_DISPLAYS).sections)
}

fn frames(sections: &[Section]) -> Vec<(String, bool)> {
    sections[0].groups[0]
        .rows
        .iter()
        .filter_map(|row| match &row.control {
            Control::Screen(screen) => Some((screen.name.clone(), screen.selected)),
            _ => None,
        })
        .collect()
}

fn titles(sections: &[Section]) -> Vec<&str> {
    sections.iter().map(|section| section.title.as_str()).collect()
}

#[test]
fn frames_follow_positions() {
    let statuses = outputs();
    let shown = sections(None, &statuses);
    assert_eq!(sections(None, &statuses)[0].groups[0].kind, GroupKind::Displays);
    assert_eq!(
        frames(&shown),
        [("DP-1".into(), true), ("DP-3".into(), false), ("HDMI-A-1".into(), false)]
    );
    assert_eq!(titles(&shown)[2..], ["DP-1 · Selected", "DP-1 · Sound and playback"]);
}

#[test]
fn pick_moves_rows() {
    let statuses = outputs();
    let shown = sections(Some("DP-3"), &statuses);
    assert_eq!(frames(&shown)[1], ("DP-3".into(), true));
    assert_eq!(titles(&shown)[2..], ["DP-3 · Selected", "DP-3 · Sound and playback"]);
    let gone = sections(Some("HDMI-A-1"), &statuses);
    assert_eq!(titles(&gone)[2], "DP-1 · Selected");
}

#[test]
fn gone_offers_forget() {
    let statuses = outputs();
    let shown = sections(None, &statuses);
    let last = shown[0].groups[0].rows.last().map(|row| &row.control);
    assert!(matches!(last, Some(Control::ActionBtn { id: ActionId::ForgetMonitor(_), .. })));
}

#[test]
fn detecting_waits() {
    let shown = sections(None, &[]);
    let rows = &shown[0].groups[0].rows;
    assert!(matches!(rows.as_slice(), [row] if matches!(row.control, Control::Static)));
    assert_eq!(shown.len(), 2);
}

#[test]
fn images_grey_sound() {
    let mut statuses = outputs();
    statuses[1].kind = MediaKind::Static;
    let shown = sections(Some("DP-1"), &statuses);
    let sound = shown.last().expect("sound section");
    assert_eq!(sound.title, "DP-1 · Sound and playback");
    assert!(sound.groups[0].greyed);
    assert_eq!(sound.rows().count(), 2);
    assert!(sound.foot.as_deref().is_some_and(|foot| foot.starts_with("Images have no sound")));
    let video = sections(Some("DP-3"), &statuses);
    assert!(!video.last().expect("sound section").groups[0].greyed);
}
