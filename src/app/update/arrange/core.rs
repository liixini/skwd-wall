use std::collections::BTreeSet;

use iced::{Point, Rectangle, Size, Task};
use serde_json::{Value, json};

use super::{board, displays, effects, placement, studio};
use crate::app::state::arrange::{ArrangeSession, Closing};
use crate::app::state::edit_history::{EditHistory, EditSnapshot};
use crate::app::{App, Message};
use crate::domain::strand::{Chord, Command, Key as Stroke, command};
use crate::frontend::arrange::{self, Arrange, ArrangeMsg, Target};
use crate::frontend::settings;
use crate::infrastructure::config::LayoutSaveError;
use skwd_config::keys::{filter_bar, selector};

fn differing(before: Option<&Value>, now: Option<&Value>) -> usize {
    if before == now {
        return 0;
    }
    let maps = [before, now].map(|value| value.and_then(Value::as_object));
    if maps.iter().all(Option::is_none) {
        return 1;
    }
    let keys: BTreeSet<&String> = maps.iter().flatten().flat_map(|map| map.keys()).collect();
    keys.into_iter()
        .map(|key| differing(before.and_then(|at| at.get(key)), now.and_then(|at| at.get(key))))
        .sum()
}

fn changes(app: &App) -> usize {
    let Some(session) = app.panels.arrange.as_ref() else { return 0 };
    differing(Some(&session.start), Some(app.config.root()))
}

pub(super) const CSV_SEPARATOR: &str = ",";
const FRAME_FIELDS: usize = 4;
const STEP_START: &str = "arrange-step-start";
pub(super) const STEP_MOVE: &str = "arrange-step-move";
pub(super) const STEP_SIZE: &str = "arrange-step-size";
pub(super) const STEP_DENSITY: &str = "arrange-step-density";
pub(super) const STEP_BUTTON: &str = "arrange-step-button";
pub(super) const STEP_ORDER: &str = "arrange-step-order";
pub(super) const STEP_STYLE: &str = "arrange-step-style";
pub(super) const STEP_RESET: &str = "arrange-step-reset";
const DEFAULT_FRAME: [f32; 4] = [0.1, 0.2, 0.8, 0.6];
pub(in crate::app::update) const SAVE_ERROR: &str = "arrange-save-error";

pub(in crate::app) fn snapshot(app: &App) -> EditSnapshot {
    EditSnapshot {
        values: app
            .config
            .document()
            .as_object()
            .expect("configuration object")
            .iter()
            .map(|(path, value)| (path.clone(), Some(value.clone())))
            .collect(),
    }
}

pub(super) fn document(snapshot: &EditSnapshot) -> serde_json::Value {
    serde_json::Value::Object(
        snapshot
            .values
            .iter()
            .filter_map(|(path, value)| value.clone().map(|value| (path.clone(), value)))
            .collect(),
    )
}

pub(in crate::app) fn record(app: &mut App, label: &str) {
    if app.panels.arrange.is_none() {
        return;
    }
    super::super::settings_policy::normalize_picker_frame(app);
    let snapshot = snapshot(app);
    if let Some(session) = app.panels.arrange.as_mut() {
        session.history.record(snapshot, label.to_owned());
    }
}

pub(super) fn restore(app: &mut App, snapshot: &EditSnapshot) {
    app.config.replace_document(document(snapshot));
    app.sync_picker_preview();
    app.apply_layout();
    app.chrome.bar.cache.clear();
    app.retick();
}

