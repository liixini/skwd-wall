use super::crescents::{land, nest_app};
use super::*;
use crate::app::controls;
use crate::contracts::settings::FLIP_EFFECTS;
use crate::domain::input::MouseButton;
use crate::frontend::ui::{BackControl, back_covers};
use crate::rendering::scene::BACKFACE;
use crate::rendering::scene::atlas::AtlasMap;

const WALLS: usize = 12;
const SETTLE: usize = 150;
const PAUSE: usize = 6;
const DRAWN: usize = 3;
const GONE: usize = 36;
const LANDSCAPE: (f32, f32) = (1280.0, 720.0);
const PORTRAIT: (f32, f32) = (768.0, 1366.0);
const SPEEDS_MS: [f32; 2] = [100.0, 5000.0];
const GRID: f32 = 16.0;
const NOWHERE: (f32, f32) = (-5000.0, -5000.0);
const FULLSCREEN: [&str; 3] = ["lighthouse", "crescents", "bias"];
const TOGGLES: [(usize, bool); 5] =
    [(0, true), (SETTLE, false), (PAUSE, true), (PAUSE, false), (PAUSE, true)];
const TAG: &str = "beach";
const CHIPLESS: &str = "hand";
const GRIDS: [&str; 3] = ["wall", "hex", "collection"];
const TURNING: [&str; 4] = ["slices", "depth", "sandy", "hand"];
const SHADED: [&str; 3] = ["slices", "depth", "sandy"];
const SCAN: f32 = 2.0;
const PROBES: [f32; 5] = [0.0, -0.45, 0.45, -0.9, 0.9];
const LATEST_MS: u128 = 100;
const SLOW_MS: f32 = 3000.0;
const FRONT_MS: [(&str, u128); 9] = [
    ("Ignite", 895),
    ("Edge Fracture", 423),
    ("Tonal Wipe", 541),
    ("Ash", 473),
    ("Light Streaks", 971),
    ("Pixel Sort", 769),
    ("Rack Focus", 1286),
    ("Topographic", 603),
    ("Tonal Layers", 708),
];
const MODES: [&str; 10] = [
    "lighthouse",
    "crescents",
    "bias",
    "slices",
    "depth",
    "hand",
    "sandy",
    "wall",
    "hex",
    "collection",
];
const SPOTS: [Spot; 4] = [
    Spot::Tag,
    Spot::Control(BackControl::Favourite),
    Spot::Control(BackControl::AddTag),
    Spot::Body,
];
const OPEN_BODY: [(&str, bool, bool); 10] = [
    ("lighthouse", true, true),
    ("crescents", true, true),
    ("bias", true, true),
    ("slices", false, false),
    ("depth", false, false),
    ("hand", true, false),
    ("sandy", true, false),
    ("wall", true, false),
    ("hex", true, false),
    ("collection", true, false),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Tag,
    Control(BackControl),
    Body,
}

fn aim(app: &App) -> (f32, f32) {
    let hits = &app.scene.render.hits;
    let card = hits.iter().find(|hit| hit.index == app.scene.current).expect("current card");
    PROBES
        .iter()
        .flat_map(|dy| {
            PROBES.iter().map(move |dx| (card.cx + dx * card.hw, card.cy + dy * card.hh))
        })
        .find(|&(x, y)| {
            hits.iter().find(|hit| hit.contains(x, y)).is_some_and(|hit| hit.index == card.index)
        })
        .expect("clickable point")
}

fn grid((width, height): (f32, f32)) -> impl Iterator<Item = (f32, f32)> {
    let steps = move |size: f32| (1..(size / GRID) as usize).map(|step| step as f32 * GRID);
    steps(height).flat_map(move |y| steps(width).map(move |x| (x, y)))
}

fn card_at(app: &App, (x, y): (f32, f32)) -> Option<usize> {
    app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index)
}

fn other_cards(app: &App) -> Vec<(f32, f32)> {
    grid(app.scene.viewport)
        .filter(|&at| card_at(app, at).is_some_and(|idx| idx != app.scene.current))
        .collect()
}

fn run_frames(app: &mut App, now: &mut Instant, (width, height): (f32, f32), count: usize) {
    for _ in 0..count {
        *now = (*now).max(app.runtime_state.clock.now()) + FRAME_STEP;
        frame(app, *now, width, height);
    }
}

struct Release {
    ms: u128,
    cued: bool,
}

#[derive(Debug, PartialEq)]
struct Outcome {
    calls: Vec<String>,
    current: usize,
    open: bool,
    exits: bool,
}

