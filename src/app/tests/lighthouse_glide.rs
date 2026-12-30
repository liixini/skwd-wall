use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;

use super::*;
use crate::contracts::picker::LighthouseScroll;
use crate::frontend::scene::glide::{BACKLOG, SPEED_CAP};

const SETTLE_FRAMES: usize = 90;
const HOLD_FRAMES: usize = 40;
const FEELS: [&str; 3] = ["silk", "coast", "cog"];
const SLOW_MOTION: f32 = 2.0;
const REST_LIMIT: usize = 600;
const SLOW_SWIPES: usize = 10;
const SLOW_SWIPE: f32 = 0.01;
const RIP_FRAMES: usize = 10;
const RIP_PER_FRAME: usize = 6;
const RIP_MARGIN: usize = 40;
const RIP_WALLS: i64 = 200;
const RIP_NOTCH: f32 = 1.0;
const FRAME_SECS: f32 = 0.016;

fn dial(scroll: Option<&str>) -> (App, Instant) {
    dial_of(scroll, 12)
}

fn dial_of(scroll: Option<&str>, count: i64) -> (App, Instant) {
    let mut app = test_app();
    let walls: Vec<Value> =
        (0..count).map(|idx| wall(&format!("w{idx:02}.png"), "static", idx, 0)).collect();
    seed(&mut app, &walls);
    app.scene.viewport = (1280.0, 720.0);
    if let Some(scroll) = scroll {
        app.config.save_key(skwd_config::keys::selector::LIGHTHOUSE_SCROLL, json!(scroll));
    }
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    let mut now = Instant::now();
    app.runtime_state.clock.pin(now);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    (app, now)
}

fn arrow(app: &mut App) {
    let _ = update(
        app,
        Message::KeyPressed(keyboard::Key::Named(Named::ArrowRight), Modifiers::default(), None),
    );
}

fn release(app: &mut App) {
    let _ = update(app, Message::KeyReleased(keyboard::Key::Named(Named::ArrowRight)));
}

fn applied(app: &App) -> Option<String> {
    drain_calls(app)
        .into_iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_APPLY)
        .and_then(|(_, params)| params["path"].as_str().map(str::to_owned))
}

fn path_at(app: &App, filtered: usize) -> String {
    let store = app.library_session.filtered[filtered] as usize;
    app.library_session.library.catalog().items[store].path.clone()
}

fn frames_to_rest(app: &mut App, now: &mut Instant) -> usize {
    let mut frames = 0;
    while app.scene.is_animating() && frames < REST_LIMIT {
        tick_frames(app, now, 1);
        frames += 1;
    }
    frames
}

#[test]
fn defaults_to_silk() {
    let (app, _) = dial(None);
    assert_eq!(app.config.lighthouse_scroll(), LighthouseScroll::Silk);
    assert!(app.scene.lighthouse_glides());
}

#[test]
fn key_glides_over() {
    let (mut app, mut now) = dial(None);
    let _ = update(&mut app, Message::KeyNext);
    assert_eq!(app.scene.current, 0);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert_eq!(app.scene.current, 1);
    assert!(!app.scene.is_animating());
}

#[test]
fn swipe_moves_fraction() {
    let (mut app, mut now) = dial(Some("coast"));
    for _ in 0..4 {
        let _ = update(&mut app, Message::Swipe(-0.1));
        tick_frames(&mut app, &mut now, 1);
    }
    assert_eq!(app.scene.current, 0);
    assert!(app.scene.lighthouse_dial().unwrap().scroll > 0.5 + 0.3);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!(!app.scene.is_animating());
}

#[test]
fn lift_lands_sooner() {
    for feel in FEELS {
        let mut frames = Vec::new();
        for lift in [true, false] {
            let (mut app, mut now) = dial(Some(feel));
            for _ in 0..SLOW_SWIPES {
                let _ = update(&mut app, Message::Swipe(-SLOW_SWIPE));
                tick_frames(&mut app, &mut now, 1);
            }
            if lift {
                let _ = update(&mut app, Message::Lift);
            }
            frames.push(frames_to_rest(&mut app, &mut now));
        }
        assert!(frames[0] < frames[1], "{feel} {frames:?}");
    }
}

#[test]
fn stray_lift_stays_idle() {
    let (mut app, _) = dial(None);
    let _ = update(&mut app, Message::Lift);
    assert!(!app.scene.is_animating());
    assert_eq!(app.scene.current, 0);
}

