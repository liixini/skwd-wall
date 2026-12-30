use iced::Task;
use serde_json::json;

use crate::app::{App, Message};
use skwd_config::corners::{self, CornerStyle, Corners, TOP_LEFT};

use crate::app::helpers::modal::{Answer, Ask};
use crate::app::state::SideWrite;
use crate::contracts::settings::{DEFAULT_CORNER, PREMADES, keys};
use crate::frontend::settings::{
    ActionId, LAYOUT_NAME_KEY, LayoutPending, PREMADE_KEY, SAVED_KEY, SettingsMsg,
};
use crate::infrastructure::config::FailedLayout;

const FIRST_NAME: &str = "settings-layout-first";
const NEXT_NAME: &str = "settings-layout-next";
const REJECTED: &str = "settings-layout-rejected";
const TOPIC: &str = "settings-layout-saved";
const KEEP: &str = "settings-layout-keep";
const KEEP_TEXT: &str = "settings-layout-keep-text";
const SAVE_FIRST: &str = "settings-layout-save-first";
const DISCARD: &str = "settings-layout-discard";
const CANCEL: &str = "settings-layout-cancel";

pub(super) fn seed(app: &mut App) {
    app.config.seed_saved_layouts(crate::i18n::tr(FIRST_NAME));
}

fn refresh(app: &mut App) -> Task<Message> {
    app.apply_layout();
    app.apply_motion_speeds();
    app.scene.set_preview_config(
        app.config.video_preview_enabled(),
        app.config.video_preview_delay_ms(),
        app.config.video_preview_fps(),
    );
    let effect = app.config.str_path(keys::selector::FLIP_EFFECT);
    super::settings::settings_pick_side_effects(app, keys::selector::FLIP_EFFECT, &effect);
    app.init_settings_inputs();
    close_vanished_section(app);
    app.retick();
    Task::none()
}

pub(super) fn close_vanished_section(app: &mut App) {
    let place = super::settings::settings_place(app, &app.panels.settings.tab);
    let open = app.panels.settings.open_section;
    if open.is_some_and(|id| !place.sections.iter().any(|section| section.id == id)) {
        app.panels.settings.close_sections();
    }
    app.panels.settings.section =
        app.panels.settings.section.min(place.sections.len().saturating_sub(1));
}

fn run_pending(app: &mut App, pending: LayoutPending) -> Task<Message> {
    app.panels.settings.pop = None;
    let outcome = match pending {
        LayoutPending::Switch(at) => app.config.switch_layout(at),
        LayoutPending::Delete => app.config.delete_layout(),
        LayoutPending::Premade(at) => PREMADES.get(at).map_or(Ok(()), |premade| {
            app.config.apply_premade(premade)?;
            app.panels.settings.premade = Some(at);
            Ok(())
        }),
    };
    if outcome.is_err() {
        app.show_toast(crate::i18n::tr(REJECTED));
    }
    refresh(app)
}

pub(in crate::app) fn saved(app: &mut App) {
    match app.config.failed_layout() {
        Some(FailedLayout::Rejected) => {
            app.panels.settings.premade = None;
            let _ = refresh(app);
            app.show_toast(crate::i18n::tr(REJECTED));
        }
        Some(FailedLayout::Unsaved(error)) => {
            app.show_toast(crate::i18n::tr_args!(super::arrange::SAVE_ERROR, error => error));
        }
        None => {}
    }
}

fn guard(app: &mut App, pending: LayoutPending) -> Task<Message> {
    let view = app.config.saved_layouts_view();
    if !view.dirty() {
        return run_pending(app, pending);
    }
    let name = current_name(app);
    let answer = |key, id| Answer::of(key, Some(Message::Settings(SettingsMsg::Run(id))));
    crate::app::helpers::modal::ask(
        app,
        Ask {
            topic: crate::i18n::tr(TOPIC).to_owned(),
            title: crate::i18n::tr_args!(KEEP, count => view.changes),
            text: vec![crate::i18n::tr_args!(KEEP_TEXT, name => name.as_str()).into()],
            dismiss: Some(Answer::of(CANCEL, None)),
            alternative: Some(answer(DISCARD, ActionId::DropThenLayout(pending))),
            confirm: answer(SAVE_FIRST, ActionId::SaveThenLayout(pending)),
        },
    );
    Task::none()
}

fn current_name(app: &App) -> String {
    let view = app.config.saved_layouts_view();
    view.current().unwrap_or_else(|| crate::i18n::tr(FIRST_NAME)).to_string()
}

fn has_current(app: &App) -> bool {
    app.config.saved_layouts_view().current().is_some()
}

fn settle(app: &mut App) -> Task<Message> {
    app.retick();
    Task::none()
}

