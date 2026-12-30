use futures_channel::mpsc::UnboundedReceiver;

use super::*;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::settings::keys::selector as sel;
use crate::frontend::scene::bias::{BIAS, BiasExit, BiasOrigin, BiasSwap, TAKES};
use crate::infrastructure::runtime::Wake;

const OUT: &str = "SKWD_BIAS_OUT";
pub(super) const FILES: &str = "SKWD_BIAS_FILES";
pub(super) const OUTPUT: &str = "DP-1";
pub(super) const SCREEN: (f32, f32) = (1280.0, 720.0);
const REST: usize = 90;
const MID: f32 = 0.5;
const RETREAT: f32 = 0.4;
const SWAPS: [(BiasSwap, f32); 4] = [
    (BiasSwap::Close, BIAS.list_close),
    (BiasSwap::Sweep, TAKES.sweep),
    (BiasSwap::Relay, TAKES.relay),
    (BiasSwap::Ripple, TAKES.ripple),
];
const EXITS: [BiasExit; 3] = [BiasExit::Retreat, BiasExit::Cascade, BiasExit::Pass];
const ORIGINS: [(BiasOrigin, &str); 8] = [
    (BiasOrigin::BottomRight, "corner"),
    (BiasOrigin::BottomLeft, "corner"),
    (BiasOrigin::TopLeft, "corner"),
    (BiasOrigin::TopRight, "corner"),
    (BiasOrigin::Right, "side"),
    (BiasOrigin::Left, "side"),
    (BiasOrigin::Top, "side"),
    (BiasOrigin::Bottom, "side"),
];

pub(super) fn library(list: &str, size: (f32, f32)) -> (App, UnboundedReceiver<Wake>) {
    let rows: Vec<Vec<&str>> = list.lines().map(|line| line.split('\t').collect()).collect();
    let mut app = test_app();
    let walls: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(at, row)| wall(row[1], "static", at as i64, -(at as i64)))
        .collect();
    seed(&mut app, &walls);
    edit_catalog(&mut app, |catalog| {
        for (item, row) in catalog.items.iter_mut().zip(&rows) {
            item.path = row[0].into();
            item.width = size.0 as i64;
            item.height = size.1 as i64;
        }
    });
    app.refilter();
    app.scene.viewport = size;
    app.runtime_state.picker_output = Some(OUTPUT.into());
    app.daemon.output_statuses = vec![OutputStatus {
        name: OUTPUT.into(),
        width: size.0 as i32,
        height: size.1 as i32,
        logical_width: size.0 as i32,
        logical_height: size.1 as i32,
        ..Default::default()
    }];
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

fn shoot(app: &mut App, out: &str, name: &str) {
    std::sync::Arc::make_mut(&mut app.scene.render).vis = 1.0;
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let path = format!("{out}/{name}.png");
    let app = &*app;
    crate::frontend::headless::capture(size, crate::frontend::ui::UI_FONT, &path, || {
        crate::app::view::view_single(app)
    });
}

fn opened(list: &str, mode: &str) -> (App, UnboundedReceiver<Wake>, Instant) {
    let (mut app, mut rx) = library(list, SCREEN);
    let _ = update(&mut app, Message::SetViewMode(mode.into()));
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    (app, rx, now)
}

fn keyed(list: &str, pairs: &[(&str, &str)]) -> (App, UnboundedReceiver<Wake>, Instant) {
    let (mut app, mut rx) = library(list, SCREEN);
    for (key, value) in pairs {
        app.config.set_key(key, json!(value));
    }
    let _ = update(&mut app, Message::SetViewMode(String::from("bias")));
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    (app, rx, now)
}

fn frames(seconds: f32) -> usize {
    (seconds / FRAME_STEP.as_secs_f32()).round() as usize
}

