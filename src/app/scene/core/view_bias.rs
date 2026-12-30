use crate::contracts::rendering::{BORDER_WIDTH, InstanceRaw};
use crate::frontend::animation::lerp;
use crate::frontend::scene::bias::{BIAS, BiasExit, BiasSwap, Lines, Slant};
use crate::frontend::scene::nest::{closed, stack};

use super::exit_state::Exit;
use super::layout_helpers::{linear4, vis_range};
use super::model::{RebuildCtx, RebuildSinks, SceneCore};
use super::nest_state::Pane;
use super::sharp_state::Sight;

const EPS: f32 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Piece {
    Pane { store: u32, filtered: Option<usize>, at: Option<f32>, seam: bool },
    Band { store: u32, filtered: Option<usize>, edges: [f32; 2] },
    Seam(f32),
}

pub(super) struct Still<'a> {
    pub(super) list: &'a [u32],
    pub(super) live: bool,
    pub(super) pos: f32,
    pub(super) scale: f32,
    pub(super) shut: f32,
}

impl Still<'_> {
    fn lo(&self) -> i64 {
        (self.pos + EPS).floor() as i64
    }

    fn slot(&self, step: i64) -> usize {
        step.rem_euclid(self.list.len() as i64) as usize
    }

    pub(super) fn item(&self, depth: usize) -> (u32, Option<usize>) {
        let slot = self.slot(self.lo() + depth as i64);
        (self.list[slot], self.live.then_some(slot))
    }

    pub(super) fn depth(&self, depth: usize) -> f32 {
        depth as f32 - (self.pos - (self.pos + EPS).floor())
    }

    pub(super) fn line(&self, lines: &Lines, depth: usize) -> f32 {
        lines.line(self.depth(depth), self.scale)
    }

    pub(super) fn pane(&self, lines: &Lines, depth: usize, at: f32, seam: bool) -> Piece {
        let (store, filtered) = self.item(depth);
        Piece::Pane { store, filtered, at: (!lines.covers(at)).then_some(at), seam }
    }

    pub(super) fn total(&self, lines: &Lines) -> usize {
        lines.total(self.list.len())
    }
}

struct Pose<'a> {
    list: &'a [u32],
    live: bool,
    pos: f32,
    under: u32,
    behind: Option<usize>,
    first: i64,
    scale: f32,
    lead: i64,
    held: f32,
}

pub(super) fn clip(pieces: &[Piece], edge: f32, seam: bool, lines: &Lines) -> Vec<Piece> {
    let mut cover = None;
    let mut inside = Vec::new();
    for piece in pieces {
        match *piece {
            Piece::Pane { store, filtered, at, .. } if at.is_none_or(|at| at >= edge) => {
                cover = Some((store, filtered));
            }
            Piece::Seam(at) if at >= edge => {}
            Piece::Pane { .. } | Piece::Band { .. } | Piece::Seam(_) => inside.push(*piece),
        }
    }
    let at = (!lines.covers(edge)).then_some(edge);
    let cover = cover.map(|(store, filtered)| Piece::Pane { store, filtered, at, seam });
    cover.into_iter().chain(inside).collect()
}

fn lay(pose: &Pose<'_>, lines: &Lines) -> Vec<Piece> {
    let count = pose.list.len();
    let slot = |step: i64| step.rem_euclid(count as i64) as usize;
    let filtered = pose.behind.filter(|_| pose.live);
    let mut pieces = vec![Piece::Pane { store: pose.under, filtered, at: None, seam: false }];
    if count <= 1 {
        return pieces;
    }
    let mut drawn = false;
    for step in stack(pose.first, count, pose.behind) {
        let factor = if step == pose.lead { pose.held } else { pose.scale };
        let at = lines.line(step as f32 - pose.pos, factor);
        if lines.ends(at, drawn) {
            break;
        }
        drawn = true;
        let store = pose.list[slot(step)];
        let filtered = pose.live.then(|| slot(step));
        let at = (!lines.covers(at)).then_some(at);
        pieces.push(Piece::Pane { store, filtered, at, seam: true });
    }
    pieces
}

pub(super) fn draw(still: &Still<'_>, lines: &Lines) -> Vec<Piece> {
    let lo = still.lo();
    let pose = Pose {
        list: still.list,
        live: still.live,
        pos: still.pos,
        under: still.item(0).0,
        behind: Some(still.slot(lo)),
        first: lo + 1,
        scale: still.scale,
        lead: lo + 1,
        held: still.scale,
    };
    lay(&pose, lines)
}

impl SceneCore {
    pub(super) fn rebuild_bias(&mut self, ctx: &mut RebuildCtx<'_>, sinks: &mut RebuildSinks<'_>) {
        let count = ctx.filtered.len();
        self.sync_bias(ctx.catalog, ctx.filtered);
        if count == 0 {
            self.track_sharp(&Sight::empty(ctx));
            return;
        }
        self.current = self.current.min(count - 1);
        self.nest.picked = Some(ctx.filtered[self.current]);
        self.camera.set_zeta(BIAS.nest.zeta);
        self.period = Some(count as f32);
        let [vw, vh] = [self.viewport.0, self.viewport.1];
        let lines = Lines::new([vw, vh], self.bias_ratio(), self.xp.bias.origin);
        let pieces = self.paint_bias(ctx.filtered, &lines);
        let top = self.still(ctx.filtered, true, self.drift(), false);
        let seen = (top.lo(), top.lo() + top.total(&lines) as i64);
        let screen = [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5];
        for (at, piece) in pieces.iter().enumerate() {
            self.bias_piece(ctx, sinks, &lines, piece, screen, at == 0);
        }
        let mut shown = Vec::new();
        let panes = pieces.iter().filter_map(|piece| match *piece {
            Piece::Pane { store, filtered, .. } | Piece::Band { store, filtered, .. } => {
                Some((filtered.is_none(), store))
            }
            Piece::Seam(_) => None,
        });
        let mut ranked: Vec<(bool, u32)> = panes.collect();
        ranked.sort_by_key(|(stale, _)| *stale);
        for (_, store) in ranked {
            if !shown.contains(&store) {
                shown.push(store);
            }
        }
        let seen = Some(seen);
        self.track_sharp(&Sight { shown, seen, filtered: ctx.filtered, catalog: ctx.catalog });
        (self.vis_lo, self.vis_hi) = vis_range(seen, self.current, count);
        self.nest_back(ctx, sinks);
    }

