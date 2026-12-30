use super::*;
use crate::domain::input::MouseButton;
use crate::frontend::scene::lighthouse::FOLD;

const WALLS: usize = 12;
const MODES: [&str; 2] = ["crescents", "bias"];
const SCREENS: [(f32, f32); 2] = [(1366.0, 768.0), (768.0, 1366.0)];
const SETTLE: usize = 200;
const STARTED: usize = 3;
const PROBE: usize = 24;

struct Rig {
    app: App,
    now: Instant,
}

fn rig(mode: &str, screen: (f32, f32)) -> Rig {
    let mut app = test_app();
    let walls: Vec<Value> = (0..WALLS)
        .map(|idx| {
            let kind = if idx % 3 == 2 { "video" } else { "static" };
            let file = format!("w{idx:02}.png");
            let mut item = wall(&file, kind, idx as i64, 0);
            item["key"] = json!(format!("{kind}:{file}"));
            item["path"] = json!(format!("/wall/{file}"));
            item
        })
        .collect();
    seed(&mut app, &walls);
    app.scene.viewport = screen;
    let _ = update(&mut app, Message::SetViewMode(mode.to_owned()));
    let now = Instant::now();
    app.runtime_state.clock.pin(now);
    let mut rig = Rig { app, now };
    rig.frames(SETTLE);
    rig
}

impl Rig {
    fn frames(&mut self, count: usize) {
        let (width, height) = self.app.scene.viewport;
        for _ in 0..count {
            self.now = self.now.max(self.app.runtime_state.clock.now()) + FRAME_STEP;
            frame(&mut self.app, self.now, width, height);
        }
    }

    fn hit(&self, (x, y): (f32, f32)) -> Option<usize> {
        self.app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index)
    }

    fn aim(&self, want: impl Fn(usize) -> bool) -> (f32, f32) {
        let (width, height) = self.app.scene.viewport;
        let step = |side: f32, at: usize| side * (at as f32 + 0.5) / PROBE as f32;
        let points = (0..PROBE).flat_map(|col| (0..PROBE).map(move |row| (col, row)));
        let mut points = points.map(|(col, row)| (step(width, col), step(height, row)));
        points.find(|&point| self.hit(point).is_some_and(&want)).expect("card on screen")
    }

    fn click(&mut self, point: (f32, f32), button: MouseButton) {
        let _ = update(&mut self.app, Message::Click(point.0, point.1, button));
    }

    fn open(&mut self) {
        let current = self.app.scene.current;
        self.click(self.aim(|idx| idx == current), MouseButton::Right);
        self.frames(SETTLE);
    }
}

fn each(test: impl Fn(Rig, &str)) {
    for mode in MODES {
        for screen in SCREENS {
            test(rig(mode, screen), mode);
        }
    }
}

#[test]
fn right_click_opens() {
    each(|mut rig, mode| {
        rig.open();
        let scene = &rig.app.scene;
        assert!(scene.flip_open(), "{mode}");
        assert_eq!(scene.flipped(), Some(scene.current));
        assert!(scene.render.hits.is_empty(), "{mode} hits");
        let (width, height) = scene.viewport;
        let back = scene.render.back.as_ref().expect("back placed");
        assert!(back.cx - back.hw >= 0.0 && back.cy - back.hh >= 0.0, "{mode}");
        assert!(back.cx + back.hw <= width && back.cy + back.hh <= height, "{mode}");
        assert!(!scene.render.overlay);
    });
}

#[test]
fn right_click_steers() {
    each(|mut rig, mode| {
        let before = rig.app.scene.current;
        rig.click(rig.aim(|idx| idx != before), MouseButton::Right);
        rig.frames(SETTLE);
        assert_ne!(rig.app.scene.current, before, "{mode}");
        assert!(!rig.app.scene.flip_open());
        assert!(rig.app.scene.render.back.is_none());
    });
}

#[test]
fn flip_key_toggles() {
    each(|mut rig, mode| {
        let _ = update(&mut rig.app, Message::KeyFlip);
        rig.frames(SETTLE);
        assert!(rig.app.scene.flip_open(), "{mode}");
        let _ = update(&mut rig.app, Message::KeyFlip);
        rig.frames(SETTLE);
        assert!(rig.app.scene.flipped().is_none(), "{mode}");
        assert!(rig.app.scene.render.back.is_none());
        assert!(!rig.app.scene.render.hits.is_empty());
    });
}

#[test]
fn escape_closes() {
    each(|mut rig, mode| {
        rig.open();
        let _ = update(&mut rig.app, Message::Exit);
        assert!(!rig.app.scene.flip_open(), "{mode}");
        rig.frames(SETTLE);
        assert!(rig.app.scene.flipped().is_none());
        assert!(!rig.app.scene.render.hits.is_empty());
    });
}

#[test]
fn filter_closes() {
    each(|mut rig, mode| {
        rig.open();
        let _ = update(&mut rig.app, Message::SetTypeFilter(String::from("video")));
        rig.frames(SETTLE);
        assert!(rig.app.scene.flipped().is_none(), "{mode}");
        assert!(rig.app.scene.render.back.is_none());
    });
}

#[test]
fn fold_settles_idle() {
    each(|mut rig, mode| {
        assert!(!rig.app.scene.is_animating(), "{mode}");
        let current = rig.app.scene.current;
        rig.click(rig.aim(|idx| idx == current), MouseButton::Right);
        rig.frames(STARTED);
        assert!(rig.app.scene.is_animating(), "{mode}");
        rig.frames(SETTLE);
        assert!(rig.app.scene.flip_open());
        assert!(!rig.app.scene.is_animating(), "{mode}");
    });
}

#[test]
fn back_dims_scene() {
    each(|mut rig, mode| {
        let dimmed = |rig: &Rig| {
            let fills = rig.app.scene.render.instances.iter().map(|inst| inst.fill);
            fills
                .filter(|&[r, g, b, a]| [r, g, b] == [0.0; 3] && (a - FOLD.dim).abs() < 1e-4)
                .count()
        };
        assert_eq!(dimmed(&rig), 0, "{mode}");
        rig.open();
        assert_eq!(dimmed(&rig), 1, "{mode}");
    });
}

#[test]
fn back_click_picks() {
    each(|mut rig, mode| {
        rig.open();
        drain_calls(&rig.app);
        let back = rig.app.scene.render.back.clone().expect("back placed");
        rig.click((back.cx, back.cy), MouseButton::Left);
        assert!(rig.app.scene.exiting(), "{mode}");
        let calls = drain_calls(&rig.app);
        assert!(calls.iter().any(|(method, _)| method == "wall.apply"), "{mode}");
    });
}
