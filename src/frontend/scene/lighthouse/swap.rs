use crate::contracts::picker::LighthouseSwap;
use crate::frontend::animation::{ease_in_out_cubic, ease_out_cubic, lerp};

use super::dial::{DEG, FAN, OPENING, Slice};

pub struct SwapSpec {
    pub page: f32,
    pub grow: f32,
    pub turn: f32,
    pub pad: f32,
    pub aim: f32,
    pub page_switch: f32,
    pub grow_switch: f32,
    pub grow_gap: f32,
    pub grow_full: f32,
    pub ring_alpha: f32,
    pub ring_width: f32,
}

pub const SWAP: SwapSpec = SwapSpec {
    page: 1.0,
    grow: 0.85,
    turn: 180.0 * DEG,
    pad: 2.0 * DEG,
    aim: 12.0,
    page_switch: 0.5,
    grow_switch: 0.3,
    grow_gap: 4.0,
    grow_full: 1000.0,
    ring_alpha: 0.9,
    ring_width: 1.5,
};

impl SwapSpec {
    pub fn grow_ratio(&self) -> f32 {
        let [design_w, design_h] = OPENING.design_frame;
        self.grow_full / (design_w * 0.5).hypot(design_h)
    }

    pub fn seconds(&self, swap: LighthouseSwap) -> f32 {
        match swap {
            LighthouseSwap::Classic => 0.0,
            LighthouseSwap::Page => self.page,
            LighthouseSwap::Grow => self.grow,
        }
    }

    pub fn switched(&self, swap: LighthouseSwap, clock: f32) -> bool {
        match swap {
            LighthouseSwap::Classic => true,
            LighthouseSwap::Page => clock >= self.page_switch,
            LighthouseSwap::Grow => clock >= self.grow_switch,
        }
    }

    pub fn dial(&self, swap: LighthouseSwap, clock: f32, scroll: [f32; 2]) -> f32 {
        match swap {
            LighthouseSwap::Page => scroll[0] + ease_in_out_cubic(clock) * self.aim,
            LighthouseSwap::Classic | LighthouseSwap::Grow => scroll[1],
        }
    }

    pub fn radius(&self, clock: f32, [hub, farthest]: [f32; 2]) -> f32 {
        lerp(hub + self.grow_gap, self.grow_ratio() * farthest, ease_out_cubic(clock))
    }

    pub fn turned(&self, clock: f32, [old, new]: [&[Slice]; 2]) -> [Vec<Slice>; 2] {
        let eased = ease_in_out_cubic(clock);
        let edge = FAN.half + self.pad;
        let roll = |slices: &[Slice], by: f32| -> Vec<Slice> {
            slices
                .iter()
                .filter(|slice| slice.a1 > -edge && slice.a0 < edge)
                .map(|slice| Slice { a0: slice.a0 + by, a1: slice.a1 + by, ..*slice })
                .filter(|slice| slice.a1 > -FAN.visible && slice.a0 < FAN.visible)
                .collect()
        };
        [roll(old, -self.turn * eased), roll(new, self.turn * (1.0 - eased))]
    }
}

mod tests;
