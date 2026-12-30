use std::path::PathBuf;

use iced::Task;
use serde_json::json;

use crate::app::{App, Message};
use crate::contracts::settings::FolderKind;
use crate::domain::library::filter::Filters;
use crate::infrastructure::file_picker::{self, FilePicker};

const FOLDER_PICKER_ERROR_KEY: &str = "settings-paths-folder-picker-error";

fn folders(app: &App, kind: FolderKind) -> Vec<String> {
    match kind {
        FolderKind::Source => {
            crate::contracts::settings::SettingsSource::library_folders(&app.config)
        }
        FolderKind::Excluded => app
            .config
            .array_values(kind.key())
            .iter()
            .filter_map(|folder| folder.as_str().map(str::to_owned))
            .collect(),
    }
}

fn smb_folders(app: &App) -> Vec<String> {
    app.config
        .array_values(skwd_config::keys::library::SMB_FOLDERS)
        .into_iter()
        .filter_map(|folder| folder.as_str().map(str::to_owned))
        .collect()
}

fn has_smb_folder(app: &App, path: &str) -> bool {
    let Some(path) = normalized_folder(path) else { return false };
    smb_folders(app).iter().any(|folder| normalized_folder(folder).as_ref() == Some(&path))
}

fn stage_smb_removal(app: &mut App, path: &str) {
    let Some(path) = normalized_folder(path) else { return };
    let mut folders = smb_folders(app);
    let count = folders.len();
    folders.retain(|folder| normalized_folder(folder).as_ref() != Some(&path));
    if folders.len() != count {
        app.config.set_key(skwd_config::keys::library::SMB_FOLDERS, json!(folders));
    }
}

pub(super) fn stage_smb_toggle(app: &mut App, index: usize) {
    let Some(path) =
        folders(app, FolderKind::Source).get(index).and_then(|path| normalized_folder(path))
    else {
        return;
    };
    let mut smb = smb_folders(app);
    if smb.iter().any(|folder| normalized_folder(folder).as_ref() == Some(&path)) {
        smb.retain(|folder| normalized_folder(folder).as_ref() != Some(&path));
    } else {
        smb.push(path);
    }
    app.config.set_key(skwd_config::keys::library::SMB_FOLDERS, json!(smb));
}

pub(super) fn add_folder(app: &mut App, kind: FolderKind) -> Task<Message> {
    if app.panels.settings.file_picking {
        return Task::none();
    }
    let draft = app.panels.settings.folder_drafts.remove(kind.key()).unwrap_or_default();
    app.panels.settings.inputs.remove(&crate::frontend::settings::draft_key(kind));
    let path = draft.trim();
    if !path.is_empty() {
        append_folder(app, kind, path);
    }
    Task::none()
}

fn append_folder(app: &mut App, kind: FolderKind, path: &str) {
    let mut folders = folders(app, kind);
    if let Some(existing) = folders.iter().position(|folder| same_folder(kind, folder, path)) {
        flash(app, kind, existing);
        return;
    }
    folders.push(path.to_owned());
    app.panels.settings.folder_undo = None;
    save_folders(app, kind, &folders);
    flash(app, kind, folders.len() - 1);
    if kind == FolderKind::Source {
        reveal_source_folder(app, path);
    }
}

fn replace_folder(app: &mut App, kind: FolderKind, index: usize, path: &str) {
    let mut folders = folders(app, kind);
    let taken = folders
        .iter()
        .enumerate()
        .any(|(other, folder)| other != index && same_folder(kind, folder, path));
    let Some(folder) = folders.get_mut(index).filter(|folder| !same_folder(kind, folder, path))
    else {
        return;
    };
    if taken && kind == FolderKind::Source {
        return;
    }
    let previous = folder.clone();
    path.clone_into(folder);
    app.panels.settings.folder_undo = None;
    if kind == FolderKind::Source && normalized_folder(&previous) != normalized_folder(path) {
        stage_smb_removal(app, &previous);
    }
    save_folders(app, kind, &folders);
    if kind == FolderKind::Source {
        reveal_source_folder(app, path);
    }
}

fn same_folder(kind: FolderKind, folder: &str, other: &str) -> bool {
    match kind {
        FolderKind::Source => normalized_folder(folder) == normalized_folder(other),
        FolderKind::Excluded => folder == other,
    }
}

fn flash(app: &mut App, kind: FolderKind, index: usize) {
    let key = crate::frontend::settings::flash_key(&format!("{}.{index}", kind.key()));
    let motion = app.motion_profile();
    app.panels.settings.flash(key, motion);
    app.retick();
}

pub(super) fn restore_folder(app: &mut App) -> Task<Message> {
    let Some(undo) = app.panels.settings.folder_undo.take() else {
        return Task::none();
    };
    let mut folders = folders(app, undo.kind);
    if folders.iter().any(|folder| same_folder(undo.kind, folder, &undo.path)) {
        return Task::none();
    }
    let index = undo.index.min(folders.len());
    folders.insert(index, undo.path.clone());
    if undo.smb {
        let mut smb = smb_folders(app);
        smb.push(normalized_folder(&undo.path).unwrap_or(undo.path));
        app.config.set_key(skwd_config::keys::library::SMB_FOLDERS, json!(smb));
    }
    save_folders(app, undo.kind, &folders);
    flash(app, undo.kind, index);
    Task::none()
}

