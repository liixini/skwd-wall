use crate::contracts::picker::{CrescentsExit, LighthousePreview};
use crate::frontend::animation::ease_in_out_cubic;

use super::handover::HANDOVER;
use super::nest::{Curve, NestSpec, stack};
use super::{ExitTiming, SharpenSpec};

pub struct CrescentSpec {
    pub hub: [f32; 2],
    pub outer: f32,
    pub inner: f32,
    pub ecc: f32,
    pub seam: f32,
    pub overreach: f32,
    pub smallest: f32,
    pub rings: usize,
    pub design_height: f32,
    pub nest: NestSpec,
    pub apply: ExitTiming,
}

pub const CRESCENTS: CrescentSpec = CrescentSpec {
    hub: [0.903, 0.5],
    outer: 0.42,
    inner: 0.42,
    ecc: 0.78,
    seam: 2.5,
    overreach: 1.25,
    smallest: 0.5,
    rings: 3,
    design_height: 720.0,
    nest: NestSpec { open: 1.0, omega: 15.0, zeta: 1.0, chrome_apply: 0.25 },
    apply: ExitTiming { windup: 0.7, reveal: 0.0 },
};

pub const CRESCENTS_SHARPEN: SharpenSpec = SharpenSpec {
    rest: 0.15,
    live: 0.1,
    stand_in: 1.5,
    ease: ease_in_out_cubic,
    flanks: true,
    cap: 6,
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
pub struct CrescentsParams {
    pub preview: LighthousePreview,
    pub exit: CrescentsExit,
}

impl CrescentsParams {
    pub fn morph_toward(&mut self, target: Self) {
        *self = target;
    }

    pub fn settled_to(self, target: Self) -> bool {
        self == target
    }
}

pub fn timing(take: CrescentsExit) -> &'static ExitTiming {
    match take {
        CrescentsExit::Home => &HANDOVER.crescents,
        CrescentsExit::Picker => &HANDOVER.picker,
        CrescentsExit::Inward => &CRESCENTS.apply,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    pub centre: [f32; 2],
    pub radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub step: i64,
    pub depth: f32,
}

pub struct Rings {
    hub: [f32; 2],
    outer: f32,
    reach: f32,
    pub seam: f32,
    smallest: f32,
}

impl Rings {
    pub fn new([width, height]: [f32; 2]) -> Self {
        let px = height / CRESCENTS.design_height;
        let hub = [width * CRESCENTS.hub[0], height * CRESCENTS.hub[1]];
        let seam = CRESCENTS.seam * px;
        Self {
            hub,
            outer: height * CRESCENTS.outer,
            reach: reach(hub, [width, height], seam),
            seam,
            smallest: CRESCENTS.smallest * px,
        }
    }

    pub fn radius(&self, depth: f32) -> f32 {
        radius(depth, self.outer, self.reach)
    }

    pub fn disc(&self, depth: f32) -> Option<Disc> {
        let radius = self.radius(depth);
        (radius.is_finite() && radius >= self.smallest)
            .then_some(Disc { centre: [self.hub[0] - CRESCENTS.ecc * radius, self.hub[1]], radius })
    }
}

fn reach(hub: [f32; 2], [width, height]: [f32; 2], seam: f32) -> f32 {
    let ecc = CRESCENTS.ecc;
    let fit = |[x, y]: [f32; 2]| {
        let [dx, dy] = [x - hub[0], y - hub[1]];
        let along = ecc * dx;
        (along + (along * along + (1.0 - ecc * ecc) * (dx * dx + dy * dy)).sqrt())
            / (1.0 - ecc * ecc)
    };
    let corners = [[0.0, 0.0], [width, 0.0], [0.0, height], [width, height]];
    let far = corners.map(fit).into_iter().fold(0.0, f32::max);
    (far + seam) * CRESCENTS.overreach
}

fn radius(depth: f32, outer: f32, reach: f32) -> f32 {
    if depth <= 0.0 {
        return f32::INFINITY;
    }
    let rings = CRESCENTS.rings as f32;
    let ratio = CRESCENTS.inner.powf(1.0 / (rings - 1.0).max(1.0));
    let curve = Curve { first: outer, reach, ratio };
    if depth <= rings {
        return curve.at(depth);
    }
    if depth < rings + 1.0 {
        let x = rings + 1.0 - depth;
        let lead = 2.0 - curve.fall();
        return outer * ratio.powf(rings - 1.0) * (lead * x + (1.0 - lead) * x * x);
    }
    0.0
}

pub fn place(pos: f32, count: usize, shift: f32, rest: f32) -> Vec<Ring> {
    if count <= 1 {
        return Vec::new();
    }
    let rings = CRESCENTS.rings as f32;
    let first = pos.floor() as i64 + 1;
    let settled = pos.round() as i64;
    let behind = (first - 1).rem_euclid(count as i64) as usize;
    stack(first, count, Some(behind))
        .map(|step| {
            let held = if step == settled { 1.0 - rest } else { 1.0 };
            Ring { step, depth: step as f32 - pos + shift * held }
        })
        .take_while(|ring| ring.depth < rings + 1.0)
        .collect()
}

#[cfg(test)]
#[path = "crescents_tests.rs"]
mod tests;
