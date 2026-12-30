use crate::contracts::picker::Handover;
use crate::contracts::rendering::InstanceRaw;
use crate::frontend::animation::lerp;
use crate::frontend::scene::crescents::{CRESCENTS, Disc, Rings, place};
use crate::frontend::scene::handover::leave;
use crate::frontend::scene::layout::CardCorners;
use crate::frontend::scene::nest::ripple;

use super::layout_helpers::{linear4, vis_range};
use super::model::{RebuildCtx, RebuildSinks, SceneCore};
use super::nest_state::Pane;
use super::sharp_state::Sight;

#[derive(Clone, Copy)]
struct Band {
    store: u32,
    filtered: Option<usize>,
    depth: f32,
}

impl SceneCore {
    pub(super) fn rebuild_crescents(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
    ) {
        let count = ctx.filtered.len();
        self.sync_crescents(ctx.catalog, ctx.filtered);
        if count == 0 {
            self.track_sharp(&Sight::empty(ctx));
            return;
        }
        self.current = self.current.min(count - 1);
        self.nest.picked = Some(ctx.filtered[self.current]);
        self.camera.set_zeta(CRESCENTS.nest.zeta);
        self.period = Some(count as f32);
        let [vw, vh] = [self.viewport.0, self.viewport.1];
        let rings = Rings::new([vw, vh]);
        let rest = self.nest_rest();
        let drift = self.current as f32 + self.camera.x;
        let pos = lerp(drift, drift.round(), rest);
        let shift = rest * (CRESCENTS.rings + 1) as f32;
        let held = if rest > 0.0 { 1.0 } else { 0.0 };
        let slot = |step: i64| step.rem_euclid(count as i64) as usize;
        let lo = pos.floor() as i64;
        let band = |step: i64, depth: f32| {
            let filtered = slot(step);
            Band { store: ctx.filtered[filtered], filtered: Some(filtered), depth }
        };
        let placed = place(pos, count, shift, held);
        let last = placed.last().map_or(lo, |ring| ring.step);
        let laid: Vec<Band> = std::iter::once(band(lo, (lo as f32 - pos).min(0.0)))
            .chain(placed.iter().map(|ring| band(ring.step, ring.depth)))
            .collect();
        let mut map: Vec<(u32, f32)> = Vec::new();
        for laid in &laid {
            if !map.iter().any(|(store, _)| *store == laid.store) {
                map.push((laid.store, laid.depth));
            }
        }
        let bands = match self.crescents.ripple.as_ref() {
            Some(moving) => {
                let moved = ripple(
                    &moving.from,
                    &map,
                    moving.progress().max(0.0),
                    CRESCENTS.rings as f32 + 1.0,
                );
                let bands = ordered(&rings, &moved, &laid);
                map = moved;
                bands
            }
            None => laid,
        };
        self.crescents.shown = map;
        let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
        let mut shown = Vec::new();
        let run = self.outward();
        let all = (CRESCENTS.rings + 1) as f32;
        let hole = run.and_then(|run| rings.disc(all - run));
        let run = run.unwrap_or(0.0);
        let covering = bands.iter().rposition(|band| band.depth <= run).unwrap_or(0);
        let bands = if run < all { &bands[covering..] } else { &[] };
        for band in bands {
            let depth = band.depth - run;
            let (rect, disc, seam) = if depth <= 0.0 {
                (screen, None, 0.0)
            } else {
                let Some(Disc { centre: [cx, cy], radius }) = rings.disc(depth) else {
                    break;
                };
                let outer = radius + rings.seam * 0.5;
                ([cx, cy, outer, outer], Some(radius), rings.seam)
            };
            let pane = Pane {
                store: band.store,
                filtered: band.filtered,
                rect,
                skew: 0.0,
                disc,
                seam,
                under: band.depth <= 0.0,
                hole,
            };
            self.nest_window(ctx, sinks, &pane);
            if !shown.contains(&band.store) {
                shown.push(band.store);
            }
        }
        if let Some(Disc { centre: [cx, cy], radius }) = hole.filter(|_| run < all) {
            let outer = radius + rings.seam * 0.5;
            let mut seam = InstanceRaw {
                rect: [cx, cy, outer, outer],
                border: linear4(ctx.palette.background, 1.0),
                params: [0.0, rings.seam, 1.0, 0.0],
                ..Default::default()
            };
            CardCorners::round(outer).stamp(&mut seam);
            sinks.instances.push(seam);
        }
        let seen = Some((lo, last));
        self.track_sharp(&Sight { shown, seen, filtered: ctx.filtered, catalog: ctx.catalog });
        (self.vis_lo, self.vis_hi) = vis_range(Some((lo, last)), self.current, count);
        self.nest_back(ctx, sinks);
    }

    fn outward(&self) -> Option<f32> {
        let leaving = self.exiting() && self.handover() == Handover::Home;
        leaving.then(|| (CRESCENTS.rings + 1) as f32 * leave(self.exit.windup.x))
    }
}

fn ordered(rings: &Rings, moved: &[(u32, f32)], laid: &[Band]) -> Vec<Band> {
    let filtered =
        |store: u32| laid.iter().find(|band| band.store == store).and_then(|band| band.filtered);
    let mut bands: Vec<Band> = moved
        .iter()
        .map(|&(store, depth)| Band { store, filtered: filtered(store), depth })
        .collect();
    bands.sort_by(|left, right| {
        rings
            .radius(right.depth)
            .total_cmp(&rings.radius(left.depth))
            .then(left.depth.total_cmp(&right.depth))
    });
    let behind = bands.iter().rposition(|band| band.depth <= 0.0).unwrap_or(0);
    let under = Band { depth: bands[behind].depth.min(0.0), ..bands[behind] };
    let front = bands.into_iter().filter(|band| band.depth > 0.0);
    std::iter::once(under).chain(front).collect()
}
