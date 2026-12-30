use std::time::{Duration, Instant};

use iced::Task;
use serde_json::json;
use wall_proto::random_deal::{self, DealtKeys};
use wall_proto::rpc;

use crate::frontend::nav::{Ends, grid_step, step};
use crate::frontend::scene::glide::{BACKLOG, Input};
use crate::frontend::scene::layout::Mode;

use super::super::{
    App, Message, Pending, apply_task, browser_key_nav, browser_select, open_effects, pick_task,
    toggle_favourite,
};
use super::browser::browser_apply_current;
use super::effects::effects_nav;
use super::update_inner;
use crate::app::helpers::browser_wraps;

const WHEEL_REST: Duration = Duration::from_millis(250);

fn ends(app: &App, armed: bool) -> Ends {
    if app.scene.mode == Mode::Lighthouse || app.scene.mode.nests() {
        return Ends::Loop;
    }
    if app.config.loop_around() && app.scene.connected() { Ends::Loop } else { gated(app, armed) }
}

fn gated(app: &App, armed: bool) -> Ends {
    Ends::wrap_if(armed && app.config.loop_around())
}

fn loops(app: &App) -> Ends {
    ends(app, !app.input.held)
}

fn hand_nav_closes_flip(app: &mut App) -> bool {
    if app.scene.mode == Mode::Hand && app.scene.flip_open() && !app.menu_capturing() {
        app.scene.close_flip();
        return true;
    }
    false
}

pub(super) fn wheel(app: &mut App, amount: f32, swiped: bool) -> Task<Message> {
    if !hand_nav_closes_flip(app) && (app.detail_open() || app.menu_capturing()) {
        return Task::none();
    }
    app.scene.close_collection();
    arm_wheel(app);
    if app.scene.mode == Mode::Bias && app.input.mods.ctrl {
        if take_wheel_arm(app) {
            app.scene.zoom_bias(amount.signum() as i32);
            app.retick();
        }
        return Task::none();
    }
    if app.scene.lighthouse_glides() {
        glide_wheel(app, amount, swiped);
        app.retick();
        return Task::none();
    }
    match app.scene.mode {
        Mode::Slices
        | Mode::Depth
        | Mode::Sandy
        | Mode::Hand
        | Mode::Collection
        | Mode::Lighthouse
        | Mode::Crescents
        | Mode::Bias => {
            let steps = app.scene.slice_steps(amount);
            let ends = if steps == 0 { Ends::Stop } else { wheel_ends(app) };
            app.scene.slice_move(steps, app.library_session.filtered.len(), ends);
        }
        Mode::Grid => app.scene.grid_scroll(-amount),
        Mode::Hex => {
            let ends = wheel_ends(app);
            hex_wheel(app, amount, ends);
        }
    }
    app.retick();
    Task::none()
}

fn glide_wheel(app: &mut App, amount: f32, swiped: bool) {
    let count = app.library_session.filtered.len();
    let at = app.runtime_state.clock.now();
    if swiped {
        app.scene.glide(Input::Touch(-amount), at, count);
        return;
    }
    let steps = app.scene.slice_steps(amount);
    let dir = -(steps.signum() as f32);
    for _ in 0..steps.unsigned_abs() {
        if app.scene.glide_owed() * dir >= BACKLOG {
            break;
        }
        app.scene.glide(Input::Key(dir), at, count);
    }
}

pub(super) fn glide_up(app: &mut App) {
    if app.input.steer.take().is_some() {
        let at = app.runtime_state.clock.now();
        app.scene.glide(Input::Up, at, app.library_session.filtered.len());
        app.retick();
    }
}

pub(super) fn glide_lift(app: &mut App) {
    let at = app.runtime_state.clock.now();
    if app.scene.lift_glide(at, app.library_session.filtered.len()) {
        log::debug!("lighthouse: finger lifted");
        app.retick();
    }
}

pub(super) fn arm_wheel(app: &mut App) {
    let now = Instant::now();
    let rested = app.input.last_wheel.is_none_or(|at| now.duration_since(at) >= WHEEL_REST);
    app.input.last_wheel = Some(now);
    app.input.wheel_armed |= rested;
}

fn wheel_ends(app: &mut App) -> Ends {
    let armed = take_wheel_arm(app);
    ends(app, armed)
}

pub(super) fn take_wheel_arm(app: &mut App) -> bool {
    std::mem::take(&mut app.input.wheel_armed)
}

pub(super) fn wheel_edge(amount: f32) -> usize {
    if amount > 0.0 { usize::MAX } else { 0 }
}

fn hex_wheel(app: &mut App, amount: f32, ends: Ends) {
    let count = app.library_session.filtered.len();
    if count == 0 {
        return;
    }
    let rows = app.scene.hp.rows.max(1);
    let delta = -(amount.signum() as i32) * app.scene.hp.scroll_step as i32;
    let col = app.scene.current / rows;
    let col = step(col, delta, count.div_ceil(rows), ends).unwrap_or(col);
    app.scene.set_current((col * rows + app.scene.hex_row).min(count - 1), count);
}

