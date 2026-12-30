use crate::contracts::picker::LighthouseSwap;
use crate::contracts::rendering::{
    INSTANCE_FLAGS, SECTOR, SECTOR_BARE_END, SECTOR_BARE_START, SECTOR_BEND, SECTOR_HUB_X,
    SECTOR_HUB_Y, SECTOR_INNER, SECTOR_LAP_END, SECTOR_LAP_START, SECTOR_LINE, SECTOR_REACH,
    SECTOR_RIB, SECTOR_SPAN, SECTOR_SQUEEZE, SQUEEZE_AXIS, SQUEEZE_SCALE,
};
use crate::frontend::animation::lerp;
use crate::frontend::scene::InstanceRaw;
use crate::frontend::scene::layout::{CardCorners, Hit};
use crate::frontend::scene::lighthouse::{
    Bend, DETENT, EdgeFrame, Entry, FAN, Fold, Hub, LOOK, Lens, OPENING, Opening, Placed, SHARPEN,
    SWAP, Slice, Wedge, fan, opening, place,
};
use crate::frontend::scene::lighthouse_exit::{self, Draw, Piece, Room, Squeeze};
use crate::frontend::theme::Palette;
use crate::frontend::ui::DIAL;

use super::layout_helpers::{CardSpec, blend, linear4, vis_range, widen};
use super::model::{RebuildCtx, RebuildSinks, SceneCore};
use super::sharp_state::Sight;

struct Cut<'a> {
    entry: Entry,
    slice: &'a Placed,
    wedge: Wedge,
    rect: [f32; 4],
}

struct Stage<'a> {
    frame: EdgeFrame,
    bend: Bend,
    fold: &'a Fold,
}

struct Swapped {
    old: Vec<Placed>,
    entries: Vec<Entry>,
    grown: Option<f32>,
    ring: bool,
}

