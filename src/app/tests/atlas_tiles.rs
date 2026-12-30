use super::*;
use std::collections::{HashMap, HashSet};

use crate::contracts::rendering::{FAR, InstanceRaw, NEAR};
use crate::infrastructure::preview::Job;
use crate::rendering::scene::atlas::{AtlasMap, FAR_H, FAR_W};

const SCREEN: (f32, f32) = (1280.0, 720.0);
const WALLS: usize = 12;
const SETTLE_FRAMES: usize = 120;
const PICKED: usize = 2;
const UNFAVOURED: usize = 1;
const EDGE_SLACK: f32 = 0.5;

fn names() -> Vec<String> {
    (0..WALLS).map(|idx| format!("{idx:02}.png")).collect()
}

fn load_tiles(app: &mut App) {
    let atlas = app.preview_resources.atlas.as_mut().unwrap();
    for tier in [&mut atlas.near, &mut atlas.far] {
        for store in tier.slot_of.keys().copied().collect::<Vec<_>>() {
            tier.mark_ready(store);
        }
    }
    app.scene.touch();
}

fn shown(mode: &str) -> App {
    let mut app = test_app();
    app.preview_resources.decoder = idle_pool(&app);
    let _ = update(&mut app, Message::Viewport(SCREEN.0, SCREEN.1));
    let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
    let walls: Vec<Value> = names()
        .iter()
        .zip((1..).map(|step| 360 - step * 10))
        .map(|(name, hue)| {
            let mut item = static_wall(name, hue);
            item["favourite"] = json!(i32::from(*name != names()[UNFAVOURED]));
            item["thumb"] = json!(format!("/thumbs/{name}.webp"));
            item
        })
        .collect();
    seed(&mut app, &walls);
    app.scene.viewport = SCREEN;
    run_frames(&mut app, SETTLE_FRAMES);
    load_tiles(&mut app);
    app.scene.set_current(PICKED, WALLS);
    run_frames(&mut app, SETTLE_FRAMES);
    load_tiles(&mut app);
    run_frames(&mut app, 1);
    app
}

fn idle_pool(app: &App) -> crate::infrastructure::preview::DecodePool {
    let (tx, _rx) = futures_channel::mpsc::unbounded();
    crate::infrastructure::preview::DecodePool::start(app.preview_resources.uploads.clone(), tx, 0)
}

fn atlas(app: &App) -> &AtlasMap {
    app.preview_resources.atlas.as_ref().unwrap()
}

fn faults(app: &App) -> Vec<String> {
    app.scene.atlas_faults(&app.library_session.filtered, atlas(app))
}

type Tile = (u32, u32, [u32; 2]);

fn tile(body: &InstanceRaw) -> Option<Tile> {
    let [tier, layer, ..] = body.misc;
    let at = [body.uv[0], body.uv[1]].map(f32::to_bits);
    matches!(tier, NEAR | FAR).then_some((tier, layer, at))
}

fn shared_tiles(app: &App) -> bool {
    let mut seen = HashSet::new();
    app.scene.render.instances.iter().filter_map(tile).any(|tile| !seen.insert(tile))
}

fn mapped(app: &App) -> Vec<(Tile, String)> {
    let atlas = atlas(app);
    let near = atlas.near.slot_of.iter().map(|(store, slot)| {
        let (at, _, layer) = AtlasMap::near_uv(slot.id);
        (*store, NEAR, at, layer)
    });
    let far = atlas.far.slot_of.iter().map(|(store, slot)| {
        let (at, _, layer) = atlas.far_uv(slot.id);
        (*store, FAR, at, layer)
    });
    let items = &app.library_session.library.catalog().items;
    near.chain(far)
        .map(|(store, tier, at, layer)| {
            ((tier, layer, at.map(f32::to_bits)), items[store].key.clone())
        })
        .collect()
}

struct Pictures(HashMap<Tile, String>);

impl Pictures {
    fn of(app: &App) -> Self {
        Self(mapped(app).into_iter().collect())
    }

    fn frame(&mut self, app: &mut App) {
        run_frames(app, 1);
        let leaving: Option<HashSet<Tile>> = app.scene.rolling_out().map(tile).collect();
        let leaving = leaving.expect("no picture kept");
        for (tile, key) in mapped(app) {
            let old = self.0.insert(tile, key.clone());
            assert!(old.as_ref() == Some(&key) || !leaving.contains(&tile), "{old:?} became {key}");
        }
        assert_eq!(faults(app), Vec::<String>::new());
        load_tiles(app);
    }

