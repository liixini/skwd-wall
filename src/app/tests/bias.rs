use futures_channel::mpsc::UnboundedReceiver;

use super::crescents::{frames_for, land, nest_app, space};
use super::*;
use crate::app::scene::{Exit, PEEK};
use crate::contracts::rendering::{BORDER_WIDTH, INSTANCE_FLAGS, SHARP, SHARP_LAYER};
use crate::contracts::settings::keys::selector as sel;
use crate::domain::input::{Mods, MouseButton};
use crate::frontend::scene::bias::{
    BIAS, BIAS_SHARPEN, BiasExit, BiasOrigin, BiasSwap, Lines, ratio,
};
use crate::infrastructure::runtime::Wake;

const WALLS: usize = 24;
const SCREEN: [f32; 2] = [1280.0, 720.0];
pub(super) const BANDS: usize = 7;
pub(super) const CORNER: (f32, f32) = (1.0, 1.0);

pub(super) fn bias_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>) {
    nest_app(dir, "static", "bias", WALLS)
}

pub(super) fn taking(app: &mut App, swap: BiasSwap, exit: BiasExit) {
    app.config.set_key(sel::BIAS_SWAP, json!(swap.as_key()));
    app.config.set_key(sel::BIAS_EXIT, json!(exit.as_key()));
    app.snap_layout();
}

fn classic(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>, Instant) {
    let (mut app, mut rx) = bias_app(dir);
    taking(&mut app, BiasSwap::Close, BiasExit::Retreat);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    (app, rx, now)
}

pub(super) fn settled(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>, Instant) {
    let (mut app, mut rx) = bias_app(dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    (app, rx, now)
}

pub(super) fn seams(app: &App) -> usize {
    let instances = app.scene.render.instances.iter();
    instances.filter(|inst| inst.params[BORDER_WIDTH] > 0.0).count()
}

fn desk(app: &App) -> Option<usize> {
    hit(app, CORNER)
}

pub(super) fn hit(app: &App, (x, y): (f32, f32)) -> Option<usize> {
    app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index)
}

pub(super) fn reach(app: &App) -> f32 {
    let bands = app.scene.render.hits.iter().filter(|hit| hit.skew != 0.0);
    bands.map(|hit| hit.cx).fold(f32::MAX, f32::min)
}

fn sharp_layers(app: &App) -> Vec<u32> {
    let instances = app.scene.render.instances.iter();
    let sharp = instances.filter(|inst| inst.misc[INSTANCE_FLAGS] & SHARP != 0);
    sharp.map(|inst| inst.quad_w[SHARP_LAYER] as u32).collect()
}

pub(super) fn inside(origin: BiasOrigin, depth: f32) -> (f32, f32) {
    let lines = Lines::new(SCREEN, ratio(0), origin);
    let mid = (lines.line(depth, 1.0) + lines.line(depth + 1.0, 1.0)) * 0.5;
    let [x, y] = lines.point(mid);
    (x, y)
}

pub(super) fn far(origin: BiasOrigin) -> (f32, f32) {
    let lines = Lines::new(SCREEN, ratio(0), origin);
    let [x, y] = lines.point(lines.full() * 0.5);
    (x, y)
}

pub(super) fn click(app: &mut App, (x, y): (f32, f32)) {
    let _ = update(app, Message::Click(x, y, MouseButton::Left));
}

#[test]
fn rest_shows_bands() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _rx, _) = settled(&dir);
    assert_eq!(seams(&app), BANDS);
    let mut layers = sharp_layers(&app);
    assert_eq!(layers.len(), BANDS + 1);
    layers.sort_unstable();
    layers.dedup();
    assert_eq!(layers.len(), BANDS + 1);
    assert!(app.scene.render.renderer.sharp_layers <= BIAS_SHARPEN.cap);
    assert_eq!(desk(&app), Some(0));
    assert!(!app.scene.is_animating());
}

#[test]
fn opens_from_corner() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = bias_app(&dir);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 1);
    assert_eq!(seams(&app), 0);
    let mut shown = 0;
    for _ in 0..frames_for(BIAS.nest.open) {
        tick_frames(&mut app, &mut now, 1);
        assert!(seams(&app) >= shown, "bands closed again");
        shown = seams(&app);
    }
    land(&mut app, &mut rx, &mut now);
    assert_eq!(seams(&app), BANDS);
}

#[test]
fn step_moves_once() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = settled(&dir);
    let _ = update(&mut app, Message::KeyNext);
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.current, 1);
    assert_eq!(desk(&app), Some(1));
    let _ = update(&mut app, Message::Wheel(-1.0));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.current, 2);
    assert_eq!(seams(&app), BANDS);
}

