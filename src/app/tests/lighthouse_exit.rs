use std::sync::Arc;

use futures_channel::mpsc::UnboundedReceiver;

use super::*;
use crate::app::scene::{APPLY_GIVE_UP, Exit, Shot};
use crate::app::state::Pick;
use crate::infrastructure::mirror::tests::ShortDir;
use crate::infrastructure::mirror::{Feed, Miss, Picture};
use crate::infrastructure::runtime::Wake;

pub(super) const OUTPUT: &str = "DP-1";
const CLOCK_LEAD: Duration = Duration::from_secs(3600);
const GLIDE_FRAMES: usize = 40;
const WINDUP_FRAMES: usize = 30;
const REVEAL_FRAMES: usize = 72;
const BUSY_AHEAD: Duration = Duration::from_secs(3600);
const OPEN_FRAMES: usize = 120;
const TOAST_FRAMES: usize = 20;
const SLOW_APPLY: Duration = Duration::from_secs(3);

pub(super) struct Rig {
    pub(super) app: App,
    pub(super) rx: UnboundedReceiver<Wake>,
    pub(super) now: Instant,
    _dir: ShortDir,
}

pub(super) fn rig(close: bool, kind: &str) -> Rig {
    let mut app = test_app();
    seed(
        &mut app,
        &[wall("a.png", kind, 1, 0), wall("b.png", kind, 2, 0), wall("c.png", kind, 3, 0)],
    );
    app.scene.viewport = (1280.0, 720.0);
    app.config.save_key(skwd_config::keys::general::CLOSE_ON_SELECTION, json!(close));
    app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_EXIT, json!("lamp"));
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    assert_eq!(app.scene.mode, Mode::Lighthouse);
    let dir = ShortDir::new();
    app.runtime_state.picker_output = Some(OUTPUT.into());
    app.runtime_state.mirror.dir = Some(dir.path().to_path_buf());
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    let now = Instant::now() + CLOCK_LEAD;
    app.runtime_state.clock.pin(now);
    Rig { app, rx, now, _dir: dir }
}

impl Rig {
    pub(super) fn apply(&mut self) -> u64 {
        let _ = update(&mut self.app, Message::ApplyCurrent);
        self.pending(|kind| matches!(kind, Pending::LighthouseApply { .. })).expect("apply tracked")
    }

    pub(super) fn pending(&self, test: fn(&Pending) -> bool) -> Option<u64> {
        self.app.daemon.pending.iter().find(|(_, pending)| test(pending)).map(|(id, _)| *id)
    }

    pub(super) fn frames(&mut self, count: usize) {
        tick_frames(&mut self.app, &mut self.now, count);
    }

    pub(super) fn steps_on(&mut self) {
        let before = self.app.scene.current;
        let _ = update(&mut self.app, Message::KeyNext);
        self.frames(GLIDE_FRAMES);
        assert_ne!(self.app.scene.current, before);
    }

    pub(super) fn hides(&mut self) -> usize {
        std::iter::from_fn(|| self.rx.try_recv().ok())
            .filter(|wake| matches!(wake, Wake::Hide))
            .count()
    }

    fn socket(&self) -> std::path::PathBuf {
        self.app.runtime_state.mirror.feed.as_ref().expect("feed").path().to_path_buf()
    }

    fn deliver(&mut self, result: Result<Picture, Miss>) {
        let id = self.app.runtime_state.mirror.feed.as_ref().map_or(0, Feed::id);
        self.deliver_as(id, result);
    }

    fn deliver_as(&mut self, id: u64, result: Result<Picture, Miss>) {
        let wake = Wake::Mirror(id, result.map(Arc::new));
        let _ = update(&mut self.app, Message::Daemon(wake));
    }
}

fn picture_size() -> [u32; 2] {
    [2, 1]
}

fn picture() -> Picture {
    Picture { size: picture_size(), rgba: vec![9; 8], fourcc: u32::from_le_bytes(*b"AB24") }
}

pub(super) fn mirror_calls(calls: &[(String, Value)]) -> Vec<&Value> {
    calls
        .iter()
        .filter(|(method, _)| method == wall_proto::rpc::WALL_MIRROR)
        .map(|(_, params)| params)
        .collect()
}

fn mirrored(app: &App) -> bool {
    app.scene.sharp_loaded().is_some_and(|picture| picture.size == picture_size())
}

fn settled(app: &App) {
    assert!(!app.scene.is_animating());
    assert!(app.scene.exit_deadline().is_none());
}

