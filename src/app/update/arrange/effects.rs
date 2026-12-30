use iced::{Point, Rectangle, Size};
use serde_json::json;
use skwd_config::keys::{filter_bar, selector};

use super::{
    CSV_SEPARATOR, STEP_BUTTON, STEP_DENSITY, STEP_MOVE, STEP_ORDER, STEP_SIZE, apply_rect,
    changed, controls, placement, record, restore, set_frame, snapshot,
};
use crate::app::App;
use crate::domain::strand::Rect;
use crate::frontend::arrange::{Effect, Step, Target};
use crate::frontend::scene::layout::Mode;
use crate::frontend::settings::Shift;
use crate::frontend::ui::BarItem;

fn rectangle(rect: Rect) -> Rectangle {
    Rectangle { x: rect.x, y: rect.y, width: rect.w, height: rect.h }
}

pub(super) fn pinned(app: &App, target: Target) -> bool {
    target == Target::Bar && app.scene.mode == Mode::Lighthouse
}

pub(super) fn apply(app: &mut App, effects: Vec<Effect>) {
    for effect in effects {
        match effect {
            Effect::Place(target, _) | Effect::Nudge(target, ..) if pinned(app, target) => {}
            Effect::Commit(target, ..) if pinned(app, target) => release(app),
            Effect::Place(target, rect) => {
                hold(app);
                apply_rect(app, target, rectangle(rect));
            }
            Effect::Grid(rect, cells) => {
                hold(app);
                set_frame(app, rectangle(rect));
                app.config.set_key(selector::GRID_COLUMNS, json!(cells[0]));
                app.config.set_key(selector::GRID_ROWS, json!(cells[1]));
                app.apply_layout();
            }
            Effect::Commit(target, anchor, step) => {
                placement::anchor(app, target, anchor);
                release(app);
                app.apply_layout();
                record(app, label(step));
            }
            Effect::Nudge(target, rect, anchor, amend) => {
                apply_rect(app, target, rectangle(rect));
                placement::anchor(app, target, anchor);
                app.apply_layout();
                if amend {
                    super::super::settings_policy::normalize_picker_frame(app);
                    let snapshot = snapshot(app);
                    app.panels.arrange.as_mut().unwrap().history.amend(snapshot);
                } else {
                    record(app, STEP_MOVE);
                }
            }
            Effect::Abandon => settle(app),
            Effect::Reorder { id, grab, at } => reorder(app, &id, grab.into(), at.into()),
            Effect::Drop => drop(app),
            Effect::Hide(id) => {
                app.chrome.bar.reorder = None;
                release(app);
                hide(app, &id);
                changed(app, STEP_BUTTON);
            }
            Effect::Layout(forward) => controls::layout(app, forward),
            Effect::Reset(target) => controls::reset(app, target),
            Effect::Message(message) => {
                let _ = super::update(app, message);
            }
        }
    }
}

fn label(step: Step) -> &'static str {
    match step {
        Step::Move => STEP_MOVE,
        Step::Size => STEP_SIZE,
        Step::Grid => STEP_DENSITY,
    }
}

fn hold(app: &mut App) {
    if app.panels.arrange.as_ref().is_some_and(|session| session.gesture.is_none()) {
        let before = snapshot(app);
        app.panels.arrange.as_mut().unwrap().gesture = Some(before);
    }
}

fn release(app: &mut App) {
    if let Some(session) = app.panels.arrange.as_mut() {
        session.gesture = None;
    }
}

pub(super) fn settle(app: &mut App) {
    app.chrome.bar.reorder = None;
    let Some(session) = app.panels.arrange.as_mut() else { return };
    if let Some(before) = session.gesture.take() {
        restore(app, &before);
    }
}

fn reorder(app: &mut App, id: &str, grab: Point, point: Point) {
    hold(app);
    if app.chrome.bar.reorder.is_none() {
        lift(app, id, grab);
    }
    let (width, height) = app.scene.viewport;
    if app.chrome.bar.reorder.as_mut().is_some_and(|reorder| reorder.move_to(point)) {
        let (model, bar) = crate::app::view::filter_bar_target(app, width, height);
        app.chrome.bar.reorder.as_mut().unwrap().retarget(&model, bar);
    }
}