struct Rig {
    app: App,
    now: Instant,
    screen: (f32, f32),
    at: (f32, f32),
    others: Vec<(f32, f32)>,
    key: String,
    _dir: tempfile::TempDir,
}

impl Rig {
    fn new(mode: &str) -> Self {
        Self::sized(mode, LANDSCAPE)
    }

    fn sized(mode: &str, screen: (f32, f32)) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = nest_app(&dir, "static", mode, WALLS);
        let mut now = Instant::now();
        land(&mut app, &mut rx, &mut now);
        app.scene.touch();
        run_frames(&mut app, &mut now, screen, SETTLE);
        let at = aim(&app);
        let others = other_cards(&app);
        let session = &app.library_session;
        let slot = session.filtered[app.scene.current] as usize;
        let key = session.library.catalog().items[slot].key.clone();
        Self { app, now, screen, at, others, key, _dir: dir }
    }

    fn frames(&mut self, count: usize) {
        run_frames(&mut self.app, &mut self.now, self.screen, count);
    }

    fn click(&mut self, button: MouseButton) -> Outcome {
        drain_calls(&self.app);
        let (x, y) = self.at;
        let _ = update(&mut self.app, Message::Click(x, y, button));
        Outcome {
            calls: drain_calls(&self.app).into_iter().map(|(method, _)| method).collect(),
            current: self.app.scene.current,
            open: self.app.scene.flip_open(),
            exits: self.app.scene.exiting(),
        }
    }

    fn right_click(&mut self) -> bool {
        self.click(MouseButton::Right).open
    }

    fn fold(&mut self, frames: usize) {
        self.right_click();
        self.frames(SETTLE);
        self.right_click();
        self.frames(frames);
        assert!(!self.app.scene.flip_open());
    }

    fn on_back(&self, (x, y): (f32, f32)) -> bool {
        self.app.scene.render.back.as_ref().is_some_and(|back| back_covers(back, x, y))
    }

    fn textured(mode: &str) -> Self {
        let mut rig = Self::new(mode);
        let mut atlas = AtlasMap::new(WALLS);
        for idx in 0..WALLS {
            atlas.near.acquire(idx);
            atlas.near.mark_ready(idx);
        }
        rig.app.preview_resources.atlas = Some(atlas);
        rig.app.scene.touch();
        rig.frames(SETTLE);
        rig
    }

    fn turned(&self) -> bool {
        self.app
            .scene
            .render
            .instances
            .iter()
            .any(|inst| inst.flip[0] > 0.0 || inst.misc[3] & BACKFACE != 0)
    }

    fn held(&self) -> bool {
        let id = self.app.scene.card_flip_effect() as usize;
        let cut = FLIP_EFFECTS[id].turned_above;
        self.app
            .scene
            .render
            .instances
            .iter()
            .any(|inst| inst.flip[0] > cut || inst.misc[3] & BACKFACE != 0)
    }

    fn release(&mut self) -> Release {
        self.right_click();
        self.frames(SETTLE * 2);
        self.right_click();
        let mut cued = true;
        for frame in 1..SETTLE * 2 {
            self.frames(1);
            self.at = aim(&self.app);
            let held = self.held();
            let found = self.click(MouseButton::Left);
            assert!(!found.exits, "frame {frame}");
            cued &= applies(&found.calls) != held;
            if applies(&found.calls) {
                let ms = (FRAME_STEP * u32::try_from(frame).unwrap()).as_millis();
                return Release { ms, cued };
            }
        }
        panic!("stays turned");
    }

    fn effect(mode: &str, name: &str) -> Self {
        let mut rig = Self::textured(mode);
        let id = FLIP_EFFECTS.iter().position(|effect| effect.name == name).expect("effect");
        rig.app.scene.set_effect(u32::try_from(id).unwrap());
        rig
    }

    fn tagged(mode: &str) -> Self {
        let mut rig = Self::new(mode);
        let key = rig.key.clone();
        edit_catalog(&mut rig.app, |catalog| {
            catalog.tags.insert(key, vec![String::from(TAG)]);
        });
        rig.right_click();
        rig.frames(SETTLE);
        rig
    }

    fn aim_at(&mut self, spot: Spot) -> bool {
        let back = self.app.scene.render.back.as_ref().expect("back placed");
        let layout = crate::frontend::ui::back_layout(back);
        let rect = match spot {
            Spot::Body => {
                self.at = (back.cx, back.cy);
                return true;
            }
            Spot::Tag => layout.tags.first().copied(),
            Spot::Control(wanted) => layout
                .controls()
                .into_iter()
                .find_map(|(control, rect)| (control == wanted).then_some(rect)),
        };
        let Some(rect) = rect else { return false };
        let steps = |half: f32| {
            let count = (half * 2.0 / SCAN) as i32;
            (-count..=count).map(|step| step as f32 * SCAN)
        };
        let inside: Vec<(f32, f32)> = steps(back.hh)
            .flat_map(|dy| steps(back.hw).map(move |dx| (back.cx + dx, back.cy + dy)))
            .filter(|&(x, y)| crate::frontend::ui::back_contains(back, &layout, rect, x, y))
            .collect();
        self.at = inside[inside.len() / 2];
        true
    }

    fn keeps_tag(&self) -> bool {
        self.app.library_session.library.catalog().tags[&self.key] == [TAG]
    }
}

