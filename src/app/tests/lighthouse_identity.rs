use std::sync::Arc;

use futures_channel::mpsc::UnboundedReceiver;
use image::{Rgba, RgbaImage};

use super::*;
use crate::app::scene::Exit;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::contracts::picker::LighthouseEdge;
use std::collections::HashMap;

use crate::contracts::picker::LighthouseSlices;
use crate::contracts::rendering::{INSTANCE_FLAGS, SECTOR, SHARP, SHARP_LAYER};
use crate::domain::input::MouseButton;
use crate::frontend::scene::lighthouse::{DEG, EdgeFrame, FAN, Lens, centre, fan};
use crate::infrastructure::mirror::{Feed, Miss};
use crate::infrastructure::runtime::Wake;

const OUTPUT: &str = "DP-1";
const WALLS: usize = 30;
const SCREEN: (f32, f32) = (1280.0, 720.0);
const HALF: f32 = FAN.half;
const EPS: f32 = 1e-4;

struct Rig {
    app: App,
    frame: EdgeFrame,
    rx: UnboundedReceiver<Wake>,
    now: Instant,
    dir: tempfile::TempDir,
}

const ADDED: usize = 31;

const STEP: usize = 80;

fn colour(idx: usize) -> [u8; 4] {
    let level = |part: usize| (part * STEP) as u8;
    [level(idx % 4), level(idx / 4 % 4), level(idx / 16 * 2) + 40, 255]
}

fn shows(pixel: &[u8], want: [u8; 4]) -> bool {
    let gap = |idx: usize| -> u32 {
        pixel.iter().zip(colour(idx)).map(|(got, want)| u32::from(got.abs_diff(want)).pow(2)).sum()
    };
    (0..=ADDED).min_by_key(|idx| gap(*idx)).is_some_and(|idx| colour(idx) == want)
}

fn tint(name: &str) -> [u8; 4] {
    colour(name.trim_start_matches('w').trim_end_matches(".png").parse().unwrap())
}

fn rig(edge: LighthouseEdge) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let mut app = test_app();
    let walls: Vec<Value> = (0..WALLS)
        .map(|idx| {
            let kind = if idx % 4 == 3 { "video" } else { "static" };
            let mut item = wall(&format!("w{idx:02}.png"), kind, ((idx * 11) % WALLS) as i64, 0);
            item["key"] = json!(format!("key-{idx}"));
            item
        })
        .collect();
    seed(&mut app, &walls);
    edit_catalog(&mut app, |catalog| {
        for (idx, item) in catalog.items.iter_mut().enumerate() {
            let path = dir.path().join(&item.name);
            RgbaImage::from_pixel(16, 8, Rgba(colour(idx))).save(&path).unwrap();
            item.key = format!("key-{idx}");
            item.path = path.to_string_lossy().into_owned();
            if idx % 5 == 1 {
                catalog.hidden.insert(item.key.clone());
            }
        }
    });
    app.refilter();
    app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_EDGE, json!(edge.as_key()));
    app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_EXIT, json!("lamp"));
    app.scene.viewport = SCREEN;
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    app.runtime_state.picker_output = Some(OUTPUT.into());
    let applied = app.library_session.filtered[7] as usize;
    app.daemon.output_statuses = vec![OutputStatus {
        name: OUTPUT.into(),
        kind: MediaKind::Static,
        path: app.library_session.library.catalog().items[applied].path.clone(),
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        ..Default::default()
    }];
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    app.runtime_state.mirror.dir = Some(dir.path().to_path_buf());
    let frame = EdgeFrame::new(edge, [SCREEN.0, SCREEN.1]);
    let now = Instant::now();
    app.runtime_state.clock.pin(now);
    Rig { app, frame, rx, now, dir }
}

impl Rig {
    fn settle(&mut self) {
        for _ in 0..40 {
            tick_frames(&mut self.app, &mut self.now, 5);
            while self.app.scene.sharp_in_flight() {
                let wake = sharp_wake(&mut self.rx);
                let _ = update(&mut self.app, Message::Daemon(wake));
            }
        }
        tick_frames(&mut self.app, &mut self.now, 60);
    }

    fn store(&self, filtered: usize) -> usize {
        self.app.library_session.filtered[filtered] as usize
    }

