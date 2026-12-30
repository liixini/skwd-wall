use std::f32::consts::PI;

use crate::contracts::picker::LighthouseExit;
use crate::frontend::animation::{
    ease_in_cubic, ease_in_out_cubic, ease_out_back, ease_out_cubic, lerp, linear, smoothstep,
};

use super::ExitTiming;
use super::handover::{HANDOVER, leave};
use super::lighthouse::{DEG, FAN, Hub, Placed};

pub struct Span {
    pub from: f32,
    pub to: f32,
}

impl Span {
    pub fn at(&self, t: f32) -> f32 {
        linear(t, self.from, self.to - self.from)
    }
}

pub struct LampSpec {
    pub timing: ExitTiming,
    pub wind_back: f32,
    pub sweep_margin: f32,
    pub sweep_to: f32,
    pub seam_exit: f32,
    pub accent_from: f32,
    pub trail_fade: Span,
    pub held_fade: Span,
    pub ink: Span,
    pub rings: Span,
    pub sink: Span,
}

pub const LAMP: LampSpec = LampSpec {
    timing: ExitTiming { windup: 0.32, reveal: 1.05 },
    wind_back: -5.0 * DEG,
    sweep_margin: 3.0 * DEG,
    sweep_to: 0.9,
    seam_exit: 2.0 * DEG,
    accent_from: 0.55,
    trail_fade: Span { from: 0.7, to: 0.9 },
    held_fade: Span { from: 0.15, to: 0.45 },
    ink: Span { from: 0.3, to: 0.6 },
    rings: Span { from: 0.42, to: 0.86 },
    sink: Span { from: 0.56, to: 0.93 },
};

pub struct TumblerSpec {
    pub timing: ExitTiming,
    pub bands: usize,
    pub far_pad: f32,
    pub overlap: f32,
    pub cut_width: f32,
    pub cut_from: f32,
    pub cut_stagger: f32,
    pub cut_span: f32,
    pub click: f32,
    pub click_from: f32,
    pub click_stagger: f32,
    pub click_span: f32,
    pub click_snap: f32,
    pub release_stagger: f32,
    pub run: f32,
    pub spin: f32,
    pub spin_pow: f32,
    pub thin_from: f32,
    pub seam_fade: f32,
    pub sliver: f32,
    pub held_fade: f32,
    pub hub_spin: f32,
    pub hub_from: f32,
    pub rings: Span,
    pub sink: Span,
    pub ink: Span,
}

pub const TUMBLERS: TumblerSpec = TumblerSpec {
    timing: ExitTiming { windup: 0.42, reveal: 1.2 },
    bands: 6,
    far_pad: 6.0,
    overlap: 2.0,
    cut_width: 3.0,
    cut_from: 0.0,
    cut_stagger: 0.06,
    cut_span: 0.32,
    click: 1.8 * DEG,
    click_from: 0.42,
    click_stagger: 0.07,
    click_span: 0.2,
    click_snap: 2.4,
    release_stagger: 0.085,
    run: 0.42,
    spin: 150.0 * DEG,
    spin_pow: 2.4,
    thin_from: 0.1,
    seam_fade: 0.25,
    sliver: 1.0,
    held_fade: 0.15,
    hub_spin: 140.0 * DEG,
    hub_from: 0.58,
    rings: Span { from: 0.66, to: 0.92 },
    sink: Span { from: 0.74, to: 0.97 },
    ink: Span { from: 0.5, to: 0.72 },
};

pub struct LouvreSpec {
    pub timing: ExitTiming,
    pub rest_tilt: f32,
    pub wound_tilt: f32,
    pub edge_on: f32,
    pub perspective: f32,
    pub turn_to: f32,
    pub shade: f32,
    pub rib: f32,
    pub reach_pad: f32,
    pub ribs: Span,
    pub held_fade: Span,
    pub ink: Span,
    pub rings: Span,
    pub sink: Span,
    pub rod_travel: f32,
    pub squeeze_min: f32,
    pub join: f32,
    pub matched: f32,
}

