pub use crate::contracts::picker::{BiasExit, BiasOrigin, BiasSwap};
use crate::frontend::animation::{ease_in_out_cubic, ease_out_cubic};

use super::handover::HANDOVER;
use super::nest::{Curve, NestSpec};
use super::{ExitTiming, SharpenSpec};

pub struct BiasSpec {
    pub angle: f32,
    pub out: f32,
    pub first: f32,
    pub seam: f32,
    pub overreach: f32,
    pub close_span: f32,
    pub cut: f32,
    pub floor: f32,
    pub hair: f32,
    pub ratios: [f32; 4],
    pub zoom: [i32; 2],
    pub zoom_time: f32,
    pub list_close: f32,
    pub list_hold: f32,
    pub list_open: f32,
    pub design_height: f32,
    pub nest: NestSpec,
    pub apply: ExitTiming,
}

const RAMP_SLOPE: f32 = 3.0;

pub const BIAS: BiasSpec = BiasSpec {
    angle: 62.0,
    out: 4.0,
    first: 0.36,
    seam: 2.5,
    overreach: 1.12,
    close_span: 1.5,
    cut: 64.0,
    floor: 20.0,
    hair: 1.0,
    ratios: [0.72, 0.67, 0.62, 0.55],
    zoom: [-2, 1],
    zoom_time: 0.34,
    list_close: 0.3,
    list_hold: 0.08,
    list_open: 0.8,
    design_height: 720.0,
    nest: NestSpec { open: 1.0, omega: 15.0, zeta: 1.0, chrome_apply: 0.25 },
    apply: ExitTiming { windup: 0.7, reveal: 0.0 },
};

pub struct TakeSpec {
    pub settle: f32,
    pub prior: f32,
    pub recall: usize,
    pub history: usize,
    pub sweep: f32,
    pub relay: f32,
    pub relay_wipe: f32,
    pub ripple: f32,
    pub cascade: f32,
}

pub const TAKES: TakeSpec = TakeSpec {
    settle: 0.3,
    prior: 1.0 / 120.0,
    recall: 3,
    history: 12,
    sweep: 0.7,
    relay: 0.9,
    relay_wipe: 0.38,
    ripple: 0.95,
    cascade: 0.66,
};