#[test]
fn apply_winds_up() {
    let mut rig = rig(true, "static");
    rig.apply();
    let calls = drain_calls(&rig.app);
    let (_, params) =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::WALL_APPLY).expect("apply");
    assert_eq!(params["no_transition"], true);
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
    assert_eq!(rig.hides(), 0);
}

#[test]
fn apply_exits_without_close() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    assert!(rig.app.scene.exiting());
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Err(Miss::TimedOut));
    rig.frames(120);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn mirror_sequence_order() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    drain_calls(&rig.app);
    respond(&mut rig.app, id, json!({}));
    let calls = drain_calls(&rig.app);
    let request = mirror_calls(&calls);
    assert_eq!(request.len(), 1);
    let socket = rig.socket();
    assert_eq!(request[0]["output"], OUTPUT);
    assert_eq!(request[0]["socket"], socket.to_string_lossy().as_ref());
    assert_eq!(request[0]["shm"], true);
    assert!(socket.exists());
    rig.deliver(Ok(picture()));
    let stop = drain_calls(&rig.app);
    assert_eq!(mirror_calls(&stop), [&json!({"output": OUTPUT, "socket": ""})]);
    assert!(!socket.exists());
    rig.frames(WINDUP_FRAMES / 2);
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
    rig.frames(WINDUP_FRAMES / 2);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    assert!(!mirrored(&rig.app));
    assert_eq!(rig.hides(), 0);
    rig.frames(REVEAL_FRAMES);
    assert_eq!(rig.hides(), 1);
    rig.frames(10);
    assert_eq!(rig.hides(), 0);
    settled(&rig.app);
    assert!(drain_calls(&rig.app).is_empty());
}

#[test]
fn mirror_rpc_fails() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    let socket = rig.socket();
    drain_calls(&rig.app);
    let mirror = rig.pending(|kind| *kind == Pending::LighthouseMirror).expect("mirror tracked");
    reject_with_code(&mut rig.app, mirror, -32602, "no renderer for DP-1");
    assert_eq!(mirror_calls(&drain_calls(&rig.app)).len(), 1);
    assert!(!socket.exists());
    rig.deliver(Err(Miss::TimedOut));
    assert!(drain_calls(&rig.app).is_empty());
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    rig.frames(REVEAL_FRAMES);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn mirror_unusable_falls_back() {
    let mut rig = rig(false, "video");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Err(Miss::Unusable));
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    rig.frames(REVEAL_FRAMES);
    assert_eq!(rig.hides(), 1);
    settled(&rig.app);
}

#[test]
fn mirror_timeout_falls_back() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    rig.deliver(Err(Miss::TimedOut));
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    rig.frames(REVEAL_FRAMES);
    assert_eq!(rig.hides(), 1);
}

#[test]
fn slow_apply_holds() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    rig.now += SLOW_APPLY;
    rig.frames(1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    assert!(rig.app.runtime_state.toast.is_none());
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Ok(picture()));
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}