    fn roll_out(&mut self, app: &mut App) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(app);
        }
        assert_eq!(app.scene.filter_flip_count(), 0);
    }
}

fn key_at(app: &App, index: usize) -> String {
    let store = app.library_session.filtered[index] as usize;
    app.library_session.library.catalog().items[store].key.clone()
}

fn remove(app: &mut App, name: &str) {
    app.on_event("skwd.wall.removed", &json!({"key": format!("static:{name}")}));
}

fn spare_tiles(app: &App) -> usize {
    let atlas = atlas(app);
    atlas.near.spare() + atlas.far.spare()
}

fn assert_copies_pass(app: &App, mode: &str) {
    assert!(shared_tiles(app), "{mode} draws one copy");
    assert_eq!(faults(app), Vec::<String>::new(), "{mode}");
}

#[test]
fn card_back_copy_passes() {
    let mut app = shown("wall");
    let _ = update(&mut app, Message::KeyFlip);
    run_frames(&mut app, SETTLE_FRAMES);
    assert_copies_pass(&app, "card back");
}

#[test]
fn hero_copies_pass() {
    for mode in ["sandy", "hand"] {
        assert_copies_pass(&shown(mode), mode);
    }
}

#[test]
fn double_map_is_fault() {
    let mut app = shown("wall");
    let far = &mut app.preview_resources.atlas.as_mut().unwrap().far;
    let taken = far.slot_of[&0];
    far.slot_of.insert(1, taken);
    assert!(faults(&app).iter().any(|fault| fault.starts_with("far double-map")));
}

#[test]
fn taken_tile_is_fault() {
    let mut app = shown("wall");
    let atlas = app.preview_resources.atlas.as_mut().unwrap();
    atlas.hold(std::iter::empty());
    atlas.near.release(0);
    atlas.near.acquire(WALLS);
    assert!(faults(&app).iter().any(|fault| fault.starts_with("dup")), "{:?}", faults(&app));
}

#[test]
fn swapped_pictures_are_faults() {
    for mode in Mode::ALL {
        let mut app = shown(mode.as_key());
        assert_eq!(faults(&app), Vec::<String>::new(), "{mode:?}");
        let bodies = &mut std::sync::Arc::make_mut(&mut app.scene.render).instances;
        let mut cards: Vec<_> =
            bodies.iter_mut().rev().filter(|body| matches!(body.misc[0], NEAR | FAR)).collect();
        let (uv, misc) = (cards[0].uv, cards[0].misc);
        (cards[0].uv, cards[0].misc) = (cards[1].uv, cards[1].misc);
        (cards[1].uv, cards[1].misc) = (uv, misc);
        let found = faults(&app);
        assert!(found.iter().any(|fault| fault.starts_with("card idx")), "{mode:?} {found:?}");
    }
}

#[test]
fn leaving_cards_keep_pictures() {
    for mode in ["wall", "hex", "slices", "sandy"] {
        let mut app = shown(mode);
        let mut pictures = Pictures::of(&app);
        let gone = key_at(&app, app.scene.current);
        app.on_event("skwd.wall.removed", &json!({"key": gone}));
        let shown: Vec<_> = app
            .scene
            .rolling_out()
            .filter_map(tile)
            .map(|tile| pictures.0[&tile].clone())
            .collect();
        assert!(shown.contains(&gone), "{mode} {shown:?}");
        pictures.frame(&mut app);
        assert!(app.scene.filter_flip_count() > 0, "{mode}");
        pictures.roll_out(&mut app);
    }
}

fn remove_current(app: &mut App) {
    let gone = key_at(app, app.scene.current);
    app.on_event("skwd.wall.removed", &json!({"key": gone}));
}

fn show_favourites(app: &mut App) {
    app.change_filters(|filters| filters.favourites_only = true);
}

fn leaves_from(body: &InstanceRaw, card: &InstanceRaw) -> bool {
    let left = |body: &InstanceRaw| body.rect[0] - body.rect[2];
    let cut = body.rect[2] > EDGE_SLACK && body.rect[2] < card.rect[2] - EDGE_SLACK;
    cut && tile(body) == tile(card) && (left(body) - left(card)).abs() < EDGE_SLACK
}

