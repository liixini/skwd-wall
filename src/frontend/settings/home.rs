#[cfg(test)]
#[path = "home_tests.rs"]
mod tests;

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::contracts::picker::{KEY_BINDINGS, format_config_number};
use crate::contracts::settings::schema::{self, DefaultValue, ValueKind};
use crate::contracts::settings::{ModelTask, Overview, SettingChange, SettingsSource, Undo, keys};
use crate::domain::input::{InputMap, Trigger, parse_binding};
use crate::i18n::{self, tr, tr_args};

use super::folio::default_text;
use super::folio::number_editor::duration_caption;
use super::number_caption;
use super::page_key as key;
use super::places::{PlaceSource, SUMMARY_JOINER};
use super::{
    ActionId, Control, Group, GroupKind, Note, Place, Row, RuntimeStatus, Say, Section, SectionId,
    library, masked, place, place_crumb,
};

pub const LEAD: SectionId = SectionId::new(place::HOME, "settings-place-home");
pub(super) const SHORTCUTS: &str = "settings-overview-shortcuts";
const CHANGED_ITEM: &str = "settings-overview-changed-item";
const CHANGED_MORE: &str = "settings-overview-changed-more";
const CHANGED_LIST: &str = "settings-overview-changed-list";
const CHANGED_JOINER: &str = ", ";
const LISTED: usize = 3;