pub const LOUVRE: LouvreSpec = LouvreSpec {
    timing: ExitTiming { windup: 0.3, reveal: 1.25 },
    rest_tilt: 18.0 * DEG,
    wound_tilt: 3.0 * DEG,
    edge_on: 90.0 * DEG,
    perspective: 0.6,
    turn_to: 0.68,
    shade: 0.88,
    rib: 1.5,
    reach_pad: 1.3,
    ribs: Span { from: 0.56, to: 0.92 },
    held_fade: Span { from: 0.1, to: 0.4 },
    ink: Span { from: 0.3, to: 0.6 },
    rings: Span { from: 0.55, to: 0.9 },
    sink: Span { from: 0.66, to: 1.0 },
    rod_travel: 18.0 * DEG,
    squeeze_min: 0.002,
    join: 0.012,
    matched: 1e-6,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    pub windup: f32,
    pub reveal: f32,
    pub revealing: bool,
}

pub struct Room {
    pub reach: f32,
    pub far: f32,
    pub hub: f32,
    pub half_edge: f32,
    pub seam: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Squeeze {
    pub ray: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub entry: usize,
    pub a0: f32,
    pub a1: f32,
    pub inner: f32,
    pub reach: f32,
    pub dim: f32,
    pub picture: bool,
    pub seams: [bool; 2],
    pub laps: [bool; 2],
    pub accent: f32,
    pub alpha: f32,
    pub rib: Option<f32>,
    pub squeeze: Option<Squeeze>,
}

impl Piece {
    fn of(slice: &Placed, a0: f32, a1: f32, reach: f32) -> Self {
        Self {
            entry: slice.entry,
            a0,
            a1,
            inner: 0.0,
            reach,
            dim: slice.dim,
            picture: true,
            seams: [true; 2],
            laps: slice.laps,
            accent: 0.0,
            alpha: 1.0,
            rib: None,
            squeeze: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub radius: f32,
    pub width: f32,
    pub a0: f32,
    pub a1: f32,
    pub alpha: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Draw {
    Underlay,
    Piece(Piece),
    Cut(Cut),
}

pub struct Pose {
    pub draws: Vec<Draw>,
    pub hub: Hub,
}

pub fn timing(take: LighthouseExit) -> &'static ExitTiming {
    match take {
        LighthouseExit::Home => &HANDOVER.lighthouse,
        LighthouseExit::Picker => &HANDOVER.picker,
        LighthouseExit::Lamp => &LAMP.timing,
        LighthouseExit::Louvre => &LOUVRE.timing,
        LighthouseExit::Tumblers => &TUMBLERS.timing,
    }
}

pub fn pose(take: LighthouseExit, clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    match take {
        LighthouseExit::Home => home(clock, placed, room),
        LighthouseExit::Picker => still(clock, placed, room),
        LighthouseExit::Lamp => lamp(clock, placed, room),
        LighthouseExit::Louvre => louvre(clock, placed, room),
        LighthouseExit::Tumblers => tumblers(clock, placed, room),
    }
}

fn home(clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    let open = leave(clock.windup);
    let since = clock.windup * HANDOVER.lighthouse.windup;
    let hub = Hub { sink: ease_in_cubic(HANDOVER.hub.at(since)), ..Hub::REST };
    let Some(picked) = placed.iter().find(|slice| slice.picked) else {
        return Pose { draws: Vec::new(), hub };
    };
    let cut = picked.a1;
    let left = lerp(cut, -HANDOVER.horizon, open) - cut;
    let right = lerp(cut, HANDOVER.horizon, open) - cut;
    let seamed = |edge: f32| edge.abs() <= FAN.seam_limit;
    let piece = |slice: &Placed| {
        let turn = if (slice.a0 + slice.a1) * 0.5 < cut { left } else { right };
        let (a0, a1) = (slice.a0 + turn, slice.a1 + turn);
        (open < 1.0 && a1 > -FAN.visible && a0 < FAN.visible).then(|| {
            Draw::Piece(Piece {
                seams: [seamed(a0), seamed(a1)],
                accent: if slice.picked { 1.0 } else { 0.0 },
                ..Piece::of(slice, a0, a1, room.reach)
            })
        })
    };
    let others = placed.iter().filter(|slice| !slice.picked);
    Pose { draws: others.chain([picked]).filter_map(piece).collect(), hub }
}

fn still(clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    let piece = |slice: &Placed| {
        Draw::Piece(Piece {
            seams: slice.seams,
            accent: if slice.picked { 1.0 } else { 0.0 },
            ..Piece::of(slice, slice.a0, slice.a1, room.reach)
        })
    };
    let others = placed.iter().filter(|slice| !slice.picked);
    let picked = placed.iter().filter(|slice| slice.picked);
    let draws = std::iter::once(Draw::Underlay).chain(others.chain(picked).map(piece)).collect();
    Pose { draws, hub: Hub { sink: ease_in_cubic(clock.windup), ..Hub::REST } }
}

fn beyond(placed: &[Placed], side: f32) -> impl Iterator<Item = Placed> + '_ {
    let (start, end) = placed.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), slice| {
        (lo.min(slice.a0), hi.max(slice.a1))
    });
    placed.iter().filter_map(move |slice| {
        let (a0, a1) = (slice.a0 + side * PI, slice.a1 + side * PI);
        let (a0, a1) = if side > 0.0 { (a0.max(end), a1) } else { (a0, a1.min(start)) };
        (a1 > a0).then_some(Placed { a0, a1, picked: false, ..*slice })
    })
}