pub(super) fn choose_folder(
    app: &mut App,
    kind: FolderKind,
    index: Option<usize>,
) -> Task<Message> {
    let title = crate::i18n::tr("settings-paths-folder-choose-action");
    let start = index.and_then(|index| folders(app, kind).get(index).map(PathBuf::from));
    super::settings::pick_file(app, move || {
        let result = file_picker::choose(&FilePicker {
            title,
            directory: true,
            filters: &[],
            start: start.as_deref(),
        });
        Message::FolderChosen(kind, index, result)
    })
}

pub(super) fn folder_chosen(
    app: &mut App,
    kind: FolderKind,
    index: Option<usize>,
    result: Result<Option<PathBuf>, String>,
) -> Task<Message> {
    let library = super::settings::library_after_choice(&result);
    match result {
        Ok(Some(path)) => {
            let path = path.to_string_lossy().into_owned();
            match index {
                Some(index) => replace_folder(app, kind, index, &path),
                None => append_folder(app, kind, &path),
            }
        }
        Ok(None) => {}
        Err(error) => {
            app.show_toast(crate::i18n::tr_args!(FOLDER_PICKER_ERROR_KEY, error => error));
        }
    }
    super::settings::finish_file_pick(app, library)
}

pub(super) fn remove_folder(app: &mut App, kind: FolderKind, index: usize) -> Task<Message> {
    if app.panels.settings.file_picking {
        return Task::none();
    }
    let mut folders = folders(app, kind);
    if index < folders.len() {
        let removed = folders.remove(index);
        let smb = kind == FolderKind::Source && has_smb_folder(app, &removed);
        let selected = kind == FolderKind::Source
            && normalized_folder(&removed).as_deref()
                == Some(app.library_session.filters.folder.as_str());
        if selected {
            app.change_filters(|filters| filters.folder = Filters::default().folder);
        }
        if kind == FolderKind::Source {
            stage_smb_removal(app, &removed);
        }
        save_folders(app, kind, &folders);
        app.panels.settings.folder_undo =
            Some(crate::app::state::FolderUndo { kind, index, path: removed, smb });
    }
    Task::none()
}

pub(super) fn stage_committed_smb_folder(app: &mut App, key: &str, original: &str) {
    let Some(index) = source_index(key) else { return };
    let sources = folders(app, FolderKind::Source);
    let Some(path) = sources.get(index) else { return };
    if normalized_folder(path) != normalized_folder(original) {
        stage_smb_removal(app, original);
    }
}

pub(super) fn reveal_committed_folder(app: &mut App, key: &str, original: &str) {
    let Some(index) = source_index(key) else { return };
    let sources = folders(app, FolderKind::Source);
    let Some(path) = sources.get(index) else { return };
    if path.is_empty()
        || normalized_folder(path) == normalized_folder(original)
        || sources
            .iter()
            .filter(|folder| normalized_folder(folder) == normalized_folder(path))
            .count()
            != 1
    {
        return;
    }
    let path = path.clone();
    reveal_source_folder(app, &path);
}

fn source_index(key: &str) -> Option<usize> {
    key.strip_prefix(FolderKind::Source.key())
        .and_then(|suffix| suffix.strip_prefix('.'))
        .and_then(|index| index.parse::<usize>().ok())
}

fn reveal_source_folder(app: &mut App, path: &str) {
    let Some(folder) = normalized_folder(path) else { return };
    let sort = app.library_session.filters.sort.clone();
    app.library_session.set_playlist_filter(None);
    app.tags.tag_search.clear();
    app.tags.semantic.search.clear();
    app.clear_semantic_search();
    app.change_filters(|filters| *filters = Filters { folder, sort, ..Filters::default() });
    app.rebuild_folder_options();
    app.close_settings();
}

fn normalized_folder(path: &str) -> Option<String> {
    (!path.trim().is_empty()).then(|| crate::app::settings_source::resolved_folder(path))
}

pub(super) fn edit_folder(app: &mut App, key: &str, raw: &str) -> bool {
    if let Some(kind) = crate::frontend::settings::folder_draft(key) {
        app.panels.settings.folder_drafts.insert(kind.key(), raw.to_owned());
        return true;
    }
    if key == crate::frontend::settings::FILTER_KEY {
        raw.clone_into(&mut app.panels.settings.profile_filter);
        return true;
    }
    for kind in [FolderKind::Source, FolderKind::Excluded] {
        let Some(index) = key
            .strip_prefix(kind.key())
            .and_then(|suffix| suffix.strip_prefix('.'))
            .and_then(|index| index.parse::<usize>().ok())
        else {
            continue;
        };
        let mut folders = folders(app, kind);
        if let Some(folder) = folders.get_mut(index) {
            raw.clone_into(folder);
            app.config.set_key(kind.key(), json!(folders));
        }
        return true;
    }
    false
}

fn save_folders(app: &mut App, kind: FolderKind, folders: &[String]) {
    app.config.save_key(kind.key(), json!(folders));
    if kind == FolderKind::Source {
        app.rebuild_folder_options();
        app.refilter_from_start();
    }
    app.init_settings_inputs();
    app.retick();
}
