use std::path::{Path, PathBuf};
use std::sync::Mutex;

use futures_channel::mpsc::UnboundedReceiver;

use super::*;
use crate::contracts::media::MediaKind;
use crate::contracts::rendering::{Canvas, FOOTAGE};
use crate::frontend::settings::SettingsMsg;
use crate::infrastructure::footage::{Opened, Source, StandIn};
use crate::infrastructure::runtime::Wake;

const OUTPUT: &str = "DP-1";
const WAIT: Duration = Duration::from_secs(5);
const STALE_MS: u64 = 30_000;
const LAG_MS: u64 = 200;
const APPLIED: &str = "b.mp4";
const BACK_FRAMES: usize = 200;
const STEP_FRAMES: usize = 3;

fn footage_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>) {
    let mut app = test_app();
    seed(&mut app, &[wall("a", "we", 1, 0), wall("b", "we", 2, 0), wall("c", "we", 3, 0)]);
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.we_id.clone_from(&item.name);
            item.scene_clip =
                dir.path().join(format!("{}.mp4", item.name)).to_string_lossy().into();
        }
    });
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    app.runtime_state.picker_output = Some(OUTPUT.into());
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: OUTPUT.into(),
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        ..Default::default()
    }];
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    (app, rx)
}

fn rest(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    let mut now = Instant::now();
    tick_frames(app, &mut now, 30);
    while app.scene.sharp_in_flight() {
        let wake = sharp_wake(rx);
        let _ = update(app, Message::Daemon(wake));
    }
    tick_frames(app, &mut now, 30);
}

#[test]
fn clips_open_streams() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    let tokens = app.scene.footage_tokens();
    assert!(!tokens.is_empty());
    assert!(tokens.len() <= crate::frontend::scene::lighthouse::SHARPEN.streams);
    let player = app.runtime_state.footage.as_ref().expect("player");
    assert!(tokens.iter().all(|token| player.open().contains(token)));
}

fn switch(app: &mut App, on: bool) {
    let path = skwd_config::keys::video_preview::ENABLED.to_owned();
    let _ = update(app, Message::Settings(SettingsMsg::Toggle(path, on)));
}

#[test]
fn switch_rules_every_mode() {
    let dir = tempfile::tempdir().unwrap();
    for mode in crate::contracts::picker::Mode::ALL {
        let (mut app, mut rx) = footage_app(&dir);
        let _ = update(&mut app, Message::SetViewMode(mode.as_key().to_owned()));
        app.scene.set_current(1, 3);
        rest(&mut app, &mut rx);
        assert!(!app.scene.footage_tokens().is_empty(), "{mode:?}");
        switch(&mut app, false);
        rest(&mut app, &mut rx);
        assert!(app.scene.footage_tokens().is_empty(), "{mode:?}");
        switch(&mut app, true);
        rest(&mut app, &mut rx);
        assert!(!app.scene.footage_tokens().is_empty(), "{mode:?}");
    }
}

#[test]
fn back_pauses_streams() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    assert!(!app.scene.footage_tokens().is_empty());
    let _ = update(&mut app, Message::KeyFlip);
    rest(&mut app, &mut rx);
    assert!(app.scene.footage_tokens().is_empty());
    assert!(app.runtime_state.footage.as_ref().expect("player").open().is_empty());
    let _ = update(&mut app, Message::KeyFlip);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, BACK_FRAMES);
    assert!(app.scene.flipped().is_none());
    assert!(!app.scene.footage_tokens().is_empty());
}

fn drain_ended(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    let start = Instant::now();
    while !app.scene.footage_tokens().is_empty() {
        assert!(start.elapsed() < WAIT, "streams left open");
        if let Ok(wake) = rx.try_recv() {
            if matches!(wake, Wake::Footage(_)) {
                let _ = update(app, Message::Daemon(wake));
            }
            continue;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut now = Instant::now();
    tick_frames(app, &mut now, 120);
    assert!(app.scene.footage_tokens().is_empty());
    assert!(!app.scene.is_animating());
}

#[test]
fn unreadable_clip_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    drain_ended(&mut app, &mut rx);
}

#[test]
fn cards_stream_clips() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    app.scene.set_current(1, app.library_session.filtered.len());
    rest(&mut app, &mut rx);
    assert_eq!(app.scene.footage_tokens().len(), 1);
    drain_ended(&mut app, &mut rx);
}