#[test]
fn ctrl_wheel_zooms() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = settled(&dir);
    let _ = update(&mut app, Message::SetMods(Mods::new(true, false, false)));
    let _ = update(&mut app, Message::Wheel(-1.0));
    let _ = update(&mut app, Message::Wheel(-1.0));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.current, 0);
    assert_eq!(seams(&app), 8);
    assert!(app.scene.zoom_bias(-1));
    assert!(!app.scene.zoom_bias(-1));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(seams(&app), 10);
    assert!(app.scene.zoom_bias(3));
    land(&mut app, &mut rx, &mut now);
    assert!(seams(&app) < BANDS);
    assert!(!app.scene.is_animating());
}

#[test]
fn zoom_keeps_first_line() {
    for level in BIAS.zoom[0]..=BIAS.zoom[1] {
        let lines = Lines::new(SCREEN, ratio(level), BiasOrigin::BottomRight);
        let held = Lines::new(SCREEN, ratio(0), BiasOrigin::BottomRight);
        assert_eq!(lines.line(1.0, 1.0), held.line(1.0, 1.0), "{level}");
    }
}

#[test]
fn peek_closes_bands() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = settled(&dir);
    space(&mut app, true);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert_eq!(seams(&app), 0);
    assert_eq!(desk(&app), Some(0));
    assert_eq!(app.scene.chrome_fade(), 0.0);
    assert!(!app.scene.is_animating(), "still animating");
    space(&mut app, false);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert_eq!(seams(&app), BANDS);
    assert!((app.scene.chrome_fade() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn apply_retreats() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = classic(&dir);
    let _ = update(&mut app, Message::ApplyCurrent);
    assert_eq!(app.scene.exit_state(), Exit::Windup);
    let mut widest = reach(&app);
    for _ in 0..frames_for(BIAS.apply.windup) {
        tick_frames(&mut app, &mut now, 1);
        assert!(reach(&app) >= widest, "bands reopened");
        assert_eq!(desk(&app), Some(0), "selection covered");
        widest = reach(&app);
    }
    assert_eq!(seams(&app), 0);
    assert_eq!(app.scene.chrome_fade(), 0.0);
    assert_eq!(app.scene.exit_state(), Exit::Hold);
}

#[test]
fn click_band_selects() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = settled(&dir);
    click(&mut app, inside(BiasOrigin::BottomRight, 2.0));
    assert_eq!(app.scene.current, 2);
    assert_eq!(app.scene.exit_state(), Exit::Idle);
    land(&mut app, &mut rx, &mut now);
    assert_eq!(desk(&app), Some(2));
    click(&mut app, CORNER);
    assert_eq!(app.scene.exit_state(), Exit::Windup);
}

pub(super) fn mixed(
    dir: &tempfile::TempDir,
    swap: BiasSwap,
) -> (App, UnboundedReceiver<Wake>, Instant) {
    let (mut app, mut rx) = bias_app(dir);
    taking(&mut app, swap, BiasExit::Retreat);
    edit_catalog(&mut app, |catalog| {
        for item in catalog.items.iter_mut().skip(1).step_by(2) {
            item.kind = crate::domain::library::catalog::WallpaperKind::Video;
        }
    });
    app.refilter();
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::KeyNext);
    land(&mut app, &mut rx, &mut now);
    (app, rx, now)
}

#[test]
fn filter_closes_then_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = mixed(&dir, BiasSwap::Close);
    assert_eq!(desk(&app), Some(1));
    let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_close / 3.0));
    assert!(seams(&app) > 0, "bands vanished at once");
    assert_eq!(desk(&app), None, "old selection kept");
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_close));
    assert_eq!(seams(&app), 0);
    assert_eq!(desk(&app), None, "old selection kept");
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_hold + BIAS.list_open));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(seams(&app), BANDS);
    assert_eq!(desk(&app), Some(app.scene.current));
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn search_holds_closed() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = classic(&dir);
    let _ = update(&mut app, Message::OpenTagCloud);
    assert!(app.scene.is_animating());
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_close));
    assert_eq!(seams(&app), 0);
    assert_eq!(desk(&app), Some(0));
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_open));
    assert_eq!(seams(&app), 0, "reopened while searching");
    let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
    let _ = update(&mut app, Message::KeyPressed(escape, keyboard::Modifiers::default(), None));
    assert!(!app.tags.cloud_open);
    tick_frames(&mut app, &mut now, frames_for(BIAS.list_hold + BIAS.list_open));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(seams(&app), BANDS);
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn mode_key_saved() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _rx) = bias_app(&dir);
    assert_eq!(app.config.display_mode(), "bias");
    assert_eq!(layout_params(&app.config).mode, Mode::Bias);
}