#[test]
fn lift_ignored_elsewhere() {
    let (mut app, _) = dial(Some("steps"));
    let _ = update(&mut app, Message::Swipe(-0.6));
    let _ = update(&mut app, Message::Lift);
    let _ = update(&mut app, Message::Swipe(-0.6));
    assert_eq!(app.scene.current, 1);
    for mode in ["slices", "hex", "grid", "sandy"] {
        let (mut app, mut now) = dial(None);
        let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        let current = app.scene.current;
        let _ = update(&mut app, Message::Lift);
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        assert_eq!(app.scene.current, current, "{mode}");
    }
}

#[test]
fn steps_swipe_accumulates() {
    let (mut app, _) = dial(Some("steps"));
    assert!(!app.scene.lighthouse_glides());
    let _ = update(&mut app, Message::Swipe(-0.6));
    assert_eq!(app.scene.current, 0);
    let _ = update(&mut app, Message::Swipe(-0.6));
    assert_eq!(app.scene.current, 1);
}

#[test]
fn release_ends_hold() {
    let (mut app, mut now) = dial(Some("silk"));
    arrow(&mut app);
    for _ in 0..6 {
        arrow(&mut app);
        tick_frames(&mut app, &mut now, 4);
    }
    assert!(app.input.steer.is_some());
    let _ = update(&mut app, Message::KeyReleased(keyboard::Key::Named(Named::ArrowRight)));
    assert!(app.input.steer.is_none());
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!((4..9).contains(&app.scene.current), "{}", app.scene.current);
    assert!(!app.scene.is_animating());
}

#[test]
fn unfocus_ends_hold() {
    let (mut app, mut now) = dial(Some("cog"));
    arrow(&mut app);
    arrow(&mut app);
    let _ = update(&mut app, Message::WindowUnfocused);
    assert!(app.input.steer.is_none());
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!(!app.scene.is_animating());
}

#[test]
fn glide_arms_theme() {
    let (mut app, mut now) = dial(None);
    app.theme.armed = false;
    let _ = update(&mut app, Message::KeyNext);
    assert!(!app.theme.armed);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert_eq!(app.scene.current, 1);
    assert!(app.theme.armed);
}

#[test]
fn apply_takes_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        drain_calls(&app);
        let _ = update(&mut app, Message::KeyNext);
        let _ = update(&mut app, Message::ApplyCurrent);
        assert_eq!(app.scene.current, 1, "{feel}");
        assert_eq!(applied(&app), Some(path_at(&app, 1)), "{feel}");
    }
}

#[test]
fn ipc_pick_takes_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        drain_calls(&app);
        for command in ["nav right", "nav right", "pick"] {
            let wake = crate::infrastructure::runtime::Wake::Command(command.to_string());
            let _ = update(&mut app, Message::Daemon(wake));
        }
        assert_eq!(app.scene.current, 2, "{feel}");
        assert_eq!(applied(&app), Some(path_at(&app, 2)), "{feel}");
    }
}

fn key_at(app: &App, filtered: usize) -> String {
    let store = app.library_session.filtered[filtered] as usize;
    app.library_session.library.catalog().items[store].key.clone()
}

fn command(app: &mut App, text: &str) {
    let wake = crate::infrastructure::runtime::Wake::Command(text.to_string());
    let _ = update(app, Message::Daemon(wake));
}

#[test]
fn favourite_takes_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        drain_calls(&app);
        let _ = update(&mut app, Message::KeyNext);
        let _ = update(&mut app, Message::KeyFavourite);
        let calls = drain_calls(&app);
        let favourited = calls.iter().find(|(method, _)| method == "wall.set_favourite");
        let key = favourited.and_then(|(_, params)| params["key"].as_str());
        assert_eq!(key, Some(key_at(&app, 1).as_str()), "{feel}");
    }
}

#[test]
fn state_reports_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        let _ = update(&mut app, Message::KeyNext);
        let state: Value = crate::app::update::ui_state_json(&app).parse().unwrap();
        assert_eq!(state["current"], 1, "{feel}");
        assert_eq!(state["selection"], key_at(&app, 1), "{feel}");
    }
}

#[test]
fn ipc_current_takes_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        command(&mut app, "demo begin");
        command(&mut app, "tag-mode begin");
        let next = app.scene.current + 1;
        let _ = update(&mut app, Message::KeyNext);
        command(&mut app, "tag-select current");
        let picked = app.library_session.filtered[next];
        assert_eq!(app.tags.select.iter().copied().collect::<Vec<_>>(), [picked], "{feel}");
    }
}

