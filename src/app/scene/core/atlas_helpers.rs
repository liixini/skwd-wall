use std::collections::HashMap;

use crate::contracts::rendering::{FAR, NEAR};
use crate::domain::library::catalog::Wallpaper;
use crate::frontend::scene::InstanceRaw;
use crate::frontend::scene::layout::Hit;
use crate::infrastructure::preview::{DecodePool, Job};
use crate::rendering::scene::atlas::{self, AtlasMap, SlotState};

pub(super) fn atlas_debug_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("SKWD_WALL_ATLAS_DBG").is_some())
}

type Tile = (u32, u32, [u32; 2]);

fn tile_key(tier: u32, layer: u32, uv: [f32; 2]) -> Tile {
    (tier, layer, uv.map(f32::to_bits))
}

fn tile_of(body: &InstanceRaw) -> Option<Tile> {
    let [tier, layer, ..] = body.misc;
    matches!(tier, NEAR | FAR).then(|| tile_key(tier, layer, [body.uv[0], body.uv[1]]))
}

fn claimed(hits: &[Hit], filtered: &[u32], body: &InstanceRaw) -> Option<usize> {
    let centre = [body.rect[0], body.rect[1]].map(f32::to_bits);
    let hit = hits.iter().find(|hit| [hit.cx, hit.cy].map(f32::to_bits) == centre)?;
    filtered.get(hit.index).map(|&store| store as usize)
}

pub(super) fn audit_atlas(
    instances: &[InstanceRaw],
    hits: &[Hit],
    filtered: &[u32],
    held: &[(InstanceRaw, u32, f32)],
    atlas: &AtlasMap,
) -> Vec<String> {
    let mut faults = Vec::new();
    let mut owners = HashMap::new();
    for (tier, name, map) in [(NEAR, "near", &atlas.near), (FAR, "far", &atlas.far)] {
        for (&store, slot) in &map.slot_of {
            let (uv, _, layer) =
                if tier == NEAR { AtlasMap::near_uv(slot.id) } else { atlas.far_uv(slot.id) };
            if let Some((other, _)) = owners.insert(tile_key(tier, layer, uv), (store, slot.state))
            {
                faults.push(format!("{name} double-map id={} idx {other}&{store}", slot.id));
            }
        }
    }
    let kept: HashMap<Tile, usize> = held
        .iter()
        .filter_map(|(body, store, _)| Some((tile_of(body)?, *store as usize)))
        .collect();
    for body in instances {
        let Some(tile) = tile_of(body) else { continue };
        let Some(&(owner, state)) = owners.get(&tile) else { continue };
        let taken = match kept.get(&tile) {
            Some(&store) => store != owner,
            None => state == SlotState::Pending,
        };
        let (tier, layer, _) = tile;
        let [x, y, w, _] = body.rect;
        if let Some(store) = claimed(hits, filtered, body)
            && store != owner
            && !kept.contains_key(&tile)
        {
            faults.push(format!("card idx {store} at ({x:.0},{y:.0} w{w:.0}) shows idx {owner}"));
        }
        if taken {
            faults.push(format!(
                "dup mode={tier} layer={layer} at ({x:.0},{y:.0} w{w:.0}) belongs to idx {owner}"
            ));
        }
    }
    faults
}

pub(super) fn enqueue_near(
    pool: &DecodePool,
    atlas: &mut AtlasMap,
    item: &Wallpaper,
    store_index: usize,
    visible: bool,
    direct: bool,
) {
    if let Some(id) = atlas.near.acquire(store_index) {
        let (layer, x, y) = AtlasMap::near_px(id);
        let compressed = !direct && crate::contracts::preview::compressed_thumbnails();
        pool.enqueue(
            Job {
                store_idx: store_index,
                path: if compressed {
                    crate::infrastructure::library::near_block_path(&item.thumb)
                } else {
                    item.thumb.clone()
                },
                fallback: None,
                tier: 1,
                layer,
                x,
                y,
                w: atlas::NEAR_W,
                h: atlas::NEAR_H,
                compressed,
            },
            visible,
        );
    }
}

pub(super) fn enqueue_far(
    pool: &DecodePool,
    atlas: &mut AtlasMap,
    item: &Wallpaper,
    store_index: usize,
    visible: bool,
    direct: bool,
) {
    if let Some(id) = atlas.far.acquire(store_index) {
        let (layer, x, y) = atlas.far_px(id);
        let compressed = !direct && crate::contracts::preview::compressed_thumbnails();
        pool.enqueue(
            Job {
                store_idx: store_index,
                path: if compressed {
                    crate::infrastructure::library::far_block_path(&item.thumb)
                } else {
                    item.thumb.clone()
                },
                fallback: compressed.then(|| item.thumb.clone()),
                tier: 2,
                layer,
                x,
                y,
                w: atlas::FAR_W,
                h: atlas::FAR_H,
                compressed,
            },
            visible,
        );
    }
}