impl SceneCore {
    #[expect(
        clippy::too_many_lines,
        reason = "declarative composition of one Lighthouse frame: fan, swap, slices, sheen, ring"
    )]
    pub(super) fn rebuild_lighthouse(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
    ) {
        let count = ctx.filtered.len();
        self.sync_lighthouse(ctx.filtered);
        if count == 0 || self.lighthouse.entries.is_empty() {
            self.track_sharp(&Sight::empty(ctx));
            return;
        }
        self.current = self.current.min(count - 1);
        let Some(picked) = self.picked_entry() else { return };
        let picked_store = self.lighthouse.entries[picked].store;
        self.lighthouse.picked_store = Some(picked_store);
        self.camera.set_zeta(DETENT.zeta);
        self.period = Some(count as f32);
        let weights = self.lighthouse.weights();
        let params = self.xp.lighthouse;
        let screen = [self.viewport.0, self.viewport.1];
        let scroll = self.fan_scroll(&weights, picked);
        let shape = opening(self.lighthouse.opening.tween.x, screen, params.scale);
        let frame = EdgeFrame::new(params.edge, screen);
        self.dim_behind_back(sinks);
        let look = &self.lighthouse.look;
        let whip = if params.look.whips() { look.bend() * shape.opened } else { 0.0 };
        let bend = Bend { angle: whip, span: frame.farthest(screen) };
        let lens = Lens {
            limit: if whip == 0.0 { FAN.visible } else { FAN.visible + LOOK.limit_pad() },
            look: (params.look.cascades() && look.dealing()).then_some(look),
        };
        let sheen = lens.look.is_some();
        let fanned = fan(&weights, scroll, picked, params.slices, &lens);
        let tip = bend.at(shape.reach);
        let (swapped, fanned) = self.swapped(fanned, &shape);
        let mut placed = place(&fanned, shape.opened, tip);
        let fold = Fold::new(&placed, self.back_fold());
        let live = !self.flip_open();
        let bare = self.card.flipped.is_none();
        let lines = if sheen && bare { sheen_lines(&placed, shape.seams) } else { Vec::new() };
        placed.sort_by_key(|slice| slice.picked);
        self.lighthouse.scroll = scroll;
        self.lighthouse.aim = swapped
            .iter()
            .flat_map(|swapped| &swapped.old)
            .chain(&placed)
            .find(|slice| slice.picked)
            .map(|slice| (slice.a0 + slice.a1) * 0.5)
            .filter(|aim| aim.abs() < FAN.half)
            .unwrap_or(0.0);
        let mut seen = None;
        if let Some(clock) = self.exit_clock() {
            let room = Room {
                reach: shape.reach,
                far: frame.farthest(screen),
                hub: DIAL.reach() * params.scale,
                half_edge: frame.half_edge(screen),
                seam: params.borders.card,
            };
            let pose = lighthouse_exit::pose(self.lighthouse_take(), clock, &placed, &room);
            let sink = pose.hub.sink.max(self.hub_sunk());
            self.lighthouse.hub = Hub { sink, ..pose.hub };
            for draw in &pose.draws {
                self.exit_draw(ctx, sinks, &Stage { frame, bend, fold: &fold }, draw);
            }
            self.place_back(ctx, sinks, &frame, DIAL.reach() * params.scale);
            return;
        }
        self.lighthouse.hub = Hub::REST;
        let mut shown = vec![(-1.0, picked_store)];
        if let Some(swapped) = swapped.as_ref().filter(|_| bare) {
            for slice in &swapped.old {
                let wedge = Wedge {
                    frame,
                    a0: slice.a0,
                    a1: slice.a1,
                    inner: swapped.grown.unwrap_or(0.0),
                    reach: shape.reach,
                    bend: Bend::NONE,
                };
                let Some(rect) = wedge.bounds(screen, 0.0) else { continue };
                let entry = Entry { filtered: None, ..swapped.entries[slice.entry] };
                self.lighthouse_slice(ctx, sinks, &Cut { entry, slice, wedge, rect });
            }
        }
        let reach = swapped.as_ref().and_then(|swapped| swapped.grown).unwrap_or(shape.reach);
        for slice in &mut placed {
            slice.seams = slice.seams.map(|shown| shown && shape.seams);
            let wedge = Wedge { frame, a0: slice.a0, a1: slice.a1, inner: 0.0, reach, bend };
            let Some(rect) = wedge.bounds(screen, 0.0) else { continue };
            let entry = self.lighthouse.entries[slice.entry];
            if let Some(filtered) = entry.filtered {
                seen = Some(widen(seen, filtered as i64 + i64::from(slice.turn) * count as i64));
                if SHARPEN.flanks && !slice.picked {
                    let away = ((slice.a0 + slice.a1) * 0.5 - self.lighthouse.aim).abs();
                    shown.push((away, entry.store));
                }
            }
            let entry = if live { entry } else { Entry { filtered: None, ..entry } };
            sinks.hits.extend(entry.filtered.map(|index| {
                let [cx, cy, hw, hh] = rect;
                Hit { index, cx, cy, hw, hh, sector: Some(wedge), ..Hit::default() }
            }));
            let extent = || frame.extent(slice.a0, slice.a1, screen);
            let Some(folded) = fold.reach(slice.entry, reach, extent) else { continue };
            let wedge = Wedge { reach: folded, ..wedge };
            let Some(rect) = (if folded == reach { Some(rect) } else { wedge.bounds(screen, 0.0) })
            else {
                continue;
            };
            self.lighthouse_slice(ctx, sinks, &Cut { entry, slice, wedge, rect });
        }
        let ink = ctx.palette.surface_text;
        for (angle, lift) in lines {
            let wedge = Wedge { frame, a0: angle, a1: angle, inner: 0.0, reach, bend };
            sinks.instances.extend(seam_light(&wedge, screen, lift, ink));
        }
        shown.sort_by(|left, right| left.0.total_cmp(&right.0));
        let shown = shown.into_iter().map(|(_, store)| store).collect();
        self.track_sharp(&Sight { shown, seen, filtered: ctx.filtered, catalog: ctx.catalog });
        (self.vis_lo, self.vis_hi) = vis_range(seen, self.current, count);
        if let Some(radius) =
            swapped.filter(|swapped| swapped.ring).and_then(|swapped| swapped.grown)
        {
            sinks.instances.push(ring(&frame, radius, ctx.palette.primary));
        }
        if shape.beam > 0.0 {
            sinks.instances.push(beam(&frame, &shape, ctx.palette.primary));
        }
        self.place_back(ctx, sinks, &frame, DIAL.reach() * params.scale);
    }

    fn swapped(&self, fanned: Vec<Slice>, shape: &Opening) -> (Option<Swapped>, Vec<Slice>) {
        let Some(swap) = self.lighthouse.swap.as_ref() else { return (None, fanned) };
        let screen = [self.viewport.0, self.viewport.1];
        let params = self.xp.lighthouse;
        let clock = swap.clock.x;
        let weights = swap.weights();
        let old = fan(&weights, swap.scroll, swap.picked, params.slices, &Lens::PLAIN);
        let hub = DIAL.reach() * params.scale;
        let (old, fanned, grown) = match swap.kind {
            LighthouseSwap::Page => {
                let [old, fanned] = SWAP.turned(clock, [&old, &fanned]);
                (old, fanned, None)
            }
            LighthouseSwap::Grow => {
                let old = old.into_iter().map(|slice| Slice { picked: false, ..slice }).collect();
                let farthest = EdgeFrame::new(params.edge, screen).farthest(screen);
                (old, fanned, Some(SWAP.radius(clock, [hub, farthest])))
            }
            LighthouseSwap::Classic => (Vec::new(), fanned, None),
        };
        let swapped = Swapped {
            old: place(&old, shape.opened, 0.0),
            entries: swap.entries.clone(),
            grown,
            ring: clock < 1.0,
        };
        (Some(swapped), fanned)
    }

    fn lighthouse_slice(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
        cut: &Cut<'_>,
    ) {
        let Cut { entry, slice, wedge, rect } = *cut;
        let [cx, cy, hw, hh] = rect;
        let store_idx = entry.store as usize;
        let mut body = if let Some(filtered_idx) = entry.filtered {
            let (body, _) = self.place_card(
                ctx,
                sinks.wanted,
                sinks.chrome,
                &CardSpec {
                    filtered_idx,
                    store_idx,
                    cx,
                    cy,
                    hw,
                    hh,
                    skew: 0.0,
                    edge_tilt: 0.0,
                    corners: CardCorners::default(),
                    hex: false,
                    view: 0,
                    chrome_radius: 0.0,
                    opacity: 1.0,
                    chrome_opacity: 0.0,
                    body_inset: 0.0,
                    near_ok: true,
                },
            );
            body
        } else {
            self.body_instance(
                ctx,
                sinks.wanted,
                store_idx,
                rect,
                CardCorners::default(),
                0.0,
                0.0,
                true,
            )
        };
        let piece = Piece {
            entry: slice.entry,
            a0: slice.a0,
            a1: slice.a1,
            inner: wedge.inner,
            reach: wedge.reach,
            dim: slice.dim,
            picture: true,
            seams: slice.seams,
            laps: slice.laps,
            accent: if slice.picked { 1.0 } else { 0.0 },
            alpha: 1.0,
            rib: None,
            squeeze: None,
        };
        self.paint_wedge(ctx.palette, &mut body, &piece, &wedge, rect);
        self.sharpen(&mut body, ctx, entry.store);
        sinks.instances.push(body);
    }

    fn exit_draw(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
        stage: &Stage<'_>,
        draw: &Draw,
    ) {
        let Stage { frame, bend, fold } = *stage;
        let [vw, vh] = [self.viewport.0, self.viewport.1];
        let palette = ctx.palette;
        let clear = self.back_clear();
        let piece = match draw {
            Draw::Underlay => {
                sinks.instances.push(InstanceRaw {
                    rect: [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5],
                    fill: linear4(palette.background, clear),
                    params: [0.0, 0.0, 1.0, 0.0],
                    ..Default::default()
                });
                return;
            }
            Draw::Cut(cut) => {
                let (inner, reach) = (cut.radius - cut.width * 0.5, cut.radius + cut.width * 0.5);
                let wedge = Wedge { frame, a0: cut.a0, a1: cut.a1, inner, reach, bend };
                let Some(rect) = wedge.bounds([vw, vh], 0.0) else { return };
                let mut ring = InstanceRaw {
                    rect,
                    fill: linear4(palette.background, cut.alpha * clear),
                    params: [0.0, 0.0, 1.0, 0.0],
                    ..Default::default()
                };
                stamp_sector(&mut ring, &wedge, [false; 2]);
                sinks.instances.push(ring);
                return;
            }
            Draw::Piece(piece) => piece,
        };
        let extent = || frame.extent(piece.a0, piece.a1, [vw, vh]);
        let Some(reach) = fold.reach(piece.entry, piece.reach, extent) else { return };
        let wedge = Wedge { frame, a0: piece.a0, a1: piece.a1, inner: piece.inner, reach, bend };
        let pad = piece.rib.map_or(0.0, |width| width * 0.5);
        let Some(rect) = wedge.bounds([vw, vh], pad) else { return };
        let store = self.lighthouse.entries[piece.entry].store;
        let mut body = if piece.picture {
            let corners = CardCorners::default();
            self.body_instance(ctx, sinks.wanted, store as usize, rect, corners, 0.0, 0.0, true)
        } else {
            InstanceRaw { rect, params: [0.0, 0.0, 1.0, 0.0], ..Default::default() }
        };
        self.paint_wedge(palette, &mut body, piece, &wedge, rect);
        if piece.picture {
            self.sharpen(&mut body, ctx, store);
        }
        sinks.instances.push(body);
    }

    fn paint_wedge(
        &self,
        palette: &Palette,
        body: &mut InstanceRaw,
        piece: &Piece,
        wedge: &Wedge,
        rect: [f32; 4],
    ) {
        let [_, _, hw, hh] = rect;
        self.pin_to_screen(body, rect);
        stamp_sector(body, wedge, piece.seams);
        body.tint = linear4(palette.background, piece.dim);
        let borders = self.xp.lighthouse.borders.fitted(hw, hh);
        let seam = linear4(palette.background, 1.0);
        let [r, g, b, _] = blend(seam, linear4(palette.primary, 1.0), piece.accent);
        body.border = [r, g, b, piece.alpha];
        body.params[1] = lerp(borders.card * 0.5, borders.selected, piece.accent);
        if let Some(width) = piece.rib {
            body.misc[INSTANCE_FLAGS] |= SECTOR_RIB;
            body.params[1] = width;
        } else {
            for (lap, flag) in piece.laps.into_iter().zip([SECTOR_LAP_START, SECTOR_LAP_END]) {
                body.misc[INSTANCE_FLAGS] |= if lap { flag } else { 0 };
            }
        }
        if let Some(squeeze) = piece.squeeze {
            stamp_squeeze(body, wedge, squeeze);
        }
    }
}