fn stuck(
    modes: &[&'static str],
    rig: impl Fn(&str) -> Rig,
    script: &[(usize, bool)],
) -> Vec<(&'static str, usize)> {
    modes
        .iter()
        .filter_map(|&mode| {
            let mut rig = rig(mode);
            let missed = script.iter().position(|&(wait, open)| {
                rig.frames(wait);
                rig.right_click() != open
            });
            missed.map(|click| (mode, click + 1))
        })
        .collect()
}

#[test]
fn reopens_mid_close() {
    assert_eq!(stuck(&MODES, Rig::new, &TOGGLES), []);
}

#[test]
fn reopens_in_portrait() {
    assert_eq!(stuck(&FULLSCREEN, |mode| Rig::sized(mode, PORTRAIT), &TOGGLES), []);
}

#[test]
fn reopens_at_any_speed() {
    for speed in SPEEDS_MS {
        let timed = |mode: &str| {
            let mut rig = Rig::new(mode);
            rig.app.scene.set_card_flip_options(speed, true, true);
            rig
        };
        assert_eq!(stuck(&MODES, timed, &TOGGLES), [], "{speed} ms");
    }
}

#[test]
fn reopens_without_animation() {
    let still = |mode: &str| {
        let mut rig = Rig::new(mode);
        rig.app.scene.set_card_flip_options(SPEEDS_MS[0], false, false);
        rig
    };
    assert_eq!(stuck(&MODES, still, &TOGGLES), []);
}

#[test]
fn reverses_mid_open() {
    let script = [(0, true), (PAUSE, false), (PAUSE, true)];
    assert_eq!(stuck(&MODES, Rig::new, &script), []);
}

#[test]
fn rapid_clicks_toggle() {
    let script = [(0, true), (0, false), (0, true), (0, false), (0, true)];
    assert_eq!(stuck(&MODES, Rig::new, &script), []);
}

fn beside_fold(mode: &str, screen: (f32, f32), wait: usize) -> Option<Rig> {
    let mut rig = Rig::sized(mode, screen);
    rig.fold(wait);
    let shown = |at| FULLSCREEN.contains(&mode) || card_at(&rig.app, at).is_some();
    rig.at = rig.others.iter().copied().find(|&at| !rig.on_back(at) && shown(at))?;
    Some(rig)
}

fn at_rest(mode: &str, screen: (f32, f32), at: (f32, f32), button: MouseButton) -> Outcome {
    let mut rig = Rig::sized(mode, screen);
    rig.at = at;
    rig.click(button)
}

#[test]
fn right_click_selects_other() {
    for (mode, screen) in
        FULLSCREEN.into_iter().flat_map(|mode| [(mode, LANDSCAPE), (mode, PORTRAIT)])
    {
        for wait in [DRAWN, PAUSE, GONE] {
            let mut rig = beside_fold(mode, screen, wait).expect("card beside");
            let found = rig.click(MouseButton::Right);
            assert_eq!(found, at_rest(mode, screen, rig.at, MouseButton::Right), "{mode} {wait}");
            assert!(found.current != 0 && !found.open, "{mode} {wait}");
        }
    }
}

#[test]
fn left_click_acts_beside() {
    for (mode, wait) in
        MODES.into_iter().flat_map(|mode| [(mode, DRAWN), (mode, PAUSE), (mode, GONE)])
    {
        let Some(mut rig) = beside_fold(mode, LANDSCAPE, wait) else {
            assert_eq!(mode, "collection");
            continue;
        };
        let found = rig.click(MouseButton::Left);
        assert_eq!(found, at_rest(mode, LANDSCAPE, rig.at, MouseButton::Left), "{mode} {wait}");
    }
}

fn stepped_click(aim: impl Fn(&Rig) -> (f32, f32)) {
    let steps = || [Message::KeyNext, Message::KeyEdge { last: true }, Message::Wheel(-1.0)];
    let modes = FULLSCREEN.into_iter().chain(TURNING);
    for (mode, step) in modes.flat_map(|mode| steps().map(|step| (mode, step))) {
        let mut rig = Rig::new(mode);
        rig.fold(DRAWN);
        let _ = update(&mut rig.app, step);
        let target = rig.app.acting();
        assert_ne!(target, 0, "{mode}");
        rig.at = aim(&rig);
        rig.right_click();
        rig.frames(SETTLE);
        assert_eq!((rig.app.scene.current, rig.app.scene.flip_open()), (target, false), "{mode}");
    }
}

#[test]
fn stepped_fold_stays() {
    stepped_click(|rig| grid(rig.screen).find(|&at| rig.on_back(at)).expect("folding back"));
}

#[test]
fn empty_click_keeps_step() {
    stepped_click(|rig| {
        assert!(card_at(&rig.app, NOWHERE).is_none() && !rig.on_back(NOWHERE));
        NOWHERE
    });
}

fn chipped() -> impl Iterator<Item = &'static str> {
    MODES.into_iter().filter(|&mode| mode != CHIPLESS)
}

