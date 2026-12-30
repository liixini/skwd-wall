use iced::Task;
use serde_json::json;
use skwd_config::keys::{filter_bar, selector, transition};

use super::{CSV_SEPARATOR, STEP_RESET, STEP_STYLE, changed, effects, placement, sync};
use crate::app::{App, Message};
use crate::frontend::arrange::{ArrangeMsg, Effect, Object, PERCENT, StudioMsg, Target};
use crate::frontend::settings::{self, SHADER_FAMILY_KEY, SettingsMsg};
use crate::frontend::ui::edit_id;

struct Fitted {
    path: &'static str,
    target: Target,
    axis: usize,
    share: bool,
}

const fn fitted(path: &'static str, target: Target, axis: usize, share: bool) -> Fitted {
    Fitted { path, target, axis, share }
}

const FITTED: [Fitted; 8] = [
    fitted(filter_bar::OFFSET_X, Target::Bar, 0, false),
    fitted(filter_bar::OFFSET_Y, Target::Bar, 1, false),
    fitted(filter_bar::POSITION_X, Target::Bar, 0, true),
    fitted(filter_bar::POSITION_Y, Target::Bar, 1, true),
    fitted(selector::TAG_CLOUD_OFFSET_X, Target::Search, 0, false),
    fitted(selector::TAG_CLOUD_OFFSET_Y, Target::Search, 1, false),
    fitted(selector::TAG_CLOUD_POSITION_X, Target::Search, 0, true),
    fitted(selector::TAG_CLOUD_POSITION_Y, Target::Search, 1, true),
];
const SHOW_PREFIX: &str = "filterBar.show.";

pub(super) fn update(app: &mut App, message: StudioMsg) -> Task<Message> {
    if let StudioMsg::Scroll(offset) = message {
        if let Some(session) = app.panels.arrange.as_mut() {
            session.editor.studio.scroll = offset;
        }
        super::core::place_stage(app);
        return Task::none();
    }
    if !matches!(message, StudioMsg::Search(_)) {
        close_values(app);
    }
    let Some(session) = app.panels.arrange.as_mut() else { return Task::none() };
    let editor = &mut session.editor;
    editor.studio.focus = false;
    match message {
        StudioMsg::Object(object) => {
            editor.studio.object = object;
            editor.studio.playing = false;
            match object.target() {
                Some(target) if editor.board.present[target.index()] => editor.select(target),
                _ => editor.deselect(),
            }
        }
        StudioMsg::Play => match editor.studio.object {
            Object::Picker => app.scene.replay_opening(),
            Object::Transitions if editor.studio.playing => {}
            Object::Transitions => {
                editor.studio.playing = true;
                app.panels.transition_preview.stop();
            }
            Object::Bar | Object::Search => {}
        },
        StudioMsg::Reset => reset(app),
        StudioMsg::Zoom(zoom) => {
            editor.studio.zoom = zoom;
            editor.studio.scroll = [0.0; 2];
        }
        StudioMsg::Panel => editor.studio.panel = !editor.studio.panel,
        StudioMsg::Search(query) => editor.studio.query = query,
        StudioMsg::Topic(at) => {
            editor.studio.query.clear();
            editor.studio.pick(at);
        }
        StudioMsg::ResetTopic => reset_topic(app),
        StudioMsg::Restore(path) => restore(app, &path),
        StudioMsg::Cancel => {
            let effects = editor.revert();
            effects::apply(app, effects);
        }
        StudioMsg::Scroll(_) => {}
    }
    sync(app);
    app.retick();
    Task::none()
}

pub(in crate::app) fn preview_size(app: &App) -> Option<[u32; 2]> {
    let output = [app.scene.viewport.0, app.scene.viewport.1];
    let studio = &app.panels.arrange.as_ref()?.editor.studio;
    let stage = crate::frontend::arrange::stage(output, studio, app.config.ui_scale());
    let scale = crate::frontend::components::surface_scale();
    Some(stage.desktop(output).map(|side| ((side * scale).round() as u32).max(1)))
}

pub(in crate::app) fn spot_of(
    source: &settings::PlaceSource<'_>,
    path: &str,
) -> Option<(Object, usize)> {
    let card = settings::studio_card_for(path);
    Object::ALL.into_iter().find_map(|object| {
        let cards = super::core::object_cards(object, source);
        let at = cards.iter().position(|found| {
            card.map_or_else(
                || found.settings.iter().any(|setting| setting.row.control.path() == Some(path)),
                |key| found.key == key,
            )
        })?;
        Some((object, at))
    })
}

