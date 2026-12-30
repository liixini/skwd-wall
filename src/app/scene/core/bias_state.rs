use crate::domain::library::catalog::Catalog;
use crate::frontend::animation::{
    MS_PER_SECOND, MotionProfile, Tween, ease_in_out_cubic, ease_out_cubic, lerp,
};
use crate::frontend::scene::bias::{BIAS, BIAS_SHARPEN, BiasSwap, TAKES, closing, ratio, timing};
use crate::frontend::scene::layout::Mode;

use super::model::SceneCore;
use super::sharp_state::Stance;

const ZOOM_REASON: &str = "bias_zoom";
const SWAP_REASON: &str = "bias_swap";
const SEARCH_REASON: &str = "bias_search";

pub(super) struct Change {
    pub(super) prev: Vec<u32>,
    pub(super) pos: f32,
    pub(super) from: u32,
    pub(super) age: f32,
    pub(super) search: bool,
    pub(super) moved: bool,
}

pub(super) struct BiasState {
    pub(super) level: i32,
    pub(super) zoom: Tween,
    pub(super) ratio: [f32; 2],
    pub(super) changes: Vec<Change>,
    pub(super) searching: bool,
    pub(super) search_age: f32,
}

impl BiasState {
    pub(super) fn new() -> Self {
        let level = 0;
        let at = ratio(level).ln();
        Self {
            level,
            zoom: MotionProfile::default().override_tween(1.0, BIAS.zoom_time * MS_PER_SECOND),
            ratio: [at, at],
            changes: Vec::new(),
            searching: false,
            search_age: f32::INFINITY,
        }
    }
}

fn closed_for() -> f32 {
    BIAS.list_close + BIAS.list_hold + BIAS.list_open
}

fn horizon(swap: BiasSwap) -> f32 {
    match swap {
        BiasSwap::Close => closed_for(),
        BiasSwap::Sweep => TAKES.sweep + TAKES.settle,
        BiasSwap::Relay => TAKES.relay + TAKES.settle,
        BiasSwap::Ripple => TAKES.ripple + TAKES.settle,
    }
}

impl SceneCore {
    pub(super) fn bias_stance(&self) -> Stance {
        self.nest_stance(&BIAS_SHARPEN, timing(self.bias_take()), false)
    }

    pub fn zoom_bias(&mut self, dir: i32) -> bool {
        let [low, high] = BIAS.zoom;
        let level = (self.bias.level + dir).clamp(low, high);
        if self.mode != Mode::Bias || level == self.bias.level {
            return false;
        }
        self.bias.ratio = [self.bias_ratio().ln(), ratio(level).ln()];
        let ms = BIAS.zoom_time * MS_PER_SECOND * self.motion.scale;
        self.bias.zoom = self.motion.profile.override_tween(0.0, ms);
        self.bias.zoom.retarget(1.0);
        self.bias.level = level;
        self.motion.needs_frame = true;
        log::debug!("bias: zoom {level}");
        true
    }

    pub(super) fn bias_ratio(&self) -> f32 {
        let [from, to] = self.bias.ratio;
        lerp(from, to, ease_in_out_cubic(self.bias.zoom.x)).exp()
    }

    pub fn search_open(&mut self, open: bool) {
        if self.bias.searching == open {
            return;
        }
        self.bias.searching = open;
        self.bias.search_age = 0.0;
        self.motion.needs_frame |= self.mode == Mode::Bias;
    }

    pub(super) fn tick_bias(&mut self, dt: f32) {
        self.bias.zoom.tick(dt);
        let step = dt / self.motion.scale;
        self.bias.search_age += step;
        let horizon = horizon(self.xp.bias.swap).max(closed_for());
        for change in &mut self.bias.changes {
            change.age += step;
        }
        self.bias.changes.retain(|change| change.age < horizon);
    }

    pub(super) fn bias_reason(&self) -> Option<&'static str> {
        if self.mode != Mode::Bias {
            None
        } else if !self.bias.zoom.settled() {
            Some(ZOOM_REASON)
        } else if self.swapping() {
            Some(SWAP_REASON)
        } else if self.searching() {
            Some(SEARCH_REASON)
        } else {
            None
        }
    }

    fn swapping(&self) -> bool {
        let horizon = horizon(self.xp.bias.swap);
        self.bias.changes.iter().any(|change| change.age < horizon)
    }

    fn searching(&self) -> bool {
        let age = self.bias.search_age;
        if self.bias.searching {
            age < BIAS.list_close
        } else {
            age + BIAS.list_close < closed_for()
        }
    }

    pub(super) fn bias_search(&self) -> f32 {
        let age = self.bias.search_age;
        if self.bias.searching {
            ease_in_out_cubic(age / BIAS.list_close)
        } else {
            closing(age + BIAS.list_close)
        }
    }

    pub(super) fn bias_desk(&self) -> (Option<u32>, f32) {
        let mut moved = self.bias.changes.iter().filter(|change| change.moved);
        if let Some(last) = moved.clone().next_back()
            && last.search
            && last.age < BIAS.list_open
        {
            return (Some(last.from), 1.0 - ease_out_cubic(last.age / BIAS.list_open));
        }
        let latest = self.bias.changes.len().saturating_sub(1);
        let close = self
            .bias
            .changes
            .iter()
            .enumerate()
            .filter(|(at, change)| !change.search && (change.moved || *at == latest))
            .map(|(_, change)| closing(change.age))
            .fold(0.0, f32::max);
        let base = moved.find(|change| !change.search && closing(change.age) > 0.0);
        (base.map(|change| change.from), close)
    }

    pub(super) fn bias_before(&self) -> Option<(&[u32], usize)> {
        let latest = self.bias.changes.last().filter(|change| change.age < BIAS.list_close)?;
        let at = latest.prev.iter().position(|&store| store == latest.from)?;
        Some((&latest.prev, at))
    }

    pub(super) fn sync_bias(&mut self, catalog: &Catalog, list: &[u32]) {
        let Some(swapped) = self.sync_nest(catalog, list) else { return };
        let from = swapped.from.filter(|_| swapped.storm && !self.exiting());
        let Some(from) = from.filter(|_| !swapped.before.is_empty()) else {
            self.bias.changes.clear();
            return;
        };
        let moved = list.get(self.current) != Some(&from);
        let at = swapped.before.iter().position(|&store| store == from).unwrap_or_default();
        let pos = at as f32;
        let prev = swapped.before;
        let search = swapped.typed;
        self.bias.changes.push(Change { prev, pos, from, age: 0.0, search, moved });
        let extra = self.bias.changes.len().saturating_sub(TAKES.history);
        self.bias.changes.drain(..extra);
        self.motion.needs_frame = true;
    }
}
