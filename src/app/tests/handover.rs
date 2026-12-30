use std::path::PathBuf;

use futures_channel::mpsc::UnboundedReceiver;
use iced::advanced::clipboard::Null;
use iced_runtime::user_interface::{Cache, State, UserInterface};

use super::lighthouse_exit::{OUTPUT, Rig, mirror_calls, rig};
use super::*;
use crate::app::TOAST_MS;
use crate::app::scene::{APPLY_GIVE_UP, Exit};
use crate::contracts::daemon::{NO_TRANSITION, OutputStatus};
use crate::contracts::rendering::Frame;
use crate::frontend::scene::handover::HANDOVER;
use crate::infrastructure::runtime::Wake;
use skwd_config::keys::{display, general, paper, selector, transition, we_render};
use wall_proto::transitions::{Plan, Played, Reason};
use wall_proto::{ev, rpc};

const AHEAD: Duration = Duration::from_millis(400);
const PORTRAIT_FRAMES: usize = 40;
const TOAST_SPAN: Duration = Duration::from_millis(TOAST_MS as u64);

fn taking(close: bool, exit: &str) -> Rig {
    let mut rig = rig(close, "static");
    rig.app.config.set_key(selector::LIGHTHOUSE_EXIT, json!(exit));
    rig.app.snap_layout();
    drain_calls(&rig.app);
    rig
}

fn frames_in(seconds: f32) -> usize {
    (seconds / FRAME_STEP.as_secs_f32()).ceil() as usize
}

fn lead() -> usize {
    frames_in(HANDOVER.lighthouse.windup)
}

pub(super) fn applies(app: &App) -> Vec<Value> {
    let calls = drain_calls(app).into_iter();
    calls.filter(|(method, _)| method == rpc::WALL_APPLY).map(|(_, params)| params).collect()
}

pub(super) fn tracked(app: &App) -> u64 {
    let mut pending = app.daemon.pending.iter();
    let own = pending.find(|(_, kind)| matches!(kind, Pending::LighthouseApply { .. }));
    *own.expect("apply tracked").0
}

pub(super) fn start(app: &mut App, id: u64, ahead: Duration) {
    let at_ms = paper_control::monotonic_ms() + ahead.as_millis() as u64;
    let token = apply_token(app, id);
    app.on_event(
        ev::TRANSITION_START,
        &json!({"request_id": id, "apply_token": token, "at_ms": at_ms}),
    );
}

fn fail(rig: &mut Rig, id: u64) {
    reject_with_code(&mut rig.app, id, -1, "renderer crashed");
}

fn pick(rig: &mut Rig) {
    let _ = update(&mut rig.app, Message::ApplyCurrent);
}

pub(super) fn develop(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    let develop = app.scene.shutter.release().expect("shutter pressed");
    develop(Some(Frame { size: [2, 1], stride: 8, bgra: false, texels: &[9; 8] }));
    let wake = std::iter::from_fn(|| rx.try_recv().ok())
        .find(|wake| matches!(wake, Wake::Portrait(..)))
        .expect("portrait wake");
    let _ = update(app, Message::Daemon(wake));
}

fn shot(rig: &mut Rig) -> (u64, PathBuf) {
    pick(rig);
    rig.frames(1);
    develop(&mut rig.app, &mut rig.rx);
    let path = rig.app.runtime_state.mirror.portrait.as_ref().expect("portrait").path().to_owned();
    (tracked(&rig.app), path)
}

#[test]
fn home_sends_start() {
    let mut rig = taking(false, "home");
    let before = paper_control::monotonic_ms();
    rig.apply();
    let after = paper_control::monotonic_ms();
    let sent = applies(&rig.app);
    assert_eq!(sent.len(), 1);
    let at = sent[0]["transition_at_ms"].as_u64().expect("start");
    assert!((before + 460..=after + 460).contains(&at), "{at} from {before}");
    assert!(sent[0].get(NO_TRANSITION).is_none());
    assert!(sent[0].get("transition_from").is_none());
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
}