    fn check(&self, what: &str) {
        let scene = &self.app.scene;
        let items = &self.app.library_session.library.catalog().items;
        let mut sharp = 0;
        for hit in &scene.render.hits {
            let drawn = scene.lighthouse_store(hit.index).expect("entry") as usize;
            assert_eq!(drawn, self.store(hit.index), "{what} wedge {}", hit.index);
            let inst = scene
                .render
                .instances
                .iter()
                .find(|inst| {
                    inst.misc[INSTANCE_FLAGS] & SECTOR != 0
                        && inst.rect == [hit.cx, hit.cy, hit.hw, hit.hh]
                })
                .expect("instance");
            if inst.misc[INSTANCE_FLAGS] & SHARP != 0 {
                let slot = inst.quad_w[SHARP_LAYER] as u32;
                let (_, picture) = scene
                    .render
                    .renderer
                    .sharp
                    .iter()
                    .find(|(held, _)| *held == slot)
                    .expect("picture");
                let want = tint(&items[drawn].name);
                let pixel = &picture.rgba().unwrap()[..4];
                assert!(shows(pixel, want), "{what} sharp on {}: {pixel:?}", items[drawn].name);
                sharp += 1;
            }
        }
        assert!(sharp > 1, "{what} sharp wedges {sharp}");
        let [x, y] = self.frame.along(0.0, SCREEN.1 * 0.4);
        let centre = scene.render.hits.iter().find(|hit| hit.contains(x, y)).expect("centre");
        assert_eq!(centre.index, scene.current, "{what} centre wedge");
    }

    fn applied(&mut self) -> String {
        drain_calls(&self.app);
        let _ = update(&mut self.app, Message::ApplyCurrent);
        let calls = drain_calls(&self.app);
        let (_, params) = calls.iter().find(|(method, _)| method == "wall.apply").expect("apply");
        params["path"].as_str().unwrap_or_default().to_owned()
    }
}

#[test]
fn wedges_match_items() {
    for edge in
        [LighthouseEdge::Bottom, LighthouseEdge::Right, LighthouseEdge::Top, LighthouseEdge::Left]
    {
        wedges_on(edge);
    }
}

fn wedges_on(edge: LighthouseEdge) {
    let mut rig = rig(edge);
    let applied = rig.store(7);
    assert_ne!(applied, 7);
    rig.app.open_on_applied();
    rig.settle();
    assert_eq!((rig.app.scene.current, rig.store(0)), (0, applied));
    rig.check("open");
    for _ in 0..3 {
        let _ = update(&mut rig.app, Message::KeyNext);
        rig.settle();
    }
    rig.check("steps");
    let _ = update(&mut rig.app, Message::SetSort(String::from("date")));
    rig.settle();
    rig.check("filter");
    let [x, y] = rig.frame.along(-50.0 * DEG, SCREEN.1 * 0.4);
    let flank = rig
        .app
        .scene
        .render
        .hits
        .iter()
        .find(|hit| hit.index != rig.app.scene.current && hit.contains(x, y))
        .map(|hit| hit.index)
        .expect("flank");
    let _ = update(&mut rig.app, Message::Click(x, y, MouseButton::Left));
    rig.settle();
    assert_eq!(rig.app.scene.current, flank);
    rig.check("flank click");
    let want = rig.app.library_session.library.catalog().items[rig.store(rig.app.scene.current)]
        .path
        .clone();
    assert_eq!(rig.applied(), want);
}

impl Rig {
    fn cover(&self, store: usize, what: &str) {
        let scene = &self.app.scene;
        let items = &self.app.library_session.library.catalog().items;
        let want = tint(&items[store].name);
        assert_eq!(scene.lighthouse_store(scene.current), Some(store as u32), "{what} picked");
        let picture = scene.sharp_loaded().expect("cover picture");
        if picture.size == [8, 4] {
            assert!(shows(&picture.rgba().unwrap()[..4], want), "{what} cover");
        }
        let picked = scene
            .render
            .instances
            .iter()
            .rfind(|inst| inst.misc[INSTANCE_FLAGS] & SECTOR != 0)
            .expect("picked wedge");
        if picked.misc[INSTANCE_FLAGS] & SHARP != 0 {
            let slot = picked.quad_w[SHARP_LAYER] as u32;
            let (_, shown) =
                scene.render.renderer.sharp.iter().find(|(held, _)| *held == slot).expect("layer");
            assert!(Arc::ptr_eq(shown, &picture), "{what} layer");
        }
    }
}

