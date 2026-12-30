use crate::contracts::settings::{FolderKind, keys};
use crate::i18n::{tr, tr_args};

use super::pages::shown_row;
use super::places::PlaceSource;
use super::tables::WEATHER_CONDITIONS;
use super::tabs::folder_ledger;
use super::{ActionId, Control, Row, profiles_page};

const NONE: &str = "settings-control-none";
const ADD: &str = "settings-fold-add";
const EDIT: &str = "settings-fold-edit";
const REVIEW: &str = "settings-fold-review";
const FIXED: &str = "settings-row-keybinds-fixed-value";
const CONFLICTS: &str = "settings-row-keybinds-conflicts-value";
const APPS: &str = "settings-fold-apps";
const OUTPUTS: &str = "settings-fold-outputs";
const PLAYLISTS: &str = "settings-fold-playlists";
const COMMANDS: &str = "settings-fold-commands";
const SCANNED: &str = "settings-row-folders-scanned";
const SCANNED_SMB: &str = "settings-row-folders-scanned-smb";
const REMOVE: &str = "settings-fold-remove";
const FOLDER_BLANK: &str = "settings-paths-empty-path";
const NAME_LEAF: &str = "name";
const NAV_CUSTOM: &str = "settings-keybinds-second-keys-custom";
const ACTIVE_PROFILE: &str = "settings-row-folders-profile-desc";
const COPY: &str = "settings-profiles-copy-action";
pub(super) const PLAYLIST_KEYS: &str = "weather.playlists.";

pub(super) fn add(_: &PlaceSource<'_>) -> String {
    tr(ADD).to_string()
}

pub(super) fn edit(_: &PlaceSource<'_>) -> String {
    tr(EDIT).to_string()
}

pub(super) fn review(_: &PlaceSource<'_>) -> String {
    tr(REVIEW).to_string()
}

pub(super) fn second_nav(source: &PlaceSource<'_>) -> String {
    let current = super::keybinds::second_keys(&source.cfg.bindings());
    tr(current.map_or(NAV_CUSTOM, |keys| keys.label_key())).to_string()
}

pub(super) fn fixed(_: &PlaceSource<'_>) -> Vec<Row> {
    vec![shown_row(tr(FIXED))]
}

pub(super) fn conflicts(source: &PlaceSource<'_>) -> Vec<Row> {
    let count = source.cfg.bindings().conflicts().len();
    if count == 0 {
        return vec![shown_row(tr(NONE))];
    }
    vec![shown_row(&tr_args!(CONFLICTS, count => count))]
}

pub(super) fn apps(source: &PlaceSource<'_>) -> String {
    let apps = source.runtime.app_themes.map_or(&[][..], |result| result.apps.as_slice());
    let on = apps.iter().filter(|app| app.enabled).count();
    if on == 0 {
        return tr(NONE).to_string();
    }
    tr_args!(APPS, count => on)
}

pub(super) fn outputs(source: &PlaceSource<'_>) -> String {
    let list = keys::integrations::LIST;
    let count = source.cfg.array_len(list);
    let first = source.cfg.text(&format!("{list}.0.{NAME_LEAF}"));
    if count == 0 || first.is_empty() {
        return tr(NONE).to_string();
    }
    if count == 1 {
        return first;
    }
    tr_args!(OUTPUTS, name => first, more => count - 1)
}

pub(super) fn playlists(source: &PlaceSource<'_>) -> String {
    let set = WEATHER_CONDITIONS
        .iter()
        .filter(|(condition, _)| {
            !source.cfg.text(&format!("{PLAYLIST_KEYS}{condition}")).is_empty()
        })
        .count();
    if set == 0 {
        return tr(NONE).to_string();
    }
    tr_args!(PLAYLISTS, count => set, all => WEATHER_CONDITIONS.len())
}

pub(super) fn commands(source: &PlaceSource<'_>) -> String {
    let count = source.cfg.array_len(keys::post_processing::LIST);
    if count == 0 {
        return tr(NONE).to_string();
    }
    tr_args!(COMMANDS, count => count)
}

pub(super) fn tuning(source: &PlaceSource<'_>) -> String {
    crate::contracts::picker::format_config_number(
        source.cfg.number(keys::weather::SEMANTIC_MAX_RESULTS),
    )
}

pub(super) fn folders(source: &PlaceSource<'_>) -> Vec<Row> {
    let ledger = folder_ledger(source.cfg, FolderKind::Source, source.runtime.library_watch);
    ledger
        .rows
        .into_iter()
        .map(|folder| {
            let desc = tr(if folder.smb { SCANNED_SMB } else { SCANNED }).to_string();
            let label = tr(REMOVE).to_string();
            let id = ActionId::RemoveFolder(FolderKind::Source, folder.index);
            let path =
                if folder.path.is_empty() { tr(FOLDER_BLANK).to_string() } else { folder.path };
            Row::of(path, desc, Control::ActionBtn { id, label })
        })
        .collect()
}

pub(super) fn profile(source: &PlaceSource<'_>) -> Vec<Row> {
    let listed = profiles_page(source.cfg, source.folders, 0, "");
    let at = listed.profiles.iter().position(|entry| entry.active).unwrap_or(0);
    let page = profiles_page(source.cfg, source.folders, at, "");
    let entry = page.current();
    let name = if entry.name.is_empty() { entry.id.clone() } else { entry.name.clone() };
    let desc = tr_args!(ACTIVE_PROFILE, summary => page.summary.as_str());
    let control = Control::ActionBtn { id: ActionId::CopyProfile, label: tr(COPY).to_string() };
    vec![Row::of(name, desc, control)]
}

pub(super) fn new_profile(_: &PlaceSource<'_>) -> Vec<Row> {
    let control = Control::ActionBtn { id: ActionId::NewProfile, label: tr(ADD).to_string() };
    vec![Row::of(String::new(), String::new(), control)]
}