enum Task {
    Page(&'static str, Option<&'static str>),
    Studio(&'static str),
}

const TASKS: [(&str, Task); 8] = [
    (
        "settings-overview-task-sound",
        Task::Page(key::WALLPAPERS_SOUND, Some(keys::wallpaper::MUTE)),
    ),
    (
        "settings-overview-task-battery",
        Task::Page(key::SYSTEM_BATTERY, Some(keys::performance::BATTERY_SAVER)),
    ),
    ("settings-overview-task-apps", Task::Page(key::COLOURS_APP_THEMES, None)),
    (
        "settings-overview-task-rotation",
        Task::Page(key::AUTOMATION_ROTATION_AND_SCHEDULE, Some(keys::general::RANDOM_ROTATE)),
    ),
    (
        "settings-overview-task-folder",
        Task::Page(key::LIBRARY_FOLDERS_AND_PROFILES, Some(keys::library::FOLDERS)),
    ),
    (
        "settings-overview-task-lock",
        Task::Page(key::DESKTOP_LOCK_SCREENS, Some(keys::plasma::LOCK_SCREEN_MODE)),
    ),
    ("settings-overview-task-size", Task::Studio(keys::general::UI_SCALE)),
    (
        "settings-overview-task-language",
        Task::Page(key::SYSTEM_GENERAL, Some(keys::general::LANGUAGE)),
    ),
];

pub(super) const CHANGED: &str = "settings-home-changed";

const STUDIO: &str = "arrange-title";
const CHANGED_SAY: &str = "settings-home-changed-say";
const CHANGED_NONE: &str = "settings-home-changed-none";
const REVIEW: &str = "settings-home-review";
const RESET: &str = "settings-home-reset";
const RESET_ALL: &str = "settings-home-reset-all";
const RESET_SCOPE: &str = "settings-home-reset-scope";
const ITEMS: &str = "settings-home-items";
const AUTOMATIC: &str = "settings-home-automatic";
const NO_VALUE: &str = "settings-control-none";
const TOGGLE_OFF: &str = "settings-toggle-off";
const TOGGLE_ON: &str = "settings-toggle-on";

const SECONDS: &str = "s";
const SAME_NUMBER: f64 = 1e-9;
pub(super) const PATHS_PREFIX: &str = "paths.";
const STAMP_FLAGS: usize = 3;

const PERSONAL: [&str; 11] = [
    keys::general::LOCALE,
    keys::schedule::LATITUDE,
    keys::schedule::LONGITUDE,
    keys::steam::USERNAME,
    keys::wallhaven::USERNAME,
    keys::steam::API_KEY,
    keys::wallhaven::API_KEY,
    keys::sources::PEXELS_API_KEY,
    keys::sources::UNSPLASH_ACCESS_KEY,
    keys::library::FOLDERS,
    keys::library::EXCLUDED_FOLDERS,
];
const HIDDEN: [&str; 2] = [keys::steam::USERNAME, keys::wallhaven::USERNAME];
const LISTS: [(&str, &str); 3] = [
    (library::FOLDERS, keys::library::FOLDERS),
    (library::EXCLUDED, keys::library::EXCLUDED_FOLDERS),
    (library::PROFILES, keys::library::PROFILES),
];

fn stamp(source: &PlaceSource<'_>) -> u64 {
    let cfg = source.cfg;
    let flags: [bool; STAMP_FLAGS] =
        [cfg.default_semantic_model_available(), cfg.is_niri(), cfg.on_battery_power()];
    let mut hasher = DefaultHasher::new();
    (i18n::active_tag(), source.themes, source.folders, source.backends, flags).hash(&mut hasher);
    hasher.finish()
}

pub(super) fn overview(source: &PlaceSource<'_>) -> Arc<Overview> {
    source.cfg.overview(stamp(source), &|| scan(source))
}

#[cfg(test)]
pub fn setting_changes(source: &PlaceSource<'_>) -> Vec<SettingChange> {
    overview(source).changes.clone()
}

pub fn fresh_changes(source: &PlaceSource<'_>) -> Vec<SettingChange> {
    scan(source).changes
}

pub(super) fn compose(source: &PlaceSource<'_>) -> Vec<Section> {
    vec![changed(&overview(source)), shortcuts()]
}

fn shortcuts() -> Section {
    let head = TASKS
        .iter()
        .map(|(title, target)| {
            let (id, crumb) = match target {
                Task::Page(page, setting) => {
                    (ActionId::OpenPlace { place: page, setting: *setting }, place_crumb(page))
                }
                Task::Studio(path) => {
                    (ActionId::OpenStudio((*path).to_string()), tr(STUDIO).to_string())
                }
            };
            let label = tr(title).to_string();
            Row::of(label.clone(), crumb, Control::ActionBtn { id, label })
        })
        .collect();
    Section { head, ..Section::new(SectionId::new(place::HOME, SHORTCUTS), tr(SHORTCUTS), "") }
}

fn worded(change: &SettingChange) -> String {
    tr_args!(CHANGED_ITEM, title => change.title.as_str(), now => change.now.as_str(), was => change.was.as_str())
}

fn listing(overview: &Overview) -> String {
    let count = overview.changes.len();
    if count == 0 {
        return tr(CHANGED_NONE).to_string();
    }
    let mut items: Vec<String> = overview.changes.iter().take(LISTED).map(worded).collect();
    if count > LISTED {
        items.push(tr_args!(CHANGED_MORE, count => count - LISTED));
    }
    tr_args!(CHANGED_LIST, items => items.join(CHANGED_JOINER))
}

fn changed(overview: &Overview) -> Section {
    let count = overview.changes.len();
    let text = if count == 0 {
        tr(CHANGED_NONE).to_string()
    } else {
        tr_args!(CHANGED_SAY, count => count)
    };
    let mut groups = Vec::new();
    if count > 0 {
        let rows = overview.changes.iter().map(reset_row).collect();
        let label = tr(RESET_ALL).to_string();
        let all = Row::of(
            label.clone(),
            tr(RESET_SCOPE).to_string(),
            Control::ActionBtn { id: ActionId::ResetEverything, label },
        );
        groups.push(Group::new(GroupKind::Spread, None, rows));
        groups.push(Group::new(GroupKind::Foot, None, vec![all]));
    }
    Section {
        say: Say { text, ..Say::default() },
        groups,
        opens: Some(tr(REVIEW)),
        undivided: true,
        min_columns: 2,
        ..Section::new(SectionId::new(place::HOME, CHANGED), tr(CHANGED), &listing(overview))
    }
}

fn reset_row(change: &SettingChange) -> Row {
    let control = Control::ActionBtn {
        id: ActionId::ResetSetting(Box::new(change.clone())),
        label: tr(RESET).to_string(),
    };
    let mut row = Row::of(change.title.clone(), String::new(), control);
    row.look.note = Note::Own(change.spot.clone());
    row
}

fn scan(source: &PlaceSource<'_>) -> Overview {
    let source =
        PlaceSource { model_task: &ModelTask::Idle, runtime: RuntimeStatus::default(), ..*source };
    let cfg = source.cfg;
    let map = cfg.bindings();
    let mut changes = Vec::new();
    let mut seen = HashSet::new();
    for shown in source.places() {
        let sleepers = source.asleep(shown.key, &shown.sections);
        let sections = shown.sections.iter();
        let awake =
            sections.flat_map(|section| section.rows().map(|row| (row, section.title.as_str())));
        let woken =
            sleepers.iter().map(|asleep| (&asleep.row, spot_of(&shown.sections, asleep.wakes)));
        for (row, section) in awake.chain(woken) {
            for row in leaves(row) {
                let Some(path) = row.control.path().filter(|path| seen.insert(path.to_string()))
                else {
                    continue;
                };
                changes.extend(change(row, &map, cfg).map(|found| SettingChange {
                    place: shown.key,
                    spot: spot_label(&place_crumb(shown.key), section),
                    title: if row.title.is_empty() { section } else { &row.title }.to_string(),
                    path: path.to_string(),
                    was: found.was,
                    now: found.now,
                    undo: found.undo,
                    spared: spared(row, path),
                }));
            }
        }
        changes.extend(lists(&shown, cfg));
    }
    let studio = tr(STUDIO);
    for row in super::studio::moved_rows(&source) {
        let Some(path) = row.control.path().filter(|path| seen.insert(path.to_string())) else {
            continue;
        };
        changes.extend(change(&row, &map, cfg).map(|found| SettingChange {
            place: place::LAYOUT,
            spot: studio.to_string(),
            title: row.title.clone(),
            path: path.to_string(),
            was: found.was,
            now: found.now,
            undo: found.undo,
            spared: spared(&row, path),
        }));
    }
    Overview { changes }
}

fn lists(shown: &Place, cfg: &dyn SettingsSource) -> Vec<SettingChange> {
    let owner = shown.key == key::LIBRARY_FOLDERS_AND_PROFILES;
    let found = LISTS.iter().filter(|_| owner).filter_map(|(section, path)| {
        let count = cfg.array_len(path);
        let title = &shown.sections.iter().find(|candidate| candidate.id.key == *section)?.title;
        (count > 0).then(|| SettingChange {
            place: shown.key,
            spot: place_crumb(shown.key),
            title: title.clone(),
            path: (*path).to_string(),
            was: tr(NO_VALUE).to_string(),
            now: tr_args!(ITEMS, count => count),
            undo: Undo::Clear,
            spared: true,
        })
    });
    found.collect()
}

fn spared(row: &Row, path: &str) -> bool {
    matches!(row.control, Control::TextField { .. })
        || PERSONAL.contains(&path)
        || LISTS.iter().any(|(_, list)| *list == path)
        || path.starts_with(PATHS_PREFIX)
}

fn spot_of<'s>(sections: &'s [Section], wakes: &str) -> &'s str {
    let found =
        sections.iter().find(|section| section.rows().any(|row| row.control.path() == Some(wakes)));
    found.map_or("", |section| section.title.as_str())
}

