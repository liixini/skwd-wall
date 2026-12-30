use super::bias::{BANDS, bias_app, hit, settled, taking};
use super::crescents::{land, nest_app};
use super::*;
use crate::contracts::rendering::{BORDER_WIDTH, HOLE, HOLE_RADIUS, INSTANCE_FLAGS};
use crate::contracts::settings::keys::selector as sel;
use crate::frontend::scene::bias::{BiasExit, BiasOrigin, BiasSwap, Lines, ratio};
use crate::frontend::scene::handover::HANDOVER;

const ORIGINS: [BiasOrigin; 8] = [
    BiasOrigin::BottomRight,
    BiasOrigin::BottomLeft,
    BiasOrigin::TopLeft,
    BiasOrigin::TopRight,
    BiasOrigin::Right,
    BiasOrigin::Left,
    BiasOrigin::Top,
    BiasOrigin::Bottom,
];
const CLOSE: f32 = 0.05;
const BESIDE: f32 = 6.0;

fn rounds(app: &App) -> Vec<f32> {
    app.scene.render.hits.iter().filter_map(|hit| hit.disc).collect()
}

fn holes(app: &App) -> Vec<f32> {
    let holed =
        |inst: &&crate::contracts::rendering::InstanceRaw| inst.misc[INSTANCE_FLAGS] & HOLE != 0;
    let instances = app.scene.render.instances.iter().filter(holed);
    instances.map(|inst| inst.quad_l[HOLE_RADIUS]).collect()
}

#[test]
fn crescents_open_outward() {
    let design = [
        (8, 16.510, &[203.40, 131.82][..]),
        (16, 102.537, &[263.80, 170.96][..]),
        (24, 224.102, &[][..]),
    ];
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = nest_app(&dir, "static", "crescents", 8);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::ApplyCurrent);
    let mut done = 0;
    for (frame, hole, rings) in design {
        tick_frames(&mut app, &mut now, frame - done);
        done = frame;
        let cut = holes(&app);
        assert!(!cut.is_empty(), "no hole at {frame}");
        assert!(cut.iter().all(|radius| (radius - hole).abs() < CLOSE), "{frame}: {cut:?}");
        let shown = rounds(&app);
        for want in rings {
            assert!(shown.iter().any(|got| (got - want).abs() < CLOSE), "{frame}: {shown:?}");
        }
    }
    tick_frames(&mut app, &mut now, 10);
    assert!(app.scene.exit_bare());
    assert!(app.scene.render.instances.is_empty(), "scene left");
}

fn edge(origin: BiasOrigin, run: f32) -> (f32, f32) {
    let lines = Lines::new([1280.0, 720.0], ratio(0), origin);
    let [x, y] = lines.point(lines.out() + run);
    (x, y)
}

#[test]
fn bias_bares_corner() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = settled(&dir);
    let _ = update(&mut app, Message::ApplyCurrent);
    let mut done = 0;
    for (frame, run) in [(8, 45.656), (16, 365.249), (24, 1131.594)] {
        tick_frames(&mut app, &mut now, frame - done);
        done = frame;
        let origin = BiasOrigin::BottomRight;
        assert_eq!(hit(&app, edge(origin, run - BESIDE)), None, "{frame}");
        assert!(hit(&app, edge(origin, run + BESIDE)).is_some(), "{frame}");
    }
    tick_frames(&mut app, &mut now, 8);
    assert!(app.scene.exit_bare());
    assert!(app.scene.render.instances.is_empty(), "scene left");
}

#[test]
fn bias_leaves_every_origin() {
    for origin in ORIGINS {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = bias_app(&dir);
        app.config.set_key(sel::BIAS_ORIGIN, json!(origin.as_key()));
        taking(&mut app, BiasSwap::Sweep, BiasExit::Home);
        let mut now = Instant::now();
        land(&mut app, &mut rx, &mut now);
        let _ = update(&mut app, Message::ApplyCurrent);
        tick_frames(&mut app, &mut now, 16);
        let run = Lines::new([1280.0, 720.0], ratio(0), origin).extent() * 1.02 * 0.243_90;
        assert_eq!(hit(&app, edge(origin, run - BESIDE)), None, "{origin:?}");
        assert!(hit(&app, edge(origin, run + BESIDE)).is_some(), "{origin:?}");
        tick_frames(&mut app, &mut now, 15);
        assert!(app.scene.render.instances.is_empty(), "{origin:?}");
    }
}

#[test]
fn nests_stand_for_picture() {
    let frames = (HANDOVER.picker.windup / FRAME_STEP.as_secs_f32()).ceil() as usize;
    for mode in ["crescents", "bias"] {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = nest_app(&dir, "static", mode, 24);
        app.config.set_key(sel::CRESCENTS_EXIT, json!("picker"));
        app.config.set_key(sel::BIAS_EXIT, json!("picker"));
        app.snap_layout();
        app.runtime_state.mirror.dir = Some(dir.path().to_path_buf());
        let mut now = Instant::now();
        land(&mut app, &mut rx, &mut now);
        let rects = |app: &App| -> Vec<[f32; 4]> {
            app.scene.render.instances.iter().map(|inst| inst.rect).collect()
        };
        let before = rects(&app);
        let _ = update(&mut app, Message::ApplyCurrent);
        tick_frames(&mut app, &mut now, frames / 2);
        let fade = app.scene.chrome_fade();
        assert!((0.4..0.6).contains(&fade), "{mode} {fade}");
        tick_frames(&mut app, &mut now, frames);
        assert_eq!(rects(&app), before, "{mode}");
        assert_eq!(app.scene.chrome_fade(), 0.0, "{mode}");
        assert!(!app.scene.exit_bare(), "{mode}");
    }
}

#[test]
fn bands_keep_seams() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = settled(&dir);
    let _ = update(&mut app, Message::ApplyCurrent);
    tick_frames(&mut app, &mut now, 1);
    let lined = app.scene.render.instances.iter().filter(|inst| inst.params[BORDER_WIDTH] > 0.0);
    assert_eq!(lined.count(), BANDS + 1);
}