fn lift(app: &mut App, id: &str, grab: Point) {
    let (width, height) = app.scene.viewport;
    let (model, bar) = crate::app::view::filter_bar_target(app, width, height);
    if model.ring.is_some() {
        return;
    }
    let held = |item: &BarItem| item.edit_id().as_deref() == Some(id);
    let under = |item: &BarItem| {
        let spot = Point::new(bar.x + item.x, bar.y + item.y);
        held(item) && Rectangle::new(spot, Size::new(item.w, item.h)).contains(grab)
    };
    let mut items = model.items.iter();
    let Some(index) = items.position(under).or_else(|| model.items.iter().position(held)) else {
        return;
    };
    app.chrome.bar.reorder = crate::frontend::ui::ReorderPreview::new(
        model,
        bar,
        index,
        grab,
        app.chrome.filter_bar_vertical && app.scene.mode != Mode::Sandy,
        app.config.ui_scale(),
        app.chrome.motion,
    );
}

fn drop(app: &mut App) {
    release(app);
    let Some(reorder) = app.chrome.bar.reorder.as_mut() else { return };
    reorder.finish();
    let saved = reorder.saved_order(app.config.filter_bar_order());
    let moved = saved.is_some();
    if reorder.finished() {
        app.chrome.bar.reorder = None;
    }
    if let Some(saved) = saved {
        app.config.set_key(filter_bar::BUTTON_ORDER, json!(saved.join(CSV_SEPARATOR)));
        app.chrome.bar.cache.clear();
    }
    if moved {
        changed(app, STEP_ORDER);
    }
}

fn hide(app: &mut App, id: &str) {
    if id == crate::frontend::ui::edit_id::SETTINGS || id == crate::frontend::ui::edit_id::STASH {
        return;
    }
    if Target::floating(id).is_some() {
        if let Some(path) = crate::frontend::ui::edit_id::visibility_key(id) {
            app.config.set_key(&path, json!(false));
        }
        return;
    }
    let mut hidden = app.config.filter_bar_hidden_buttons();
    if !hidden.iter().any(|item| item == id) {
        hidden.push(id.to_owned());
    }
    app.config.set_key(filter_bar::HIDDEN_BUTTONS, json!(hidden.join(CSV_SEPARATOR)));
}

pub(super) fn bar_buttons(app: &App) -> Vec<(String, String)> {
    let (model, _) =
        crate::app::view::filter_bar_target(app, app.scene.viewport.0, app.scene.viewport.1);
    let titled = |id: &str| {
        let item = model.items.iter().find(|item| item.edit_id().as_deref() == Some(id))?;
        Some((id.to_owned(), item.edit_title()))
    };
    let ids: Vec<String> = match model.facets.as_ref() {
        Some(layout) => layout.sequence.clone(),
        None => model.items.iter().filter_map(BarItem::edit_id).collect(),
    };
    let mut seen = std::collections::HashSet::new();
    ids.iter().filter(|id| seen.insert(id.as_str())).filter_map(|id| titled(id)).collect()
}

pub(in crate::app) fn move_button(app: &mut App, id: &str, shift: Shift) {
    let Some(session) = app.panels.arrange.as_ref() else { return };
    let shown: Vec<&str> = session.buttons.iter().map(|(id, _)| id.as_str()).collect();
    let Some(at) = shown.iter().position(|each| *each == id) else { return };
    let next = match shift {
        Shift::Earlier => at.checked_sub(1),
        Shift::Later => at.checked_add(1),
    };
    let Some(other) = next.and_then(|next| shown.get(next)).map(|other| (*other).to_owned()) else {
        return;
    };
    let mut saved = app.config.filter_bar_order();
    for each in &shown {
        if !saved.iter().any(|kept| kept == each) {
            saved.push((*each).to_owned());
        }
    }
    let place = |wanted: &str| saved.iter().position(|kept| kept == wanted);
    if let (Some(from), Some(to)) = (place(id), place(&other)) {
        saved.swap(from, to);
    }
    app.config.set_key(filter_bar::BUTTON_ORDER, json!(saved.join(CSV_SEPARATOR)));
    app.chrome.bar.cache.clear();
}
