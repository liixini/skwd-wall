use super::*;
use crate::frontend::arrange::Object;
use crate::frontend::settings::{self, Control, scrub_bounds};
use skwd_config::keys::{general, motion, selector, system, video_preview as video};
use std::hash::{Hash, Hasher};

const OPENING: usize = 30;
const MOVES: usize = 24;
const TURN: usize = 130;
const SWAP: usize = 30;
const LIBRARY: usize = 40;
const WAIT_MS: u64 = 1500;

const UNSEEN: [&str; 10] = [
    settings::PREMADE_KEY,
    settings::SAVED_KEY,
    system::MONITOR,
    general::UI_SCALE,
    selector::SHOW_TYPE_BADGES,
    video::ENABLED,
    video::DELAY_MS,
    selector::LIVE_PREVIEW,
    motion::FAST_MS,
    motion::SLOW_MS,
];

const ON: [&str; 4] = [
    selector::SLICE_WOBBLE,
    selector::HAND_BACKDROP,
    selector::DEPTH_SELECTION_FRAME,
    selector::FRAME_ENABLED,
];
const FRAMED: [(&str, f64); 4] = [
    (selector::FRAME_X, 10.0),
    (selector::FRAME_Y, 10.0),
    (selector::FRAME_WIDTH, 60.0),
    (selector::FRAME_HEIGHT, 60.0),
];

fn shelved(mode: Mode) -> App {
    let mut app = test_app();
    app.runtime_state.clock.pin(app.input.last_activity);
    app.scene.viewport = (1920.0, 1080.0);
    let walls: Vec<Value> = (0..LIBRARY)
        .map(|at| {
            let kind = if at % 2 == 0 { "static" } else { "video" };
            let mut item = wall(&format!("w{at}.png"), kind, (at * 9) as i64, at as i64);
            item["path"] = json!(format!("/walls/w{at}"));
            item
        })
        .collect();
    seed(&mut app, &walls);
    app.config.set_key(selector::DISPLAY_MODE, json!(mode.as_key()));
    for path in ON {
        app.config.set_key(path, json!(true));
    }
    for (path, value) in FRAMED {
        app.config.set_key(path, json!(value));
    }
    app.apply_layout();
    app
}

fn note(app: &App, seen: &mut std::hash::DefaultHasher) {
    let render = &app.scene.render;
    format!("{:?}", render.instances).hash(seen);
    format!("{:?}", render.chrome).hash(seen);
    if let Some(back) = &render.back {
        let flips = crate::frontend::scene::card_flip_phases(
            back.progress,
            back.animate_flip_shader,
            back.animate_flip_back,
        );
        let plain = crate::frontend::scene::BackPanel {
            animate_flip_shader: false,
            animate_flip_back: false,
            ..back.clone()
        };
        format!("{plain:?}").hash(seen);
        if back.coordinated_flip {
            format!("{flips:?}").hash(seen);
        }
    }
    format!("{:?}", render.sandy).hash(seen);
    format!("{:?}{:?}", render.clip, render.transition).hash(seen);
    app.scene.chrome_open_fade().to_bits().hash(seen);
}

fn played(app: &mut App) -> u64 {
    let mut seen = std::hash::DefaultHasher::new();
    let mut run = |app: &mut App, frames| {
        for _ in 0..frames {
            run_frames(app, 1);
            note(app, &mut seen);
        }
    };
    app.scene.replay_opening();
    run(app, OPENING);
    for _ in 0..3 {
        let _ = update(app, Message::KeyNext);
        run(app, MOVES);
    }
    let _ = update(app, Message::MouseMoved(1240.0, 500.0));
    run(app, MOVES);
    let _ = update(app, Message::KeyFlip);
    run(app, TURN);
    let _ = update(app, Message::KeyFlip);
    run(app, TURN);
    let _ = update(app, Message::SetTypeFilter(String::from("video")));
    run(app, SWAP);
    seen.finish()
}

fn other(app: &App, control: &Control) -> Option<(String, Vec<Value>)> {
    match control {
        Control::Toggle { path, value } => Some((path.clone(), vec![json!(!value)])),
        Control::Number { path, .. } => {
            let (min, max, step) = scrub_bounds(path);
            let now = app.config.num_path(path);
            let ends = [min, max, now + 10.0 * step].map(|value| value.clamp(min, max));
            Some((
                path.clone(),
                ends.into_iter().filter(|end| *end != now).map(|end| json!(end)).collect(),
            ))
        }
        Control::Dropdown { path, options, current, .. }
        | Control::Chips { path, options, current, .. } => {
            let rest = options.iter().filter(|(key, _)| key != current);
            Some((path.clone(), rest.map(|(key, _)| json!(key)).collect()))
        }
        _ => None,
    }
}

