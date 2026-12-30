use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::contracts::picker::{
    LighthouseEdge, LighthouseExit, LighthouseLook, LighthousePreview, LighthouseScroll,
    LighthouseSlices, LighthouseSwap,
};
use crate::frontend::animation::{ease_in_out_cubic, ease_out_cubic, lerp, linear};

use crate::frontend::scene::SharpenSpec;
use crate::frontend::scene::layout::CardBorders;

use super::look::{self, Bend, LOOK, Look};

pub const DEG: f32 = PI / 180.0;
pub const CORE_RADIUS: f32 = 95.0;
const HALF_SQRT_PI: f32 = 0.886_226_9;
const ERF: [f32; 6] =
    [0.327_591_1, 0.254_829_6, -0.284_496_72, 1.421_413_8, -1.453_152_1, 1.061_405_4];
const BOUND_STEP: f32 = 45.0 * DEG;
const TURNS: [i32; 3] = [-1, 0, 1];
const BOUND_REACH: f32 = 2.0;
const MIN_EXTENT: f32 = 0.5;

pub struct FanSpec {
    pub unit_wide: f32,
    pub unit_even: f32,
    pub few: f32,
    pub few_blend: f32,
    pub bump: f32,
    pub sigma: f32,
    pub half: f32,
    pub visible: f32,
    pub arc_min: f32,
    pub seam_limit: f32,
    pub dim: f32,
    pub dim_min: f32,
    pub handover: f32,
    pub core: f32,
}

pub const FAN: FanSpec = FanSpec {
    unit_wide: 17.0 * DEG,
    unit_even: 20.0 * DEG,
    few: 9.0,
    few_blend: 2.0,
    bump: 1.6,
    sigma: 0.6,
    half: 90.0 * DEG,
    visible: 96.0 * DEG,
    arc_min: 0.002,
    seam_limit: 89.5 * DEG,
    dim: 0.3,
    dim_min: 0.01,
    handover: 0.25,
    core: 0.5,
};

pub struct OpeningSpec {
    pub seconds: f32,
    pub ray_end: f32,
    pub fan_from: f32,
    pub beam_until: f32,
    pub seam_from: f32,
    pub reach: f32,
    pub design_frame: [f32; 2],
    pub beam_width: f32,
}

pub const OPENING: OpeningSpec = OpeningSpec {
    seconds: 1.0,
    ray_end: 0.55,
    fan_from: 0.2,
    beam_until: 0.2,
    seam_from: 0.05,
    reach: 1700.0,
    design_frame: [1280.0, 720.0],
    beam_width: 1.5,
};

pub struct WaitSpec {
    pub delay: f32,
    pub fade: f32,
    pub arc: f32,
    pub period: f32,
    pub swing: f32,
    pub line: f32,
}

pub const WAIT: WaitSpec = WaitSpec {
    delay: 0.35,
    fade: 0.25,
    arc: 46.0 * DEG,
    period: 1.6,
    swing: 62.0 * DEG,
    line: 2.0,
};