pub(super) fn stamp_squeeze(body: &mut InstanceRaw, wedge: &Wedge, squeeze: Squeeze) {
    let [x, y] = wedge.frame.ray(squeeze.ray);
    body.misc[INSTANCE_FLAGS] |= SECTOR_SQUEEZE;
    body.radii[SQUEEZE_AXIS] = x;
    body.radii[SQUEEZE_AXIS + 1] = y;
    body.quad_w[SQUEEZE_SCALE] = squeeze.scale;
}

pub(super) fn stamp_sector(body: &mut InstanceRaw, wedge: &Wedge, seams: [bool; 2]) {
    let [n0, n1] = wedge.normals();
    let hub = wedge.hub();
    body.quad_l = [n0[0], n0[1], n1[0], n1[1]];
    body.shape[SECTOR_INNER] = wedge.inner;
    body.shape[SECTOR_HUB_X] = hub[0];
    body.shape[SECTOR_HUB_Y] = hub[1];
    body.shape[SECTOR_REACH] = wedge.reach;
    body.radii[SECTOR_SPAN] = wedge.bend.span;
    body.quad_w[SECTOR_BEND] = wedge.bend.angle;
    body.misc[INSTANCE_FLAGS] |= SECTOR;
    if !seams[0] {
        body.misc[INSTANCE_FLAGS] |= SECTOR_BARE_START;
    }
    if !seams[1] {
        body.misc[INSTANCE_FLAGS] |= SECTOR_BARE_END;
    }
}