#[test]
fn silent_apply_gives_up() {
    let mut rig = rig(false, "static");
    rig.apply();
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    rig.now += APPLY_GIVE_UP;
    rig.frames(1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    assert!(!rig.app.scene.take_exit_give_up());
    rig.frames(WINDUP_FRAMES);
    assert!(!rig.app.scene.exiting());
    assert_eq!(rig.hides(), 0);
}

#[test]
fn late_reply_ignored() {
    let mut rig = rig(false, "static");
    let old = rig.apply();
    rig.frames(WINDUP_FRAMES);
    rig.now += APPLY_GIVE_UP;
    rig.frames(1 + WINDUP_FRAMES);
    assert!(!rig.app.scene.exiting());
    let new = rig.apply();
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    respond(&mut rig.app, old, json!({}));
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    respond(&mut rig.app, new, json!({}));
    rig.deliver(Ok(picture()));
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}

#[test]
fn hide_in_hold() {
    let mut rig = rig(true, "static");
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    rig.app.on_hidden();
    assert_eq!(rig.app.scene.exit_state(), Exit::Idle);
    drain_calls(&rig.app);
    respond(&mut rig.app, id, json!({}));
    assert_eq!(rig.app.scene.exit_state(), Exit::Idle);
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    assert!(drain_calls(&rig.app).is_empty());
}

#[test]
fn frames_pass_busy_clock() {
    let mut rig = rig(false, "static");
    let ahead = Instant::now() + BUSY_AHEAD;
    rig.app.runtime_state.last_tick = Some(ahead);
    rig.frames(1);
    assert!(rig.app.runtime_state.last_tick.is_some_and(|last| last > ahead));
}

#[test]
fn toast_fades_in_alone() {
    let mut rig = rig(false, "static");
    rig.frames(OPEN_FRAMES);
    assert!(!rig.app.animating());
    rig.app.show_toast(crate::i18n::tr("status-daemon-lost"));
    rig.app.runtime_state.toast.as_mut().expect("toast").1 = rig.now;
    assert!(rig.app.animating());
    let mut frames = 0;
    while rig.app.toast_rise() < 1.0 {
        rig.frames(1);
        frames += 1;
        assert!(frames <= TOAST_FRAMES, "never full");
    }
    rig.frames(1);
    assert_eq!(rig.app.toast_rise(), 1.0);
    assert!(!rig.app.animating());
}

#[test]
fn unanswered_toasts() {
    let mut rig = rig(false, "static");
    crate::app::helpers::lighthouse::unanswered(&mut rig.app);
    let (message, _) = rig.app.runtime_state.toast.clone().expect("toast");
    assert!(message.contains(crate::i18n::tr("status-daemon-lost")));
}

#[test]
fn span_skips_mirror() {
    let mut rig = rig(false, "static");
    rig.app.config.save_key(skwd_config::keys::display::FILL_MODE, json!("span"));
    let id = rig.apply();
    drain_calls(&rig.app);
    respond(&mut rig.app, id, json!({}));
    assert!(mirror_calls(&drain_calls(&rig.app)).is_empty());
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}

#[test]
fn apply_failure_unwinds() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES / 3);
    let token = apply_token(&rig.app, id);
    reject_with_code(&mut rig.app, id, -1, "renderer crashed");
    rig.app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({"request_id": id, "ok": false, "output": OUTPUT, "apply_token": token, "error_kind": "apply_failed", "detail": "renderer crashed"}),
    );
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    assert!(rig.app.runtime_state.toast.is_some());
    rig.frames(WINDUP_FRAMES / 2);
    assert!(!rig.app.scene.exiting());
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    rig.steps_on();
    assert_eq!(rig.hides(), 0);
}

#[test]
fn event_first_keeps_kind() {
    let detail = "image /wp/a.png: No such file or directory (os error 2)";
    let mut rig = rig(false, "static");
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES / 3);
    rig.app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({"request_id": id, "ok": false, "output": "*", "apply_token": apply_token(&rig.app, id), "error_kind": "file_missing", "detail": detail}),
    );
    reject_with_code(&mut rig.app, id, -1, detail);
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    let toast = rig.app.runtime_state.toast.as_ref().map(|(text, _)| text.clone());
    assert_eq!(toast, Some(apply_error_message("file_missing", detail)));
    rig.frames(WINDUP_FRAMES / 2);
    assert!(!rig.app.scene.exiting());
    assert_eq!(rig.hides(), 0);
}

#[test]
fn foreign_event_keeps_exit() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES / 3);
    rig.app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({"request_id": id, "ok": false, "output": "*", "apply_token": "other-client", "error_kind": "file_missing"}),
    );
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
    assert!(rig.app.daemon.pending.contains_key(&id));
}

#[test]
fn hide_cleans_mirror() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    let socket = rig.socket();
    drain_calls(&rig.app);
    rig.app.on_hidden();
    assert_eq!(mirror_calls(&drain_calls(&rig.app)), [&json!({"output": OUTPUT, "socket": ""})]);
    assert!(!socket.exists());
    assert!(rig.app.runtime_state.mirror.requested.is_none());
}

#[test]
fn exit_ignores_input() {
    use crate::domain::input::MouseButton;

    let mut rig = rig(true, "static");
    let id = rig.apply();
    let (current, mode) = (rig.app.scene.current, rig.app.scene.mode);
    let favourites = rig.app.library_session.library.catalog().favourites.clone();
    let blocked = || {
        [
            Message::Click(640.0, 600.0, MouseButton::Left),
            Message::Wheel(1.0),
            Message::KeyNext,
            Message::KeyPrev,
            Message::KeyDown,
            Message::KeyUp,
            Message::KeyPressed(
                iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight),
                iced::keyboard::Modifiers::default(),
                None,
            ),
            Message::ApplyCurrent,
            Message::ApplyRandom,
            Message::KeyFlip,
            Message::KeyFavourite,
            Message::CycleMode { backwards: false },
        ]
    };
    let check = |rig: &mut Rig, stage: &str| {
        drain_calls(&rig.app);
        for message in blocked() {
            let label = format!("{stage} {message:?}");
            let _ = update(&mut rig.app, message);
            assert_eq!(rig.app.scene.current, current, "{label}");
            assert_eq!(rig.app.scene.mode, mode, "{label}");
            assert!(!rig.app.scene.flip_open(), "{label}");
            assert_eq!(rig.app.library_session.library.catalog().favourites, favourites, "{label}");
            assert!(drain_calls(&rig.app).is_empty(), "{label}");
        }
    };
    check(&mut rig, "windup");
    rig.frames(WINDUP_FRAMES);
    check(&mut rig, "hold");
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Ok(picture()));
    rig.frames(1);
    check(&mut rig, "reveal");
}