impl Rig {
    fn uncovered(&self, what: &str) {
        let scene = &self.app.scene;
        let picture = scene.sharp_loaded().expect("cover picture");
        let slot =
            scene.render.renderer.sharp.iter().find(|(_, shown)| Arc::ptr_eq(shown, &picture));
        let Some((slot, _)) = slot else { return };
        let drawn = scene.render.instances.iter().any(|inst| {
            inst.misc[INSTANCE_FLAGS] & SHARP != 0 && inst.quad_w[SHARP_LAYER] as u32 == *slot
        });
        assert!(!drawn, "{what} picked drawn");
    }
}

#[test]
fn recent_keeps_cover() {
    let mut rig = rig(LighthouseEdge::Bottom);
    let _ = update(&mut rig.app, Message::SetSort(String::from("recent")));
    rig.app.open_on_applied();
    rig.settle();
    for _ in 0..2 {
        let _ = update(&mut rig.app, Message::KeyNext);
        rig.settle();
    }
    let store = rig.store(rig.app.scene.current);
    assert_ne!(rig.app.scene.current, 0);
    let key = rig.app.library_session.library.catalog().items[store].key.clone();
    let _ = update(&mut rig.app, Message::ApplyCurrent);
    let id = rig
        .app
        .daemon
        .pending
        .iter()
        .find(|(_, pending)| matches!(pending, Pending::LighthouseApply { .. }))
        .map(|(id, _)| *id)
        .expect("tracked");
    for step in 0..400 {
        if step == 10 {
            rig.app.on_event(wall_proto::ev::APPLIED, &json!({"key": key, "kind": "static"}));
            assert_eq!(rig.store(1), store, "recent moved");
        }
        if step == 20 {
            respond(&mut rig.app, id, json!({}));
            let feed = rig.app.runtime_state.mirror.feed.as_ref().map_or(0, Feed::id);
            let wake = Wake::Mirror(feed, Err(Miss::TimedOut));
            let _ = update(&mut rig.app, Message::Daemon(wake));
        }
        tick_frames(&mut rig.app, &mut rig.now, 1);
        match rig.app.scene.exit_state() {
            Exit::Due | Exit::Done => return,
            Exit::Reveal => rig.uncovered(&format!("step {step}")),
            _ => rig.cover(store, &format!("step {step}")),
        }
    }
    panic!("exit never ended");
}

#[test]
fn removal_keeps_cover() {
    let mut rig = rig(LighthouseEdge::Bottom);
    rig.app.open_on_applied();
    rig.settle();
    let current = rig.app.scene.current;
    let store = rig.store(current);
    let _ = update(&mut rig.app, Message::ApplyCurrent);
    tick_frames(&mut rig.app, &mut rig.now, 5);
    crate::app::helpers::toggle_hidden(&mut rig.app, current);
    assert!(!rig.app.library_session.filtered.contains(&(store as u32)));
    for step in 0..20 {
        tick_frames(&mut rig.app, &mut rig.now, 1);
        rig.cover(store, &format!("step {step}"));
    }
}

#[test]
fn rescan_keeps_pictures() {
    let mut rig = rig(LighthouseEdge::Bottom);
    rig.app.open_on_applied();
    rig.settle();
    let _ = update(&mut rig.app, Message::KeyNext);
    tick_frames(&mut rig.app, &mut rig.now, 30);
    let mut catalog = rig.app.library_session.library.catalog().clone();
    let mut added = catalog.items[0].clone();
    added.name = format!("w{ADDED}.png");
    added.key = format!("key-{ADDED}");
    added.path = rig.dir.path().join(&added.name).to_string_lossy().into_owned();
    RgbaImage::from_pixel(16, 8, Rgba(colour(ADDED))).save(&added.path).unwrap();
    catalog.items.insert(0, added);
    let picked = rig.app.library_session.library.catalog().items[rig.store(rig.app.scene.current)]
        .key
        .clone();
    rig.app.on_list(catalog);
    rig.settle();
    rig.check("rescan");
    let now = &rig.app.library_session.library.catalog().items[rig.store(rig.app.scene.current)];
    assert_eq!(now.key, picked);
}

