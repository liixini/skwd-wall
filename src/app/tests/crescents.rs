use std::sync::Arc;

use futures_channel::mpsc::UnboundedReceiver;
use iced::keyboard::{Key, Modifiers, key::Named};
use image::{Rgba, RgbaImage};

use super::*;
use crate::app::scene::{Exit, PEEK};
use crate::contracts::daemon::{OutputStatus, OutputsResult};
use crate::contracts::media::MediaKind;
use crate::contracts::rendering::{INSTANCE_FLAGS, SHARP, SHARP_LAYER};
use crate::frontend::animation::{MS_PER_SECOND, MotionProfile};
use crate::frontend::scene::crescents::{CRESCENTS, CRESCENTS_SHARPEN};
use crate::frontend::scene::nest::RIPPLE;
use crate::infrastructure::mirror::tests::ShortDir;
use crate::infrastructure::mirror::{Miss, Picture};
use crate::infrastructure::observability::metrics::Metrics;
use crate::infrastructure::runtime::Wake;

const OUTPUT: &str = "DP-1";
const WALLS: usize = 8;
const REST: usize = 90;
const LATE: usize = 2;

fn status() -> OutputStatus {
    OutputStatus {
        name: OUTPUT.into(),
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        ..Default::default()
    }
}

fn crescents_app(dir: &tempfile::TempDir, kind: &str) -> (App, UnboundedReceiver<Wake>) {
    nest_app(dir, kind, "crescents", WALLS)
}

pub(super) fn nest_app(
    dir: &tempfile::TempDir,
    kind: &str,
    mode: &str,
    count: usize,
) -> (App, UnboundedReceiver<Wake>) {
    let mut app = test_app();
    let walls: Vec<Value> =
        (0..count).map(|at| wall(&format!("{at}.png"), kind, at as i64, 0)).collect();
    seed(&mut app, &walls);
    edit_catalog(&mut app, |catalog| {
        for (at, item) in catalog.items.iter_mut().enumerate() {
            let path = dir.path().join(format!("{at}.png"));
            let shade = (at * 30) as u8;
            RgbaImage::from_pixel(16, 8, Rgba([shade, 100, 50, 255])).save(&path).unwrap();
            item.path = path.to_string_lossy().into_owned();
            item.we_id.clone_from(&item.name);
            item.scene_clip = dir.path().join(format!("{at}.mp4")).to_string_lossy().into();
        }
    });
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
    app.runtime_state.picker_output = Some(OUTPUT.into());
    app.daemon.output_statuses = vec![status()];
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    (app, rx)
}

pub(super) fn land(app: &mut App, rx: &mut UnboundedReceiver<Wake>, now: &mut Instant) {
    tick_frames(app, now, REST);
    while app.scene.sharp_in_flight() {
        let wake = sharp_wake(rx);
        let _ = update(app, Message::Daemon(wake));
    }
    tick_frames(app, now, REST);
}

fn sharp_layers(app: &App) -> Vec<u32> {
    let instances = &app.scene.render.instances;
    let sharp = instances.iter().filter(|inst| inst.misc[INSTANCE_FLAGS] & SHARP != 0);
    sharp.map(|inst| inst.quad_w[SHARP_LAYER] as u32).collect()
}

#[test]
fn rest_sharpens_rings() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let picture = app.scene.sharp_loaded().expect("selection");
    assert_eq!(picture.size, [8, 4]);
    let mut layers = sharp_layers(&app);
    assert_eq!(layers.len(), CRESCENTS.rings + 1);
    layers.sort_unstable();
    layers.dedup();
    assert_eq!(layers.len(), CRESCENTS.rings + 1);
    assert!(!app.scene.is_animating());
    assert!(app.scene.sharp_due().is_none());
}

#[test]
fn step_keeps_layers() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::KeyNext);
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.current, 1);
    assert_eq!(sharp_layers(&app).len(), CRESCENTS.rings + 1);
    assert_eq!(app.scene.render.renderer.sharp_layers, CRESCENTS_SHARPEN.cap);
}

