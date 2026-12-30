use super::{Line, TransitionChooser, lines};
use crate::contracts::settings::transitions::{DRAWING, Family, NONE, RANDOM};

fn chooser(current: Option<&str>) -> TransitionChooser {
    TransitionChooser {
        key: String::from("static:a.png"),
        name: String::from("a"),
        current: current.map(str::to_string),
        unscrolled: false,
    }
}

#[test]
fn random_follows_default() {
    let all = lines();
    assert_eq!(all[..2], [Line::Entry(None), Line::Entry(Some(RANDOM))]);
    assert!(!all.contains(&Line::Heading(Family::Random)));
    assert_eq!(all.last(), Some(&Line::Entry(Some(NONE))));
    assert!(all.contains(&Line::Entry(Some(DRAWING))));
}

#[test]
fn unknown_pin_unticked() {
    let unknown = chooser(Some("future-wipe"));
    assert!(!unknown.ticks(None));
    assert_eq!(unknown.pinned_fraction(), None);
    assert!(chooser(None).ticks(None));
    assert!(chooser(Some(DRAWING)).ticks(Some(DRAWING)));
}

#[test]
fn retired_pin_unticked() {
    for retired in [
        "splat-storm-polished",
        "splat-storm-dense",
        "splat-storm-drain-first",
        "splat-storm-drain-first-dense",
        "splat-storm-ultra",
        "fog-bank",
        "voxel-city",
    ] {
        let pinned = chooser(Some(retired));
        assert_eq!(pinned.pinned_fraction(), None, "{retired}");
        assert!(!lines().contains(&Line::Entry(Some(retired))), "{retired}");
    }
}

#[test]
fn pinned_row_fraction() {
    assert_eq!(chooser(None).pinned_fraction(), None);
    assert_eq!(chooser(Some(NONE)).pinned_fraction(), Some(1.0));
    let random = chooser(Some(RANDOM)).pinned_fraction().unwrap();
    let drawing = chooser(Some(DRAWING)).pinned_fraction().unwrap();
    assert!(random < drawing && drawing < 1.0, "{random} {drawing}");
}