#[test]
fn hide_follows_reveal() {
    let mut rig = rig(true, "static");
    let id = rig.apply();
    rig.frames(10);
    assert_eq!(rig.hides(), 0);
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Err(Miss::TimedOut));
    rig.frames(WINDUP_FRAMES + REVEAL_FRAMES);
    assert_eq!(rig.hides(), 1);
    rig.frames(30);
    assert_eq!(rig.hides(), 0);
}

fn finish(rig: &mut Rig) {
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Err(Miss::TimedOut));
    rig.frames(120);
    assert_eq!(rig.hides(), 1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Done);
}

#[test]
fn mode_change_unlocks() {
    let mut rig = rig(false, "static");
    finish(&mut rig);
    let _ = update(&mut rig.app, Message::SetViewMode(String::from("slices")));
    assert!(!rig.app.scene.exiting());
    let before = rig.app.scene.current;
    let _ = update(&mut rig.app, Message::KeyNext);
    assert_ne!(rig.app.scene.current, before);
}

#[test]
fn hide_resets_exit() {
    let mut rig = rig(false, "static");
    finish(&mut rig);
    rig.app.on_hidden();
    assert_eq!(rig.app.scene.exit_state(), Exit::Idle);
    rig.steps_on();
}

#[test]
fn random_keeps_plain() {
    let mut rig = rig(false, "static");
    drain_calls(&rig.app);
    let _ = update(&mut rig.app, Message::ApplyRandom);
    let calls = drain_calls(&rig.app);
    let (_, params) =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::WALL_APPLY).expect("apply");
    assert!(params.get("no_transition").is_none());
    assert_eq!(rig.app.scene.exit_state(), Exit::Idle);
    assert!(rig.pending(|kind| matches!(kind, Pending::LighthouseApply { .. })).is_none());
}

#[test]
fn second_pick_ignored() {
    let mut rig = rig(false, "static");
    rig.apply();
    rig.frames(10);
    drain_calls(&rig.app);
    let current = rig.app.scene.current;
    let _ = crate::app::helpers::pick_task(&mut rig.app, current);
    let _ = crate::app::helpers::apply_task(&mut rig.app, 0);
    assert!(drain_calls(&rig.app).is_empty());
    let applies = rig
        .app
        .daemon
        .pending
        .values()
        .filter(|kind| matches!(kind, Pending::LighthouseApply { .. }));
    assert_eq!(applies.count(), 1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Windup);
}

#[test]
fn late_failure_unwinds() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    rig.app.scene.exit_applied(rig.now);
    rig.app.scene.exit_shot(Shot::Missed, rig.now);
    rig.frames(WINDUP_FRAMES + 6);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    reject_with_code(&mut rig.app, id, -1, "renderer crashed");
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    assert!(rig.app.runtime_state.toast.is_some());
    rig.frames(WINDUP_FRAMES + 7);
    assert!(!rig.app.scene.exiting());
    assert_eq!(rig.hides(), 0);
    rig.steps_on();
}

#[test]
fn stale_mirror_ignored() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    let live = rig.app.runtime_state.mirror.feed.as_ref().map(Feed::id).expect("feed");
    drain_calls(&rig.app);
    rig.deliver_as(live - 1, Ok(picture()));
    assert!(rig.app.runtime_state.mirror.feed.is_some());
    assert!(drain_calls(&rig.app).is_empty());
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
}

#[test]
fn failed_reveal_unwinds() {
    let mut rig = rig(false, "static");
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    rig.deliver(Ok(picture()));
    rig.frames(WINDUP_FRAMES + 10);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
    rig.app.scene.exit_failed(rig.now);
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    rig.frames(WINDUP_FRAMES + 10);
    assert_eq!(rig.app.scene.exit_state(), Exit::Idle);
    assert!(!mirrored(&rig.app));
    assert!(!rig.app.scene.exit_bare());
}