#[test]
fn rest_timer_not_frame() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    app.config.set_key(skwd_config::keys::selector::LIVE_PREVIEW, json!(false));
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    app.runtime_state.metrics = Metrics::new();
    let _ = update(&mut app, Message::KeyNext);
    let _ = (0..REST).find(|_| {
        tick_frames(&mut app, &mut now, 1);
        !app.animating()
    });
    let settled = app.runtime_state.last_tick.expect("settled");
    let due = app.scene.sharp_due().expect("rest timer");
    let rest = (due - settled).as_secs_f32() * MS_PER_SECOND;
    frame(&mut app, due, 1280.0, 720.0);
    assert_eq!(app.runtime_state.last_tick, Some(due));
    let slowest = app.runtime_state.metrics.slowest_ms();
    assert!(slowest < rest, "{slowest} of {rest} ms");
}

#[test]
fn clips_open_streams() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "we");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let tokens = app.scene.footage_tokens();
    assert!(!tokens.is_empty());
    assert!(tokens.len() <= CRESCENTS_SHARPEN.streams);
}

#[test]
fn opens_on_applied() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = crescents_app(&dir, "static");
    let store = 5;
    let path = app.library_session.library.catalog().items[store].path.clone();
    app.daemon.output_statuses = vec![OutputStatus { kind: MediaKind::Static, path, ..status() }];
    app.open_on_applied();
    assert_eq!(app.library_session.filtered[app.scene.current], store as u32);
}

fn covers_screen(app: &App) -> bool {
    let [width, height] = [app.scene.viewport.0, app.scene.viewport.1];
    app.scene.render.instances.iter().any(|inst| {
        let [cx, cy, hw, hh] = inst.rect;
        cx - hw <= 0.0 && cy - hh <= 0.0 && cx + hw >= width && cy + hh >= height
    })
}

fn waits_for_desktop(mode: &str) {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = nest_app(&dir, "static", mode, WALLS);
    let store = 5;
    let path = app.library_session.library.catalog().items[store].path.clone();
    app.daemon.output_statuses.clear();
    app.scene.reset_to_index(2, WALLS);
    app.scene.begin_open_fade();
    app.open_on_applied();
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 1);
    assert!(!covers_screen(&app), "{mode} before outputs");
    let applied = OutputStatus { kind: MediaKind::Static, path, ..status() };
    app.on_outputs(OutputsResult { outputs: vec![applied] });
    tick_frames(&mut app, &mut now, 1);
    assert_eq!(app.library_session.filtered[app.scene.current], store as u32);
    assert!(!covers_screen(&app), "{mode} after outputs");
}

#[test]
fn crescents_wait_outputs() {
    waits_for_desktop("crescents");
}

#[test]
fn bias_waits_outputs() {
    waits_for_desktop("bias");
}

#[test]
fn unknown_desktop_rests() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = crescents_app(&dir, "static");
    app.daemon.output_statuses.clear();
    app.scene.begin_open_fade();
    app.open_on_applied();
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, REST);
    assert!(covers_screen(&app));
}

#[test]
fn wheel_steps_once() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::Wheel(-1.0));
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.current, 1);
    assert_eq!(sharp_layers(&app).len(), CRESCENTS.rings + 1);
    assert!(!app.scene.is_animating());
}

#[test]
fn click_ring_selects() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let rings = crate::frontend::scene::crescents::Rings::new([1280.0, 720.0]);
    let inner = rings.disc(CRESCENTS.rings as f32).expect("inner");
    let [x, y] = inner.centre;
    let hit = app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index);
    assert_eq!(hit, Some(CRESCENTS.rings));
    let corner = app.scene.render.hits.iter().find(|hit| hit.contains(1.0, 1.0));
    assert_eq!(corner.map(|hit| hit.index), Some(0));
}

fn rings_shown(app: &App) -> Vec<f32> {
    app.scene.render.hits.iter().filter_map(|hit| hit.disc).collect()
}

fn selection_shown(app: &App) -> bool {
    app.scene.render.hits.iter().any(|hit| hit.disc.is_none() && hit.index == app.scene.current)
}

pub(super) fn frames_for(seconds: f32) -> usize {
    (seconds / FRAME_STEP.as_secs_f32()).ceil() as usize + LATE
}

pub(super) fn space(app: &mut App, down: bool) {
    let key = Key::Named(Named::Space);
    let message = if down {
        Message::KeyPressed(key, Modifiers::default(), None)
    } else {
        Message::KeyReleased(key)
    };
    let _ = update(app, message);
}

fn inward(app: &mut App) {
    app.config.set_key(skwd_config::keys::selector::CRESCENTS_EXIT, json!("inward"));
    app.snap_layout();
}