#[test]
fn hide_releases_streams() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    assert!(app.runtime_state.footage.is_some());
    app.on_hidden();
    assert!(app.runtime_state.footage.is_none());
    assert!(app.scene.footage_tokens().is_empty());
}

#[test]
fn other_modes_close() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    let dial = app.scene.footage_tokens();
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    rest(&mut app, &mut rx);
    assert_eq!(app.scene.mode, crate::frontend::scene::layout::Mode::Slices);
    let player = app.runtime_state.footage.as_ref().expect("player kept while shown");
    assert!(player.open().iter().all(|token| !dial.contains(token)));
    assert!(player.open().len() <= 1);
}

fn pump(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    while let Ok(wake) = rx.try_recv() {
        if matches!(wake, Wake::Footage(_) | Wake::Sharp(..)) {
            let _ = update(app, Message::Daemon(wake));
        }
    }
}

fn draw(app: &mut App) {
    let shown = {
        let mut feed = app.preview_resources.feed.lock().unwrap();
        let drawn: Vec<_> = feed
            .lanes
            .iter_mut()
            .filter_map(|lane| lane.frame.take().map(|frame| (lane.token, frame.at)))
            .collect();
        for (token, at) in drawn {
            feed.showed(token, at, 0);
        }
        feed.card_shown()
    };
    if let Some(token) = shown {
        let _ = update(app, Message::Daemon(Wake::Shown(token)));
    }
}

fn lane(app: &App, canvas: Canvas) -> Option<(u64, bool)> {
    let feed = app.preview_resources.feed.lock().unwrap();
    let lane = feed.lanes.iter().find(|lane| lane.canvas == canvas)?;
    Some((lane.token, lane.frame.is_some()))
}

fn settle(
    app: &mut App,
    rx: &mut UnboundedReceiver<Wake>,
    now: &mut Instant,
    done: impl Fn(&App) -> bool,
) {
    let start = Instant::now();
    while !done(app) {
        assert!(start.elapsed() < WAIT, "never settled");
        tick_frames(app, now, 1);
        pump(app, rx);
        draw(app);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn sandy_outgoing_plays() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a", "b", "c"] {
        std::fs::write(dir.path().join(format!("{name}.mp4")), b"").unwrap();
    }
    let (mut app, mut rx) = footage_app(&dir);
    let _ = update(&mut app, Message::SetViewMode(String::from("sandy")));
    let mut now = Instant::now();
    app.scene.set_preview_config(true, 0, 24);
    app.scene.set_current(1, 3);
    settle(&mut app, &mut rx, &mut now, |app| lane(app, Canvas::Card).is_some());
    let (first, _) = lane(&app, Canvas::Card).unwrap();
    tick_frames(&mut app, &mut now, 120);
    app.scene.set_current(2, 3);
    tick_frames(&mut app, &mut now, 2);
    assert_eq!(app.scene.outgoing_token(), Some(first));
    assert_eq!(app.runtime_state.footage.as_ref().expect("player").open().len(), 2);
    app.preview_resources.feed.lock().unwrap().lane(first).unwrap().frame = None;
    let start = Instant::now();
    while lane(&app, Canvas::Outgoing) != Some((first, true)) {
        assert!(start.elapsed() < WAIT, "outgoing froze");
        std::thread::sleep(Duration::from_millis(5));
    }
    settle(&mut app, &mut rx, &mut now, |app| app.scene.outgoing_token().is_none());
    assert_eq!(lane(&app, Canvas::Outgoing), None);
    assert_eq!(app.scene.footage_tokens().len(), 1);
}

