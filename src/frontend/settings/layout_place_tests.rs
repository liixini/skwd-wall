use super::*;
use crate::contracts::settings::keys::filter_bar as bar;
use crate::frontend::settings::place;
use crate::frontend::settings::places::drawn;
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source as source, plain};
use crate::frontend::settings::{ActionId, PREMADE_KEY};

const ARRANGED: [&str; 6] = [
    bar::ARRANGE_POSITION_ENABLED,
    bar::ARRANGE_POSITION_X,
    bar::ARRANGE_POSITION_Y,
    bar::SWATCH_POSITION_ENABLED,
    bar::SWATCH_POSITION_X,
    bar::SWATCH_POSITION_Y,
];
const LEGACY: [&str; 7] = [
    sel::ROUND_CORNERS,
    sel::GRID_ROUND_CORNERS,
    sel::GRID_CORNER_RADIUS,
    sel::HAND_CORNER_RADIUS,
    sel::DEPTH_CORNERS,
    sel::COLLECTION_CORNERS,
    sel::HEX_ARC_INTENSITY,
];

fn cfg(mode: Mode) -> FakeSettingsSource {
    FakeSettingsSource::default().with_text(sel::DISPLAY_MODE, mode.as_key())
}

fn sections(cfg: &dyn SettingsSource) -> Vec<Section> {
    crate::i18n::with_language("en-US", || source(cfg).place(place::LAYOUT).sections)
}

fn said(cfg: &dyn SettingsSource, key: &str) -> String {
    let found = sections(cfg).into_iter().find(|section| section.id.key == key).expect("section");
    plain(&found.say.text)
}

fn shown(sections: &[Section], path: &str) -> bool {
    sections.iter().flat_map(Section::rows).any(|row| row.control.path() == Some(path))
}

fn sleeping(mode: Mode, path: &str) -> (bool, bool) {
    let cfg = cfg(mode);
    let src = source(&cfg);
    let placed = crate::i18n::with_language("en-US", || src.place(place::LAYOUT).sections);
    let sleepers = crate::i18n::with_language("en-US", || src.asleep(place::LAYOUT, &placed));
    let asleep = sleepers.iter().any(|sleeper| sleeper.row.control.path() == Some(path));
    (shown(&placed, path), asleep)
}

#[test]
fn two_sections_each_mode() {
    for mode in Mode::ALL {
        let keys: Vec<_> = sections(&cfg(mode)).iter().map(|section| section.id.key).collect();
        assert_eq!(keys, [STYLE, OPENING], "{mode:?}");
    }
}

#[test]
fn style_points_studio() {
    for mode in Mode::ALL {
        let style = sections(&cfg(mode)).swap_remove(0);
        let [pointer] = &style.head[..] else { panic!("one pointer") };
        let Control::ActionBtn { id, label } = &pointer.control else { panic!("button") };
        assert_eq!(*id, ActionId::OpenStudio(sel::DISPLAY_MODE.to_owned()));
        assert_eq!(label, "Open Layout");
        assert!(plain(&style.say.text).ends_with("on the live picker."));
        assert_eq!(style.rows().count(), 1, "{mode:?}");
    }
}

#[test]
fn head_rows_drawn() {
    for mode in Mode::ALL {
        for section in sections(&cfg(mode)) {
            assert!(drawn(&section), "{mode:?} {}", section.title);
        }
    }
}

#[test]
fn moved_rows_left() {
    for mode in Mode::ALL {
        for section in sections(&cfg(mode)) {
            for row in section.rows() {
                let path = row.control.path();
                assert!(!path.is_some_and(super::super::studio::owns), "{mode:?} {path:?}");
            }
        }
    }
}

