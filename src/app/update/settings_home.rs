use std::collections::HashSet;

use iced::Task;
use serde_json::json;
use skwd_config::keys;

use crate::app::{App, Message};
use crate::contracts::settings::{SettingChange, Undo};
use crate::frontend::settings::SettingsFocus;
use crate::infrastructure::config::WriteHold;

use super::settings::{
    clamp_keyboard_control, open_settings_search_result, set_settings_tab, settings_input,
    settings_pick, settings_place, settings_toggle, store_keybind,
};
use super::settings_layouts::put_back;

pub(super) fn open_place(
    app: &mut App,
    place: &'static str,
    setting: Option<&'static str>,
) -> Task<Message> {
    let ctx = app.page_ctx();
    let spots = |path: &str, row: &crate::frontend::settings::Row| {
        let own = row.control.path();
        own == Some(path)
            || own
                .and_then(crate::frontend::settings::folder_draft)
                .is_some_and(|kind| kind.key() == path)
    };
    let target = setting.and_then(|path| {
        settings_place(app, place).sections.iter().enumerate().find_map(|(section, candidate)| {
            let lines = crate::frontend::settings::page_rows(candidate.id, &ctx);
            let row = candidate.rows().chain(&lines).position(|row| spots(path, row))?;
            Some((section, row))
        })
    });
    let Some((section, row)) = target else {
        app.panels.settings.focus = SettingsFocus::Index;
        return set_settings_tab(app, place);
    };
    open_settings_search_result(app, place.to_string(), section, row)
}

fn undo(app: &mut App, change: &SettingChange) -> Task<Message> {
    let path = change.path.as_str();
    let task = if put_back(app, |write| write.key == path) {
        Task::none()
    } else {
        reverse(app, path, &change.undo)
    };
    put_back(app, |write| write.cause == path);
    task
}

fn reverse(app: &mut App, path: &str, undo: &Undo) -> Task<Message> {
    match undo {
        Undo::Toggle(value) => settings_toggle(app, path, *value),
        Undo::Pick(value) => settings_pick(app, path, value),
        Undo::Input { key, raw } => {
            let task = settings_input(app, key, raw);
            super::settings_policy::flush_staged(app);
            task
        }
        Undo::Binding => {
            app.panels.settings.keys_moved = None;
            app.panels.settings.keys_same = None;
            store_keybind(app, path, "");
            Task::none()
        }
        Undo::Forget => {
            app.config.remove_key(path);
            app.config.persist();
            app.apply_layout();
            app.init_settings_inputs();
            Task::none()
        }
        Undo::Clear => {
            app.config.save_key(path, json!([]));
            if path == keys::library::PROFILES {
                app.reload_library_profile();
            }
            app.rebuild_folder_options();
            app.refilter_from_start();
            Task::none()
        }
    }
}

fn settle(app: &mut App) {
    app.init_settings_inputs();
    let place = settings_place(app, &app.panels.settings.tab);
    let open = app.panels.settings.open_section;
    if place.sections.iter().any(|section| Some(section.id) == open && !section.has_body()) {
        app.panels.settings.close_sections();
    }
    clamp_keyboard_control(app);
    app.retick();
}

pub(super) fn reset(app: &mut App, change: &SettingChange) -> Task<Message> {
    let task = undo(app, change);
    settle(app);
    task
}

pub(super) fn undo_last(app: &mut App) -> Task<Message> {
    let Some(path) = app.panels.settings.last_change.take() else {
        return Task::none();
    };
    let changes = crate::frontend::settings::fresh_changes(&app.place_source());
    let Some(change) = changes.into_iter().find(|change| change.path == path) else {
        return Task::none();
    };
    reset(app, &change)
}

struct Held<'a> {
    app: &'a mut App,
    hold: Option<WriteHold>,
}

impl<'a> Held<'a> {
    fn new(app: &'a mut App) -> Self {
        let hold = Some(app.config.hold_writes());
        Self { app, hold }
    }
}

impl std::ops::Deref for Held<'_> {
    type Target = App;

    fn deref(&self) -> &App {
        self.app
    }
}

impl std::ops::DerefMut for Held<'_> {
    fn deref_mut(&mut self) -> &mut App {
        self.app
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.hold.take();
        self.app.config.flush_writes();
    }
}

pub(super) fn reset_everything(app: &mut App) -> Task<Message> {
    let mut paths = HashSet::new();
    let mut held = Held::new(app);
    let mut tasks = Vec::new();
    while let Some(change) = crate::frontend::settings::fresh_changes(&held.place_source())
        .into_iter()
        .find(|change| !change.spared && paths.insert(change.path.clone()))
    {
        tasks.push(undo(&mut held, &change));
    }
    drop(held);
    settle(app);
    Task::batch(tasks)
}

#[cfg(test)]
#[path = "settings_home_tests.rs"]
mod tests;