pub const SHARPEN: SharpenSpec = SharpenSpec {
    rest: 0.15,
    live: 0.1,
    stand_in: 1.5,
    ease: ease_in_out_cubic,
    flanks: true,
    cap: 12,
    threads: 8,
    budget: 144 << 20,
    ahead: 3,
    lead: 0.2,
    reach: 8,
    shelf: 72 << 20,
    land: 32 << 20,
    streams: 4,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hub {
    pub spin: f32,
    pub ticks: f32,
    pub counter: bool,
    pub rings: f32,
    pub sink: f32,
    pub ink: f32,
    pub aim: f32,
}

impl Hub {
    pub const REST: Self =
        Self { spin: 0.0, ticks: 0.0, counter: false, rings: 1.0, sink: 0.0, ink: 1.0, aim: 0.0 };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    pub opening: f32,
    pub scroll: f32,
    pub aim: f32,
    pub speed: f32,
    pub hub: Hub,
    pub wait: f32,
}

impl Dial {
    pub const REST: Self =
        Self { opening: 1.0, scroll: 0.0, aim: 0.0, speed: 0.0, hub: Hub::REST, wait: 0.0 };
}

pub struct DetentSpec {
    pub omega: f32,
    pub zeta: f32,
    pub snap: f32,
}

pub const DETENT: DetentSpec = DetentSpec { omega: 22.0, zeta: 0.62, snap: 0.004 };

pub struct PresenceSpec {
    pub rate: f32,
    pub floor: f32,
}

pub const PRESENCE: PresenceSpec = PresenceSpec { rate: 7.0, floor: 0.6 };

#[derive(Debug, Clone, Copy)]
pub struct LighthouseParams {
    pub edge: LighthouseEdge,
    pub slices: LighthouseSlices,
    pub scroll: LighthouseScroll,
    pub exit: LighthouseExit,
    pub look: LighthouseLook,
    pub swap: LighthouseSwap,
    pub preview: LighthousePreview,
    pub borders: CardBorders,
    pub scale: f32,
}

impl LighthouseParams {
    pub fn morph_toward(&mut self, target: &Self, amount: f32) {
        self.edge = target.edge;
        self.slices = target.slices;
        self.scroll = target.scroll;
        self.exit = target.exit;
        self.look = target.look;
        self.swap = target.swap;
        self.preview = target.preview;
        self.scale = target.scale;
        self.borders.morph_toward(target.borders, amount);
    }

    pub fn settled_to(&self, target: &Self) -> bool {
        self.edge == target.edge
            && self.slices == target.slices
            && self.scroll == target.scroll
            && self.exit == target.exit
            && self.look == target.look
            && self.swap == target.swap
            && self.preview == target.preview
            && self.scale == target.scale
            && self.borders.settled_to(target.borders)
    }
}

pub fn erf(x: f32) -> f32 {
    let [scale, c1, c2, c3, c4, c5] = ERF;
    let ax = x.abs();
    let t = 1.0 / (1.0 + scale * ax);
    let poly = ((((c5 * t + c4) * t + c3) * t + c2) * t + c1) * t;
    (1.0 - poly * (-ax * ax).exp()).copysign(x)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slice {
    pub entry: usize,
    pub turn: i32,
    pub a0: f32,
    pub a1: f32,
    pub focus: f32,
    pub picked: bool,
    pub speed: [f32; 2],
}

struct Warp {
    bump: f32,
    unit: f32,
    u: f32,
}

impl Warp {
    fn new(total: f32, variant: LighthouseSlices) -> Self {
        let few = if variant == LighthouseSlices::Few {
            ease_in_out_cubic(1.0 - (total - FAN.few + FAN.few_blend * 0.5) / FAN.few_blend)
        } else {
            0.0
        };
        let (bump, unit) = if variant == LighthouseSlices::Even {
            (0.0, FAN.unit_even)
        } else {
            (FAN.bump * (1.0 - few), FAN.unit_wide)
        };
        let mut warp = Self { bump, unit, u: unit };
        let ring = warp.of(total * 0.5) * 2.0;
        warp.u = unit.max(FAN.half * 2.0 / ring);
        warp
    }

    fn of(&self, away: f32) -> f32 {
        away + self.bump * FAN.sigma * HALF_SQRT_PI * erf(away / FAN.sigma)
    }

    fn side(&self, reach: Option<f32>) -> Side {
        let Some(reach) = reach.filter(|reach| *reach > 0.0) else {
            return Side { pivot: FAN.core, at: self.u * self.of(FAN.core), unit: self.unit };
        };
        let pivot = (reach - FAN.core).clamp(0.0, FAN.core);
        let at = self.u * self.of(pivot);
        let room = self.of(reach) - self.of(pivot);
        let unit = if room > 0.0 { self.unit.max((FAN.half - at) / room) } else { self.unit };
        Side { pivot, at, unit }
    }
}

struct Side {
    pivot: f32,
    at: f32,
    unit: f32,
}

#[derive(Clone, Copy)]
struct Span {
    idx: usize,
    x0: f32,
    x1: f32,
    weight: f32,
}

fn handover(span: Span, far: f32, total: f32) -> (bool, f32) {
    let phase = (far - span.x0) / span.weight;
    let lone = 1.0 - total / (2.0 * span.weight);
    let mark = FAN.handover.max((lone + 0.5) * 0.5);
    let shown = ((phase - mark).abs() / mark).min(1.0);
    (phase >= mark, shown)
}

fn seat(weights: &[f32], scroll: f32, anchor: usize) -> (usize, f32) {
    let count = weights.len();
    let last = TURNS.len() * count - 1;
    let mut idx = TURNS.len() / 2 * count + anchor;
    let mut origin: f32 = weights[..anchor].iter().sum();
    while idx < last && origin + weights[idx % count] <= scroll {
        origin += weights[idx % count];
        idx += 1;
    }
    while idx > 0 && origin > scroll {
        idx -= 1;
        origin -= weights[idx % count];
    }
    (idx, origin)
}

struct Course<'a> {
    weights: &'a [f32],
    scroll: f32,
    total: f32,
    warp: &'a Warp,
    reach: Reach,
}

impl Course<'_> {
    fn walk(
        &self,
        idxs: impl Iterator<Item = usize>,
        origin: f32,
        sign: f32,
        cut: f32,
    ) -> (Vec<Span>, Option<f32>) {
        let count = self.weights.len();
        let mut spans = Vec::new();
        let mut near = origin;
        for idx in idxs {
            if spans.len() >= self.reach.cap {
                return (spans, None);
            }
            let weight = self.weights[idx % count];
            let outer = near + sign * weight;
            let span = Span { idx, x0: near.min(outer), x1: near.max(outer), weight };
            let inner = near;
            near = outer;
            if sign * (inner - cut) >= 0.0 {
                return (spans, Some(sign * (inner - self.scroll)));
            }
            if self.warp.unit * self.warp.of(sign * (inner - self.scroll)) > self.reach.limit {
                return (spans, None);
            }
            if sign * (outer - cut) > 0.0 {
                let (right, shown) = handover(span, cut, self.total);
                let kept = right == (sign > 0.0);
                let edge = if kept { inner + sign * shown * weight } else { inner };
                if kept {
                    spans.push(Span { x0: inner.min(edge), x1: inner.max(edge), ..span });
                }
                return (spans, Some(sign * (edge - self.scroll)));
            }
            spans.push(span);
        }
        (spans, None)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Reach {
    pub limit: f32,
    pub cap: usize,
}

impl Reach {
    pub const VISIBLE: Self = Self { limit: FAN.visible, cap: usize::MAX };
}

pub struct Lens<'a> {
    pub limit: f32,
    pub look: Option<&'a Look>,
}

impl Lens<'_> {
    pub const PLAIN: Lens<'static> = Lens { limit: FAN.visible, look: None };
}