fn spin_up(x: f32) -> f32 {
    x * x * (2.0 - x)
}

fn lamp(clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    let ring: Vec<Placed> = placed.iter().copied().chain(beyond(placed, 1.0)).collect();
    let others: Vec<&Placed> = ring.iter().filter(|slice| !slice.picked).collect();
    let lead = others.iter().map(|slice| slice.a0).fold(f32::INFINITY, f32::min);
    let sweep = FAN.half - lead + LAMP.sweep_margin;
    let back = LAMP.wind_back * ease_out_cubic(clock.windup);
    let turn = lerp(back, sweep, spin_up((clock.reveal / LAMP.sweep_to).min(1.0)));
    let limit = FAN.half + LAMP.seam_exit;
    let mut draws = Vec::new();
    if !clock.revealing {
        draws.push(Draw::Underlay);
    }
    for slice in &others {
        let (a0, a1) = (slice.a0 + turn, slice.a1 + turn);
        if a0 > FAN.visible || a1 < -FAN.visible {
            continue;
        }
        let piece = Piece {
            seams: [a0.abs() <= limit, a1.abs() <= limit],
            ..Piece::of(slice, a0, a1, room.reach)
        };
        draws.push(Draw::Piece(piece));
    }
    let glow =
        (clock.reveal / LAMP.accent_from).min(1.0) * (1.0 - LAMP.trail_fade.at(clock.reveal));
    let trail = others.iter().find(|slice| slice.a0 == lead);
    if let Some(slice) = trail.filter(|slice| glow > 0.0 && (slice.a0 + turn).abs() <= limit) {
        let (a0, a1) = (slice.a0 + turn, slice.a1 + turn);
        let piece = Piece {
            picture: false,
            seams: [true, false],
            accent: 1.0,
            alpha: glow,
            ..Piece::of(slice, a0, a1, room.reach)
        };
        draws.push(Draw::Piece(piece));
    }
    let held = 1.0 - LAMP.held_fade.at(clock.reveal);
    if let Some(picked) =
        ring.iter().find(|slice| slice.picked).filter(|_| !clock.revealing || held > 0.0)
    {
        let piece = Piece {
            picture: !clock.revealing,
            accent: 1.0,
            alpha: held,
            ..Piece::of(picked, picked.a0 + back, picked.a1 + back, room.reach)
        };
        draws.push(Draw::Piece(piece));
    }
    let hub = Hub {
        spin: turn,
        ticks: turn,
        counter: false,
        rings: 1.0 - ease_in_cubic(LAMP.rings.at(clock.reveal)),
        sink: ease_in_cubic(LAMP.sink.at(clock.reveal)),
        ink: 1.0 - LAMP.ink.at(clock.reveal),
        aim: back,
    };
    Pose { draws, hub }
}

struct Band {
    r0: f32,
    r1: f32,
    order: usize,
    turn: f32,
    thin: f32,
}

impl Band {
    fn span(&self, slice: &Placed) -> Option<(f32, f32)> {
        let mid = (slice.a0 + slice.a1) * 0.5 + self.turn;
        let half = (slice.a1 - slice.a0) * 0.5 * self.thin;
        let (a0, a1) = (mid - half, mid + half);
        let wide = half * 2.0 * self.r1 >= TUMBLERS.sliver;
        (wide && a1 >= -FAN.visible && a0 <= FAN.visible).then_some((a0, a1))
    }
}