#[test]
fn layout_paths_reached() {
    let mut reached: HashSet<String> = HashSet::new();
    for mode in Mode::ALL {
        let cfg = cfg(mode);
        let src = source(&cfg);
        let placed = crate::i18n::with_language("en-US", || src.place(place::LAYOUT).sections);
        reached.extend(
            placed
                .iter()
                .flat_map(Section::rows)
                .filter_map(|row| row.control.path())
                .map(str::to_string),
        );
        reached.extend(
            asleep(&placed, &src)
                .into_iter()
                .filter_map(|sleeper| sleeper.row.control.path().map(str::to_string)),
        );
    }
    let lost: Vec<_> = layout_paths()
        .filter(|path| {
            !reached.contains(*path)
                && !super::super::studio::owns(path)
                && !ARRANGED.contains(path)
                && !LEGACY.contains(path)
        })
        .collect();
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn every_sleeper_lands() {
    for mode in Mode::ALL {
        let cfg = cfg(mode);
        let src = source(&cfg);
        let placed = crate::i18n::with_language("en-US", || src.place(place::LAYOUT).sections);
        for sleeper in src.asleep(place::LAYOUT, &placed) {
            let lands = placed.iter().flat_map(Section::rows).any(|row| match &row.control {
                Control::ActionBtn { id: ActionId::OpenStudio(path), .. } => path == sleeper.wakes,
                control => control.path() == Some(sleeper.wakes),
            });
            assert!(lands, "{mode:?} {}", sleeper.wakes);
        }
    }
}

#[test]
fn opening_reads_right() {
    let closing = cfg(Mode::Slices).with_flag(general::CLOSE_ON_SELECTION, true);
    assert_eq!(said(&cfg(Mode::Slices), OPENING), "Opens at [0]. Stays open on apply.");
    assert_eq!(said(&closing, OPENING), "Opens at [0]. Closes on apply.");
}

#[test]
fn no_blank_values() {
    for mode in Mode::ALL {
        for section in sections(&cfg(mode)) {
            for row in section.rows() {
                let named = row.control.current_label().is_some_and(|label| !label.is_empty());
                let menu = matches!(row.control, Control::Dropdown { .. } | Control::Chips { .. });
                assert!(!menu || named, "{}", row.title);
            }
            let said = plain(&section.say.text);
            for gap in ["  ", " .", " ,", " ;", "()"] {
                assert!(!said.contains(gap), "{said}");
            }
            assert!(!said.trim().is_empty(), "{}", section.title);
        }
    }
}

#[test]
fn premade_stays_studio() {
    assert_eq!(premade().control.path(), Some(PREMADE_KEY));
    for mode in Mode::ALL {
        assert!(!shown(&sections(&cfg(mode)), PREMADE_KEY));
    }
}

#[test]
fn fan_opening_reads() {
    let said = said(&cfg(Mode::Lighthouse), OPENING);
    assert!(said.contains("on the wallpaper the screen shows"), "{said}");
    assert!(said.ends_with("Picking the middle slice always closes it."), "{said}");
    assert!(!said.contains("Stays open"), "{said}");
}

#[test]
fn start_place_reads() {
    for mode in Mode::ALL.into_iter().filter(|mode| mode.fullscreen()) {
        let said = said(&cfg(mode).with_flag(sel::OPEN_ON_CURRENT, false), OPENING);
        assert!(said.starts_with("Opens at"), "{said}");
        assert!(said.ends_with("Closes on apply."), "{said}");
    }
}

#[test]
fn open_on_current_place() {
    for mode in Mode::ALL {
        let fills = mode.fullscreen();
        assert_eq!(sleeping(mode, sel::OPEN_ON_CURRENT), (fills, !fills), "{mode:?}");
    }
}

#[test]
fn fan_rows_asleep() {
    for path in [general::HOVER_SELECTS, sel::LOOP_AROUND] {
        for mode in Mode::ALL {
            let fills = mode == Mode::Lighthouse || mode.nests();
            assert_eq!(sleeping(mode, path), (!fills, fills), "{mode:?} {path}");
        }
    }
}

#[test]
fn close_stays_awake() {
    for mode in Mode::ALL {
        assert_eq!(sleeping(mode, general::CLOSE_ON_SELECTION), (true, false), "{mode:?}");
    }
}