#[test]
fn card_waits_for_draw() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a", "b", "c"] {
        std::fs::write(dir.path().join(format!("{name}.mp4")), b"").unwrap();
    }
    let (mut app, mut rx) = footage_app(&dir);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    app.scene.set_current(1, 3);
    let mut now = Instant::now();
    let start = Instant::now();
    while lane(&app, Canvas::Card).is_none() {
        assert!(start.elapsed() < WAIT, "no card frame");
        tick_frames(&mut app, &mut now, 1);
        pump(&mut app, &mut rx);
        std::thread::sleep(Duration::from_millis(5));
    }
    tick_frames(&mut app, &mut now, 1);
    assert!(!footage_card(&app), "live before drawn");
    draw(&mut app);
    tick_frames(&mut app, &mut now, 1);
    assert!(footage_card(&app));
}

fn footage_card(app: &App) -> bool {
    app.scene.render.instances.iter().any(|instance| instance.misc[0] == FOOTAGE)
}

static STARTS: Mutex<Vec<(PathBuf, Duration)>> = Mutex::new(Vec::new());

struct Recording;

impl Source for Recording {
    type Clip = <StandIn as Source>::Clip;

    fn open(&mut self, path: &Path, start: Duration) -> Result<Opened<Self::Clip>, &'static str> {
        STARTS.lock().unwrap().push((path.to_path_buf(), start));
        StandIn.open(path, start)
    }
}

fn starts(dir: &Path) -> Vec<Duration> {
    let applied = dir.join(APPLIED);
    let starts = STARTS.lock().unwrap();
    starts
        .iter()
        .filter(|(path, start)| *path == applied && !start.is_zero())
        .map(|(_, start)| *start)
        .collect()
}

fn playhead(at_ms: u64, paused: bool) -> paper_control::Playhead {
    paper_control::Playhead {
        position_ms: 4_200,
        at_ms,
        duration_ms: 60_000,
        paused,
        rate_permille: paper_control::UNIT_RATE_PERMILLE,
    }
}

fn desktop_app(
    dir: &Path,
    playhead: paper_control::Playhead,
    paused: bool,
) -> (App, UnboundedReceiver<Wake>) {
    let mut app = test_app();
    seed(&mut app, &[wall("a.mp4", "video", 1, 0), wall("b.mp4", "video", 2, 0)]);
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.path = dir.join(&item.name).to_string_lossy().into();
            item.video_file.clone_from(&item.path);
            std::fs::write(&item.path, b"").unwrap();
        }
    });
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    app.runtime_state.picker_output = Some(OUTPUT.into());
    let applied = dir.join(APPLIED).to_string_lossy().into_owned();
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: OUTPUT.into(),
        kind: MediaKind::Video,
        path: applied.clone(),
        current: applied,
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        paused,
        playhead: Some(playhead),
        ..Default::default()
    }];
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    app.runtime_state.footage_start =
        |feed, wake| crate::app::helpers::footage::start(Recording, feed, wake);
    app.scene.begin_open_fade();
    app.open_on_applied();
    (app, rx)
}

#[test]
fn applied_plays_in_step() {
    let dir = tempfile::tempdir().unwrap();
    let head = playhead(paper_control::monotonic_ms() - LAG_MS, false);
    let (mut app, mut rx) = desktop_app(dir.path(), head, false);
    let started = Instant::now();
    while starts(dir.path()).is_empty() {
        assert!(started.elapsed() < WAIT, "no stream opened");
        rest(&mut app, &mut rx);
    }
    let behind = paper_control::monotonic_ms() - head.at_ms;
    let lowest = head.position_ms + LAG_MS;
    for start in starts(dir.path()) {
        let ms = start.as_millis() as u64;
        assert!((lowest..=head.position_ms + behind).contains(&ms), "{ms} not in {lowest}..");
    }
}