#[test]
fn every_card_rolls() {
    for mode in ["wall", "hex", "slices", "sandy"] {
        for change in [remove_current, show_favourites] {
            let mut app = shown(mode);
            let mut pictures = Pictures::of(&app);
            change(&mut app);
            let mut waiting: Vec<InstanceRaw> = app.scene.rolling_out().copied().collect();
            assert!(!waiting.is_empty(), "{mode}");
            for _ in 0..SETTLE_FRAMES {
                pictures.frame(&mut app);
                let bodies = &app.scene.render.instances;
                waiting.retain(|card| !bodies.iter().any(|body| leaves_from(body, card)));
            }
            assert_eq!(waiting.len(), 0, "{mode} stayed");
        }
    }
}

#[test]
fn unchanged_card_rolls() {
    for change in [remove_current, show_favourites] {
        let mut app = shown("wall");
        let still = key_at(&app, 0);
        let tiles: Vec<Tile> =
            mapped(&app).into_iter().filter(|(_, key)| *key == still).map(|(at, _)| at).collect();
        let halves = |app: &App| -> Vec<f32> {
            let bodies = app.scene.render.instances.iter();
            let own = bodies.filter(|body| tile(body).is_some_and(|at| tiles.contains(&at)));
            own.map(|body| body.rect[2]).filter(|&half| half > EDGE_SLACK).collect()
        };
        let full: f32 = halves(&app).iter().sum();
        assert!(full > 0.0, "card shown");
        change(&mut app);
        let mut rolled = false;
        for _ in 0..SETTLE_FRAMES {
            run_frames(&mut app, 1);
            load_tiles(&mut app);
            let drawn = halves(&app);
            assert!((drawn.iter().sum::<f32>() - full).abs() <= EDGE_SLACK, "{drawn:?}");
            rolled |= drawn.len() == 2;
        }
        assert!(rolled, "never rolled");
    }
}

#[test]
fn second_reset_keeps_pictures() {
    let mut app = shown("wall");
    let mut pictures = Pictures::of(&app);
    remove(&mut app, &names()[PICKED]);
    pictures.frame(&mut app);
    remove(&mut app, &names()[PICKED + 1]);
    pictures.frame(&mut app);
    let catalog = app.library_session.library.catalog().clone();
    app.on_list(catalog);
    assert!(app.scene.filter_flip_count() > 0);
    pictures.roll_out(&mut app);
}

#[test]
fn left_tiles_are_released() {
    let mut app = shown("wall");
    let mut pictures = Pictures::of(&app);
    let mut spare = spare_tiles(&app);
    for name in &names()[..WALLS / 2] {
        remove(&mut app, name);
        pictures.frame(&mut app);
        let catalog = app.library_session.library.catalog().clone();
        app.on_list(catalog);
        pictures.roll_out(&mut app);
        let left = spare_tiles(&app);
        assert!(left > spare, "{name} {spare} then {left}");
        spare = left;
    }
    assert!(atlas(&app).far.capacity() <= WALLS as u32 * 3);
}

#[test]
fn removal_drops_old_jobs() {
    let mut app = shown("wall");
    let job = Job {
        store_idx: 0,
        path: String::from("old.bc1"),
        fallback: None,
        tier: FAR,
        layer: 0,
        x: 0,
        y: 0,
        w: FAR_W,
        h: FAR_H,
        compressed: true,
    };
    app.preview_resources.decoder.enqueue(job, true);
    remove(&mut app, &names()[PICKED]);
    assert!(app.preview_resources.decoder.is_idle());
}

#[test]
fn kept_files_keep_tiles() {
    for (event, data) in [
        ("skwd.wall.file_removed", json!({"name": names()[PICKED]})),
        ("skwd.wall.folder_removed", json!({"names": [names()[PICKED]]})),
    ] {
        let mut app = shown("wall");
        let before = Pictures::of(&app);
        app.on_event(event, &data);
        let after = mapped(&app);
        assert!(!after.is_empty(), "{event}");
        assert!(after.iter().all(|(tile, key)| before.0[tile] == *key), "{event}");
    }
}
