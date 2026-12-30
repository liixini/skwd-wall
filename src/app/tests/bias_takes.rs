use super::bias::{
    BANDS, CORNER, bias_app, click, far, hit, inside, mixed, reach, seams, settled, taking,
};
use super::crescents::{frames_for, land, space};
use super::*;
use crate::app::scene::PEEK;
use crate::contracts::rendering::BORDER_WIDTH;
use crate::contracts::settings::keys::selector as sel;
use crate::frontend::scene::bias::{BIAS, BiasExit, BiasOrigin, BiasSwap, Lines, TAKES, ratio};

const STATIC: &str = "static";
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

fn front(app: &App) -> Option<f32> {
    let current = app.scene.current;
    let mut hits = app.scene.render.hits.iter();
    hits.find(|hit| hit.index == current && hit.skew != 0.0).map(|hit| hit.cx)
}

fn band(app: &App) -> Option<f32> {
    let mut hits = app.scene.render.hits.iter();
    hits.find(|hit| hit.index == 1 && hit.skew != 0.0).map(|hit| hit.cx)
}

fn lines_only(app: &App) -> usize {
    let instances = app.scene.render.instances.iter();
    let bare = instances.filter(|inst| inst.misc[0] == 0 && inst.fill[3] == 0.0);
    bare.filter(|inst| inst.params[BORDER_WIDTH] > 0.0).count()
}

fn filtered(app: &mut App, kind: &str) {
    let _ = update(app, Message::SetTypeFilter(kind.into()));
}

#[test]
fn sweep_front_travels() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = mixed(&dir, BiasSwap::Sweep);
    filtered(&mut app, STATIC);
    let mut fronts = Vec::new();
    for _ in 0..frames_for(TAKES.sweep) {
        tick_frames(&mut app, &mut now, 1);
        fronts.extend(front(&app));
    }
    assert!(fronts.len() > 2, "no sweep");
    assert!(fronts.windows(2).all(|pair| pair[1] <= pair[0]), "front turned back");
    land(&mut app, &mut rx, &mut now);
    assert_eq!(front(&app), None);
    assert_eq!(seams(&app), BANDS);
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn relay_wipes_strips() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = mixed(&dir, BiasSwap::Relay);
    filtered(&mut app, STATIC);
    tick_frames(&mut app, &mut now, frames_for(TAKES.relay * 0.5));
    assert!(lines_only(&app) > 0, "no relay seams");
    land(&mut app, &mut rx, &mut now);
    assert_eq!(lines_only(&app), 0);
    assert_eq!(seams(&app), BANDS);
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn ripple_never_empties() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, mut now) = mixed(&dir, BiasSwap::Ripple);
    filtered(&mut app, STATIC);
    for _ in 0..frames_for(TAKES.ripple) {
        tick_frames(&mut app, &mut now, 1);
        assert!(seams(&app) > 0, "bands closed");
    }
    land(&mut app, &mut rx, &mut now);
    let lines = Lines::new([1280.0, 720.0], ratio(0), BiasOrigin::BottomRight);
    assert_eq!(seams(&app), lines.total(app.library_session.filtered.len()));
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn swaps_survive_interruptions() {
    for swap in [BiasSwap::Sweep, BiasSwap::Relay, BiasSwap::Ripple] {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx, mut now) = mixed(&dir, swap);
        filtered(&mut app, STATIC);
        tick_frames(&mut app, &mut now, frames_for(TAKES.settle));
        filtered(&mut app, "");
        tick_frames(&mut app, &mut now, frames_for(TAKES.settle));
        let _ = update(&mut app, Message::KeyNext);
        space(&mut app, true);
        tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
        assert_eq!(seams(&app), 0, "{swap:?}");
        space(&mut app, false);
        land(&mut app, &mut rx, &mut now);
        assert!(seams(&app) >= BANDS - 1, "{swap:?}");
        assert_eq!(hit(&app, far(BiasOrigin::BottomRight)), Some(app.scene.current));
        assert!(!app.scene.is_animating(), "{swap:?}");
    }
}

#[test]
fn cascade_narrow_first() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = settled(&dir);
    taking(&mut app, BiasSwap::Sweep, BiasExit::Cascade);
    tick_frames(&mut app, &mut now, 1);
    let widest = reach(&app);
    let _ = update(&mut app, Message::ApplyCurrent);
    tick_frames(&mut app, &mut now, frames_for(BIAS.apply.windup * TAKES.cascade * 0.5));
    assert!((reach(&app) - widest).abs() < 0.5, "wide band left early");
    assert!(seams(&app) < BANDS, "narrow bands stayed");
    tick_frames(&mut app, &mut now, frames_for(BIAS.apply.windup));
    assert_eq!(seams(&app), 0);
}

