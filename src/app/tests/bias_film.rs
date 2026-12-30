use std::fmt::Write as _;
use std::path::PathBuf;

use futures_channel::mpsc::UnboundedReceiver;
use iced::keyboard::{Key, Modifiers, key::Named};

use super::bias_render::{FILES, SCREEN, land, library};
use super::*;
use crate::contracts::rendering::{INSTANCE_FLAGS, SHARP};
use crate::contracts::settings::keys::selector as sel;
use crate::infrastructure::runtime::Wake;

const FILM: &str = "SKWD_FILM_OUT";
const PERF: &str = "SKWD_PERF_OUT";
const PERF_MODE: &str = "SKWD_PERF_MODE";
const PERF_SIZE: &str = "SKWD_PERF_SIZE";
const PERF_RUNS: &str = "SKWD_PERF_RUNS";
const APPLIED: usize = 3;
const STEP: usize = 2;
const HOLD: f32 = 0.1;
const OPEN: f32 = 1.2;
const SWAP: f32 = 1.5;
const EXIT: f32 = 1.0;
const PEEK: f32 = 0.6;
const PHASE: usize = 60;
const SETTLE: usize = 90;
const SHARP_WAIT: Duration = Duration::from_secs(10);

struct Reel {
    dir: PathBuf,
    shot: usize,
}

impl Reel {
    fn new(out: &str, name: &str) -> Self {
        let dir = PathBuf::from(out).join(name);
        std::fs::create_dir_all(&dir).expect("reel dir");
        Self { dir, shot: 0 }
    }

    fn roll(
        &mut self,
        app: &mut App,
        rx: &mut UnboundedReceiver<Wake>,
        now: &mut Instant,
        film: (f32, bool),
    ) {
        let (seconds, pump) = film;
        let shots = (seconds / FRAME_STEP.as_secs_f32()).round() as usize / STEP;
        let mut shown = false;
        for _ in 0..shots {
            while pump && let Ok(wake) = rx.try_recv() {
                let _ = update(app, Message::Daemon(wake));
            }
            tick_frames(app, now, STEP);
            let path = self.dir.join(format!("frame-{:04}.png", self.shot));
            let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
            let app = &*app;
            shown |= crate::frontend::headless::film(
                size,
                crate::frontend::ui::UI_FONT,
                &path.to_string_lossy(),
                || crate::app::view::view_single(app),
            );
            self.shot += 1;
        }
        assert!(shown, "{} is blank", self.dir.display());
    }
}

fn opening(list: &str, pairs: &[(&str, &str)]) -> (App, UnboundedReceiver<Wake>) {
    let (mut app, rx) = library(list, SCREEN);
    let applied = app.library_session.library.catalog().items[APPLIED].path.clone();
    app.daemon.output_statuses[0].path = applied;
    for (key, value) in pairs {
        app.config.set_key(key, json!(value));
    }
    app.apply_layout();
    app.scene.begin_open_fade();
    app.open_on_applied();
    (app, rx)
}

fn mixed(app: &mut App) {
    edit_catalog(app, |catalog| {
        for (at, item) in catalog.items.iter_mut().enumerate() {
            item.hue = (at % 2) as i64;
        }
    });
    app.refilter();
}

fn pick(app: &mut App) {
    let applied = APPLIED as u32;
    let filtered = &app.library_session.filtered;
    let at = filtered.iter().position(|&store| store == applied).expect("applied listed");
    let count = filtered.len();
    app.scene.set_current(at, count);
}

fn narrow(app: &mut App) {
    let _ = update(app, Message::SetColorFilter(0));
}

fn space(app: &mut App, down: bool) {
    let key = Key::Named(Named::Space);
    let message = if down {
        Message::KeyPressed(key, Modifiers::default(), None)
    } else {
        Message::KeyReleased(key)
    };
    let _ = update(app, message);
}

fn opened_reel(
    out: &str,
    list: &str,
    name: &str,
    pairs: &[(&str, &str)],
    then: impl FnOnce(&mut App),
) {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut rx) = opening(list, pairs);
    let mut now = Instant::now();
    let mut reel = Reel::new(out, name);
    reel.roll(&mut app, &mut rx, &mut now, (HOLD, false));
    reel.roll(&mut app, &mut rx, &mut now, (OPEN, true));
    then(&mut app);
    reel.roll(&mut app, &mut rx, &mut now, (PEEK, true));
}

fn settled_reel(
    out: &str,
    list: &str,
    name: &str,
    pairs: &[(&str, &str)],
    act: impl FnOnce(&mut App),
    seconds: f32,
) {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut rx) = opening(list, pairs);
    let mut now = Instant::now();
    mixed(&mut app);
    land(&mut app, &mut rx, &mut now);
    pick(&mut app);
    land(&mut app, &mut rx, &mut now);
    let mut reel = Reel::new(out, name);
    reel.roll(&mut app, &mut rx, &mut now, (HOLD, true));
    act(&mut app);
    reel.roll(&mut app, &mut rx, &mut now, (seconds, true));
}