#[test]
fn removal_moves_applied() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = desktop_app(dir.path(), playhead(0, false), false);
    let keys: Vec<String> =
        app.library_session.library.catalog().items.iter().map(|item| item.key.clone()).collect();
    assert!(app.scene.desktop_plays(1));
    app.on_event(wall_proto::ev::REMOVED, &serde_json::json!({ "key": keys[0] }));
    assert!(app.scene.desktop_plays(0) && !app.scene.desktop_plays(1));
    app.on_event(wall_proto::ev::REMOVED, &serde_json::json!({ "key": keys[1] }));
    assert!(!app.scene.desktop_plays(0));
}

#[test]
fn applied_holds_paused() {
    let stale = paper_control::monotonic_ms().saturating_sub(STALE_MS);
    let held = Duration::from_millis(4_200);
    for (head_paused, out_paused) in [(true, false), (false, true)] {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = desktop_app(dir.path(), playhead(stale, head_paused), out_paused);
        let started = Instant::now();
        while starts(dir.path()).is_empty() {
            assert!(started.elapsed() < WAIT, "no stream opened");
            rest(&mut app, &mut rx);
        }
        assert_eq!(starts(dir.path()), vec![held], "{head_paused} {out_paused}");
    }
}

const POSTER: Duration = Duration::from_millis(100);
const SHOWN: Duration = Duration::from_millis(6_120);
const ANCHOR: u64 = 81_000;

fn mixed_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>) {
    let (mut app, rx) = footage_app(dir);
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            std::fs::write(&item.scene_clip, b"").unwrap();
        }
        let video = &mut catalog.items[0];
        video.kind = WallpaperKind::Video;
        video.path = std::mem::take(&mut video.scene_clip);
        video.poster_ms = Some(POSTER.as_millis() as u64);
        let image = &mut catalog.items[2];
        image.kind = WallpaperKind::Static;
        image.scene_clip.clear();
    });
    (app, rx)
}

fn playing(app: &mut App, rx: &mut UnboundedReceiver<Wake>, index: usize) -> u64 {
    app.scene.set_current(index, app.library_session.filtered.len());
    let mut now = Instant::now();
    let store = app.library_session.filtered[index];
    settle(app, rx, &mut now, |app| {
        let feed = app.preview_resources.feed.lock().unwrap();
        app.scene.play_token(store).is_some_and(|token| feed.shown(token).is_some())
    });
    app.scene.play_token(store).unwrap()
}

fn sent_start(app: &mut App, index: usize) -> Option<(Value, Value)> {
    use wall_proto::apply_fields::{ANCHOR_MS, START_MS};
    let _ = crate::app::helpers::apply_task(app, index);
    let params = app.daemon.last_wallpaper.as_ref()?;
    Some((params.get(START_MS)?.clone(), params.get(ANCHOR_MS)?.clone()))
}

#[test]
fn first_frame_shown() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let token = playing(&mut app, &mut rx, 0);
    let shown = app.preview_resources.feed.lock().unwrap().shown(token).unwrap();
    assert_eq!(shown.start_ms, POSTER.as_millis() as u64);
    let age = paper_control::monotonic_ms() - shown.anchor_ms.unwrap();
    assert!(age < WAIT.as_millis() as u64, "anchor {age}ms old");
}

#[test]
fn resume_sends_shown() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let token = playing(&mut app, &mut rx, 0);
    app.preview_resources.feed.lock().unwrap().showed(token, SHOWN, ANCHOR);
    assert_eq!(sent_start(&mut app, 0), Some((json!(6_120), json!(ANCHOR))));
}

#[test]
fn resume_skips_paused() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let token = playing(&mut app, &mut rx, 0);
    app.preview_resources.feed.lock().unwrap().showed(token, SHOWN, ANCHOR);
    let store = app.library_session.filtered[0];
    app.scene.set_current(1, app.library_session.filtered.len());
    let mut now = Instant::now();
    settle(&mut app, &mut rx, &mut now, |app| app.scene.play_token(store).is_none());
    assert_eq!(sent_start(&mut app, 0), None);
}