#[test]
fn home_bares_desktop() {
    let mut rig = taking(false, "home");
    let id = rig.apply();
    rig.frames(lead() - 1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
    assert!(!rig.app.scene.exit_bare());
    rig.frames(1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    assert!(rig.app.scene.exit_bare());
    assert!(rig.app.scene.render.instances.is_empty(), "scene left");
    assert_eq!(rig.hides(), 0);
    start(&mut rig.app, id, Duration::ZERO);
    rig.frames(1);
    assert_eq!(rig.hides(), 1);
    assert!(mirror_calls(&drain_calls(&rig.app)).is_empty());
    respond(&mut rig.app, id, json!({}));
    rig.frames(2);
    assert_eq!(rig.hides(), 0);
}

#[test]
fn start_hides_at_once() {
    for ahead in [Duration::ZERO, AHEAD] {
        let mut rig = taking(false, "home");
        let id = rig.apply();
        rig.frames(lead());
        assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
        rig.app.preview_resources.render_loop_active = true;
        start(&mut rig.app, id, ahead);
        assert_eq!(rig.hides(), 1, "{ahead:?}");
        rig.frames(2);
        assert_eq!(rig.hides(), 0, "{ahead:?}");
    }
}

#[test]
fn early_start_closes_fully() {
    let mut rig = taking(false, "home");
    let id = rig.apply();
    start(&mut rig.app, id, Duration::ZERO);
    rig.frames(lead() - 1);
    assert_eq!(rig.hides(), 0);
    rig.frames(3);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn reply_ends_silent_apply() {
    for exit in ["home", "picker"] {
        let mut rig = taking(false, exit);
        pick(&mut rig);
        rig.frames(1);
        if exit == "picker" {
            develop(&mut rig.app, &mut rig.rx);
        }
        let id = tracked(&rig.app);
        rig.frames(lead());
        assert_eq!(rig.hides(), 0, "{exit}");
        respond(&mut rig.app, id, json!({}));
        rig.frames(2);
        awaited(&mut rig.rx, |wake| matches!(wake, Wake::Hide));
        assert!(rig.app.runtime_state.mirror.portrait.is_none(), "{exit}");
    }
}

#[test]
fn foreign_start_ignored() {
    let mut rig = taking(false, "home");
    let id = rig.apply();
    rig.frames(lead());
    let own = apply_token(&rig.app, id);
    let at_ms = paper_control::monotonic_ms();
    for (request, token) in [(id, "other"), (id + 1, own.as_str())] {
        rig.app.on_event(
            ev::TRANSITION_START,
            &json!({"request_id": request, "apply_token": token, "at_ms": at_ms}),
        );
    }
    rig.app.on_event(ev::TRANSITION_START, &json!({"request_id": id, "at_ms": at_ms}));
    rig.frames(3);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
}

#[test]
fn failure_returns_picker() {
    for (exit, waited) in [("home", lead() - 1), ("picker", lead())] {
        let mut rig = taking(false, exit);
        pick(&mut rig);
        rig.frames(1);
        if exit == "picker" {
            develop(&mut rig.app, &mut rig.rx);
        }
        let id = tracked(&rig.app);
        rig.frames(waited - 1);
        fail(&mut rig, id);
        assert_eq!(rig.app.scene.exit_state(), Exit::Unwind, "{exit}");
        assert!(!rig.app.scene.exit_bare(), "{exit}");
        rig.frames(lead() + 2);
        assert!(!rig.app.scene.exiting(), "{exit}");
        assert_eq!(rig.app.scene.chrome_fade(), 1.0, "{exit}");
        assert!(!rig.app.scene.render.instances.is_empty(), "{exit}");
        assert!(rig.app.runtime_state.mirror.portrait.is_none(), "{exit}");
        assert!(!rig.app.runtime_state.input_released, "{exit}");
        rig.steps_on();
        assert_eq!(rig.hides(), 0, "{exit}");
    }
}

fn bared() -> (Rig, u64) {
    let mut rig = taking(false, "home");
    rig.app.runtime_state.overlay = Some(iced::window::Id::unique());
    let id = rig.apply();
    rig.frames(lead() - 1);
    assert!(!rig.app.runtime_state.input_released, "released early");
    rig.frames(1);
    assert!(rig.app.runtime_state.input_released, "input kept");
    (rig, id)
}

type Ui<'a> = UserInterface<'a, Message, iced::Theme, iced::Renderer>;

fn redraw(ui: &mut Ui<'_>, renderer: &mut iced::Renderer) -> (Vec<Message>, bool) {
    let event = iced::Event::Window(iced::window::Event::RedrawRequested(Instant::now()));
    let mut messages = Vec::new();
    let away = iced::mouse::Cursor::Unavailable;
    let (state, _) = ui.update(&[event], away, renderer, &mut Null, &mut messages);
    let again = matches!(
        state,
        State::Updated { redraw_request: iced::window::RedrawRequest::NextFrame, .. }
    );
    (messages, again)
}

fn told_to_hide(messages: &[Message]) -> bool {
    messages.iter().any(|message| matches!(message, Message::Daemon(Wake::Hide)))
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn picker_clears_before_hide() {
    let mut rig = taking(false, "picker");
    let (id, _) = shot(&mut rig);
    rig.frames(lead());
    rig.app.show_toast(crate::i18n::tr("status-disk-full"));
    rig.app.runtime_state.toast.as_mut().expect("toast").1 = rig.now;
    let size = iced::Size::new(rig.app.scene.viewport.0, rig.app.scene.viewport.1);
    let mut renderer = crate::frontend::headless::renderer(crate::frontend::ui::UI_FONT);
    let view = crate::app::view::view_single(&rig.app);
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    assert!(!told_to_hide(&redraw(&mut ui, &mut renderer).0), "hidden early");
    let cache = ui.into_cache();
    start(&mut rig.app, id, AHEAD);
    assert_eq!(rig.hides(), 0, "hidden uncleared");
    assert!(rig.app.scene.exit_bare() && layers(&rig.app) == 1, "picture left");
    let view = crate::app::view::view_single(&rig.app);
    let mut ui = UserInterface::build(view, size, cache, &mut renderer);
    let (messages, again) = redraw(&mut ui, &mut renderer);
    assert!(!told_to_hide(&messages) && again, "clear frame unseen");
    assert!(told_to_hide(&redraw(&mut ui, &mut renderer).0), "kept after clear");
}

#[test]
fn frozen_output_still_hides() {
    let mut rig = taking(false, "picker");
    let (id, _) = shot(&mut rig);
    rig.frames(lead());
    let asked = Instant::now();
    start(&mut rig.app, id, AHEAD);
    awaited(&mut rig.rx, |wake| matches!(wake, Wake::Hide));
    assert!(asked.elapsed() < AHEAD, "hidden late");
}

fn layers(app: &App) -> usize {
    let view = crate::app::view::view_single(app);
    view.as_widget().children()[0].children.len()
}

fn toast_outlives_picker(rig: &mut Rig) {
    rig.app.runtime_state.toast.as_mut().expect("toast").1 = rig.now;
    rig.frames(lead());
    assert_eq!(rig.app.scene.exit_state(), Exit::Stranded);
    assert!(rig.app.scene.render.instances.is_empty(), "picker back");
    assert!(rig.app.runtime_state.input_released, "input taken");
    assert_eq!((layers(&rig.app), rig.hides()), (2, 0));
    rig.now += TOAST_SPAN;
    rig.frames(2);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn late_failure_only_tells() {
    let (mut rig, id) = bared();
    assert_eq!(layers(&rig.app), 1);
    fail(&mut rig, id);
    toast_outlives_picker(&mut rig);
}

#[test]
fn failed_result_only_tells() {
    let (mut rig, id) = bared();
    let token = apply_token(&rig.app, id);
    rig.app.on_event(
        ev::APPLY_RESULT,
        &json!({"request_id": id, "apply_token": token, "ok": false, "detail": "gone"}),
    );
    toast_outlives_picker(&mut rig);
}

#[test]
fn silence_only_tells() {
    let (mut rig, _) = bared();
    rig.now += APPLY_GIVE_UP;
    rig.frames(1);
    assert!(rig.app.scene.exit_bare(), "picker back");
    assert_eq!(rig.hides(), 1);
}

#[test]
fn silent_transitions_fall_back() {
    let off = [
        (transition::ENABLED, json!(false)),
        (transition::SHADER, json!("none")),
        (paper::PERFORMANCE_MODE, json!(true)),
    ];
    for (key, value) in off {
        for exit in ["home", "picker"] {
            let mut rig = taking(false, exit);
            rig.app.config.set_key(key, value.clone());
            rig.apply();
            let sent = applies(&rig.app);
            assert_eq!(sent[0][NO_TRANSITION], true, "{key} {exit}");
            assert!(sent[0].get("transition_at_ms").is_none(), "{key} {exit}");
            rig.frames(lead());
            assert!(!rig.app.scene.exit_bare(), "{key} {exit}");
            assert!(!rig.app.scene.render.instances.is_empty(), "{key} {exit}");
        }
    }
}

#[test]
fn picker_waits_for_picture() {
    let mut rig = taking(false, "picker");
    pick(&mut rig);
    assert!(applies(&rig.app).is_empty(), "sent too early");
    rig.frames(1);
    assert!(applies(&rig.app).is_empty(), "sent too early");
    develop(&mut rig.app, &mut rig.rx);
    let sent = applies(&rig.app);
    let portrait = rig.app.runtime_state.mirror.portrait.as_ref().expect("portrait");
    assert_eq!(sent.len(), 1);
    let path = portrait.path().to_string_lossy();
    assert_eq!(sent[0]["transition_from"], json!({"output": OUTPUT, "path": path}));
    assert!(sent[0]["transition_at_ms"].is_u64());
    assert!(sent[0].get(NO_TRANSITION).is_none());
    assert!(portrait.path().exists());
}

#[test]
fn picture_goes_at_start() {
    let mut rig = taking(false, "picker");
    let (id, path) = shot(&mut rig);
    rig.frames(lead());
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    assert!(!rig.app.scene.exit_bare());
    assert!(!rig.app.scene.render.instances.is_empty(), "fan gone");
    start(&mut rig.app, id, Duration::ZERO);
    assert!(!path.exists());
    awaited(&mut rig.rx, |wake| matches!(wake, Wake::Hide));
}

#[test]
fn failure_drops_picture() {
    let mut rig = taking(false, "picker");
    let (id, path) = shot(&mut rig);
    fail(&mut rig, id);
    assert!(!path.exists());
}

fn sink(app: &App) -> f32 {
    app.scene.lighthouse_dial().expect("dial").hub.sink
}

fn leaves_home(rig: &mut Rig) {
    let sent = applies(&rig.app);
    assert_eq!(sent.len(), 1);
    assert!(sent[0].get("transition_from").is_none());
    assert!(sent[0]["transition_at_ms"].is_u64());
    assert!(rig.app.scene.shutter.release().is_none(), "shutter pressed");
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
    let mut before = (sink(&rig.app), rig.app.scene.chrome_fade());
    for _ in 0..=lead() {
        rig.frames(1);
        let after = (sink(&rig.app), rig.app.scene.chrome_fade());
        assert!(after.0 >= before.0 && after.1 <= before.1, "{before:?} {after:?}");
        before = after;
    }
    assert!(rig.app.scene.exit_bare());
    assert!(rig.app.scene.render.instances.is_empty(), "fan left");
    let id = tracked(&rig.app);
    start(&mut rig.app, id, AHEAD);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn late_picture_leaves_home() {
    let mut rig = taking(false, "picker");
    rig.frames(120);
    drain_calls(&rig.app);
    pick(&mut rig);
    rig.frames(PORTRAIT_FRAMES - 6);
    leaves_home(&mut rig);
}

#[test]
fn missing_picture_leaves_home() {
    let mut rig = taking(false, "picker");
    rig.frames(120);
    drain_calls(&rig.app);
    pick(&mut rig);
    rig.frames(4);
    rig.app.scene.shutter.release().expect("shutter pressed")(None);
    let wake = std::iter::from_fn(|| rig.rx.try_recv().ok())
        .find(|wake| matches!(wake, Wake::Portrait(..)))
        .expect("portrait wake");
    let _ = update(&mut rig.app, Message::Daemon(wake));
    leaves_home(&mut rig);
}

#[test]
fn locked_monitor_leaves_home() {
    let mut rig = taking(false, "picker");
    rig.frames(120);
    drain_calls(&rig.app);
    let lock = format!("{}.{OUTPUT}", display::OUTPUT_LOCKS);
    rig.app.config.set_key(&lock, json!(true));
    rig.apply();
    leaves_home(&mut rig);
}

fn spanning(kind: &str, key: &str, monitors: usize) -> Rig {
    let mut rig = rig(false, kind);
    rig.app.config.set_key(selector::LIGHTHOUSE_EXIT, json!("picker"));
    rig.app.config.set_key(key, json!("span"));
    rig.app.snap_layout();
    let status = |name: &str| OutputStatus { name: name.into(), ..Default::default() };
    rig.app.daemon.output_statuses = [OUTPUT, "DP-2"].map(status)[..monitors].to_vec();
    rig.frames(120);
    drain_calls(&rig.app);
    rig
}

#[test]
fn spanned_monitors_leave_home() {
    let local = format!("{}.{OUTPUT}", display::FILL_MODES);
    for (kind, key) in
        [("static", display::FILL_MODE), ("static", &local), ("we", we_render::SCALING)]
    {
        let mut rig = spanning(kind, key, 2);
        rig.apply();
        leaves_home(&mut rig);
    }
}

#[test]
fn lone_span_gets_picture() {
    let mut rig = spanning("static", display::FILL_MODE, 1);
    shot(&mut rig);
    assert!(applies(&rig.app)[0].get("transition_from").is_some());
}

#[test]
fn own_monitor_gets_picture() {
    let mut rig = taking(false, "picker");
    let lock = format!("{}.{OUTPUT}", display::OUTPUT_LOCKS);
    rig.app.config.set_key(&lock, json!(true));
    rig.app.config.set_key(general::APPLY_ON_PICKER_MONITOR, json!(true));
    shot(&mut rig);
    assert_eq!(applies(&rig.app)[0]["transition_from"]["output"], OUTPUT);
}

fn keyed(exit: &str) -> Rig {
    let mut rig = taking(false, exit);
    edit_catalog(&mut rig.app, |catalog| {
        for item in &mut catalog.items {
            item.key = format!("static:{}", item.name);
        }
    });
    rig
}

fn plan(rig: &mut Rig, pin: Option<&str>) {
    let key = rig.app.drawing_selection().expect("key").to_owned();
    let played = pin.unwrap_or("crossfade").to_owned();
    let played = Played { wanted: played.clone(), played, reason: Reason::Chosen, side: None };
    rig.app.adopt_plan(key, Some(Plan { pin: pin.map(str::to_owned), played }));
}

#[test]
fn pin_beats_settings() {
    for (enabled, pin, plays) in [
        (false, Some("crossfade"), true),
        (true, Some("none"), false),
        (false, None, false),
        (true, None, true),
    ] {
        for exit in ["home", "picker"] {
            let mut rig = keyed(exit);
            rig.app.config.set_key(transition::ENABLED, json!(enabled));
            plan(&mut rig, pin);
            pick(&mut rig);
            rig.frames(1);
            if exit == "picker" && plays {
                develop(&mut rig.app, &mut rig.rx);
            }
            let sent = applies(&rig.app);
            assert_eq!(sent[0].get(NO_TRANSITION).is_none(), plays, "{exit} {pin:?}");
        }
    }
}

fn plan_keys(app: &App) -> Vec<Value> {
    let calls = drain_calls(app).into_iter();
    calls
        .filter(|(method, _)| method == rpc::TRANSITION_PLAN)
        .map(|(_, params)| params["key"].clone())
        .collect()
}

#[test]
fn selection_asks_for_pin() {
    let mut rig = keyed("home");
    rig.app.daemon.pending.clear();
    let _ = update(&mut rig.app, Message::KeyNext);
    rig.frames(120);
    let key = json!(rig.app.drawing_selection().expect("key"));
    assert_eq!(plan_keys(&rig.app), [key]);
    rig.app.daemon.pending.clear();
    plan(&mut rig, None);
    rig.frames(20);
    assert!(plan_keys(&rig.app).is_empty(), "asked again");
}

#[test]
fn stale_picture_dropped() {
    let mut rig = taking(false, "picker");
    let (_, path) = shot(&mut rig);
    drain_calls(&rig.app);
    let stale = rig.now + Duration::from_secs(1);
    let _ = update(&mut rig.app, Message::Daemon(Wake::Portrait(stale, None)));
    assert!(applies(&rig.app).is_empty());
    assert!(path.exists());
}

#[test]
fn hide_still_applies() {
    let mut rig = taking(true, "picker");
    pick(&mut rig);
    rig.frames(1);
    rig.app.on_hidden();
    assert_eq!(applies(&rig.app).len(), 1);
    assert!(rig.app.scene.shutter.release().is_none(), "shutter pressed");
}

#[test]
fn second_enter_ignored() {
    for exit in ["home", "picker"] {
        let mut rig = taking(false, exit);
        for _ in 0..3 {
            pick(&mut rig);
            rig.frames(1);
        }
        if exit == "picker" {
            develop(&mut rig.app, &mut rig.rx);
        }
        pick(&mut rig);
        assert_eq!(applies(&rig.app).len(), 1, "{exit}");
    }
}

#[test]
fn still_picker_stands() {
    let mut rig = taking(false, "picker");
    rig.frames(120);
    let before = rig.app.scene.render.instances.clone();
    shot(&mut rig);
    rig.frames(lead());
    let after = &rig.app.scene.render.instances;
    assert_eq!(after.len(), before.len() + 1);
    for (before, after) in before.iter().zip(after.iter().skip(1)) {
        assert_eq!(bytemuck::bytes_of(before), bytemuck::bytes_of(after));
    }
}

#[test]
fn back_shuts_before_picture() {
    let mut rig = taking(false, "picker");
    rig.frames(120);
    let _ = update(&mut rig.app, Message::KeyFlip);
    rig.frames(120);
    assert!(rig.app.scene.flip_open());
    pick(&mut rig);
    let mut frames = 0;
    while rig.app.scene.flipped().is_some() {
        assert!(rig.app.scene.shutter.release().is_none(), "back pictured");
        rig.frames(1);
        frames += 1;
    }
    assert!(frames <= frames_in(HANDOVER.chrome) + 1, "{frames} frames");
    develop(&mut rig.app, &mut rig.rx);
    assert_eq!(applies(&rig.app).len(), 1);
}