#[test]
fn pass_runs_out() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx, mut now) = settled(&dir);
    taking(&mut app, BiasSwap::Sweep, BiasExit::Pass);
    tick_frames(&mut app, &mut now, 1);
    let _ = update(&mut app, Message::ApplyCurrent);
    let mut last = band(&app).expect("first band");
    for _ in 0..frames_for(BIAS.apply.windup) {
        tick_frames(&mut app, &mut now, 1);
        let Some(cx) = band(&app) else { break };
        assert!(cx <= last, "bands came back");
        last = cx;
    }
    tick_frames(&mut app, &mut now, frames_for(BIAS.apply.windup));
    assert_eq!(seams(&app), 0);
    assert_eq!(hit(&app, far(BiasOrigin::BottomRight)), Some(0));
}

fn resting(origin: BiasOrigin, count: usize) -> usize {
    let lines = Lines::new([1280.0, 720.0], ratio(0), origin);
    let shown = (1..count).take_while(|&depth| !lines.ends(lines.line(depth as f32, 1.0), true));
    shown.count()
}

#[test]
fn every_origin_works() {
    for origin in ORIGINS {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = bias_app(&dir);
        app.config.set_key(sel::BIAS_ORIGIN, json!(origin.as_key()));
        app.snap_layout();
        let mut now = Instant::now();
        tick_frames(&mut app, &mut now, 1);
        assert_eq!(seams(&app), 0, "{origin:?} opening");
        land(&mut app, &mut rx, &mut now);
        let count = app.library_session.filtered.len();
        assert_eq!(seams(&app), resting(origin, count), "{origin:?}");
        assert_eq!(hit(&app, far(origin)), Some(0), "{origin:?}");
        click(&mut app, inside(origin, 2.0));
        assert_eq!(app.scene.current, 2, "{origin:?}");
        land(&mut app, &mut rx, &mut now);
        space(&mut app, true);
        tick_frames(&mut app, &mut now, frames_for(PEEK.seconds));
        assert_eq!(seams(&app), 0, "{origin:?} peek");
    }
}

#[test]
fn every_origin_exits() {
    for origin in ORIGINS {
        for exit in [BiasExit::Retreat, BiasExit::Cascade, BiasExit::Pass] {
            let dir = tempfile::tempdir().unwrap();
            let (mut app, _rx, mut now) = settled(&dir);
            app.config.set_key(sel::BIAS_ORIGIN, json!(origin.as_key()));
            taking(&mut app, BiasSwap::Sweep, exit);
            tick_frames(&mut app, &mut now, 1);
            let _ = update(&mut app, Message::ApplyCurrent);
            tick_frames(&mut app, &mut now, frames_for(BIAS.apply.windup) + 2);
            assert_eq!(seams(&app), 0, "{origin:?} {exit:?}");
            assert_eq!(hit(&app, far(origin)), Some(0), "{origin:?} {exit:?}");
        }
    }
}

#[test]
fn takes_saved() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = bias_app(&dir);
    assert_eq!(app.config.bias_swap(), BiasSwap::Sweep);
    assert_eq!(app.config.bias_exit(), BiasExit::Home);
    assert_eq!(app.config.bias_origin(), BiasOrigin::BottomRight);
    app.config.set_key(sel::BIAS_ORIGIN, json!("top"));
    assert_eq!(app.config.bias_origin(), BiasOrigin::Top);
    taking(&mut app, BiasSwap::Relay, BiasExit::Cascade);
    assert_eq!(app.config.bias_swap(), BiasSwap::Relay);
    assert_eq!(app.config.bias_exit(), BiasExit::Cascade);
    app.config.set_key(sel::BIAS_SWAP, json!("unknown"));
    assert_eq!(app.config.bias_swap(), BiasSwap::Sweep);
}

fn desk_pane(app: &App) -> Option<&crate::contracts::rendering::InstanceRaw> {
    let (vw, vh) = app.scene.viewport;
    let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
    app.scene.render.instances.iter().find(|inst| inst.rect == screen)
}

#[test]
fn opens_on_desktop() {
    use crate::contracts::rendering::{INSTANCE_FLAGS, SHARP};
    for mode in ["crescents", "bias"] {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = super::crescents::nest_app(&dir, STATIC, mode, 24);
        let applied = 3;
        let path = app.library_session.library.catalog().items[applied].path.clone();
        app.daemon.output_statuses[0].path = path;
        app.scene.begin_open_fade();
        app.open_on_applied();
        let mut now = Instant::now();
        for _ in 0..frames_for(BIAS.nest.open) {
            tick_frames(&mut app, &mut now, 1);
            let pane = desk_pane(&app);
            let flags = pane.map(|inst| inst.misc[INSTANCE_FLAGS]);
            assert!(flags.is_none_or(|flags| flags & SHARP != 0), "{mode} covered the desktop");
            assert_eq!(hit(&app, CORNER), Some(0), "{mode}");
        }
        land(&mut app, &mut rx, &mut now);
        let flags = desk_pane(&app).map(|inst| inst.misc[INSTANCE_FLAGS]);
        assert!(flags.is_some_and(|flags| flags & SHARP != 0), "{mode} still bare");
    }
}