fn begin(app: &mut App) {
    if app.panels.arrange.is_some() {
        return;
    }
    super::super::settings::commit_settings_input_edit(app);
    placement::refresh_output(app);
    let history = EditHistory::new(snapshot(app), STEP_START.to_owned());
    let start = app.config.root().clone();
    let bar_visible = app.chrome.filter_bar_visible;
    let _ = app.config.begin_layout();
    app.panels.settings.open = false;
    app.chrome.set_filter_bar(true);
    app.scene.close_flip();
    let (width, height) = app.scene.viewport;
    let editor = Arrange::new([width, height], board::board(app), board::tones(app));
    app.panels.arrange = Some(ArrangeSession {
        editor,
        history,
        start,
        outputs: crate::app::state::arrange::displays::OutputRefresh::default(),
        output_reviews: displays::initial_reviews(app),
        conflict: None,
        bar_visible,
        gesture: None,
        changes: 0,
        closing: None,
        buttons: Vec::new(),
        desk_source: None,
        desk: None,
        inputs: app.panels.settings.inputs.keys().cloned().collect(),
        opened: std::collections::HashMap::new(),
    });
    let opened = studio::shown_values(app);
    app.panels.arrange.as_mut().unwrap().opened = opened;
    sync(app);
    app.retick();
}

pub(super) fn dispatch(app: &mut App, message: ArrangeMsg) -> Task<Message> {
    if matches!(message, ArrangeMsg::Begin) {
        begin(app);
        return Task::none();
    }
    if app.panels.arrange.as_ref().is_none_or(|session| session.closing.is_some()) {
        return Task::none();
    }
    match message {
        ArrangeMsg::Begin => {}
        ArrangeMsg::Pointer(pointer) => {
            if matches!(pointer, arrange::Pointer::Press(_)) {
                studio::close_values(app);
            }
            let editor = &mut app.panels.arrange.as_mut().unwrap().editor;
            let clicked = editor.clicked(pointer);
            let object = editor.studio.object;
            let effects = editor.update(pointer);
            let picked = editor.studio.object != object;
            if effects.is_empty() {
                if picked {
                    sync(app);
                }
                app.retick();
                return clicked.map_or_else(Task::none, |at| press_bar(app, at.into()));
            }
            effects::apply(app, effects);
        }
        ArrangeMsg::Undo | ArrangeMsg::Redo => {
            effects::settle(app);
            let history = &mut app.panels.arrange.as_mut().unwrap().history;
            let snapshot =
                if message == ArrangeMsg::Undo { history.undo() } else { history.redo() }.cloned();
            if let Some(snapshot) = snapshot {
                restore(app, &snapshot);
            }
        }
        ArrangeMsg::Cancel => cancel(app),
        ArrangeMsg::Done | ArrangeMsg::ResolveConflict(_) => save(app, &message),
        ArrangeMsg::Escape => return escape(app),
        ArrangeMsg::Studio(message) => return studio::update(app, message),
    }
    sync(app);
    app.retick();
    Task::none()
}

fn press_bar(app: &mut App, at: iced::Point) -> Task<Message> {
    let (width, height) = app.scene.viewport;
    let geometry = crate::app::view::filter_bar_target(app, width, height);
    let (bar, bounds) = crate::app::view::filter_bar_program(app, width, height, geometry);
    let intent = bar.pressed(at - iced::Vector::new(bounds.x, bounds.y));
    intent.map_or_else(Task::none, |intent| {
        let message = crate::app::view::bar_intent_message(intent);
        crate::app::update::dispatcher::update_inner(app, message)
    })
}

fn cancel(app: &mut App) {
    effects::settle(app);
    let session = app.panels.arrange.as_mut().unwrap();
    if !session.editor.reverting() {
        let _ = session.editor.command(Command::Cancel);
    }
    session.closing = Some(Closing::Cancelled);
    session.conflict = None;
    let original = session.history.original().clone();
    restore(app, &original);
}

fn save(app: &mut App, message: &ArrangeMsg) {
    if !matches!(message, ArrangeMsg::ResolveConflict(_)) && !displays::validate_save(app) {
        return;
    }
    effects::settle(app);
    let original = document(app.panels.arrange.as_ref().unwrap().history.original());
    if let ArrangeMsg::ResolveConflict(keep) = message {
        let Some(reviewed) = app.panels.arrange.as_ref().unwrap().conflict.as_ref() else {
            return;
        };
        if let Err(error) = app.config.resolve_layout(&original, reviewed, *keep) {
            save_failed(app, error);
            return;
        }
    } else {
        app.config.finish_layout(&original);
    }
    app.panels.arrange.as_mut().unwrap().closing = Some(Closing::Saving);
    saved(app);
}