#[test]
#[ignore = "manual offscreen render of Bias"]
fn render_bias() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    let gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, _rx, _) = opened(&list, "crescents");
    shoot(&mut app, &out, "phase-a-crescents");
    drop(gpu);
    let gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let classic = [(sel::BIAS_SWAP, BiasSwap::Close.as_key())];
    let (mut app, mut rx, mut now) = keyed(&list, &classic);
    shoot(&mut app, &out, "phase-a-rest");
    let _ = update(&mut app, Message::KeyNext);
    tick_frames(&mut app, &mut now, frames(BIAS.nest.open * MID * MID));
    shoot(&mut app, &out, "phase-a-mid-step");
    land(&mut app, &mut rx, &mut now);
    for _ in BIAS.zoom[0]..0 {
        app.scene.zoom_bias(-1);
    }
    land(&mut app, &mut rx, &mut now);
    shoot(&mut app, &out, "phase-a-zoom-out");
    app.scene.peek(true);
    tick_frames(&mut app, &mut now, frames(crate::app::scene::PEEK.seconds) + 1);
    shoot(&mut app, &out, "phase-a-peek");
    app.scene.peek(false);
    land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::OpenTagCloud);
    tick_frames(&mut app, &mut now, frames(BIAS.list_close * MID));
    shoot(&mut app, &out, "phase-a-search-closing");
    drop(gpu);
    let gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, _rx, mut now) = keyed(&list, &[(sel::BIAS_EXIT, BiasExit::Retreat.as_key())]);
    let _ = update(&mut app, Message::ApplyCurrent);
    tick_frames(&mut app, &mut now, frames(BIAS.apply.windup * RETREAT));
    shoot(&mut app, &out, "phase-a-mid-apply");
    drop(gpu);
    for (swap, time) in SWAPS {
        let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
        let (mut app, mut rx, mut now) = keyed(&list, &[(sel::BIAS_SWAP, swap.as_key())]);
        edit_catalog(&mut app, |catalog| {
            for item in catalog.items.iter_mut().skip(1).step_by(2) {
                item.kind = crate::domain::library::catalog::WallpaperKind::Video;
            }
        });
        app.refilter();
        let _ = update(&mut app, Message::KeyNext);
        land(&mut app, &mut rx, &mut now);
        let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
        tick_frames(&mut app, &mut now, frames(time * RETREAT));
        shoot(&mut app, &out, &format!("phase-b-{}", swap.as_key()));
    }
    for exit in EXITS {
        let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
        let (mut app, _rx, mut now) = keyed(&list, &[(sel::BIAS_EXIT, exit.as_key())]);
        let _ = update(&mut app, Message::ApplyCurrent);
        tick_frames(&mut app, &mut now, frames(BIAS.apply.windup * RETREAT));
        shoot(&mut app, &out, &format!("phase-c-{}", exit.as_key()));
    }
    for (origin, kind) in ORIGINS {
        let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
        let (mut app, _rx, _) = keyed(&list, &[(sel::BIAS_ORIGIN, origin.as_key())]);
        shoot(&mut app, &out, &format!("phase-{kind}-{}", origin.as_key()));
    }
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, _rx, _) = opened(&list, "lighthouse");
    shoot(&mut app, &out, "phase-lighthouse");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, _rx, mut now) = opened(&list, "crescents");
    app.scene.peek(true);
    tick_frames(&mut app, &mut now, frames(crate::app::scene::PEEK.seconds) + 1);
    shoot(&mut app, &out, "swatch-peek-after");
}

const PROBE: &str = "SKWD_OPEN_OUT";
const OPEN_FRAMES: usize = 75;
const CAPTURED: [usize; 9] = [0, 1, 2, 4, 8, 12, 20, 40, 74];

fn desk(app: &App) -> String {
    let (vw, vh) = app.scene.viewport;
    let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
    let render = &app.scene.render.renderer;
    let pane = render.instances.iter().find(|inst| inst.rect == screen);
    pane.map_or_else(
        || String::from("no desktop pane"),
        |inst| {
            let flags = inst.misc[crate::contracts::rendering::INSTANCE_FLAGS];
            let sharp = flags & crate::contracts::rendering::SHARP != 0;
            let stand = flags & crate::contracts::rendering::STAND_IN != 0;
            let blur = inst.flip[crate::contracts::rendering::BLUR];
            format!("source={} sharp={sharp} stand_in={stand} blur={blur}", inst.misc[0])
        },
    )
}

#[test]
#[ignore = "manual opening probe of the fullscreen modes"]
fn opening_probe() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([PROBE, FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    let applied = list.lines().nth(3).and_then(|line| line.split('\t').next()).expect("row");
    let mut log = String::new();
    for mode in ["lighthouse", "crescents", "bias"] {
        let (mut app, mut rx) = library(&list, SCREEN);
        app.daemon.output_statuses[0].path = applied.into();
        app.config.set_key(sel::DISPLAY_MODE, json!(mode));
        app.apply_layout();
        app.scene.begin_open_fade();
        app.open_on_applied();
        let mut now = Instant::now();
        let mut kept = Vec::new();
        for at in 0..OPEN_FRAMES {
            while let Ok(wake) = rx.try_recv() {
                let _ = update(&mut app, Message::Daemon(wake));
            }
            tick_frames(&mut app, &mut now, 1);
            std::thread::sleep(FRAME_STEP);
            let line = format!(
                "{mode} frame={at} current={} vis={:.3} {}\n",
                app.scene.current,
                app.scene.render.renderer.vis,
                desk(&app)
            );
            log.push_str(&line);
            if CAPTURED.contains(&at) {
                kept.push((at, app.scene.render.clone()));
            }
        }
        let gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
        for (at, render) in kept {
            app.scene.render = render;
            let size = iced::Size::new(SCREEN.0, SCREEN.1);
            let path = format!("{out}/{mode}-{at:02}.png");
            let app = &app;
            crate::frontend::headless::capture(size, crate::frontend::ui::UI_FONT, &path, || {
                crate::app::view::view_single(app)
            });
        }
        drop(gpu);
    }
    std::fs::write(format!("{out}/opening.log"), log).expect("log");
}