const FOLDERS: [(&str, &[usize]); 4] =
    [("", &[]), ("pair", &[4, 9]), ("one", &[13]), ("other", &[17])];
const SEAM_WEIGHT: f32 = 0.05;
const SUBSTEPS: usize = 200;
const PATH_LIMIT: f32 = 8.0 * DEG;
const STORM_FRAMES: usize = 90;

type Course = (Vec<f32>, f32, Option<usize>, Vec<u32>);

fn foldered(rig: &mut Rig) {
    edit_catalog(&mut rig.app, |catalog| {
        for (idx, item) in catalog.items.iter_mut().enumerate() {
            if let Some((folder, _)) = FOLDERS.iter().find(|(_, members)| members.contains(&idx)) {
                let file = std::path::Path::new(&item.path).file_name().unwrap().to_owned();
                let dir = rig.dir.path().join(folder);
                std::fs::create_dir_all(&dir).unwrap();
                let moved = dir.join(file);
                std::fs::copy(&item.path, &moved).unwrap();
                item.path = moved.to_string_lossy().into_owned();
                item.name = format!("{folder}/{}", item.name);
            }
        }
        catalog.hidden.clear();
    });
    rig.app.refilter();
}

fn edge_map(
    weights: &[f32],
    scroll: f32,
    picked: usize,
    stores: &[u32],
) -> HashMap<u32, (f32, f32)> {
    fan(weights, scroll, picked, LighthouseSlices::Wide, &Lens::PLAIN)
        .iter()
        .map(|slice| (stores[slice.entry], (slice.a0.max(-HALF), slice.a1.min(HALF))))
        .filter(|(_, (a0, a1))| a1 > a0)
        .collect()
}

fn jump(before: &HashMap<u32, (f32, f32)>, now: &HashMap<u32, (f32, f32)>) -> f32 {
    before
        .keys()
        .chain(now.keys())
        .map(|key| match (before.get(key), now.get(key)) {
            (Some(old), Some(new)) => {
                let shift = (old.0 - new.0).abs().max((old.1 - new.1).abs());
                shift.min((old.1 - old.0) + (new.1 - new.0))
            }
            (Some(only), None) | (None, Some(only)) => only.1 - only.0,
            (None, None) => 0.0,
        })
        .fold(0.0, f32::max)
}

fn between(from: &Course, to: &Course) -> (f32, bool) {
    let (Some(picked), true) = (to.2, from.3 == to.3) else { return (0.0, false) };
    let total: f32 = to.0.iter().sum();
    let target = to.1 + total * ((from.1 - to.1) / total).round();
    let (mut worst, mut seam, mut last) = (0.0_f32, false, None);
    for step in 0..=SUBSTEPS {
        let at = step as f32 / SUBSTEPS as f32;
        let weights: Vec<f32> =
            from.0.iter().zip(&to.0).map(|(old, new)| old + (new - old) * at).collect();
        let scroll = from.1 + (target - from.1) * at;
        let sum: f32 = weights.iter().sum();
        let mut origin = 0.0;
        let mid = weights.iter().position(|weight| {
            origin += weight;
            origin > scroll.rem_euclid(sum)
        });
        let live = weights.iter().filter(|weight| **weight > 0.0).count();
        seam |= live == 2 && mid.is_some_and(|mid| weights[mid] < SEAM_WEIGHT);
        let now = edge_map(&weights, scroll, picked, &to.3);
        if let Some(before) = &last {
            worst = worst.max(jump(before, &now));
        }
        last = Some(now);
    }
    (worst, seam)
}

fn storm(rig: &mut Rig, folder: &str) -> (f32, bool) {
    let _ = update(&mut rig.app, Message::SetFolder(folder.to_owned()));
    let (mut worst, mut seam, mut last) = (0.0_f32, false, None::<Course>);
    for _ in 0..STORM_FRAMES {
        tick_frames(&mut rig.app, &mut rig.now, 1);
        let now = rig.app.scene.lighthouse_course();
        if let Some(picked) = now.2 {
            let total: f32 = now.0.iter().sum();
            let away = now.1 - centre(&now.0, picked);
            assert!(away.abs() <= total * 0.5 + EPS, "{folder} {away} {total}");
        }
        if let Some(before) = &last {
            let (step, crossed) = between(before, &now);
            worst = worst.max(step);
            seam |= crossed;
        }
        last = Some(now);
    }
    (worst, seam)
}