fn bands(clock: Clock, room: &Room) -> Vec<Band> {
    let spec = &TUMBLERS;
    let far = room.far + spec.far_pad;
    let step = (far - room.hub) / spec.bands as f32;
    let radius = |at: usize| if at == 0 { 0.0 } else { room.hub + step * at as f32 };
    (0..spec.bands)
        .map(|at| {
            let order = spec.bands - 1 - at;
            let dir = if at % 2 == 1 { 1.0 } else { -1.0 };
            let from = spec.click_from + order as f32 * spec.click_stagger;
            let snap = ease_out_back(linear(clock.windup, from, spec.click_span), spec.click_snap);
            let released = clock.reveal - order as f32 * spec.release_stagger;
            let run = if clock.reveal > 0.0 { linear(released, 0.0, spec.run) } else { 0.0 };
            Band {
                r0: radius(at),
                r1: radius(at + 1),
                order,
                turn: dir * (spec.click * snap + spec.spin * run.powf(spec.spin_pow)),
                thin: 1.0 - ease_in_out_cubic(linear(run, spec.thin_from, 1.0 - spec.thin_from)),
            }
        })
        .collect()
}

fn visible_half(half_edge: f32, radius: f32) -> f32 {
    if radius > half_edge { (half_edge / radius).asin() } else { FAN.half }
}

fn cuts(clock: Clock, list: &[Band], room: &Room) -> Vec<Draw> {
    let spec = &TUMBLERS;
    list.windows(2)
        .enumerate()
        .filter_map(|(at, pair)| {
            let [inner, band] = pair else { return None };
            let from = spec.cut_from + band.order as f32 * spec.cut_stagger;
            let drawn = ease_in_out_cubic(linear(clock.windup, from, spec.cut_span));
            let alpha = (inner.thin / spec.seam_fade).min(1.0);
            if drawn <= 0.0 || alpha <= 0.0 {
                return None;
            }
            let half = visible_half(room.half_edge, band.r0);
            let side = if at % 2 == 0 { 1.0 } else { -1.0 };
            let (a0, a1) = (side * half, side * half * (1.0 - 2.0 * drawn));
            let (a0, a1) = (a0.min(a1), a0.max(a1));
            Some(Draw::Cut(Cut { radius: band.r0, width: spec.cut_width, a0, a1, alpha }))
        })
        .collect()
}

fn tumblers(clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    let spec = &TUMBLERS;
    let list = bands(clock, room);
    let overlap = if clock.revealing { 0.0 } else { spec.overlap };
    let held = 1.0 - linear(clock.reveal, 0.0, spec.held_fade);
    let ring = placed.iter().copied().chain(beyond(placed, 1.0)).chain(beyond(placed, -1.0));
    let mut draws = Vec::new();
    if !clock.revealing {
        draws.push(Draw::Underlay);
    }
    let mut picked = Vec::new();
    for slice in ring {
        for band in list.iter().filter(|band| band.thin > 0.0) {
            let Some((a0, a1)) = band.span(&slice) else { continue };
            let piece = Piece {
                inner: band.r0,
                seams: [a0.abs() <= FAN.half, a1.abs() <= FAN.half],
                alpha: (band.thin / spec.seam_fade).min(1.0),
                ..Piece::of(&slice, a0, a1, band.r1 + overlap)
            };
            if slice.picked {
                picked.push(Draw::Piece(Piece {
                    picture: !clock.revealing,
                    accent: held,
                    ..piece
                }));
            } else {
                draws.push(Draw::Piece(piece));
            }
        }
    }
    draws.extend(picked);
    draws.extend(cuts(clock, &list, room));
    let spin =
        spec.hub_spin * ease_in_cubic(linear(clock.reveal, spec.hub_from, 1.0 - spec.hub_from));
    let hub = Hub {
        spin,
        ticks: spin,
        counter: true,
        rings: 1.0 - ease_in_cubic(spec.rings.at(clock.reveal)),
        sink: ease_in_cubic(spec.sink.at(clock.reveal)),
        ink: 1.0 - spec.ink.at(clock.reveal),
        aim: 0.0,
    };
    Pose { draws, hub }
}

#[derive(Clone, Copy)]
enum Half {
    Far,
    Near,
}

struct Blade {
    slice: Placed,
    ray: f32,
    spread: f32,
    near: f32,
    far: f32,
    edges: [f32; 2],
}

fn lean(tilt: f32, side: f32) -> f32 {
    tilt.cos() / (1.0 - side * LOUVRE.perspective * tilt.sin())
}

