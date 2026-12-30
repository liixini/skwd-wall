use std::collections::HashSet;

use futures_channel::mpsc::UnboundedReceiver;

use super::*;
use crate::infrastructure::footage::{TURNING, encode};
use crate::infrastructure::runtime::Wake;
use skwd_config::keys::selector;

const OUTPUT: &str = "DP-1";
const WALLS: usize = 12;
const VIDEO_EVERY: usize = 3;
const WAIT: Duration = Duration::from_secs(5);
const PLAN_LIMIT: usize = 120;
const NOTCHES: usize = 10;
const NOTCH_FRAMES: usize = 6;
const OWNER: [(&str, &str); 5] = [
    (selector::LIGHTHOUSE_SCROLL, "coast"),
    (selector::LIGHTHOUSE_PREVIEW, "everything"),
    (selector::LIGHTHOUSE_EDGE, "right"),
    (selector::LIGHTHOUSE_SLICES, "wide"),
    (selector::LIGHTHOUSE_LOOK, "cascade"),
];

struct Dial {
    app: App,
    rx: UnboundedReceiver<Wake>,
    now: Instant,
    opened: HashSet<u64>,
    _dir: tempfile::TempDir,
}

impl Dial {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut app = test_app();
        let walls: Vec<Value> = (0..WALLS)
            .map(|idx| {
                let kind = if idx % VIDEO_EVERY == 0 { "video" } else { "we" };
                wall(&format!("w{idx:02}"), kind, idx as i64, 0)
            })
            .collect();
        seed(&mut app, &walls);
        let base = encode(dir.path(), "base.mp4", TURNING, &["-c:v", "libx264"]);
        edit_catalog(&mut app, |catalog| {
            for item in &mut catalog.items {
                let clip = dir.path().join(format!("{}.mp4", item.name));
                std::fs::copy(&base, &clip).unwrap();
                let clip = clip.to_string_lossy().into_owned();
                if item.kind == WallpaperKind::Video {
                    item.path = clip;
                } else {
                    item.we_id.clone_from(&item.name);
                    item.scene_clip = clip;
                }
            }
        });
        for (key, value) in OWNER {
            app.config.save_key(key, json!(value));
        }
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
        let now = Instant::now();
        app.runtime_state.clock.pin(now);
        let mut dial = Self { app, rx, now, opened: HashSet::new(), _dir: dir };
        let started = Instant::now();
        while dial.thumbs() > 0 {
            assert!(started.elapsed() < WAIT, "dial never sharpened");
            dial.frame();
        }
        dial
    }

    fn frame(&mut self) {
        tick_frames(&mut self.app, &mut self.now, 1);
        let mut waiting: HashSet<u64> = self
            .app
            .scene
            .footage_tokens()
            .into_iter()
            .filter(|token| self.opened.insert(*token))
            .collect();
        let started = Instant::now();
        loop {
            if let Ok(wake) = self.rx.try_recv() {
                if let Wake::Footage(token) = wake {
                    waiting.remove(&token);
                }
                if matches!(wake, Wake::Footage(_) | Wake::Sharp(..)) {
                    let _ = update(&mut self.app, Message::Daemon(wake));
                }
                continue;
            }
            let open = self.app.scene.footage_tokens();
            waiting.retain(|token| open.contains(token));
            let decoding = self.app.scene.sharp_in_flight();
            if (waiting.is_empty() && !decoding) || started.elapsed() > WAIT {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn thumbs(&self) -> usize {
        let wedges = sharp_wedges(&self.app);
        if wedges.is_empty() {
            return WALLS;
        }
        wedges.iter().filter(|(_, sharp, _)| !sharp).count()
    }

    fn planned(&mut self, step: Message) -> Option<usize> {
        let count = self.app.library_session.filtered.len();
        let store = self.app.library_session.filtered[(self.app.scene.current + 1) % count];
        let _ = update(&mut self.app, step);
        (1..=PLAN_LIMIT).find(|_| {
            tick_frames(&mut self.app, &mut self.now, 1);
            self.app.scene.play_token(store).is_some()
        })
    }

    fn scroll(&mut self, step: fn() -> Message) -> usize {
        let mut thumbs = 0;
        for _ in 0..NOTCHES {
            let _ = update(&mut self.app, step());
            for _ in 0..NOTCH_FRAMES {
                self.frame();
                thumbs += self.thumbs();
            }
        }
        thumbs
    }
}

fn wheel() -> Message {
    Message::Wheel(-1.0)
}

fn key() -> Message {
    Message::KeyNext
}

#[test]
fn wheel_plays_like_key() {
    let key = Dial::new().planned(key()).expect("key planned");
    let wheel = Dial::new().planned(wheel());
    assert!(wheel.is_some_and(|wheel| wheel <= key), "wheel {wheel:?} key {key}");
}

#[test]
fn wheel_sharpens_like_key() {
    let key = Dial::new().scroll(key);
    let wheel = Dial::new().scroll(wheel);
    assert!(wheel <= key, "thumb frames: wheel {wheel} key {key}");
}