fn beam(frame: &EdgeFrame, shape: &Opening, accent: iced::Color) -> InstanceRaw {
    let [cx, cy] = frame.along(0.0, shape.reach * 0.5);
    let [hw, hh] = frame.rotate([OPENING.beam_width * 0.5, shape.reach * 0.5]).map(f32::abs);
    InstanceRaw {
        rect: [cx, cy, hw, hh],
        fill: linear4(accent, 1.0),
        params: [0.0, 0.0, shape.beam, 0.0],
        ..Default::default()
    }
}

fn sheen_lines(placed: &[Placed], seams: bool) -> Vec<(f32, f32)> {
    if !seams {
        return Vec::new();
    }
    let ends = placed.last().map(|slice| (slice.a1, slice.speed[1], slice.seams[1]));
    placed
        .iter()
        .map(|slice| (slice.a0, slice.speed[0], slice.seams[0]))
        .chain(ends)
        .filter(|&(_, _, shown)| shown)
        .map(|(angle, speed, _)| (angle, LOOK.lift(speed)))
        .filter(|&(_, lift)| lift > 0.0)
        .collect()
}

fn seam_light(wedge: &Wedge, screen: [f32; 2], lift: f32, ink: iced::Color) -> Option<InstanceRaw> {
    let rect = wedge.bounds(screen, LOOK.sheen_width)?;
    let mut line = InstanceRaw {
        rect,
        fill: linear4(ink, LOOK.sheen_alpha * lift),
        params: [0.0, LOOK.sheen_width, 1.0, 0.0],
        ..Default::default()
    };
    stamp_sector(&mut line, wedge, [true; 2]);
    line.misc[INSTANCE_FLAGS] |= SECTOR_LINE;
    Some(line)
}

fn ring(frame: &EdgeFrame, radius: f32, accent: iced::Color) -> InstanceRaw {
    let [cx, cy] = frame.origin;
    let outer = radius + SWAP.ring_width * 0.5;
    let mut ring = InstanceRaw {
        rect: [cx, cy, outer, outer],
        border: linear4(accent, SWAP.ring_alpha),
        params: [0.0, SWAP.ring_width, 1.0, 0.0],
        ..Default::default()
    };
    CardCorners::round(outer).stamp(&mut ring);
    ring
}