pub(super) struct Spot {
    pub(super) angle: f32,
    pub(super) speed: f32,
}

pub(super) struct Layout<'a> {
    weights: &'a [f32],
    variant: LighthouseSlices,
    picked: usize,
    scroll: f32,
    warp: Warp,
    right: Side,
    left: Side,
    spans: Vec<Span>,
}

impl<'a> Layout<'a> {
    fn new(
        weights: &'a [f32],
        scroll: f32,
        picked: usize,
        variant: LighthouseSlices,
        reach: Reach,
    ) -> Self {
        let total: f32 = weights.iter().sum();
        let warp = Warp::new(total, variant);
        let count = weights.len();
        let scroll = scroll.rem_euclid(total);
        let (mid, origin) = seat(weights, scroll, picked.min(count - 1));
        let far = scroll + total * 0.5;
        let course = Course { weights, scroll, total, warp: &warp, reach };
        let (ahead, reach_ahead) = course.walk(mid..TURNS.len() * count, origin, 1.0, far);
        let (behind, reach_behind) = course.walk((0..mid).rev(), origin, -1.0, far - total);
        let right = warp.side(reach_ahead);
        let left = warp.side(reach_behind);
        let spans =
            behind.into_iter().rev().chain(ahead).filter(|span| span.x1 > span.x0).collect();
        Self { weights, variant, picked, scroll, warp, right, left, spans }
    }