fn picked_event(rig: &Rig) -> Value {
    let pick = rig.app.runtime_state.mirror.picked.as_ref().expect("picked");
    json!({"key": pick.key, "type": "static"})
}

fn applied_event(rig: &mut Rig) {
    let data = picked_event(rig);
    rig.app.on_event(wall_proto::ev::APPLIED, &data);
}

fn held(rig: &mut Rig) -> u64 {
    let id = rig.apply();
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    drain_calls(&rig.app);
    id
}

#[test]
fn event_reveals() {
    let mut rig = rig(false, "static");
    held(&mut rig);
    applied_event(&mut rig);
    assert_eq!(mirror_calls(&drain_calls(&rig.app)).len(), 1);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
    rig.deliver(Ok(picture()));
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}

#[test]
fn reply_after_event_idle() {
    let mut rig = rig(false, "static");
    let id = held(&mut rig);
    applied_event(&mut rig);
    drain_calls(&rig.app);
    let feed = rig.app.runtime_state.mirror.feed.as_ref().map(Feed::id);
    respond(&mut rig.app, id, json!({}));
    assert!(rig.pending(|kind| matches!(kind, Pending::LighthouseApply { .. })).is_none());
    assert!(mirror_calls(&drain_calls(&rig.app)).is_empty());
    assert_eq!(rig.app.runtime_state.mirror.feed.as_ref().map(Feed::id), feed);
    rig.deliver(Ok(picture()));
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}

#[test]
fn other_event_ignored() {
    let mut rig = rig(false, "static");
    held(&mut rig);
    rig.app.on_event(wall_proto::ev::APPLIED, &json!({"key": "other", "type": "static"}));
    assert!(mirror_calls(&drain_calls(&rig.app)).is_empty());
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    rig.frames(WINDUP_FRAMES);
    assert_eq!(rig.app.scene.exit_state(), Exit::Hold);
}

fn mirror_after(pick: Pick, event: &Value) -> usize {
    let mut rig = rig(false, "static");
    held(&mut rig);
    rig.app.runtime_state.mirror.picked = Some(pick);
    rig.app.on_event(wall_proto::ev::APPLIED, event);
    mirror_calls(&drain_calls(&rig.app)).len()
}

fn pick(key: &str, applied_key: &str, path: &str) -> Pick {
    Pick { key: key.into(), applied_key: applied_key.into(), path: path.into() }
}

#[test]
fn event_by_path() {
    let event = json!({"key": "", "path": "/walls/a.png", "type": "static"});
    assert_eq!(mirror_after(pick("a", "a", "/walls/a.png"), &event), 1);
}

#[test]
fn event_by_we_id() {
    let event = json!({"key": "other", "we_id": "123", "type": "we"});
    assert_eq!(mirror_after(pick("a", "123", "/walls/a"), &event), 1);
}

#[test]
fn empty_event_ignored() {
    let event = json!({"key": "", "we_id": "", "path": "", "type": "static"});
    assert_eq!(mirror_after(pick("", "", ""), &event), 0);
}

#[test]
fn two_events_once() {
    let mut rig = rig(false, "static");
    held(&mut rig);
    applied_event(&mut rig);
    applied_event(&mut rig);
    assert_eq!(mirror_calls(&drain_calls(&rig.app)).len(), 1);
}

#[test]
fn error_after_event_unwinds() {
    let mut rig = rig(false, "static");
    let id = held(&mut rig);
    applied_event(&mut rig);
    reject_with_code(&mut rig.app, id, -1, "renderer crashed");
    assert_eq!(rig.app.scene.exit_state(), Exit::Unwind);
    assert!(rig.app.runtime_state.toast.is_some());
    assert!(rig.app.runtime_state.mirror.feed.is_none());
    rig.frames(WINDUP_FRAMES + 7);
    assert!(!rig.app.scene.exiting());
}

#[test]
fn stall_keeps_pace() {
    let mut rig = rig(false, "static");
    rig.app.config.save_key(skwd_config::keys::display::FILL_MODE, json!("span"));
    let id = rig.apply();
    respond(&mut rig.app, id, json!({}));
    std::thread::sleep(Duration::from_millis(200));
    rig.frames(WINDUP_FRAMES + REVEAL_FRAMES / 2);
    assert_eq!(rig.app.scene.exit_state(), Exit::Reveal);
}