fn save_new(app: &mut App) -> Task<Message> {
    let premade = app.panels.settings.premade.and_then(|at| PREMADES.get(at));
    let current = current_name(app);
    let name = premade.map_or_else(
        || crate::i18n::tr_args!(NEXT_NAME, name => current.as_str()),
        |premade| crate::i18n::tr(premade.name).to_string(),
    );
    let unique = app.config.unique_layout(&name);
    app.config.add_layout(&unique);
    app.panels.settings.premade = None;
    app.init_settings_inputs();
    settle(app)
}

pub(super) fn run(app: &mut App, id: &ActionId) -> Option<Task<Message>> {
    let task = match id {
        ActionId::SaveLayout if has_current(app) => {
            app.config.save_layout();
            app.panels.settings.premade = None;
            settle(app)
        }
        ActionId::SaveLayout | ActionId::SaveLayoutAs => save_new(app),
        ActionId::RevertLayout if has_current(app) => {
            if app.config.revert_layout().is_err() {
                app.show_toast(crate::i18n::tr(REJECTED));
            }
            app.panels.settings.premade = None;
            refresh(app)
        }
        ActionId::DeleteLayout
            if has_current(app) && app.config.saved_layouts_view().names.len() > 1 =>
        {
            guard(app, LayoutPending::Delete)
        }
        ActionId::SaveThenLayout(pending) => {
            app.config.save_layout();
            run_pending(app, *pending)
        }
        ActionId::DropThenLayout(pending) => run_pending(app, *pending),
        ActionId::RevertLayout | ActionId::DeleteLayout => Task::none(),
        _ => return None,
    };
    Some(task)
}

pub(super) fn rename(app: &mut App) {
    let Some(draft) = app.panels.settings.inputs.get(LAYOUT_NAME_KEY).cloned() else {
        return;
    };
    if has_current(app) && !draft.trim().is_empty() {
        app.config.rename_layout(&draft);
    }
    let name = current_name(app);
    app.panels.settings.inputs.insert(LAYOUT_NAME_KEY.to_string(), name);
}

pub(super) fn pick(app: &mut App, path: &str, value: &str) -> Option<Task<Message>> {
    let at = value.parse().ok();
    match path {
        PREMADE_KEY => {
            Some(at.map_or_else(Task::none, |at| guard(app, LayoutPending::Premade(at))))
        }
        SAVED_KEY => Some(match at {
            Some(at) if Some(at) != app.config.saved_layouts_view().active => {
                guard(app, LayoutPending::Switch(at))
            }
            _ => settle(app),
        }),
        _ => None,
    }
}

pub(super) fn sync_corners(app: &mut App, path: &str, value: &serde_json::Value) {
    let Some(keys) = corners::owner(path) else { return };
    let current = app.config.corners(keys);
    if path == keys.same {
        match value.as_bool() {
            Some(true) if !app.config.corners_all_stored(keys) => {
                side_write(app, keys.same, keys.all, json!(current.values[TOP_LEFT]));
            }
            Some(false) => {
                if current.style != CornerStyle::Straight && !app.config.corners_all_stored(keys) {
                    side_write(app, keys.same, keys.all, json!(current.all));
                }
                if keys.values.iter().all(|key| app.config.stored(key).is_none()) {
                    for key in keys.values {
                        side_write(app, keys.same, key, json!(current.all));
                    }
                }
            }
            _ => {}
        }
    } else if path == keys.style
        && current.style == CornerStyle::Straight
        && value.as_str() != Some(corners::STRAIGHT)
    {
        let shown = Corners { style: CornerStyle::Round, ..current }.sizes();
        if shown.iter().all(|size| *size == 0.0) {
            side_write(app, keys.style, keys.all, json!(DEFAULT_CORNER));
            side_write(app, keys.style, keys.same, json!(true));
        }
    }
}

fn side_write(app: &mut App, cause: &'static str, key: &'static str, value: serde_json::Value) {
    let stored = app.config.stored(key);
    let writes = &mut app.panels.settings.side_writes;
    let prior = match writes.iter().position(|write| write.key == key) {
        Some(at) => {
            let earlier = writes.remove(at);
            if earlier.wrote == stored { earlier.prior } else { stored }
        }
        None => stored,
    };
    app.config.set_key(key, value);
    let wrote = app.config.stored(key);
    app.panels.settings.side_writes.push(SideWrite { cause, key, prior, wrote });
}

pub(super) fn put_back(app: &mut App, owned: impl Fn(&SideWrite) -> bool) -> bool {
    let writes = std::mem::take(&mut app.panels.settings.side_writes);
    let (back, kept): (Vec<_>, Vec<_>) = writes.into_iter().partition(|write| owned(write));
    app.panels.settings.side_writes = kept;
    let mut restored = false;
    for write in back.into_iter().rev() {
        if app.config.stored(write.key) != write.wrote {
            continue;
        }
        match write.prior {
            Some(value) => app.config.set_key(write.key, value),
            None => app.config.remove_key(write.key),
        }
        restored = true;
    }
    if restored {
        app.config.persist();
        app.apply_layout();
    }
    restored
}