#[test]
#[ignore = "manual frame sequences of the fullscreen modes"]
fn film_modes() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([FILM, FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    for mode in ["lighthouse", "crescents", "bias"] {
        opened_reel(&out, &list, &format!("open-{mode}"), &[(sel::DISPLAY_MODE, mode)], |_| {});
    }
    for swap in ["close", "sweep", "relay", "ripple"] {
        let pairs = [(sel::DISPLAY_MODE, "bias"), (sel::BIAS_SWAP, swap)];
        settled_reel(&out, &list, &format!("swap-{swap}"), &pairs, narrow, SWAP);
    }
    for exit in ["retreat", "cascade", "pass"] {
        let pairs = [(sel::DISPLAY_MODE, "bias"), (sel::BIAS_EXIT, exit)];
        let apply = |app: &mut App| {
            let _ = update(app, Message::ApplyCurrent);
        };
        settled_reel(&out, &list, &format!("exit-{exit}"), &pairs, apply, EXIT);
    }
    for origin in ["top-right", "right"] {
        let pairs = [(sel::DISPLAY_MODE, "bias"), (sel::BIAS_ORIGIN, origin)];
        let step = |app: &mut App| {
            let _ = update(app, Message::KeyNext);
        };
        opened_reel(&out, &list, &format!("origin-{origin}"), &pairs, step);
    }
    let peek = |app: &mut App| space(app, true);
    let pairs = [(sel::DISPLAY_MODE, "bias")];
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut rx) = opening(&list, &pairs);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let mut reel = Reel::new(&out, "peek");
    reel.roll(&mut app, &mut rx, &mut now, (HOLD, true));
    peek(&mut app);
    reel.roll(&mut app, &mut rx, &mut now, (PEEK, true));
    space(&mut app, false);
    reel.roll(&mut app, &mut rx, &mut now, (PEEK, true));
}

fn timed(app: &mut App, size: (f32, f32), log: &mut String, phase: &str, frames: usize) {
    for _ in 0..frames {
        let started = Instant::now();
        run_frames(app, 1);
        let cpu = started.elapsed().as_secs_f64() * 1e3;
        let started = Instant::now();
        let app = &*app;
        let screen = iced::Size::new(size.0, size.1);
        let _ = crate::frontend::headless::render(
            screen,
            crate::frontend::ui::UI_FONT,
            (1, iced::mouse::Cursor::Unavailable),
            iced::Color::TRANSPARENT,
            || crate::app::view::view_single(app),
        );
        let gpu = started.elapsed().as_secs_f64() * 1e3;
        let _ = writeln!(log, "{phase} cpu_ms={cpu:.3} render_ms={gpu:.3}");
    }
}

fn settle(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    run_frames(app, SETTLE);
    let started = Instant::now();
    while app.scene.sharp_in_flight() {
        assert!(started.elapsed() < SHARP_WAIT, "sharp never landed");
        while let Ok(wake) = rx.try_recv() {
            let _ = update(app, Message::Daemon(wake));
        }
        std::thread::sleep(FRAME_STEP);
    }
    run_frames(app, SETTLE);
}

fn rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("status");
    let line = status.lines().find(|line| line.starts_with("VmRSS:")).expect("rss");
    line.split_whitespace().nth(1).and_then(|kib| kib.parse().ok()).expect("kib")
}

fn desktop_sharp(app: &App) -> bool {
    let (vw, vh) = app.scene.viewport;
    let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
    let instances = app.scene.render.renderer.instances.iter();
    instances.filter(|inst| inst.rect == screen).any(|inst| inst.misc[INSTANCE_FLAGS] & SHARP != 0)
}

fn sharp_size(app: &App) -> [u32; 2] {
    let sharp = &app.scene.render.renderer.sharp;
    sharp.first().map_or([0, 0], |(_, picture)| picture.size)
}

#[test]
#[ignore = "manual performance probe of the fullscreen modes"]
fn perf_modes() {
    let names = [PERF, FILES, PERF_MODE, PERF_SIZE, PERF_RUNS];
    let [out, files, mode, size, runs] = crate::infrastructure::tool_env::tool_env(names);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    let (width, height) = size.split_once('x').expect("WxH");
    let size: (f32, f32) = (width.parse().expect("width"), height.parse().expect("height"));
    let runs: usize = runs.parse().expect("runs");
    let mut log = String::new();
    for run in 0..runs {
        let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
        let (mut app, mut rx) = library(&list, size);
        mixed(&mut app);
        pick(&mut app);
        let applied = app.library_session.library.catalog().items[APPLIED].path.clone();
        app.daemon.output_statuses[0].path = applied;
        app.config.set_key(sel::DISPLAY_MODE, json!(mode));
        let started = Instant::now();
        app.apply_layout();
        app.scene.begin_open_fade();
        app.open_on_applied();
        run_frames(&mut app, 1);
        let first = started.elapsed().as_secs_f64() * 1e3;
        while !desktop_sharp(&app) {
            assert!(started.elapsed() < SHARP_WAIT, "no sharp desktop");
            while let Ok(wake) = rx.try_recv() {
                let _ = update(&mut app, Message::Daemon(wake));
            }
            run_frames(&mut app, 1);
        }
        let sharp = started.elapsed().as_secs_f64() * 1e3;
        settle(&mut app, &mut rx);
        timed(&mut app, size, &mut log, "rest", PHASE);
        let layers = app.scene.render.renderer.sharp_layers;
        let texture = sharp_size(&app);
        let rss = rss_kib();
        let _ = update(&mut app, Message::KeyNext);
        settle(&mut app, &mut rx);
        narrow(&mut app);
        timed(&mut app, size, &mut log, "swap", PHASE);
        let swap_layers = app.scene.render.renderer.sharp_layers;
        let _ = update(&mut app, Message::ApplyCurrent);
        timed(&mut app, size, &mut log, "exit", PHASE);
        let bytes = u64::from(layers) * u64::from(texture[0]) * u64::from(texture[1]) * 4;
        let _ = writeln!(
            log,
            "run={run} mode={mode} size={}x{} open_first_ms={first:.3} open_sharp_ms={sharp:.3} rss_kib={rss} sharp_layers={layers} swap_layers={swap_layers} sharp_texture={}x{} sharp_bytes={bytes}",
            size.0, size.1, texture[0], texture[1]
        );
    }
    let path = format!("{out}/perf-{mode}-{}x{}.log", size.0, size.1);
    std::fs::write(path, log).expect("perf log");
}