pub const BIAS_SHARPEN: SharpenSpec = SharpenSpec {
    rest: 0.15,
    live: 0.1,
    stand_in: 1.5,
    ease: ease_in_out_cubic,
    flanks: true,
    cap: 16,
    threads: 8,
    budget: 144 << 20,
    ahead: 3,
    lead: 0.2,
    reach: 8,
    shelf: 192 << 20,
    land: 32 << 20,
    streams: 4,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiasParams {
    pub swap: BiasSwap,
    pub exit: BiasExit,
    pub origin: BiasOrigin,
}

impl BiasParams {
    pub fn morph_toward(&mut self, target: Self) {
        *self = target;
    }

    pub fn settled_to(self, target: Self) -> bool {
        self == target
    }
}

pub fn timing(take: BiasExit) -> &'static ExitTiming {
    match take {
        BiasExit::Home => &HANDOVER.bias,
        BiasExit::Picker => &HANDOVER.picker,
        BiasExit::Retreat | BiasExit::Cascade | BiasExit::Pass => &BIAS.apply,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slant {
    pub rect: [f32; 4],
    pub skew: f32,
}

pub struct Lines {
    corner: [f32; 2],
    normal: [f32; 2],
    sin: f32,
    side: f32,
    rise: f32,
    size: [f32; 2],
    out: f32,
    full: f32,
    cut: f32,
    floor: f32,
    hair: f32,
    pub seam: f32,
    curve: Curve,
}

impl Lines {
    pub fn new([width, height]: [f32; 2], ratio: f32, at: BiasOrigin) -> Self {
        let px = height / BIAS.design_height;
        let [side, rise] = at.signs();
        let slanted = side != 0.0 && rise != 0.0;
        let (sin, cos) = if slanted { BIAS.angle.to_radians().sin_cos() } else { (1.0, 1.0) };
        let out = BIAS.out * px;
        let normal = [-side * sin, -rise * cos];
        let near = [(1.0 + side) * width * 0.5, (1.0 + rise) * height * 0.5];
        let far = [width - near[0], height - near[1]];
        let corner = [near[0] - normal[0] * out, near[1] - normal[1] * out];
        let extent = (far[0] - corner[0]) * normal[0] + (far[1] - corner[1]) * normal[1];
        let seam = BIAS.seam * px;
        let first = out + BIAS.first * (extent - out);
        let reach = (extent + seam) * BIAS.overreach;
        Self {
            corner,
            normal,
            sin,
            side,
            rise,
            size: [width, height],
            out,
            full: extent + seam,
            cut: BIAS.cut * px,
            floor: BIAS.floor * px,
            hair: BIAS.hair * px,
            seam,
            curve: Curve { first, reach, ratio },
        }
    }

    pub fn line(&self, depth: f32, scale: f32) -> f32 {
        let wide = (self.curve.at(depth) - self.out) * scale;
        self.out + self.ramp(wide)
    }

    fn ramp(&self, wide: f32) -> f32 {
        let step = (wide - self.floor) / self.floor;
        if step >= 1.0 {
            wide
        } else if step <= 0.0 {
            0.0
        } else {
            self.floor * step * (RAMP_SLOPE - step)
        }
    }

    pub fn out(&self) -> f32 {
        self.out
    }

    pub fn full(&self) -> f32 {
        self.full
    }

    pub fn extent(&self) -> f32 {
        self.full - self.out - self.seam
    }

    pub fn faint(&self, at: f32) -> bool {
        at - self.out < self.hair
    }

    pub fn total(&self, count: usize) -> usize {
        let mut depth = 0;
        while depth < count && !self.faint(self.line(depth as f32 + 1.0, 1.0)) {
            depth += 1;
        }
        depth
    }

    pub fn covers(&self, at: f32) -> bool {
        at >= self.full
    }

    pub fn ends(&self, at: f32, drawn: bool) -> bool {
        self.faint(at) || (!drawn && at - self.out < self.cut)
    }

    pub fn border(&self) -> f32 {
        self.seam / self.sin
    }

    pub fn band(&self, [near, far]: [f32; 2]) -> Slant {
        let [nx, ny] = self.normal;
        let [width, height] = self.size;
        let pad = self.seam * 0.5;
        let (near, far) = (near - pad, far + pad);
        let (mid, half) = ((near + far) * 0.5, (far - near) * 0.5);
        if nx == 0.0 {
            let y = self.corner[1] + mid / ny;
            return Slant { rect: [width * 0.5, y, width, half], skew: 0.0 };
        }
        let cy = height * 0.5;
        let skew = 2.0 * height * ny / nx;
        let x = self.corner[0] + (mid - ny * (cy - self.corner[1])) / nx;
        Slant { rect: [x, cy, half / nx.abs() + skew.abs() * 0.5, height], skew }
    }

    pub fn slant(&self, at: f32) -> Slant {
        let [nx, ny] = self.normal;
        let [width, height] = self.size;
        let edge = at + self.seam * 0.5;
        let reach = width + height;
        if nx == 0.0 {
            let y = self.corner[1] + edge / ny;
            return Slant { rect: [width * 0.5, y + self.rise * reach, width, reach], skew: 0.0 };
        }
        let cy = height * 0.5;
        let hh = height;
        let skew = 2.0 * hh * ny / nx;
        let x = self.corner[0] + (edge - ny * (cy - self.corner[1])) / nx;
        Slant { rect: [x + self.side * reach, cy, reach + skew.abs() * 0.5, hh], skew }
    }
}

pub fn ratio(level: i32) -> f32 {
    let last = BIAS.ratios.len() as i32 - 1;
    BIAS.ratios[(level - BIAS.zoom[0]).clamp(0, last) as usize]
}

#[cfg(test)]
impl Lines {
    pub fn point(&self, at: f32) -> [f32; 2] {
        [self.corner[0] + self.normal[0] * at, self.corner[1] + self.normal[1] * at]
    }
}

pub fn closing(age: f32) -> f32 {
    let open = age - BIAS.list_close - BIAS.list_hold;
    if age < 0.0 {
        0.0
    } else if age < BIAS.list_close {
        ease_in_out_cubic(age / BIAS.list_close)
    } else if open < 0.0 {
        1.0
    } else {
        1.0 - ease_out_cubic(open / BIAS.list_open)
    }
}

#[cfg(test)]
#[path = "bias_tests.rs"]
mod tests;