fn spot_label(place: &str, section: &str) -> String {
    if section.is_empty() {
        return place.to_string();
    }
    format!("{place}{SUMMARY_JOINER}{section}")
}

fn leaves(row: &Row) -> Vec<&Row> {
    match &row.control {
        Control::Details { rows, .. } | Control::StackBar { rows, .. } => {
            rows.iter().flat_map(leaves).collect()
        }
        _ => vec![row],
    }
}

struct Found {
    was: String,
    now: String,
    undo: Undo,
}

fn same_colour(stored: &str, default: &str) -> bool {
    match (super::colour::normalized(stored), super::colour::normalized(default)) {
        (Some(left), Some(right)) => left == right,
        _ => stored == default,
    }
}

fn change(row: &Row, map: &InputMap, cfg: &dyn SettingsSource) -> Option<Found> {
    if let Control::KeyBinding { path, default, .. } = &row.control {
        return binding(path, default, map);
    }
    let path = row.control.path()?;
    let now = shown_value(row, cfg);
    let now = if HIDDEN.contains(&path) { masked(&now) } else { now };
    if let Some(default) = super::tabs::catalogue_default(path) {
        let stored = cfg.text(path);
        return (!stored.is_empty() && !same_colour(&stored, &default)).then(|| Found {
            was: text_word(row, &default),
            now,
            undo: Undo::Forget,
        });
    }
    match default_of(path)? {
        DefaultValue::Boolean(default) => (cfg.flag(path) != default).then(|| Found {
            was: toggle_word(default),
            now,
            undo: Undo::Toggle(default),
        }),
        DefaultValue::Number(default) => differs(cfg.number(path), &[default]).then(|| Found {
            was: number_word(row, default),
            now,
            undo: number_undo(row, default),
        }),
        DefaultValue::ResponsiveNumber { regular, compact } => {
            differs(cfg.number(path), &[regular, compact]).then(|| Found {
                was: number_word(row, regular),
                now,
                undo: Undo::Forget,
            })
        }
        DefaultValue::Text(default) => (cfg.text(path) != default).then(|| Found {
            was: text_word(row, default),
            now,
            undo: text_undo(row, default),
        }),
        DefaultValue::EmptyArray => None,
    }
}