    fn bias_piece(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
        lines: &Lines,
        piece: &Piece,
        screen: [f32; 4],
        bottom: bool,
    ) {
        let (store, filtered, at, seam) = match *piece {
            Piece::Pane { store, filtered, at, seam } => (store, filtered, at, seam),
            Piece::Band { store, filtered, edges } => {
                let Slant { rect, skew } = lines.band(edges);
                let seam = lines.border();
                let (disc, hole, under) = (None, None, bottom);
                let pane = Pane { store, filtered, rect, skew, disc, seam, under, hole };
                self.nest_window(ctx, sinks, &pane);
                return;
            }
            Piece::Seam(at) => {
                let slant = lines.slant(at);
                let mut line = InstanceRaw { rect: slant.rect, ..Default::default() };
                line.params = [slant.skew, 0.0, 1.0, 0.0];
                line.params[BORDER_WIDTH] = lines.border();
                line.border = linear4(ctx.palette.background, 1.0);
                sinks.instances.push(line);
                return;
            }
        };
        let under = bottom && at.is_none();
        let blank = Pane {
            store,
            filtered,
            rect: screen,
            skew: 0.0,
            disc: None,
            seam: 0.0,
            under,
            hole: None,
        };
        let pane = at.map_or(blank, |at| {
            let slant = lines.slant(at);
            let seam = if seam { lines.border() } else { 0.0 };
            Pane { rect: slant.rect, skew: slant.skew, seam, ..blank }
        });
        self.nest_window(ctx, sinks, &pane);
    }

    pub(super) fn drift(&self) -> f32 {
        self.current as f32 + self.camera.x
    }

    pub(super) fn still<'a>(
        &self,
        list: &'a [u32],
        live: bool,
        pos: f32,
        exiting: bool,
    ) -> Still<'a> {
        let enter = closed(self.nest.opening.x);
        let peek = self.peeked();
        let apply = if exiting { 0.0 } else { self.nest_shut() };
        let shut = enter.max(peek).max(apply);
        let pos = lerp(pos, pos.round(), shut.clamp(0.0, 1.0));
        let scale = (1.0 - shut * BIAS.close_span).max(0.0);
        Still { list, live, pos, scale, shut: peek.max(apply) }
    }

    fn paint_bias(&self, filtered: &[u32], lines: &Lines) -> Vec<Piece> {
        let leaving = self.exit.phase != Exit::Idle;
        let share = self.exit.windup.x;
        match (self.bias_take(), self.xp.bias.swap) {
            (BiasExit::Home, _) if leaving => self.home(filtered, lines, share),
            (BiasExit::Cascade, _) if leaving => self.cascade(filtered, lines, share),
            (BiasExit::Pass, _) if leaving => self.pass(filtered, lines, share),
            (_, BiasSwap::Close) => self.close_take(filtered, lines),
            (_, BiasSwap::Sweep) => self.sweep(filtered, lines, self.bias.changes.len(), 0),
            (_, BiasSwap::Relay) => self.relay(filtered, lines, self.bias.changes.len(), 0),
            (_, BiasSwap::Ripple) => self.rippled(filtered, lines),
        }
    }

    fn close_take(&self, filtered: &[u32], lines: &Lines) -> Vec<Piece> {
        let rest = self.nest_rest();
        let (base, desk) = self.bias_desk();
        let close = desk.max(self.bias_search()).max(rest);
        let scale = (1.0 - close * BIAS.close_span).max(0.0);
        let held = (1.0 - desk * BIAS.close_span).max(0.0);
        let share = if close > 0.0 { rest / close } else { 0.0 };
        let drift = self.drift();
        let (list, pos, live) = self.bias_before().map_or_else(
            || (filtered, lerp(drift, drift.round(), rest.clamp(0.0, 1.0)), true),
            |(list, at)| (list, at as f32, false),
        );
        let count = list.len() as i64;
        let slot = |step: i64| step.rem_euclid(count) as usize;
        let lo = (pos + EPS).floor() as i64;
        let settled = pos.round() as i64;
        let closing = desk > 0.0;
        let (under, first) = if closing {
            (base.unwrap_or(list[slot(settled)]), settled)
        } else {
            (list[slot(lo)], lo + 1)
        };
        let behind =
            if closing { list.iter().position(|&store| store == under) } else { Some(slot(lo)) };
        let (lead, held) =
            if closing { (first, held) } else { (settled, 1.0 - (1.0 - scale) * (1.0 - share)) };
        let pose = Pose { list, live, pos, under, behind, first, scale, lead, held };
        lay(&pose, lines)
    }
}