    pub(super) fn moved(&self, scroll: f32) -> Self {
        let layout = Self::new(self.weights, scroll, self.picked, self.variant, Reach::VISIBLE);
        Self { scroll, ..layout }
    }

    pub(super) fn scroll(&self) -> f32 {
        self.scroll
    }

    pub(super) fn angle(&self, x: f32) -> f32 {
        let bend = |side: &Side, away: f32| {
            if away <= side.pivot {
                self.warp.u * self.warp.of(away)
            } else {
                side.at + side.unit * (self.warp.of(away) - self.warp.of(side.pivot))
            }
        };
        let away = x - self.scroll;
        if away >= 0.0 { bend(&self.right, away) } else { -bend(&self.left, -away) }
    }

    pub(super) fn edges(&self) -> Vec<f32> {
        let mut edges: Vec<f32> = self.spans.iter().map(|span| span.x0).collect();
        edges.extend(self.spans.last().map(|span| span.x1));
        edges
    }

    fn slices(&self, spots: &[Spot], limit: f32) -> Vec<Slice> {
        let count = self.weights.len();
        self.spans
            .iter()
            .zip(spots.windows(2))
            .filter_map(|(span, pair)| {
                let entry = span.idx % count;
                let (a0, a1) = (pair[0].angle, pair[1].angle);
                if a1 < -limit || a0 > limit {
                    return None;
                }
                let away = (span.x1 + span.x0) * 0.5 - self.scroll;
                let reach = away / FAN.sigma;
                Some(Slice {
                    entry,
                    turn: TURNS[span.idx / count],
                    a0,
                    a1,
                    focus: (-reach * reach).exp(),
                    picked: entry == self.picked,
                    speed: [pair[0].speed, pair[1].speed],
                })
            })
            .collect()
    }
}

pub fn fan(
    weights: &[f32],
    scroll: f32,
    picked: usize,
    variant: LighthouseSlices,
    lens: &Lens,
) -> Vec<Slice> {
    let total: f32 = weights.iter().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let mut live = weights.iter().enumerate().filter(|(_, weight)| **weight > 0.0);
    if let (Some((only, _)), None) = (live.next(), live.next()) {
        let a0 = -FAN.half;
        return vec![Slice {
            entry: only,
            turn: 0,
            a0,
            a1: FAN.half,
            focus: 1.0,
            picked: only == picked,
            speed: [0.0; 2],
        }];
    }
    let Some(look) = lens.look else {
        let reach = Reach { limit: lens.limit, ..Reach::VISIBLE };
        let layout = Layout::new(weights, scroll, picked, variant, reach);
        let spots: Vec<Spot> =
            layout.edges().iter().map(|&x| Spot { angle: layout.angle(x), speed: 0.0 }).collect();
        return layout.slices(&spots, lens.limit);
    };
    let reach = Reach { limit: f32::INFINITY, cap: LOOK.reach };
    let layout = Layout::new(weights, scroll, picked, variant, reach);
    layout.slices(&look::deal(&layout, look), lens.limit)
}

pub fn centre(weights: &[f32], entry: usize) -> f32 {
    weights[..entry].iter().sum::<f32>() + weights.get(entry).copied().unwrap_or(0.0) * 0.5
}

pub fn presence_step(presence: f32, want: f32, dt: f32) -> f32 {
    let gap = want - presence;
    let keep = 1.0 - (-PRESENCE.rate * dt).exp();
    presence + gap.signum() * gap.abs().min((gap.abs() * keep).max(PRESENCE.floor * dt))
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub store: u32,
    pub presence: f32,
    pub want: f32,
    pub filtered: Option<usize>,
}