fn listed(app: &App, path: &str) -> bool {
    let cards = settings::STUDIO_PAGES[Object::Picker.page()](&app.place_source());
    cards.iter().flat_map(|card| &card.settings).any(|row| row.row.control.path() == Some(path))
}

#[test]
fn badges_follow_chrome() {
    for mode in Mode::ALL {
        let mut app = shelved(mode);
        app.scene.replay_opening();
        run_frames(&mut app, OPENING * 4);
        let shelf = app.library_session.filtered.len();
        app.scene.select_collection(app.scene.current, shelf);
        run_frames(&mut app, OPENING * 4);
        let drawn = app.scene.render.chrome.iter().any(|item| item.opacity > 0.5);
        assert_eq!(listed(&app, selector::SHOW_TYPE_BADGES), drawn, "{mode:?}");
    }
}

struct Preview {
    waited: bool,
    played: bool,
}

fn previewed(mode: Mode, enabled: bool) -> Preview {
    let mut app = shelved(mode);
    app.scene.set_preview_config(enabled, WAIT_MS, app.config.video_preview_fps());
    let mut preview = Preview { waited: false, played: false };
    for _ in 0..3 {
        let _ = update(&mut app, Message::KeyNext);
        for _ in 0..TURN * 2 {
            run_frames(&mut app, 1);
            preview.waited |= app.scene.preview_deadline().is_some();
            preview.played |= !app.scene.footage_tokens().is_empty();
        }
    }
    preview
}

#[test]
fn preview_rows_act() {
    for mode in Mode::ALL {
        let app = shelved(mode);
        assert!(listed(&app, video::ENABLED) && listed(&app, video::DELAY_MS), "{mode:?}");
        if mode.fullscreen() {
            continue;
        }
        let [on, off] = [true, false].map(|enabled| previewed(mode, enabled));
        assert!(on.played && on.waited, "{mode:?}");
        assert!(!off.played && !off.waited, "{mode:?}");
    }
}

type Choices = Vec<(String, Vec<Value>)>;

fn choices(mode: Mode) -> Choices {
    let app = shelved(mode);
    let cards = settings::STUDIO_PAGES[Object::Picker.page()](&app.place_source());
    let shown = cards.into_iter().flat_map(|card| card.settings);
    shown
        .filter(|setting| setting.reason.is_none())
        .filter_map(|setting| other(&app, &setting.row.control))
        .filter(|(path, _)| !UNSEEN.contains(&path.as_str()))
        .collect()
}

fn acting(mode: Mode, rows: &Choices) -> Vec<String> {
    let still = played(&mut shelved(mode));
    assert_eq!(still, played(&mut shelved(mode)), "steady run");
    let acts = |path: &str, value: &Value| {
        let mut app = shelved(mode);
        app.config.set_key(path, value.clone());
        app.apply_layout();
        played(&mut app) != still
    };
    let live = rows.iter().filter(|(path, values)| values.iter().any(|value| acts(path, value)));
    live.map(|(path, _)| path.clone()).collect()
}

fn wrong(mode: Mode, shown: &Choices, shared: &Choices) -> Vec<String> {
    let app = shelved(mode);
    let mut rows = shared.clone();
    for row in &mut rows {
        if let Some(own) = shown.iter().find(|(path, _)| *path == row.0) {
            row.1.clone_from(&own.1);
        }
    }
    rows.retain(|(path, _)| !listed(&app, path) || shown.iter().any(|(key, _)| key == path));
    let live = acting(mode, &rows);
    let paths = rows.iter().map(|(path, _)| path);
    let odd = paths.filter(|path| live.contains(path) != listed(&app, path));
    odd.map(|path| format!("{mode:?} {path} listed {}", listed(&app, path))).collect()
}

#[test]
fn shared_rows_act() {
    let shown = Mode::ALL.map(|mode| (mode, choices(mode)));
    let homes = |path: &str| {
        shown.iter().filter(|(_, rows)| rows.iter().any(|(key, _)| key == path)).count()
    };
    let mut shared = Choices::new();
    for row in shown.iter().flat_map(|(_, rows)| rows) {
        if homes(&row.0) > 1 && !shared.iter().any(|(path, _)| *path == row.0) {
            shared.push(row.clone());
        }
    }
    let odd: Vec<String> = std::thread::scope(|scope| {
        let runs = shown.each_ref().map(|(mode, rows)| scope.spawn(|| wrong(*mode, rows, &shared)));
        runs.into_iter().flat_map(|run| run.join().expect("mode")).collect()
    });
    assert!(odd.is_empty(), "{odd:#?}");
}
