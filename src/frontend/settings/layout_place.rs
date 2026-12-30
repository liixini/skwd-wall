#[cfg(test)]
#[path = "layout_place_tests.rs"]
mod tests;

use std::collections::HashSet;

use crate::contracts::picker::Mode;
use crate::contracts::settings::{PREMADES, SettingsSource, keys, layout_paths};
use crate::i18n::{text, tr};

use super::category::{APP, PICKER};
use super::places::{Asleep, Bind, Choice, PlaceSource, column, pointed};
use super::places::{bind, rows, spoken, unfold};
use super::tabs::{layout_asleep_rows, take_card};
use super::{Control, Row, Section, SectionId};

use keys::general;
use keys::selector as sel;

pub const PREMADE_KEY: &str = "layout.premade";
pub const LAYOUT_NAME_KEY: &str = "layout.name";
pub const SAVED_KEY: &str = "layout.saved";

pub const STYLE: &str = "settings-section-layout-presets";
pub const OPENING: &str = "settings-layout-opening";

pub const GENERAL_CARD: &str = "settings-general-general-card";

const STUDIO_TITLE: &str = "arrange-title";
const STUDIO_DESC: &str = "settings-layout-studio-desc";
const STUDIO_SAY: &str = "settings-layout-studio-say";
const PREMADE_HEAD: &str = "settings-layout-premade-head";
pub(super) const MILLIS: &str = "ms";

const OPENING_DESC: &str = "settings-layout-opening-kept-desc";
const OPENING_SAY: &str = "settings-layout-opening-start";
const OPENING_FAN: &str = "settings-layout-opening-kept-lighthouse";
const OPENING_CRESCENTS: &str = "settings-layout-opening-kept-crescents";
const OPENING_BIAS: &str = "settings-layout-opening-kept-bias";
const OPENING_GROUP: &str = "settings-layout-opening-group";
const MOTION_GROUP: &str = "settings-layout-motion-group";
const CLOSES: Choice = Choice { arg: "closes", values: ["no", "yes"] };
const START_SLOT: Bind<'_> = Bind::new("start", sel::START_POSITION);
const AFTER_APPLYING: &str = "settings-layout-after-applying";
const NOT_SAVED: &str = "settings-layout-not-saved";
const FOLLOWS: &str = "settings-layout-follows";
const WRAPS: &str = "settings-layout-wraps";

pub(super) fn compose(source: &PlaceSource<'_>) -> Vec<Section> {
    let cfg = source.cfg;
    let mode = Mode::from_key(&cfg.display_mode());
    let mut pool = gathered(source.cards(PICKER), source.cards(APP));
    vec![studio(), opening(cfg, mode, &mut pool)]
}

pub(super) fn gathered(
    picker: Vec<(super::Card, Vec<Row>)>,
    mut app: Vec<(super::Card, Vec<Row>)>,
) -> Vec<Row> {
    let mut pool: Vec<Row> = picker.into_iter().flat_map(|(_, rows)| rows).collect();
    pool.extend(take_card(&mut app, text(GENERAL_CARD)));
    let mut pool = flattened(pool);
    pool.iter_mut().for_each(settled);
    pool
}

pub(super) fn premade() -> Row {
    let premades: Vec<(String, String)> = PREMADES
        .iter()
        .enumerate()
        .map(|(at, premade)| (at.to_string(), tr(premade.name).to_string()))
        .collect();
    Row::of(
        tr(PREMADE_HEAD).to_string(),
        String::new(),
        Control::Dropdown {
            path: PREMADE_KEY.to_string(),
            options: premades,
            current: String::new(),
            palettes: Vec::new(),
        },
    )
}

pub(super) fn asleep(sections: &[Section], source: &PlaceSource<'_>) -> Vec<Asleep> {
    let mut seen: HashSet<String> = sections
        .iter()
        .flat_map(Section::rows)
        .filter_map(|row| row.control.path().map(str::to_string))
        .collect();
    layout_asleep_rows(source.cfg)
        .into_iter()
        .filter(|row| row.control.path().is_some_and(known))
        .filter(|row| row.control.path().is_some_and(|path| seen.insert(path.to_string())))
        .map(|row| Asleep { row, wakes: sel::DISPLAY_MODE })
        .collect()
}

fn settled(row: &mut Row) {
    if let Control::Dropdown { options, current, .. } | Control::Chips { options, current, .. } =
        &mut row.control
        && current.is_empty()
        && !options.iter().any(|(value, _)| value.is_empty())
        && let Some((first, _)) = options.first()
    {
        current.clone_from(first);
    }
}

fn flattened(mut pool: Vec<Row>) -> Vec<Row> {
    while pool.iter().any(|row| matches!(row.control, Control::Details { .. })) {
        pool = unfold(pool, |_| true);
    }
    pool
}

fn known(path: &str) -> bool {
    layout_paths().any(|owned| owned == path)
}

fn id(key: &'static str) -> SectionId {
    SectionId::new(PICKER, key)
}

fn studio() -> Section {
    let section = Section {
        head: vec![pointed(sel::DISPLAY_MODE)],
        ..Section::new(id(STYLE), tr(STUDIO_TITLE), tr(STUDIO_DESC))
    };
    spoken(section, |_| {
        Some(super::Say { text: tr(STUDIO_SAY).to_string(), ..super::Say::default() })
    })
}

fn opening(cfg: &dyn SettingsSource, mode: Mode, pool: &mut Vec<Row>) -> Section {
    let fan = match mode {
        Mode::Lighthouse => Some(OPENING_FAN),
        Mode::Crescents => Some(OPENING_CRESCENTS),
        Mode::Bias => Some(OPENING_BIAS),
        _ => None,
    };
    let head = rows(pool, &[(sel::START_POSITION, None)]);
    let mut left =
        if fan.is_some() { rows(pool, &[(sel::OPEN_ON_CURRENT, None)]) } else { Vec::new() };
    left.extend(rows(
        pool,
        &[
            (general::CLOSE_ON_SELECTION, Some(AFTER_APPLYING)),
            (general::APPLY_ON_PICKER_MONITOR, Some(NOT_SAVED)),
        ],
    ));
    let mut groups = vec![column(Some(OPENING_GROUP), left)];
    if fan.is_none() {
        let right =
            rows(pool, &[(general::HOVER_SELECTS, Some(FOLLOWS)), (sel::LOOP_AROUND, Some(WRAPS))]);
        groups.push(column(Some(MOTION_GROUP), right));
    }
    let section =
        Section { head, groups, ..Section::new(id(OPENING), tr(OPENING), tr(OPENING_DESC)) };
    if let Some(said) = fan.filter(|_| cfg.flag(sel::OPEN_ON_CURRENT)) {
        return spoken(section, |section| bind(section, said, &[START_SLOT], &[]));
    }
    let closes = CLOSES.pick(fan.is_some() || cfg.flag(general::CLOSE_ON_SELECTION));
    spoken(section, |section| bind(section, OPENING_SAY, &[START_SLOT], &[closes]))
}