pub fn roster(list: &[u32]) -> Vec<Entry> {
    list.iter()
        .enumerate()
        .map(|(idx, &store)| Entry { store, presence: 1.0, want: 1.0, filtered: Some(idx) })
        .collect()
}

pub fn merge(old: &[Entry], list: &[u32]) -> Vec<Entry> {
    let position: HashMap<u32, usize> =
        list.iter().enumerate().map(|(idx, &store)| (store, idx)).collect();
    let presence: HashMap<u32, f32> =
        old.iter().map(|entry| (entry.store, entry.presence)).collect();
    let arriving = |idx: usize| Entry {
        store: list[idx],
        presence: presence.get(&list[idx]).copied().unwrap_or(0.0),
        want: 1.0,
        filtered: Some(idx),
    };
    let mut out = Vec::with_capacity(old.len().max(list.len()));
    let mut emitted = HashSet::new();
    let mut next = 0;
    for entry in old {
        match position.get(&entry.store) {
            Some(&idx) => {
                while next <= idx {
                    if emitted.insert(list[next]) {
                        out.push(arriving(next));
                    }
                    next += 1;
                }
            }
            None if entry.presence > 0.0 => {
                out.push(Entry { want: 0.0, filtered: None, ..*entry });
            }
            None => {}
        }
    }
    for (idx, store) in list.iter().enumerate().skip(next) {
        if emitted.insert(*store) {
            out.push(arriving(idx));
        }
    }
    out
}

pub struct Opening {
    pub reach: f32,
    pub opened: f32,
    pub beam: f32,
    pub seams: bool,
}

pub fn opening(progress: f32, screen: [f32; 2], scale: f32) -> Opening {
    let [design_w, design_h] = OPENING.design_frame;
    let full = OPENING.reach * screen[0].hypot(screen[1]) / design_w.hypot(design_h);
    let opened = ease_out_cubic(linear(progress, OPENING.fan_from, 1.0 - OPENING.fan_from));
    let reach =
        lerp(CORE_RADIUS * scale, full, ease_out_cubic(linear(progress, 0.0, OPENING.ray_end)));
    let beam = if opened < OPENING.beam_until { 1.0 - opened / OPENING.beam_until } else { 0.0 };
    Opening { reach, opened, beam, seams: opened >= OPENING.seam_from }
}

#[derive(Debug, Clone, Copy)]
pub struct Placed {
    pub entry: usize,
    pub turn: i32,
    pub a0: f32,
    pub a1: f32,
    pub picked: bool,
    pub dim: f32,
    pub seams: [bool; 2],
    pub laps: [bool; 2],
    pub speed: [f32; 2],
}

pub fn place(slices: &[Slice], opened: f32, tip: f32) -> Vec<Placed> {
    let pad = if tip == 0.0 { 0.0 } else { LOOK.limit_pad() };
    let (visible, seam) = (FAN.visible + pad, FAN.seam_limit);
    let shown = |a: f32| !((a > seam && a + tip > seam) || (a < -seam && a + tip < -seam));
    let mut out: Vec<Placed> = Vec::new();
    let mut spare = None;
    for slice in slices {
        let (a0, a1) = (slice.a0 * opened, slice.a1 * opened);
        if a1 < -visible || a0 > visible || a1 < a0 {
            continue;
        }
        let dim = FAN.dim * (1.0 - slice.focus);
        let mut placed = Placed {
            entry: slice.entry,
            turn: slice.turn,
            a0,
            a1,
            picked: slice.picked,
            dim: if dim > FAN.dim_min { dim } else { 0.0 },
            seams: [shown(a0), shown(a1)],
            laps: [false, !slice.picked],
            speed: slice.speed,
        };
        if a1 - a0 >= FAN.arc_min {
            placed.laps[0] = out.last().is_some_and(|prev| prev.picked);
            if let Some((edge, seam, speed)) = spare.take() {
                placed.a0 = edge;
                placed.seams[0] = seam;
                placed.speed[0] = speed;
            }
            out.push(placed);
        } else if let Some(prev) = out.last_mut() {
            prev.a1 = a1;
            prev.seams[1] = placed.seams[1];
            prev.speed[1] = placed.speed[1];
        } else {
            spare = Some((a0, placed.seams[0], placed.speed[0]));
        }
    }
    out
}