pub(in crate::app) fn saved(app: &mut App) {
    let Some(result) = app.config.layout_finished() else { return };
    if let Err(error) = result {
        save_failed(app, error);
    } else if let Some(session) = app.panels.arrange.as_mut() {
        session.conflict = None;
        session.closing = Some(Closing::Saved);
        session.editor.leave();
    }
    app.retick();
}

fn save_failed(app: &mut App, error: LayoutSaveError) {
    let Some(session) = app.panels.arrange.as_mut() else { return };
    session.closing = None;
    match error {
        LayoutSaveError::Conflict(reviewed) => session.conflict = Some(reviewed),
        LayoutSaveError::Failure(error) => {
            app.show_toast(crate::i18n::tr_args!(SAVE_ERROR, error => error));
        }
    }
}

pub(in crate::app) fn sync(app: &mut App) {
    if app.panels.arrange.is_none() {
        return;
    }
    let board = board::board(app);
    let tones = board::tones(app);
    let changes = changes(app);
    let object = app.panels.arrange.as_ref().unwrap().editor.studio.object;
    if object == arrange::Object::Bar {
        let buttons = effects::bar_buttons(app);
        app.panels.arrange.as_mut().unwrap().buttons = buttons;
    }
    let mut cards = object_cards(object, &app.place_source());
    let editing = app.panels.settings.input_edit.as_ref().map(|edit| edit.key.clone());
    for setting in cards.iter().flat_map(|card| &card.settings) {
        if setting.row.control.token().is_none_or(|key| Some(key) != editing) {
            app.init_settings_row_inputs(&setting.row);
        }
    }
    studio::mark_changed(app, &mut cards);
    let session = app.panels.arrange.as_mut().unwrap();
    session.changes = changes;
    session.editor.studio.cards = cards;
    session.editor.sync(board, tones);
    place_stage(app);
    super::desk::request(app);
}

pub(super) fn place_stage(app: &mut App) {
    let output = [app.scene.viewport.0, app.scene.viewport.1];
    let scale = app.config.ui_scale();
    let Some(session) = app.panels.arrange.as_mut() else { return };
    let stage = arrange::stage(output, &session.editor.studio, scale);
    session.editor.set_stage(stage.zoom, stage.origin);
}

pub(super) fn object_cards(
    object: arrange::Object,
    source: &settings::PlaceSource<'_>,
) -> Vec<settings::StudioCard> {
    settings::STUDIO_PAGES[object.page()](source)
}

pub(in crate::app) fn follow(app: &mut App) {
    if app.panels.arrange.is_none() {
        return;
    }
    let live = board::rect(picker_rect(app));
    if let Some(session) = app.panels.arrange.as_mut() {
        session.editor.follow(Target::Picker, live);
    }
}

pub(in crate::app) fn tick(app: &mut App, dt: f32) {
    let Some(session) = app.panels.arrange.as_mut() else { return };
    session.editor.tick(dt);
    let shown = session.editor.shown(Target::Picker).map(|rect| Rectangle {
        x: rect.x,
        y: rect.y,
        width: rect.w,
        height: rect.h,
    });
    let finished = session.editor.finished();
    app.scene.show_frame(shown);
    if finished {
        close(app);
    }
}

pub(in crate::app) fn animating(app: &App) -> bool {
    app.panels.arrange.as_ref().is_some_and(|session| session.editor.animating())
}

fn close(app: &mut App) {
    let Some(session) = app.panels.arrange.take() else { return };
    app.chrome.bar.reorder = None;
    app.scene.show_frame(None);
    if session.closing != Some(Closing::Saved) {
        app.config.drop_layout(&document(session.history.original()));
    }
    app.sync_picker_preview();
    app.apply_layout();
    app.chrome.set_filter_bar(session.bar_visible);
    app.panels.settings.open = false;
    app.panels.settings.inputs.retain(|key, _| session.inputs.contains(key));
    app.panels.settings.inputs.shrink_to_fit();
    drop(session);
    crate::shell::trim_heap();
    app.retick();
}