pub(super) fn key_step(app: &mut App, delta: i32) -> Task<Message> {
    if app.source_browser.browser.is_some() {
        return browser_key_nav(app, delta, 0);
    }
    if let Some(task) = effects_nav(app, delta, 0) {
        return task;
    }
    if !hand_nav_closes_flip(app) && (app.menu_capturing() || app.detail_open()) {
        return Task::none();
    }
    app.scene.kb_nav = true;
    let count = app.library_session.filtered.len();
    if app.scene.lighthouse_glides() {
        let dir = delta as f32;
        let input = if app.input.held { Input::Repeat(dir) } else { Input::Key(dir) };
        app.input.steer.clone_from(&app.input.last);
        app.scene.glide(input, app.runtime_state.clock.now(), count);
        app.retick();
        return Task::none();
    }
    if let Some(next) = step(app.scene.current, delta, count, loops(app)) {
        app.scene.set_current(next, count);
        app.retick();
    }
    Task::none()
}

fn page_step(scene: &crate::app::scene::SceneCore) -> usize {
    let stride = match scene.mode {
        Mode::Grid => scene.grid_capacity().0.max(1),
        Mode::Hex => scene.hp.rows.max(1),
        _ => 1,
    };
    (scene.render.hits.len() / stride).max(1) * stride
}

pub(super) fn key_page(app: &mut App, backwards: bool) -> Task<Message> {
    let browsing = app.source_browser.browser.is_some();
    let scene = if browsing { &app.source_browser.wall.scene } else { &app.scene };
    let page = page_step(scene) as i32;
    let delta = if backwards { -page } else { page };
    if browsing {
        return browser_seek(app, delta, browser_wraps(app));
    }
    let current = app.scene.current;
    let count = app.library_session.filtered.len();
    seek(app, step(current, delta, count, loops(app)).unwrap_or(current))
}

pub(super) fn key_edge(app: &mut App, last: bool) -> Task<Message> {
    if let Some(browser) = app.source_browser.browser.as_ref() {
        let count = browser.session.items.len() as i32;
        return browser_seek(app, if last { count } else { -count }, false);
    }
    seek(app, if last { usize::MAX } else { 0 })
}

fn browser_seek(app: &mut App, delta: i32, wrap: bool) -> Task<Message> {
    let Some(session) = app.source_browser.browser.as_ref().map(|browser| &browser.session) else {
        return Task::none();
    };
    if session.preview.is_some() || session.items.is_empty() {
        return Task::none();
    }
    let count = session.items.len();
    let current = app.source_browser.wall.scene.hover.unwrap_or(0);
    browser_select(app, step(current, delta, count, Ends::wrap_if(wrap)).unwrap_or(current))
}

fn seek(app: &mut App, target: usize) -> Task<Message> {
    if app.panels.effects.is_some()
        || (!hand_nav_closes_flip(app) && (app.menu_capturing() || app.detail_open()))
    {
        return Task::none();
    }
    let count = app.library_session.filtered.len();
    if count == 0 {
        return Task::none();
    }
    app.scene.kb_nav = true;
    app.scene.set_current(target.min(count - 1), count);
    app.retick();
    Task::none()
}

pub(super) fn random_other(count: usize, current: usize, seed: u64) -> usize {
    if count < 2 {
        return 0;
    }
    let pick = (seed % (count as u64 - 1)) as usize;
    if pick >= current { pick + 1 } else { pick }
}

pub(super) fn apply_random(app: &mut App) -> Task<Message> {
    if app.menu_capturing() || app.detail_open() {
        return Task::none();
    }
    let count = app.library_session.filtered.len();
    if count == 0 {
        return Task::none();
    }
    if app.config.flag_default_config(skwd_config::keys::general::RANDOM_NO_REPEAT) {
        if !app.daemon.pending.values().any(|kind| matches!(kind, Pending::RandomDealt)) {
            app.call_tracked(rpc::WALL_RANDOM_DEALT, json!({}), Pending::RandomDealt);
        }
        return Task::none();
    }
    let target = random_other(count, app.scene.current, random_seed());
    jump_and_apply(app, target)
}

pub(crate) fn apply_drawn(app: &mut App, dealt: &DealtKeys) -> Task<Message> {
    if app.menu_capturing() || app.detail_open() || app.scene.exiting() {
        return Task::none();
    }
    let items = &app.library_session.library.catalog().items;
    let keys: Vec<Option<&str>> = app
        .library_session
        .filtered
        .iter()
        .map(|&store| Some(items[store as usize].key.as_str()))
        .collect();
    let Some(drawn) = random_deal::draw(&keys, dealt, random_seed()) else {
        return Task::none();
    };
    for take in &drawn.takes {
        app.daemon.client.call(rpc::WALL_RANDOM_TAKE, json!(take));
    }
    jump_and_apply(app, drawn.index)
}