#[test]
fn resume_skips_scene_image() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = mixed_app(&dir);
    let token = playing(&mut app, &mut rx, 1);
    app.preview_resources.feed.lock().unwrap().showed(token, SHOWN, ANCHOR);
    assert_eq!(sent_start(&mut app, 1), None);
    assert_eq!(app.daemon.last_wallpaper.as_ref().unwrap()["type"], "we");
    app.scene.set_current(2, app.library_session.filtered.len());
    rest(&mut app, &mut rx);
    assert_eq!(sent_start(&mut app, 2), None);
    assert_eq!(app.daemon.last_wallpaper.as_ref().unwrap()["type"], "static");
}

fn lanes(app: &App) -> Vec<Canvas> {
    app.preview_resources.feed.lock().unwrap().lanes.iter().map(|lane| lane.canvas).collect()
}

fn playing_app(dir: &tempfile::TempDir, preview: &str) -> (App, UnboundedReceiver<Wake>) {
    for name in ["a", "b", "c"] {
        std::fs::write(dir.path().join(format!("{name}.mp4")), b"").unwrap();
    }
    let (mut app, rx) = footage_app(dir);
    let pick = crate::frontend::settings::SettingsMsg::Pick(
        skwd_config::keys::selector::LIGHTHOUSE_PREVIEW.into(),
        preview.into(),
    );
    drop(update(&mut app, Message::Settings(pick)));
    (app, rx)
}

#[test]
fn everything_bakes_sides() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = playing_app(&dir, "everything");
    let mut now = Instant::now();
    settle(&mut app, &mut rx, &mut now, |app| {
        lanes(app).iter().filter(|canvas| matches!(canvas, Canvas::Bake(_))).count() == 2
    });
    let canvases = lanes(&app);
    assert_eq!(canvases.iter().filter(|canvas| matches!(canvas, Canvas::Layer(_))).count(), 1);
    let player = app.runtime_state.footage.as_ref().expect("player");
    assert_eq!(player.open().len(), 3);
}

#[test]
fn selection_plays_one() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = playing_app(&dir, "selection");
    let mut now = Instant::now();
    settle(&mut app, &mut rx, &mut now, |app| {
        !lanes(app).is_empty() && app.scene.footage_tokens().len() == 1
    });
    tick_frames(&mut app, &mut now, 30);
    pump(&mut app, &mut rx);
    assert!(matches!(lanes(&app)[..], [Canvas::Layer(_)]));
}

#[test]
fn cards_keep_planes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    app.scene.set_current(1, app.library_session.filtered.len());
    rest(&mut app, &mut rx);
    assert_eq!(app.scene.footage_tokens().len(), 1);
    let _ = update(&mut app, Message::KeyNext);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, STEP_FRAMES);
    assert!(app.scene.footage_tokens().is_empty(), "stream stopped");
    assert!(app.scene.render.keep_planes);
}

#[test]
fn back_keeps_planes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    let _ = update(&mut app, Message::KeyFlip);
    rest(&mut app, &mut rx);
    assert!(app.scene.footage_tokens().is_empty(), "streams stopped");
    assert!(app.scene.render.keep_planes);
    let _ = update(&mut app, Message::KeyFlip);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, BACK_FRAMES);
    assert!(app.scene.render.keep_planes);
}

#[test]
fn planes_expire() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    rest(&mut app, &mut rx);
    assert_eq!(app.scene.planes_deadline(), None);
    let _ = update(&mut app, Message::KeyFlip);
    rest(&mut app, &mut rx);
    let deadline = app.scene.planes_deadline().expect("planes deadline");
    frame(&mut app, deadline, 1280.0, 720.0);
    assert!(!app.scene.render.keep_planes);
    assert_eq!(app.scene.planes_deadline(), None);
}

#[test]
fn stash_drops_planes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = footage_app(&dir);
    app.runtime_state.overlay = Some(iced::window::Id::unique());
    rest(&mut app, &mut rx);
    assert!(app.scene.render.keep_planes);
    let _ = update(&mut app, Message::Stash);
    assert!(!app.scene.render.keep_planes);
    assert_eq!(app.scene.planes_deadline(), None);
}