#[test]
fn apply_closes_rings() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    inward(&mut app);
    let mirror = ShortDir::new();
    app.runtime_state.mirror.dir = Some(mirror.path().to_path_buf());
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let current = app.scene.current;
    let _ = update(&mut app, Message::ApplyCurrent);
    assert_eq!(app.scene.exit_state(), Exit::Windup);
    let mut widest = f32::MAX;
    for _ in 0..frames_for(CRESCENTS.apply.windup) {
        tick_frames(&mut app, &mut now, 1);
        assert!(selection_shown(&app), "selection covered");
        let outer = rings_shown(&app).into_iter().fold(0.0, f32::max);
        assert!(outer <= widest, "rings reopened");
        widest = outer;
    }
    assert!(rings_shown(&app).is_empty(), "rings left");
    assert_eq!(app.scene.exit_state(), Exit::Hold);
    assert_eq!(app.scene.current, current);
    let id = app
        .daemon
        .pending
        .iter()
        .find(|(_, kind)| matches!(kind, Pending::LighthouseApply { .. }))
        .map(|(id, _)| *id)
        .expect("apply tracked");
    respond(&mut app, id, json!({}));
    tick_frames(&mut app, &mut now, 1);
    assert_eq!(app.scene.exit_state(), Exit::Hold, "reveal before proof");
    let feed = app.runtime_state.mirror.feed.as_ref().expect("feed").id();
    let picture = Picture { size: [2, 1], rgba: vec![9; 8], fourcc: u32::from_le_bytes(*b"AB24") };
    let _ = update(&mut app, Message::Daemon(Wake::Mirror(feed, Ok(Arc::new(picture)))));
    let reveal = MotionProfile::default()
        .override_tween(0.0, CRESCENTS.apply.reveal * MS_PER_SECOND)
        .duration_ms();
    tick_frames(&mut app, &mut now, frames_for(reveal / MS_PER_SECOND));
    assert!(matches!(app.scene.exit_state(), Exit::Done));
    assert!(app.scene.exit_bare());
    let hides = std::iter::from_fn(|| rx.try_recv().ok()).filter(|wake| matches!(wake, Wake::Hide));
    assert_eq!(hides.count(), 1);
}

#[test]
fn failed_apply_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    inward(&mut app);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::ApplyCurrent);
    tick_frames(&mut app, &mut now, frames_for(CRESCENTS.apply.windup));
    let _ = update(&mut app, Message::Daemon(Wake::Mirror(0, Err(Miss::TimedOut))));
    crate::app::helpers::lighthouse::unwind(&mut app);
    tick_frames(&mut app, &mut now, frames_for(CRESCENTS.apply.windup));
    assert_eq!(app.scene.exit_state(), Exit::Idle);
    assert_eq!(rings_shown(&app).len(), CRESCENTS.rings);
    assert!((app.scene.chrome_fade() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn peek_closes_rings() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    space(&mut app, true);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert!(rings_shown(&app).is_empty(), "rings left");
    assert!(selection_shown(&app));
    assert_eq!(app.scene.chrome_fade(), 0.0);
    assert!((app.scene.scene_peek() - 1.0).abs() < f32::EPSILON);
    assert!(!app.scene.is_animating(), "still animating");
    space(&mut app, false);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert_eq!(rings_shown(&app).len(), CRESCENTS.rings);
    assert!((app.scene.chrome_fade() - 1.0).abs() < f32::EPSILON);
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn peek_fades_slices() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    app.scene.viewport = (1280.0, 720.0);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, REST);
    space(&mut app, true);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert_eq!(app.scene.scene_peek(), 0.0);
    assert_eq!(app.scene.chrome_fade(), 0.0);
    space(&mut app, false);
    tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
    assert!((app.scene.scene_peek() - 1.0).abs() < f32::EPSILON);
    assert!(!app.scene.is_animating(), "still animating");
}

fn mixed_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>) {
    let (mut app, rx) = crescents_app(dir, "static");
    edit_catalog(&mut app, |catalog| {
        for item in catalog.items.iter_mut().skip(1).step_by(2) {
            item.kind = crate::domain::library::catalog::WallpaperKind::Video;
        }
    });
    app.refilter();
    (app, rx)
}