pub(in crate::app) fn opened_cards(
    source: &settings::PlaceSource<'_>,
    path: &str,
) -> Vec<settings::StudioCard> {
    spot_of(source, path)
        .map(|(object, ..)| super::core::object_cards(object, source))
        .unwrap_or_default()
}

pub(in crate::app) fn every_card(source: &settings::PlaceSource<'_>) -> Vec<settings::StudioCard> {
    Object::ALL.into_iter().flat_map(|object| super::core::object_cards(object, source)).collect()
}

pub(in crate::app) fn open_at(app: &mut App, path: &str) -> Task<Message> {
    let begun = super::update(app, ArrangeMsg::Begin);
    let spot = spot_of(&app.place_source(), path);
    let Some((object, at)) = spot else { return begun };
    let _ = update(app, StudioMsg::Object(object));
    let _ = update(app, StudioMsg::Topic(at));
    begun
}

fn reset(app: &mut App) {
    let Some(session) = app.panels.arrange.as_ref() else { return };
    let editor = &session.editor;
    let object = editor.studio.object;
    if let Some(floating) = editor.selected().filter(|target| Object::of(*target).is_none()) {
        effects::apply(app, vec![Effect::Reset(floating)]);
        return;
    }
    let cards = super::core::object_cards(object, &app.place_source());
    let shown = cards.iter().flat_map(|card| &card.settings);
    let shown = shown
        .filter_map(|setting| setting.row.control.path())
        .filter(|path| !path.starts_with(filter_bar::RESOLUTION_PRESETS));
    let paths: Vec<&str> = match object {
        Object::Picker => settings::resettable(&app.config),
        Object::Bar => {
            shown.chain([filter_bar::RESOLUTION_PRESETS, filter_bar::HIDDEN_BUTTONS]).collect()
        }
        Object::Search => shown.collect(),
        Object::Transitions => shown.chain([transition::SHADER]).collect(),
    };
    let paths: Vec<String> = paths.into_iter().map(str::to_owned).collect();
    for path in paths {
        app.config.remove_key(&path);
    }
    match object.target() {
        Some(Target::Picker) => effects::apply(app, vec![Effect::Reset(Target::Picker)]),
        Some(target) => {
            if let Err(error) = app.config.set_position(placement::component(target), None) {
                app.show_toast(crate::i18n::tr_args!(super::SAVE_ERROR, error => error));
            }
            changed(app, STEP_RESET);
        }
        None => changed(app, STEP_RESET),
    }
}

fn fit(app: &mut App, path: &str) {
    let Some(fitted) = FITTED.iter().find(|fitted| fitted.path == path) else { return };
    let view = [app.scene.viewport.0, app.scene.viewport.1][fitted.axis];
    if view <= 0.0 {
        return;
    }
    let value = app.config.num_path(path);
    let span = |rect: iced::Rectangle| {
        if fitted.axis == 0 { (rect.x, rect.width) } else { (rect.y, rect.height) }
    };
    let (low, high) = if fitted.share {
        let (_, size) = span(placement::rect(app, fitted.target));
        (0.0, (f64::from((view - size) / view * PERCENT)).max(0.0))
    } else {
        app.config.set_key(path, json!(0));
        let (rest, size) = span(placement::rect(app, fitted.target));
        (f64::from(-rest), f64::from(view - size - rest).max(f64::from(-rest)))
    };
    let kept = if fitted.share { value.clamp(low, high) } else { value.clamp(low, high).round() };
    app.config.set_key(path, json!(kept));
}

fn shown_again(app: &mut App, path: &str) {
    if !path.starts_with(SHOW_PREFIX) {
        return;
    }
    let hidden = app.config.filter_bar_hidden_buttons();
    let kept: Vec<String> = hidden
        .iter()
        .filter(|id| edit_id::visibility_key(id).as_deref() != Some(path))
        .cloned()
        .collect();
    if kept.len() != hidden.len() {
        app.config.set_key(filter_bar::HIDDEN_BUTTONS, json!(kept.join(CSV_SEPARATOR)));
    }
}