fn random_seed() -> u64 {
    use std::hash::BuildHasher;
    std::collections::hash_map::RandomState::new().hash_one(std::time::Instant::now())
}

fn jump_and_apply(app: &mut App, target: usize) -> Task<Message> {
    app.scene.kb_nav = true;
    app.scene.set_current(target, app.library_session.filtered.len());
    app.retick();
    apply_task(app, target)
}

pub(super) fn apply_current(app: &mut App) -> Task<Message> {
    if app.source_browser.browser.is_some() {
        return browser_apply_current(app);
    }
    if let Some(eff) = app.panels.effects.as_ref()
        && eff.mode() == crate::frontend::effects::EffectsMode::Studio
        && eff.has_effects_page()
    {
        let msg = if eff.crop_focused() {
            crate::frontend::effects::CropAction::Open.into()
        } else {
            Message::Effects(crate::frontend::effects::EffectsMsg::Apply)
        };
        return update_inner(app, msg);
    }
    if app.menu_capturing() {
        return Task::none();
    }
    app.scene.land_glide(app.library_session.filtered.len());
    pick_task(app, app.scene.current)
}

pub(super) fn key_favourite(app: &mut App) -> Task<Message> {
    if app.menu_capturing() {
        return Task::none();
    }
    toggle_favourite(app, app.scene.flipped().unwrap_or_else(|| app.acting()));
    Task::none()
}

pub(super) fn key_reveal(app: &mut App) -> Task<Message> {
    if app.menu_capturing()
        || app.scene.mode != Mode::Hand
        || app.library_session.filtered.is_empty()
    {
        return Task::none();
    }
    app.scene.hand_reveal_toggle();
    app.retick();
    Task::none()
}

pub(super) fn peek(app: &mut App, held: bool) -> Task<Message> {
    if held && app.menu_capturing() {
        return Task::none();
    }
    app.input.peek = if held { app.input.last.clone() } else { None };
    if app.scene.peek(held) {
        app.chrome.bar.cache.repaint();
        app.retick();
    }
    Task::none()
}

pub(super) fn key_flip(app: &mut App) -> Task<Message> {
    if app.menu_capturing() {
        return Task::none();
    }
    if app.detail_open() || app.scene.flip_open() {
        app.scene.close_flip();
        app.retick();
        return Task::none();
    }
    if app.library_session.filtered.is_empty() {
        return Task::none();
    }
    let idx = app.acting();
    match app.scene.mode {
        Mode::Slices | Mode::Depth | Mode::Hand => app.scene.toggle_flip(idx),
        Mode::Sandy => {
            app.scene.sandy_settle_now();
            app.scene.toggle_flip(idx);
        }
        Mode::Lighthouse | Mode::Crescents | Mode::Bias => {
            app.scene.flip_back(app.library_session.filtered.len());
        }
        _ => {
            let rect = app
                .scene
                .render
                .hits
                .iter()
                .find(|hit| hit.index == idx)
                .map(|hit| [hit.cx, hit.cy, hit.hw, hit.hh]);
            if rect.is_some() {
                app.scene.open_detail(idx, rect);
            }
        }
    }
    app.retick();
    Task::none()
}

pub(super) fn key_effects(app: &mut App) -> Task<Message> {
    let Some(idx) = effects_target(app) else {
        return Task::none();
    };
    open_effects(app, idx, crate::frontend::effects::EffectsMode::Displays);
    Task::none()
}

pub(super) fn key_studio(app: &mut App) -> Task<Message> {
    let Some(idx) = effects_target(app) else {
        return Task::none();
    };
    super::picker::open_studio(app, idx)
}

fn effects_target(app: &mut App) -> Option<usize> {
    if app.panels.effects.is_some() {
        app.panels.effects = None;
        app.retick();
        return None;
    }
    if app.menu_capturing() || app.library_session.filtered.is_empty() {
        return None;
    }
    Some(app.scene.flipped().unwrap_or_else(|| app.acting()))
}

pub(super) fn key_row(app: &mut App, delta: i32) -> Task<Message> {
    if app.source_browser.browser.is_some() {
        return browser_key_nav(app, 0, delta);
    }
    if let Some(task) = effects_nav(app, 0, delta) {
        return task;
    }
    if app.menu_capturing() || app.detail_open() {
        return Task::none();
    }
    let count = app.library_session.filtered.len();
    let cur = app.scene.current;
    let next = match app.scene.mode {
        Mode::Collection => return key_step(app, delta),
        Mode::Hex => {
            let rows = app.scene.hp.rows.max(1);
            let top = cur - cur % rows;
            let ends = gated(app, !app.input.held);
            step(cur % rows, delta, rows.min(count.saturating_sub(top)), ends).map(|row| top + row)
        }
        Mode::Grid => grid_step(cur, delta, app.scene.grid_capacity().0, count, loops(app)),
        _ => None,
    };
    if let Some(next) = next {
        app.scene.kb_nav = true;
        app.scene.set_current(next, count);
        app.retick();
    }
    Task::none()
}