fn drawn(app: &App) -> Vec<f32> {
    let (vw, vh) = app.scene.viewport;
    let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
    let instances = app.scene.render.instances.iter().filter(|inst| inst.rect != screen);
    let mut radii: Vec<f32> = instances.map(|inst| inst.rect[2]).collect();
    radii.sort_by(f32::total_cmp);
    radii
}

fn continues(was: &[f32], next: &[f32]) {
    assert_eq!(was.len(), next.len(), "ring count");
    for (from, to) in was.iter().zip(next) {
        assert!((from - to).abs() < 1.0, "{from} -> {to}");
    }
}

#[test]
fn filter_ripples() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let before = drawn(&app);
    let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
    tick_frames(&mut app, &mut now, 1);
    continues(&before, &drawn(&app));
    assert!(app.scene.is_animating());
    tick_frames(&mut app, &mut now, frames_for(RIPPLE.time));
    assert_eq!(rings_shown(&app).len(), CRESCENTS.rings);
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn ripple_restarts_smoothly() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
    tick_frames(&mut app, &mut now, frames_for(RIPPLE.time * 0.5));
    let mid = drawn(&app);
    let _ = update(&mut app, Message::SetTypeFilter(String::new()));
    tick_frames(&mut app, &mut now, 1);
    continues(&mid, &drawn(&app));
    tick_frames(&mut app, &mut now, frames_for(RIPPLE.time));
    assert_eq!(drawn(&app).len(), CRESCENTS.rings);
    land(&mut app, &mut rx, &mut now);
    assert!(!app.scene.is_animating(), "still animating");
}

fn chrome_at(app: &App) -> (usize, iced::Rectangle, iced::Rectangle) {
    let (vw, vh) = app.scene.viewport;
    let (model, bar) = crate::app::view::filter_bar_target(app, vw, vh);
    let context = crate::app::view::layout::LayoutContext::current(app, (vw, vh));
    (model.items.len(), bar, crate::app::view::tag_cloud_bounds(app, &context, None))
}

#[test]
fn nests_share_chrome() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = crescents_app(&dir, "static");
    app.tags.cloud_open = true;
    let _ = update(&mut app, Message::SetViewMode(String::from("hand")));
    let hand = chrome_at(&app);
    for mode in ["crescents", "bias"] {
        let _ = update(&mut app, Message::SetViewMode(mode.into()));
        assert_eq!(chrome_at(&app), hand, "{mode}");
        let (vw, vh) = app.scene.viewport;
        assert!(crate::app::view::filter_bar_footprint(&app, vw, vh).2 > 0.0, "{mode}");
    }
}

#[test]
fn nests_follow_style() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = crescents_app(&dir, "static");
    for (mode, key) in [
        ("crescents", skwd_config::keys::filter_bar::STYLE_CRESCENTS),
        ("bias", skwd_config::keys::filter_bar::STYLE_BIAS),
    ] {
        let _ = update(&mut app, Message::SetViewMode(mode.into()));
        app.config.set_key(key, json!("hex"));
        let (vw, vh) = app.scene.viewport;
        let geometry = crate::app::view::filter_bar_target(&app, vw, vh);
        let (bar, _) = crate::app::view::filter_bar_program(&app, vw, vh, geometry);
        assert_eq!(bar.visual_style, crate::frontend::ui::BarVisualStyle::Hex, "{mode}");
    }
}

#[test]
fn nests_bar_hides() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    for mode in ["crescents", "bias"] {
        let _ = update(&mut app, Message::SetViewMode(mode.into()));
        land(&mut app, &mut rx, &mut now);
        app.chrome.filter_bar_reveal.snap(1.0);
        assert!(crate::app::view::filter_bar_mounted(&app), "{mode}");
        app.chrome.filter_bar_reveal.snap(0.0);
        assert!(!crate::app::view::filter_bar_mounted(&app), "{mode}");
    }
}

#[test]
fn leaving_releases_sharp() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = crescents_app(&dir, "static");
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    assert!(app.runtime_state.shelf.bytes() > 0);
    assert!(app.runtime_state.sharp.is_some());
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    tick_frames(&mut app, &mut now, 1);
    assert_eq!(app.runtime_state.shelf.bytes(), 0);
    assert!(app.runtime_state.sharp.is_none());
    assert!(app.scene.render.renderer.sharp.is_empty());
}