fn escape(app: &mut App) -> Task<Message> {
    key(
        app,
        &iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
        iced::keyboard::Modifiers::default(),
    )
}

fn chord(key: &iced::keyboard::Key, modifiers: iced::keyboard::Modifiers) -> Option<Chord> {
    use iced::keyboard::{Key, key::Named};
    let key = match key {
        Key::Named(Named::Escape) => Stroke::Escape,
        Key::Named(Named::Tab) => Stroke::Tab,
        Key::Named(Named::ArrowLeft) => Stroke::Left,
        Key::Named(Named::ArrowRight) => Stroke::Right,
        Key::Named(Named::ArrowUp) => Stroke::Up,
        Key::Named(Named::ArrowDown) => Stroke::Down,
        Key::Named(Named::PageUp) => Stroke::PageUp,
        Key::Named(Named::PageDown) => Stroke::PageDown,
        Key::Named(Named::Delete) => Stroke::Delete,
        Key::Named(Named::Backspace) => Stroke::Backspace,
        Key::Character(text) => Stroke::Char(text.chars().next()?),
        _ => return None,
    };
    Some(Chord { key, control: modifiers.control() || modifiers.logo(), shift: modifiers.shift() })
}

pub(in crate::app) fn key(
    app: &mut App,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Task<Message> {
    let named = |name| matches!(key, iced::keyboard::Key::Named(found) if *found == name);
    let escape = named(iced::keyboard::key::Named::Escape);
    if escape && editing(app) {
        let cancel = settings::SettingsMsg::Key(settings::SettingsKey::Cancel);
        return crate::app::update::dispatcher::update_inner(app, Message::Settings(cancel));
    }
    if escape && let Some(menu) = app.chrome.bar.menu {
        return crate::app::update::panels::toggle_bar_menu(app, menu);
    }
    let Some(session) = app.panels.arrange.as_mut() else { return Task::none() };
    if session.closing.is_some() {
        return Task::none();
    }
    if escape && !session.editor.studio.query.is_empty() {
        return studio::update(app, arrange::StudioMsg::Search(String::new()));
    }
    if escape {
        session.editor.studio.focus = false;
        let effects = session.editor.command(Command::Cancel);
        effects::apply(app, effects);
        sync(app);
        app.retick();
        return Task::none();
    }
    let enter = named(iced::keyboard::key::Named::Enter);
    if enter && modifiers.control() {
        return if session.editor.hits_ready() {
            dispatch(app, ArrangeMsg::Done)
        } else {
            Task::none()
        };
    }
    let selected = session.editor.selected().is_some();
    let Some(found) = chord(key, modifiers).and_then(|chord| command(chord, selected)) else {
        return Task::none();
    };
    if app.input.held && !found.repeats() {
        return Task::none();
    }
    let effects = session.editor.command(found);
    effects::apply(app, effects);
    sync(app);
    app.retick();
    Task::none()
}

fn editing(app: &App) -> bool {
    let panel = &app.panels.settings;
    panel.input_edit.is_some() || panel.edit.is_some() || panel.pop.is_some()
}

pub(in crate::app) fn browsing(
    app: &App,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> bool {
    use iced::keyboard::{Key, key::Named};
    let steps = matches!(
        key,
        Key::Named(
            Named::ArrowLeft
                | Named::ArrowRight
                | Named::ArrowUp
                | Named::ArrowDown
                | Named::PageUp
                | Named::PageDown
                | Named::Home
                | Named::End
        )
    );
    let plain = !modifiers.shift() && !modifiers.control() && !modifiers.logo();
    steps && plain && app.panels.arrange.as_ref().is_some_and(|session| session.editor.studio.focus)
}

pub(super) fn changed(app: &mut App, label: &str) {
    app.apply_layout();
    record(app, label);
    app.chrome.bar.cache.clear();
}

pub(in crate::app) fn picker_rect(app: &App) -> Rectangle {
    app.scene
        .configured_frame_bounds()
        .unwrap_or_else(|| area_rect(DEFAULT_FRAME, app.scene.viewport))
}

pub(super) fn search_rect(app: &App) -> Rectangle {
    let ring = crate::app::view::current_dial(app, app.scene.viewport);
    crate::app::view::tag_cloud_target(app, app.scene.viewport.1, ring.as_ref())
}

pub(in crate::app) fn area_rect(area: [f32; FRAME_FIELDS], viewport: (f32, f32)) -> Rectangle {
    let [x, y, width, height] = area;
    Rectangle {
        x: x * viewport.0,
        y: y * viewport.1,
        width: width * viewport.0,
        height: height * viewport.1,
    }
}

fn freeze_bar(app: &mut App) {
    if app.config.filter_bar_position().is_some() || effects::pinned(app, Target::Bar) {
        return;
    }
    let viewport = app.scene.viewport;
    if viewport.0 <= 0.0 || viewport.1 <= 0.0 {
        return;
    }
    let rect = crate::app::view::filter_bar_target(app, viewport.0, viewport.1).1;
    app.config.set_key(filter_bar::POSITION_X, json!(rect.x / viewport.0 * arrange::PERCENT));
    app.config.set_key(filter_bar::POSITION_Y, json!(rect.y / viewport.1 * arrange::PERCENT));
    app.config.set_key(filter_bar::POSITION_ENABLED, json!(true));
}

pub(super) fn set_frame(app: &mut App, rect: Rectangle) {
    if !app.scene.frame_moves_picker() {
        return;
    }
    freeze_bar(app);
    freeze_search(app);
    let area = if app.scene.frame_sizes_picker() { rect } else { kept_size(app, rect) };
    placement::update_offset(app, Target::Picker, area);
    let viewport = app.scene.viewport;
    if viewport.0 <= 0.0 || viewport.1 <= 0.0 {
        return;
    }
    if let Err(error) = app.config.set_keys(&[
        (selector::FRAME_X, json!(area.x / viewport.0 * arrange::PERCENT)),
        (selector::FRAME_Y, json!(area.y / viewport.1 * arrange::PERCENT)),
        (selector::FRAME_WIDTH, json!(area.width / viewport.0 * arrange::PERCENT)),
        (selector::FRAME_HEIGHT, json!(area.height / viewport.1 * arrange::PERCENT)),
        (selector::FRAME_ENABLED, json!(true)),
    ]) {
        app.show_toast(crate::i18n::tr_args!(SAVE_ERROR, error => error));
        return;
    }
    app.scene.set_picker_frame(placement::frame(app));
}

fn kept_size(app: &App, rect: Rectangle) -> Rectangle {
    let (vw, vh) = app.scene.viewport;
    let stored = app.config.picker_frame().map_or_else(
        || Size::new(rect.width, rect.height),
        |[_, _, width, height]| Size::new(width * vw, height * vh),
    );
    let centre = rect.center();
    let width = stored.width.min(2.0 * centre.x.min(vw - centre.x));
    let height = stored.height.min(2.0 * centre.y.min(vh - centre.y));
    Rectangle::new(
        Point::new(centre.x - width * 0.5, centre.y - height * 0.5),
        Size::new(width, height),
    )
}

fn freeze_search(app: &mut App) {
    if app.config.tag_cloud_position().is_some() {
        return;
    }
    let rect = search_rect(app);
    apply_rect(app, Target::Search, rect);
}

pub(super) fn apply_rect(app: &mut App, selected: Target, rect: Rectangle) {
    if selected != Target::Picker {
        placement::update_offset(app, selected, rect);
    }
    match selected {
        Target::Picker => set_frame(app, rect),
        Target::Bar | Target::Search | Target::Arrange | Target::Swatch => {
            let viewport = app.scene.viewport;
            if viewport.0 > 0.0 && viewport.1 > 0.0 {
                let (enabled, x, y) = placement::position_keys(selected);
                app.config.set_key(x, json!(rect.x / viewport.0 * arrange::PERCENT));
                app.config.set_key(y, json!(rect.y / viewport.1 * arrange::PERCENT));
                app.config.set_key(enabled, json!(true));
            }
        }
    }
    app.scene.touch();
    app.chrome.bar.cache.clear();
}