impl Blade {
    fn new(slice: Placed, tilt: f32) -> Self {
        let squeeze = |side: f32| lean(tilt, side) / lean(LOUVRE.rest_tilt, side);
        let ray = (slice.a0 + slice.a1) * 0.5;
        let spread = ((slice.a1 - slice.a0) * 0.5).tan();
        let (near, far) = (squeeze(1.0), squeeze(-1.0));
        let edges = [ray - (far * spread).atan(), ray + (near * spread).atan()];
        Self { slice, ray, spread, near, far, edges }
    }

    fn half(&self, half: Half, reach: f32, rib: f32, dim: f32) -> Option<Piece> {
        let (scale, edge) = match half {
            Half::Far => (self.far, self.edges[0]),
            Half::Near => (self.near, self.edges[1]),
        };
        let seamed = edge.abs() <= FAN.half && reach > 0.0;
        let seams = match half {
            Half::Far => [seamed, false],
            Half::Near => [false, seamed],
        };
        let base =
            Piece { seams, dim, rib: Some(rib), ..Piece::of(&self.slice, edge, edge, reach) };
        if scale * self.spread < LOUVRE.squeeze_min {
            return seamed.then_some(Piece { picture: false, ..base });
        }
        let (a0, a1) = match half {
            Half::Far => (edge, self.ray),
            Half::Near => (self.ray - LOUVRE.join, edge),
        };
        Some(Piece { a0, a1, squeeze: Some(Squeeze { ray: self.ray, scale }), ..base })
    }
}

fn louvre(clock: Clock, placed: &[Placed], room: &Room) -> Pose {
    let spec = &LOUVRE;
    let far = room.far * spec.reach_pad;
    let turning =
        if clock.reveal > 0.0 { smoothstep(linear(clock.reveal, 0.0, spec.turn_to)) } else { 0.0 };
    let tilt = if clock.reveal > 0.0 {
        lerp(spec.wound_tilt, spec.edge_on, turning)
    } else {
        lerp(spec.rest_tilt, spec.wound_tilt, ease_out_cubic(clock.windup))
    };
    let reach = far * (1.0 - ease_in_out_cubic(spec.ribs.at(clock.reveal)));
    let rib = lerp(room.seam, spec.rib, turning);
    let shade = spec.shade * (1.0 - tilt.cos() / spec.rest_tilt.cos()).clamp(0.0, 1.0);
    let ring: Vec<Placed> = placed.iter().copied().chain(beyond(placed, 1.0)).collect();
    let blades: Vec<Blade> =
        ring.iter().filter(|slice| !slice.picked).map(|slice| Blade::new(*slice, tilt)).collect();
    let mut draws = Vec::new();
    if !clock.revealing {
        draws.push(Draw::Underlay);
    }
    for half in [Half::Far, Half::Near] {
        for blade in &blades {
            let dim = 1.0 - (1.0 - blade.slice.dim) * (1.0 - shade);
            draws.extend(blade.half(half, reach, rib, dim).map(Draw::Piece));
        }
    }
    let held = 1.0 - spec.held_fade.at(clock.reveal);
    if let Some(picked) =
        ring.iter().find(|slice| slice.picked).filter(|_| !clock.revealing || held > 0.0)
    {
        let touches = |edge: f32, side: fn(&Placed) -> f32| {
            blades.iter().find(|blade| (side(&blade.slice) - edge).abs() < spec.matched)
        };
        let a0 = touches(picked.a0, |slice| slice.a1).map_or(picked.a0, |blade| blade.edges[1]);
        let a1 = touches(picked.a1, |slice| slice.a0).map_or(picked.a1, |blade| blade.edges[0]);
        let piece = Piece {
            picture: !clock.revealing,
            accent: 1.0,
            alpha: held,
            rib: Some(rib),
            ..Piece::of(picked, a0, a1, reach)
        };
        draws.push(Draw::Piece(piece));
    }
    let hub = Hub {
        spin: 0.0,
        ticks: spec.rod_travel * (tilt - spec.rest_tilt) / (spec.edge_on - spec.rest_tilt),
        counter: false,
        rings: 1.0 - ease_in_cubic(spec.rings.at(clock.reveal)),
        sink: ease_in_cubic(spec.sink.at(clock.reveal)),
        ink: 1.0 - spec.ink.at(clock.reveal),
        aim: 0.0,
    };
    Pose { draws, hub }
}

mod tests;