#[derive(Debug, Clone, Copy)]
pub struct EdgeFrame {
    pub origin: [f32; 2],
    pub cos: f32,
    pub sin: f32,
}

impl EdgeFrame {
    pub fn new(edge: LighthouseEdge, screen: [f32; 2]) -> Self {
        let [vw, vh] = screen;
        let (origin, turn) = match edge {
            LighthouseEdge::Bottom => ([vw * 0.5, vh], 0.0),
            LighthouseEdge::Top => ([vw * 0.5, 0.0], PI),
            LighthouseEdge::Left => ([0.0, vh * 0.5], FRAC_PI_2),
            LighthouseEdge::Right => ([vw, vh * 0.5], -FRAC_PI_2),
        };
        Self { origin, cos: turn.cos(), sin: turn.sin() }
    }

    pub fn rotate(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x * self.cos - y * self.sin, x * self.sin + y * self.cos]
    }

    pub fn ray(&self, angle: f32) -> [f32; 2] {
        self.rotate([angle.sin(), -angle.cos()])
    }

    pub fn farthest(&self, [vw, vh]: [f32; 2]) -> f32 {
        let [hx, hy] = self.origin;
        [[0.0, 0.0], [vw, 0.0], [vw, vh], [0.0, vh]]
            .iter()
            .map(|[x, y]| (x - hx).hypot(y - hy))
            .fold(0.0, f32::max)
    }

    pub fn along(&self, angle: f32, distance: f32) -> [f32; 2] {
        let [dx, dy] = self.ray(angle);
        [self.origin[0] + dx * distance, self.origin[1] + dy * distance]
    }

    pub fn half_edge(&self, screen: [f32; 2]) -> f32 {
        (self.cos.abs() * screen[0] + self.sin.abs() * screen[1]) * 0.5
    }

    pub fn depth(&self, [vw, vh]: [f32; 2]) -> f32 {
        self.cos.abs() * vh + self.sin.abs() * vw
    }

    pub fn upright(&self) -> bool {
        self.sin.abs() > self.cos.abs()
    }

    pub fn rect(&self, [near, far]: [f32; 2], across: f32) -> [f32; 4] {
        let [dx, dy] = self.ray(0.0);
        let [tx, ty] = self.rotate([1.0, 0.0]);
        let [hx, hy] = self.origin;
        let (mid, deep) = ((near + far) * 0.5, (far - near) * 0.5);
        let centre = [hx + dx * mid, hy + dy * mid];
        let hw = (dx * deep).abs() + (tx * across).abs();
        let hh = (dy * deep).abs() + (ty * across).abs();
        [centre[0], centre[1], hw, hh]
    }

    pub fn exit(&self, angle: f32, [vw, vh]: [f32; 2]) -> f32 {
        let [dx, dy] = self.ray(angle);
        let [hx, hy] = self.origin;
        let reach = |from: f32, dir: f32, size: f32| {
            if dir > 0.0 {
                (size - from) / dir
            } else if dir < 0.0 {
                -from / dir
            } else {
                f32::INFINITY
            }
        };
        reach(hx, dx, vw).min(reach(hy, dy, vh))
    }

    pub fn extent(&self, a0: f32, a1: f32, screen: [f32; 2]) -> f32 {
        let [vw, vh] = screen;
        let [hx, hy] = self.origin;
        let corners =
            [[0.0, 0.0], [vw, 0.0], [vw, vh], [0.0, vh]].into_iter().filter_map(|[x, y]| {
                let (qx, qy) = (x - hx, y - hy);
                let (lx, ly) = (qx * self.cos + qy * self.sin, qy * self.cos - qx * self.sin);
                (a0..=a1).contains(&lx.atan2(-ly)).then_some(qx.hypot(qy))
            });
        corners.fold(self.exit(a0, screen).max(self.exit(a1, screen)), f32::max)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Wedge {
    pub frame: EdgeFrame,
    pub a0: f32,
    pub a1: f32,
    pub inner: f32,
    pub reach: f32,
    pub bend: Bend,
}

impl Wedge {
    pub fn hub(&self) -> [f32; 2] {
        self.frame.origin
    }

    pub fn normals(&self) -> [[f32; 2]; 2] {
        [
            self.frame.rotate([self.a0.cos(), self.a0.sin()]),
            self.frame.rotate([-self.a1.cos(), -self.a1.sin()]),
        ]
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        let [hx, hy] = self.hub();
        let (dx, dy) = (x - hx, y - hy);
        let radius = dx.hypot(dy);
        let (sin, cos) = self.bend.at(radius).sin_cos();
        let (qx, qy) = (dx * cos + dy * sin, dy * cos - dx * sin);
        let [n0, n1] = self.normals();
        let inner = [qx * n0[0] + qy * n0[1] >= 0.0, qx * n1[0] + qy * n1[1] >= 0.0];
        let within =
            if self.a1 - self.a0 <= PI { inner[0] && inner[1] } else { inner[0] || inner[1] };
        within && radius <= self.reach && radius >= self.inner
    }

    pub fn bounds(&self, screen: [f32; 2], pad: f32) -> Option<[f32; 4]> {
        let far = self.reach.min(screen[0].hypot(screen[1]) * BOUND_REACH);
        let tip = self.bend.at(far);
        let (from, to) = (self.a0 + tip.min(0.0), self.a1 + tip.max(0.0));
        let span = to - from;
        let steps = (span / BOUND_STEP).ceil().max(1.0);
        let step = span / steps;
        let radius = far / (step * 0.5).cos();
        let arc = |radius: f32| {
            (0..=steps as usize).map(move |at| self.frame.along(from + at as f32 * step, radius))
        };
        let mut outline: Vec<[f32; 2]> = arc(radius).collect();
        if self.inner > 0.0 {
            outline.extend(arc(self.inner).rev());
        } else {
            outline.push(self.hub());
        }
        let clipped = clip_to_screen(outline, screen);
        let (lo, hi) = clipped.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), point| {
            ([lo[0].min(point[0]), lo[1].min(point[1])], [hi[0].max(point[0]), hi[1].max(point[1])])
        });
        let (hw, hh) = ((hi[0] - lo[0]) * 0.5 + pad, (hi[1] - lo[1]) * 0.5 + pad);
        let centre = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
        (hw >= MIN_EXTENT && hh >= MIN_EXTENT).then_some([centre[0], centre[1], hw, hh])
    }
}

fn clip_to_screen(outline: Vec<[f32; 2]>, screen: [f32; 2]) -> Vec<[f32; 2]> {
    let planes = [(0, 0.0, 1.0), (0, screen[0], -1.0), (1, 0.0, 1.0), (1, screen[1], -1.0)];
    planes.into_iter().fold(outline, |shape, (axis, limit, side)| {
        let inside = |point: [f32; 2]| (point[axis] - limit) * side >= 0.0;
        let mut out = Vec::with_capacity(shape.len() + 2);
        for (at, &point) in shape.iter().enumerate() {
            let prev = shape[(at + shape.len() - 1) % shape.len()];
            if inside(point) != inside(prev) {
                let t = (limit - prev[axis]) / (point[axis] - prev[axis]);
                out.push([lerp(prev[0], point[0], t), lerp(prev[1], point[1], t)]);
            }
            if inside(point) {
                out.push(point);
            }
        }
        out
    })
}

mod tests;