impl Rig {
    fn right_click_folding_tag(mode: &str) -> Self {
        let mut rig = Self::tagged(mode);
        rig.right_click();
        rig.frames(PAUSE);
        assert!(rig.aim_at(Spot::Tag));
        rig.right_click();
        rig
    }
}

#[test]
fn folding_keeps_tags() {
    let lost: Vec<_> =
        chipped().filter(|mode| !Rig::right_click_folding_tag(mode).keeps_tag()).collect();
    assert_eq!(lost, [""; 0]);
}

#[test]
fn folding_tag_reopens() {
    let shut: Vec<_> = chipped()
        .filter(|mode| {
            let scene = &Rig::right_click_folding_tag(mode).app.scene;
            !scene.flip_open() || scene.flipped() != Some(scene.current)
        })
        .collect();
    assert_eq!(shut, [""; 0]);
}

#[test]
fn open_removes_tag() {
    let kept: Vec<_> = chipped()
        .filter(|mode| {
            let mut rig = Rig::tagged(mode);
            assert!(rig.aim_at(Spot::Tag));
            !rig.right_click() || rig.keeps_tag()
        })
        .collect();
    assert_eq!(kept, [""; 0]);
}

fn left_click(mode: &str, spot: Spot) -> Option<(Rig, Outcome)> {
    let mut rig = Rig::tagged(mode);
    rig.aim_at(spot).then(|| {
        let found = rig.click(MouseButton::Left);
        (rig, found)
    })
}

fn applies(calls: &[String]) -> bool {
    calls.iter().any(|method| method == "wall.apply")
}

fn folding(mode: &str, spot: Spot, wait: usize) -> Option<Rig> {
    let mut rig = Rig::tagged(mode);
    rig.right_click();
    rig.frames(DRAWN);
    if !rig.aim_at(spot) {
        return None;
    }
    rig.frames(wait - DRAWN);
    Some(rig)
}

#[test]
fn folding_swallows_clicks() {
    let quiet = Outcome { calls: Vec::new(), current: 0, open: false, exits: false };
    let acted: Vec<_> = MODES
        .into_iter()
        .flat_map(|mode| SPOTS.map(|spot| (mode, spot)))
        .filter(|&(mode, spot)| {
            folding(mode, spot, DRAWN).is_some_and(|mut rig| {
                let found = rig.click(MouseButton::Left);
                found != quiet || rig.app.tags.editing || !rig.keeps_tag()
            })
        })
        .collect();
    assert_eq!(acted, []);
}

#[test]
fn folded_click_acts() {
    for (mode, spot) in MODES.into_iter().flat_map(|mode| SPOTS.map(|spot| (mode, spot))) {
        let wait = if TURNING.contains(&mode) { SETTLE } else { GONE };
        let Some(mut rig) = folding(mode, spot, wait) else { continue };
        let mut rest = Rig::new(mode);
        rest.at = rig.at;
        if card_at(&rest.app, rest.at).is_none() {
            continue;
        }
        let expected = rest.click(MouseButton::Left);
        assert_eq!(rig.click(MouseButton::Left), expected, "{mode} {spot:?}");
    }
}