fn default_of(path: &str) -> Option<DefaultValue> {
    if let Some(spec) = schema::find(path) {
        return Some(spec.default);
    }
    if let Some(on) = schema::boolean_default(path) {
        return Some(DefaultValue::Boolean(on));
    }
    if let Some(text) = schema::text_default(path) {
        return Some(DefaultValue::Text(text));
    }
    (schema::value_kind(path) == Some(ValueKind::Text)).then_some(DefaultValue::Text(""))
}

fn differs(value: f64, defaults: &[f64]) -> bool {
    defaults.iter().all(|default| (value - default).abs() > SAME_NUMBER)
}

fn binding(path: &str, default: &str, map: &InputMap) -> Option<Found> {
    let action = KEY_BINDINGS.into_iter().find(|entry| entry.path == path)?.action;
    let defaults = parse_binding(default).unwrap_or_default();
    let triggers: &[Trigger] = map.triggers(action);
    (triggers != defaults.as_slice()).then(|| Found {
        was: default_text(&defaults),
        now: default_text(triggers),
        undo: Undo::Binding,
    })
}

fn toggle_word(on: bool) -> String {
    tr(if on { TOGGLE_ON } else { TOGGLE_OFF }).to_string()
}

fn number_word(row: &Row, value: f64) -> String {
    let raw = format_config_number(value);
    if let Control::Number { key, unit, .. } = &row.control {
        return caption(key, &raw, unit);
    }
    text_word(row, &raw)
}

fn caption(key: &str, raw: &str, unit: &str) -> String {
    let timed = (unit == SECONDS).then(|| duration_caption(raw)).flatten();
    timed.unwrap_or_else(|| number_caption(key, raw, unit))
}

fn text_word(row: &Row, value: &str) -> String {
    let listed = match &row.control {
        Control::Dropdown { options, .. } | Control::Chips { options, .. } => {
            options.iter().find(|(key, _)| key == value).map(|(_, label)| label.clone())
        }
        _ => None,
    };
    let menu = matches!(row.control, Control::Dropdown { .. } | Control::Chips { .. });
    let word = listed.unwrap_or_else(|| value.to_string());
    if word.is_empty() && menu {
        return tr(AUTOMATIC).to_string();
    }
    if word.is_empty() { blank_word(row) } else { word }
}

fn blank_word(row: &Row) -> String {
    let placeholder = match &row.control {
        Control::TextField { placeholder, .. } => *placeholder,
        _ => "",
    };
    row.look
        .blank
        .clone()
        .filter(|blank| !blank.is_empty())
        .or_else(|| (!placeholder.is_empty()).then(|| placeholder.to_string()))
        .unwrap_or_else(|| tr(NO_VALUE).to_string())
}

fn shown_value(row: &Row, cfg: &dyn SettingsSource) -> String {
    let text = match &row.control {
        Control::Toggle { value, .. } => toggle_word(*value),
        Control::Number { key, path, unit } => {
            caption(key, &format_config_number(cfg.number(path)), unit)
        }
        control => super::search::control_value(control, cfg),
    };
    if text.is_empty() { blank_word(row) } else { text }
}

fn number_undo(row: &Row, default: f64) -> Undo {
    let raw = format_config_number(default);
    match &row.control {
        Control::Number { key, .. } => Undo::Input { key: key.clone(), raw },
        _ => Undo::Pick(raw),
    }
}

fn text_undo(row: &Row, default: &str) -> Undo {
    match &row.control {
        Control::TextField { key, .. } | Control::Resolution { key, .. } => {
            Undo::Input { key: key.clone(), raw: default.to_string() }
        }
        _ => Undo::Pick(default.to_string()),
    }
}