#[test]
fn scale_slows_glide() {
    for feel in FEELS {
        let (mut plain, mut plain_now) = dial(Some(feel));
        let (mut slow, mut slow_now) = dial(Some(feel));
        for (app, now) in [(&mut plain, &mut plain_now), (&mut slow, &mut slow_now)] {
            let _ = update(app, Message::KeyNext);
            tick_frames(app, now, 1);
        }
        slow.scene.set_motion_scale(SLOW_MOTION);
        let quick = frames_to_rest(&mut plain, &mut plain_now);
        let long = frames_to_rest(&mut slow, &mut slow_now);
        assert_eq!((plain.scene.current, slow.scene.current), (1, 1), "{feel}");
        assert!(long as f32 >= quick as f32 * 1.8, "{feel} {quick} {long}");
    }
}

#[test]
fn filter_mid_glide() {
    for feel in FEELS {
        let (mut app, mut now) = dial(Some(feel));
        arrow(&mut app);
        for frame in 0..HOLD_FRAMES {
            arrow(&mut app);
            let sort = if frame % 2 == 0 { "date" } else { "color" };
            app.change_filters(|filters| filters.sort = String::from(sort));
            tick_frames(&mut app, &mut now, 1);
            assert!(app.scene.current < app.library_session.filtered.len(), "{feel}");
        }
        app.change_filters(|filters| filters.kind = String::from("video"));
        tick_frames(&mut app, &mut now, 2);
        app.change_filters(|filters| filters.kind = String::new());
        release(&mut app);
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        assert!(!app.scene.is_animating(), "{feel}");
        assert!(app.scene.current < app.library_session.filtered.len(), "{feel}");
    }
}

#[test]
fn unfocus_ends_lost_release() {
    for feel in FEELS {
        let (mut app, mut now) = dial(Some(feel));
        arrow(&mut app);
        for _ in 0..HOLD_FRAMES {
            arrow(&mut app);
            tick_frames(&mut app, &mut now, 1);
        }
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        assert!(app.scene.is_animating(), "{feel}");
        let _ = update(&mut app, Message::WindowUnfocused);
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        assert!(!app.scene.is_animating(), "{feel}");
        release(&mut app);
        assert!(!app.scene.is_animating(), "{feel}");
    }
}

#[test]
fn close_saves_target() {
    for feel in FEELS {
        let (mut app, _) = dial(Some(feel));
        app.config.set_key(skwd_config::keys::selector::START_POSITION, json!("browsing"));
        let _ = update(&mut app, Message::KeyNext);
        assert_eq!(app.scene.current, 0, "{feel}");
        app.save_browse_position();
        let saved = skwd_config::get(
            app.config.state.root(),
            skwd_config::keys::selector::LAST_BROWSE_POSITION,
        )
        .unwrap();
        let store = app.library_session.filtered[1] as usize;
        let key = &app.library_session.library.catalog().items[store].key;
        assert_eq!(saved["selection"].as_str(), Some(key.as_str()), "{feel}");
    }
}

fn rip(feel: &str) -> (f32, usize) {
    let (mut app, mut now) = dial_of(Some(feel), RIP_WALLS);
    for _ in 0..RIP_FRAMES {
        for _ in 0..RIP_PER_FRAME {
            let _ = update(&mut app, Message::Wheel(-1.0));
        }
        tick_frames(&mut app, &mut now, 1);
    }
    (app.scene.glide_owed(), frames_to_rest(&mut app, &mut now))
}

#[test]
fn rip_rests_in_backlog() {
    let limit = (BACKLOG / SPEED_CAP / FRAME_SECS) as usize + RIP_MARGIN;
    for feel in FEELS {
        let (owed, frames) = rip(feel);
        assert!(owed <= BACKLOG + RIP_NOTCH, "{feel} {owed}");
        assert!(frames <= limit, "{feel} {frames} of {limit}");
    }
}

#[test]
fn wheel_after_glide_lands() {
    let (mut app, mut now) = dial(Some("coast"));
    let _ = update(&mut app, Message::KeyNext);
    tick_frames(&mut app, &mut now, 5);
    let _ = update(&mut app, Message::Wheel(-1.0));
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!(!app.scene.is_animating());
    assert_eq!(app.scene.current, 2);
}