#[test]
fn folding_beside_reopens() {
    for (mode, wait) in GRIDS.into_iter().flat_map(|mode| [(mode, DRAWN), (mode, PAUSE)]) {
        let mut rig = Rig::new(mode);
        rig.at = rig.others[0];
        assert!(rig.right_click(), "{mode} open");
        rig.frames(SETTLE);
        let flipped = rig.app.scene.flipped();
        assert_ne!(flipped, Some(rig.app.scene.current), "{mode} beside");
        rig.right_click();
        rig.frames(wait);
        let back = rig.app.scene.render.back.as_ref().expect("folding back");
        rig.at = (back.cx, back.cy);
        assert!(rig.right_click(), "{mode} {wait}");
        assert_eq!(rig.app.scene.flipped(), flipped, "{mode} {wait}");
    }
}

#[test]
fn turned_card_swallows() {
    for mode in TURNING {
        let found = Rig::textured(mode).release();
        println!("{mode} takes clicks after {} ms", found.ms);
        assert!(found.cued, "{mode}");
        assert!(found.ms > (FRAME_STEP * u32::try_from(GONE).unwrap()).as_millis(), "{mode}");
    }
    for effect in &FLIP_EFFECTS {
        let found = Rig::effect("slices", effect.name).release();
        println!("slices {} takes clicks after {} ms", effect.name, found.ms);
        assert!(found.cued, "{}", effect.name);
    }
}

#[test]
fn holds_match_recordings() {
    let off: Vec<_> = FRONT_MS
        .into_iter()
        .map(|(name, front)| (name, front, Rig::effect("slices", name).release().ms))
        .filter(|&(_, front, held)| !(front..=front + LATEST_MS).contains(&held))
        .collect();
    assert_eq!(off, []);
}

#[test]
fn hold_follows_speed() {
    let usual = Rig::effect("slices", FRONT_MS[0].0).release().ms;
    let mut slow = Rig::effect("slices", FRONT_MS[0].0);
    slow.app.scene.set_card_flip_options(SLOW_MS, true, true);
    let held = slow.release().ms;
    println!("{usual} ms at the usual speed, {held} ms at {SLOW_MS} ms");
    assert!(held.abs_diff(usual * 2) <= 2 * FRAME_STEP.as_millis(), "{usual} {held}");
}

#[test]
fn unshaded_card_acts() {
    for mode in SHADED {
        let mut rig = Rig::new(mode);
        rig.app.scene.set_card_flip_options(SPEEDS_MS[1], false, true);
        rig.fold(SETTLE);
        assert!(!rig.turned(), "{mode}");
        rig.at = aim(&rig.app);
        assert!(applies(&rig.click(MouseButton::Left).calls), "{mode}");
    }
}

#[test]
fn open_click_acts() {
    for mode in MODES {
        if mode != CHIPLESS {
            let (rig, _) = left_click(mode, Spot::Tag).expect("chip");
            assert!(!rig.keeps_tag(), "{mode} tag");
        }
        let favourite = Spot::Control(BackControl::Favourite);
        let (_, found) = left_click(mode, favourite).expect("favourite");
        assert_eq!(found.calls, ["wall.set_favourite"], "{mode}");
        let add = Spot::Control(BackControl::AddTag);
        let (rig, _) = left_click(mode, add).expect("add tag");
        assert!(rig.app.tags.editing, "{mode} editor");
    }
    let body = MODES.map(|mode| {
        let (_, found) = left_click(mode, Spot::Body).expect("body");
        (mode, applies(&found.calls), found.exits)
    });
    assert_eq!(body, OPEN_BODY);
}

#[test]
fn fold_leaves_map() {
    let face = controls::Surface::Card.id(controls::CARD_FACE);
    let card = controls::Surface::Card.id("");
    let wrong: Vec<_> = MODES
        .into_iter()
        .filter_map(|mode| {
            let mut rig = Rig::new(mode);
            rig.fold(DRAWN);
            let listed: Vec<String> = controls::published(&rig.app)
                .into_iter()
                .map(|control| control.id)
                .filter(|id| id.starts_with(&card))
                .collect();
            let clickable: Vec<String> = rig
                .app
                .scene
                .render
                .hits
                .iter()
                .filter(|hit| !rig.on_back((hit.cx, hit.cy)))
                .map(|hit| format!("{face}.{}", hit.index))
                .collect();
            (listed != clickable).then_some((mode, listed, clickable))
        })
        .collect();
    assert_eq!(wrong, []);
}