#[test]
fn filters_never_pop() {
    for (from, to) in [("*", "pair"), ("*", "one"), ("one", "other"), ("pair", "one"), ("one", "*")]
    {
        let mut rig = rig(LighthouseEdge::Bottom);
        foldered(&mut rig);
        let _ = update(&mut rig.app, Message::SetFolder(from.to_owned()));
        rig.settle();
        let (worst, seam) = storm(&mut rig, to);
        assert!(!seam, "{from} {to}");
        assert!(worst < PATH_LIMIT, "{from} {to} {worst}");
    }
}

#[test]
fn storm_after_idle() {
    let mut rig = rig(LighthouseEdge::Bottom);
    foldered(&mut rig);
    rig.settle();
    rig.now += Duration::from_secs(5);
    let _ = update(&mut rig.app, Message::SetFolder(String::from("pair")));
    tick_frames(&mut rig.app, &mut rig.now, 1);
    let (weights, ..) = rig.app.scene.lighthouse_course();
    assert!(weights.len() > 2, "departures skipped");
    assert!(weights.iter().any(|weight| *weight > 0.0 && *weight < 1.0), "{weights:?}");
}

const WINDUP_FRAMES: usize = 5;
const EXIT_WATCH: usize = 30;
const FOLD_FRAMES: usize = 90;

impl Rig {
    fn start_exit(&mut self, last: bool) -> (usize, u64) {
        self.app.open_on_applied();
        self.settle();
        if last {
            let count = self.app.library_session.filtered.len();
            self.app.scene.reset_to_index(count - 1, count);
            self.settle();
        }
        let store = self.store(self.app.scene.current);
        let _ = update(&mut self.app, Message::ApplyCurrent);
        let id = self
            .app
            .daemon
            .pending
            .iter()
            .find(|(_, pending)| matches!(pending, Pending::LighthouseApply { .. }))
            .map(|(id, _)| *id)
            .expect("tracked");
        tick_frames(&mut self.app, &mut self.now, WINDUP_FRAMES);
        (store, id)
    }

    fn holds(&mut self, store: usize, what: &str) {
        for step in 0..EXIT_WATCH {
            tick_frames(&mut self.app, &mut self.now, 1);
            assert_eq!(self.app.scene.lighthouse_picked(), Some(store as u32), "{what} {step}");
        }
    }

    fn folds(&mut self, id: u64, what: &str) {
        reject_with_code(&mut self.app, id, -1, "renderer crashed");
        tick_frames(&mut self.app, &mut self.now, FOLD_FRAMES);
        self.settle();
        let scene = &self.app.scene;
        assert!(!scene.exiting(), "{what} exit");
        let count = self.app.library_session.filtered.len();
        assert!(scene.current < count, "{what} current");
        assert_eq!(scene.lighthouse_store(scene.current), Some(self.store(scene.current) as u32));
    }
}

#[test]
fn last_hidden_keeps_cover() {
    let mut rig = rig(LighthouseEdge::Bottom);
    let (store, id) = rig.start_exit(true);
    let current = rig.app.scene.current;
    crate::app::helpers::toggle_hidden(&mut rig.app, current);
    rig.holds(store, "hidden");
    rig.folds(id, "hidden");
}

#[test]
fn rescan_waits_for_fold() {
    let mut rig = rig(LighthouseEdge::Bottom);
    let (store, id) = rig.start_exit(false);
    let key = rig.app.library_session.library.catalog().items[store].key.clone();
    let mut catalog = rig.app.library_session.library.catalog().clone();
    catalog.items.retain(|item| item.key != key);
    rig.app.on_list(catalog);
    rig.holds(store, "rescan");
    assert_eq!(rig.app.library_session.library.catalog().items.len(), WALLS);
    rig.folds(id, "rescan");
    assert_eq!(rig.app.library_session.library.catalog().items.len(), WALLS - 1);
}

#[test]
fn removal_waits_for_fold() {
    let mut rig = rig(LighthouseEdge::Bottom);
    let (store, id) = rig.start_exit(false);
    let key = rig.app.library_session.library.catalog().items[store].key.clone();
    rig.app.on_event(wall_proto::ev::REMOVED, &json!({"key": key}));
    rig.holds(store, "removed");
    assert_eq!(rig.app.library_session.library.catalog().items.len(), WALLS);
    rig.folds(id, "removed");
    assert_eq!(rig.app.library_session.library.catalog().items.len(), WALLS - 1);
}