pub(in crate::app) fn close_values(app: &mut App) {
    if app.panels.settings.pop.is_none() && app.panels.settings.edit.is_none() {
        return;
    }
    super::super::settings::commit_settings_input_edit(app);
    app.panels.settings.pop = None;
    app.panels.settings.edit = None;
}

pub(in crate::app) fn edited(app: &mut App, message: &SettingsMsg, typed: bool) {
    let Some(session) = app.panels.arrange.as_mut() else { return };
    let studio = &mut session.editor.studio;
    studio.focus = false;
    match message {
        SettingsMsg::Pick(path, _) if path == SHADER_FAMILY_KEY || path == transition::SHADER => {
            studio.playing = true;
        }
        SettingsMsg::Toggle(path, true) => shown_again(app, path),
        SettingsMsg::Input(path, _) | SettingsMsg::NumberStep(path, ..) => fit(app, path),
        SettingsMsg::Commit => {
            let editing = app.panels.settings.input_edit.as_ref().map(|edit| edit.key.clone());
            if let Some(path) = editing {
                fit(app, &path);
            }
        }
        _ => {}
    }
    match message {
        SettingsMsg::Input(..) if !typed => app.snap_layout(),
        SettingsMsg::Input(..)
        | SettingsMsg::OpenPop(_)
        | SettingsMsg::EditToken(..)
        | SettingsMsg::Colour(..) => {}
        SettingsMsg::Commit
        | SettingsMsg::ColourCommit(_)
        | SettingsMsg::Toggle(..)
        | SettingsMsg::Pick(..)
        | SettingsMsg::NumberStep(..)
        | SettingsMsg::Run(_) => changed(app, STEP_STYLE),
        _ => return,
    }
    sync(app);
    app.retick();
}

pub(in crate::app) fn shown_values(app: &mut App) -> std::collections::HashMap<String, String> {
    let cards = every_card(&app.place_source());
    let rows = cards.iter().flat_map(|card| &card.settings).map(|setting| &setting.row);
    let mut shown = std::collections::HashMap::new();
    for row in rows {
        let Some(path) = row.control.path() else { continue };
        app.init_settings_row_inputs(row);
        let text = settings::studio_shown(row, &app.panels.settings.inputs);
        shown.extend(text.map(|text| (path.to_owned(), text)));
    }
    shown
}

pub(in crate::app) fn mark_changed(app: &App, cards: &mut [settings::StudioCard]) {
    let Some(session) = app.panels.arrange.as_ref() else { return };
    let values = &app.panels.settings.inputs;
    for setting in cards.iter_mut().flat_map(|card| &mut card.settings) {
        let Some(path) = setting.row.control.path() else { continue };
        let Some(before) = session.opened.get(path) else { continue };
        let now = settings::studio_shown(&setting.row, values);
        setting.was = (now.as_ref() != Some(before)).then(|| before.clone());
    }
}

fn restore(app: &mut App, path: &str) {
    let Some(session) = app.panels.arrange.as_ref() else { return };
    match skwd_config::get(&session.start, path).cloned() {
        Some(value) => app.config.set_key(path, value),
        None => app.config.remove_key(path),
    }
    app.panels.settings.inputs.remove(path);
    changed(app, STEP_STYLE);
}

fn reset_topic(app: &mut App) {
    let Some(session) = app.panels.arrange.as_ref() else { return };
    let studio = &session.editor.studio;
    let object = studio.object;
    let Some(card) = studio.cards.get(studio.topic()) else { return };
    let mut paths: Vec<String> = card
        .settings
        .iter()
        .filter_map(|setting| setting.row.control.path())
        .filter(|path| !path.starts_with(filter_bar::RESOLUTION_PRESETS))
        .map(str::to_owned)
        .collect();
    paths.extend(settings::studio_topic_keys(card.key).iter().map(|key| (*key).to_owned()));
    let placed = card.key == settings::STUDIO_PLACEMENT;
    for path in &paths {
        app.config.remove_key(path);
        app.panels.settings.inputs.remove(path);
    }
    match object.target().filter(|_| placed) {
        Some(Target::Picker) => effects::apply(app, vec![Effect::Reset(Target::Picker)]),
        Some(target) => {
            if let Err(error) = app.config.set_position(placement::component(target), None) {
                app.show_toast(crate::i18n::tr_args!(super::SAVE_ERROR, error => error));
            }
            changed(app, STEP_RESET);
        }
        None => changed(app, STEP_RESET),
    }
}
