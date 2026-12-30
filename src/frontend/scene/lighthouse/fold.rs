use std::collections::HashMap;

use crate::frontend::animation::{ease_in_out_cubic, ease_out_cubic, lerp, linear};

use super::dial::{EdgeFrame, Placed};

pub struct FoldSpec {
    pub stagger: f32,
    pub span: f32,
    pub rise_from: f32,
    pub gap: f32,
    pub margin: f32,
    pub wide_margin: f32,
    pub lead: f32,
    pub fade: f32,
    pub dim: f32,
}

pub const FOLD: FoldSpec = FoldSpec {
    stagger: 0.06,
    span: 0.667,
    rise_from: 0.35,
    gap: 18.0,
    margin: 28.0,
    wide_margin: 0.07,
    lead: 40.0,
    fade: 1.6,
    dim: 0.62,
};

impl FoldSpec {
    pub fn slice(&self, progress: f32, rank: usize) -> f32 {
        let start = (rank as f32 * self.stagger).min(1.0 - self.span);
        ease_in_out_cubic(linear(progress, start, self.span))
    }

    pub fn bare(&self) -> f32 {
        self.margin - self.gap
    }

    pub fn rise(&self, progress: f32) -> f32 {
        linear(progress, self.rise_from, 1.0 - self.rise_from)
    }
}

pub struct Fold {
    progress: f32,
    ranks: HashMap<usize, usize>,
}

impl Fold {
    pub fn new(placed: &[Placed], progress: f32) -> Self {
        if progress <= 0.0 {
            return Self { progress, ranks: HashMap::new() };
        }
        let picked = placed.iter().position(|slice| slice.picked).unwrap_or(0);
        let ranks = placed
            .iter()
            .enumerate()
            .map(|(at, slice)| (slice.entry, at.abs_diff(picked)))
            .collect();
        Self { progress, ranks }
    }

    pub fn of(&self, entry: usize) -> f32 {
        if self.progress <= 0.0 {
            return 0.0;
        }
        FOLD.slice(self.progress, self.ranks.get(&entry).copied().unwrap_or(0))
    }

    pub fn reach(&self, entry: usize, reach: f32, extent: impl FnOnce() -> f32) -> Option<f32> {
        let folded = self.of(entry);
        if folded >= 1.0 {
            return None;
        }
        Some(if folded > 0.0 { reach.min(lerp(extent(), 0.0, folded)) } else { reach })
    }
}

pub struct Dock {
    pub full: [f32; 4],
    pub shown: [f32; 4],
}

pub fn dock(frame: &EdgeFrame, screen: [f32; 2], hub: f32, rise: f32) -> Dock {
    let half = frame.half_edge(screen);
    let side = if frame.upright() { FOLD.margin } else { half * 2.0 * FOLD.wide_margin };
    let near = hub + FOLD.gap;
    let far = (frame.depth(screen) - FOLD.margin).max(near + FOLD.lead);
    let across = half - side;
    let rect = |depth: f32| frame.rect([near, depth], across);
    Dock { full: rect(far), shown: rect(lerp(near + FOLD.lead, far, ease_out_cubic(rise))) }
}

mod tests;