#[test]
fn filter_keeps_cover() {
    let mut rig = rig(LighthouseEdge::Bottom);
    let (store, id) = rig.start_exit(false);
    rig.app.change_filters(|filters| filters.kind = String::from("video"));
    assert!(!rig.app.library_session.filtered.contains(&(store as u32)));
    rig.holds(store, "filter");
    rig.folds(id, "filter");
}

#[test]
fn exit_holds_back_filters() {
    let kinds = [
        Message::SetTypeFilter(String::from("video")),
        Message::SetSort(String::from("date")),
        Message::ToggleFavourites,
        Message::SetFolder(String::from("pair")),
        Message::CycleType { backwards: false },
        Message::BarPress(0, crate::frontend::ui::BarAction::Favs),
    ];
    for message in kinds {
        let mut rig = rig(LighthouseEdge::Bottom);
        let (store, _) = rig.start_exit(false);
        let before = rig.app.library_session.filters.clone();
        let _ = update(&mut rig.app, message);
        assert!(rig.app.library_session.filters == before);
        rig.holds(store, "held back");
    }
}

#[test]
fn step_survives_reorder() {
    let mut rig = rig(LighthouseEdge::Bottom);
    rig.app.open_on_applied();
    rig.settle();
    let count = rig.app.library_session.filtered.len();
    let next = (rig.app.scene.current + 1) % count;
    rig.app.scene.set_current(next, count);
    let stepped = rig.store(next);
    rig.app.library_session.filters.sort = String::from("recent");
    rig.app.refilter();
    assert_eq!(rig.store(rig.app.scene.current), stepped);
}

#[test]
fn filter_keeps_dial() {
    let mut rig = rig(LighthouseEdge::Bottom);
    rig.app.open_on_applied();
    rig.settle();
    let _ = update(&mut rig.app, Message::KeyNext);
    let _ = update(&mut rig.app, Message::ApplyCurrent);
    let before = rig.app.scene.lighthouse_camera();
    assert!(rig.app.scene.exiting() && before != 0.0);
    rig.app.change_filters(|filters| filters.sort = String::from("date"));
    assert_eq!(rig.app.scene.lighthouse_camera(), before);
}

const LOW_HIDDEN: usize = 1;
const IN_FLIGHT_FRAMES: usize = 30;

fn drop_item(rig: &mut Rig, kind: &str, store: usize) {
    let item = &rig.app.library_session.library.catalog().items[store];
    let (key, name) = (item.key.clone(), item.name.clone());
    let data = match kind {
        wall_proto::ev::REMOVED => json!({"key": key}),
        wall_proto::ev::FILE_REMOVED => json!({"name": name}),
        _ => json!({"names": [name]}),
    };
    rig.app.on_event(kind, &data);
}

#[test]
fn removals_keep_wedges() {
    let kinds =
        [wall_proto::ev::REMOVED, wall_proto::ev::FILE_REMOVED, wall_proto::ev::FOLDER_REMOVED];
    for kind in kinds {
        for what in ["low", "wedge", "picked"] {
            let mut rig = rig(LighthouseEdge::Bottom);
            rig.app.open_on_applied();
            tick_frames(&mut rig.app, &mut rig.now, IN_FLIGHT_FRAMES);
            let store = match what {
                "low" => LOW_HIDDEN,
                "wedge" => rig.store(3),
                _ => rig.store(rig.app.scene.current),
            };
            let picked = rig.store(rig.app.scene.current);
            drop_item(&mut rig, kind, store);
            assert_eq!(rig.app.library_session.library.catalog().items.len(), WALLS - 1);
            rig.settle();
            rig.check(&format!("{kind} {what}"));
            assert!(rig.app.scene.current < rig.app.library_session.filtered.len());
            let items = &rig.app.library_session.library.catalog().items;
            if store != picked {
                let key = format!("key-{picked}");
                assert_eq!(items[rig.store(rig.app.scene.current)].key, key, "{kind} {what} pick");
            }
            let want = items[rig.store(rig.app.scene.current)].path.clone();
            assert_eq!(rig.applied(), want, "{kind} {what} applied");
        }
    }
}
