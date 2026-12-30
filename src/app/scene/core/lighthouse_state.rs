use std::time::Instant;

use crate::contracts::picker::{Handover, LighthousePreview, LighthouseSwap};
use crate::frontend::animation::{MS_PER_SECOND, MotionProfile, Tween};
use crate::frontend::nav::wrap;
use crate::frontend::scene::glide::Glide;
use crate::frontend::scene::layout::Mode;
use crate::frontend::scene::lighthouse::{
    DETENT, Dial, Entry, Hub, Look, Motion, OPENING, SHARPEN, SWAP, WAIT, centre, merge,
    presence_step, roster,
};
use crate::frontend::scene::lighthouse_exit::{self, Clock};

use super::exit_state::Exit;
use super::flip::MAX_STEP;
use super::model::SceneCore;
use super::sharp_state::Stance;

const OPENING_REASON: &str = "lighthouse_opening";
const PRESENCE_REASON: &str = "lighthouse_presence";
const GLIDE_REASON: &str = "lighthouse_glide";
const SWAP_REASON: &str = "lighthouse_swap";
const LOOK_REASON: &str = "lighthouse_look";

pub(super) struct Start {
    pub(super) tween: Tween,
    pub(super) pending: bool,
    pub(super) steered: bool,
}

pub(super) struct Swap {
    pub(super) kind: LighthouseSwap,
    pub(super) clock: Tween,
    pub(super) entries: Vec<Entry>,
    pub(super) picked: usize,
    pub(super) scroll: f32,
    pub(super) rank: usize,
    pub(super) total: usize,
}

impl Swap {
    pub(super) fn weights(&self) -> Vec<f32> {
        self.entries.iter().map(|entry| entry.presence).collect()
    }
}

pub(super) struct LighthouseState {
    pub(super) entries: Vec<Entry>,
    pub(super) list: Vec<u32>,
    pub(super) storm: bool,
    pub(super) picked_store: Option<u32>,
    pub(super) opening: Start,
    pub(super) hub: Hub,
    pub(super) scroll: f32,
    pub(super) aim: f32,
    pub(super) glide: Option<Glide>,
    pub(super) glided: bool,
    pub(super) look: Look,
    pub(super) swap: Option<Swap>,
}

impl LighthouseState {
    pub(super) fn new() -> Self {
        let motion = MotionProfile::default();
        Self {
            entries: Vec::new(),
            list: Vec::new(),
            storm: false,
            picked_store: None,
            opening: Start {
                tween: motion.override_tween(1.0, OPENING.seconds * MS_PER_SECOND),
                pending: false,
                steered: false,
            },
            hub: Hub::REST,
            scroll: 0.0,
            aim: 0.0,
            glide: None,
            glided: false,
            look: Look::default(),
            swap: None,
        }
    }

    pub(super) fn weights(&self) -> Vec<f32> {
        self.entries.iter().map(|entry| entry.presence).collect()
    }

    pub(super) fn entry_of(&self, filtered: usize) -> Option<usize> {
        self.entries.iter().position(|entry| entry.filtered == Some(filtered))
    }

    pub(super) fn entry_for(&self, store: u32) -> Option<usize> {
        self.entries.iter().position(|entry| entry.store == store)
    }

    pub(super) fn presence_settled(&self) -> bool {
        self.entries.iter().all(|entry| entry.presence == entry.want)
    }

    fn nearest(&self, weights: &[f32], from: usize) -> Option<(usize, usize)> {
        let total: f32 = weights.iter().sum();
        let origin = centre(weights, from);
        let gap = |entry: usize| wrap(centre(weights, entry) - origin, total).abs();
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| entry.filtered.map(|filtered| (at, filtered)))
            .min_by(|left, right| gap(left.0).total_cmp(&gap(right.0)))
    }
}

impl SceneCore {
    pub(super) fn lighthouse_precision(&self) -> Option<f32> {
        (self.mode == Mode::Lighthouse).then_some(DETENT.snap)
    }

    pub(super) fn lighthouse_stance(&self) -> Stance {
        let take = self.lighthouse_take();
        Stance {
            spec: &SHARPEN,
            resting: self.camera_settled() && self.glide_resting(),
            frozen: self.exit.phase != Exit::Idle,
            exit: lighthouse_exit::timing(take),
            brace: Some(Self::brace_lighthouse),
            wait: (take.handover() == Handover::Cover).then_some(WAIT.delay),
            picked: self.lighthouse.picked_store.filter(|_| !self.stilled()),
            landing: self
                .lighthouse
                .glide
                .as_ref()
                .filter(|glide| !glide.resting())
                .map_or(0, |glide| i64::from(glide.target())),
            sides: self.xp.lighthouse.preview == LighthousePreview::Everything,
        }
    }

    pub(super) fn picked_entry(&self) -> Option<usize> {
        let state = &self.lighthouse;
        let held = state.picked_store.filter(|_| self.exiting());
        held.and_then(|store| state.entry_for(store)).or_else(|| state.entry_of(self.current))
    }

    pub(super) fn lighthouse_select(&mut self, idx: usize, count: usize) {
        let state = &self.lighthouse;
        let shift = match (state.entry_of(self.current), state.entry_of(idx)) {
            (Some(from), Some(to)) => {
                let weights = state.weights();
                wrap(centre(&weights, from) - centre(&weights, to), weights.iter().sum())
            }
            _ => wrap(self.current as f32 - idx as f32, count as f32),
        };
        self.drop_glide();
        self.camera.x += shift;
        self.lighthouse.opening.steered = true;
        if let Some(entry) = self.lighthouse.entry_of(idx) {
            self.lighthouse.picked_store = Some(self.lighthouse.entries[entry].store);
        }
    }

    pub(super) fn sync_lighthouse(&mut self, list: &[u32]) {
        let starting_over = std::mem::take(&mut self.starting_over);
        if self.lighthouse.list == list {
            return;
        }
        let kept = self.lighthouse.picked_store;
        if self.exiting() && !kept.is_some_and(|store| list.contains(&store)) {
            return;
        }
        let flipped = self.card.flipped.and_then(|idx| self.lighthouse.entry_of(idx));
        self.shut_back(flipped.map(|entry| self.lighthouse.entries[entry].store), list);
        let storm = std::mem::take(&mut self.lighthouse.storm);
        let before = std::mem::replace(&mut self.lighthouse.list, list.to_vec()).len();
        if !storm || self.lighthouse.entries.is_empty() {
            self.lighthouse.entries = roster(list);
            return;
        }
        let old = std::mem::take(&mut self.lighthouse.entries);
        self.lighthouse.entries = merge(&old, list);
        if self.xp.lighthouse.swap != LighthouseSwap::Classic && !self.exiting() {
            self.start_swap(old, before, starting_over);
            return;
        }
        if starting_over {
            return;
        }
        let Some(from) = kept.and_then(|store| self.lighthouse.entry_for(store)) else {
            return;
        };
        if let Some(filtered) = self.lighthouse.entries[from].filtered {
            self.current = filtered;
            return;
        }
        let weights = self.lighthouse.weights();
        let Some((to, filtered)) = self.lighthouse.nearest(&weights, from) else { return };
        self.camera.x += wrap(centre(&weights, from) - centre(&weights, to), weights.iter().sum());
        self.current = filtered;
    }

    fn start_swap(&mut self, entries: Vec<Entry>, total: usize, starting_over: bool) {
        let kept = self.lighthouse.picked_store;
        let from = kept.and_then(|store| entries.iter().position(|entry| entry.store == store));
        let list = self.lighthouse.list.clone();
        let survivor = kept.and_then(|store| self.lighthouse.entry_for(store)).and_then(|at| {
            let weights = self.lighthouse.weights();
            self.lighthouse.entries[at]
                .filtered
                .or_else(|| self.lighthouse.nearest(&weights, at).map(|(_, filtered)| filtered))
        });
        let picked = if starting_over { Some(0) } else { survivor };
        self.lighthouse.entries = roster(&list);
        let (Some(from), Some(picked)) = (from, picked) else { return };
        let kind = self.xp.lighthouse.swap;
        let seconds = SWAP.seconds(kind) * MS_PER_SECOND * self.motion.scale;
        let mut clock = self.motion.profile.override_tween(0.0, seconds);
        clock.retarget(1.0);
        let rank = entries[from].filtered.map_or(0, |filtered| filtered + 1);
        let weights: Vec<f32> = entries.iter().map(|entry| entry.presence).collect();
        let scroll = centre(&weights, from);
        let swap = Swap { kind, clock, entries, picked: from, scroll, rank, total };
        log::debug!("lighthouse: {kind:?} swap over {seconds}ms");
        self.lighthouse.glide = None;
        self.lighthouse.look = Look::default();
        self.camera.snap(0.0);
        self.current = picked;
        self.lighthouse.picked_store = Some(list[picked]);
        self.lighthouse.swap = Some(swap);
        self.motion.needs_frame = true;
    }

    pub fn lighthouse_face(&self) -> Option<(usize, usize)> {
        let swap = self.lighthouse.swap.as_ref()?;
        (!SWAP.switched(swap.kind, swap.clock.x)).then_some((swap.rank, swap.total))
    }

    pub(super) fn fan_scroll(&self, weights: &[f32], picked: usize) -> f32 {
        centre(weights, picked) + self.camera.x + self.glide_offset()
    }

    fn tick_look(&mut self, dt: f32) {
        let look = self.xp.lighthouse.look;
        let Some(picked) = self.picked_entry() else { return };
        let weights = self.lighthouse.weights();
        let scale = self.motion.scale;
        let motion = Motion {
            dt: dt / scale,
            scroll: self.fan_scroll(&weights, picked),
            speed: (self.camera.v + self.lighthouse.glide.as_ref().map_or(0.0, Glide::speed))
                * scale,
            total: weights.iter().sum(),
        };
        self.lighthouse.look.advance(look, &motion);
    }

    pub fn keep_lighthouse_pick(&mut self, list: &[u32]) {
        if self.mode != Mode::Lighthouse || self.starting_over {
            return;
        }
        let kept = self.lighthouse.picked_store;
        if let Some(at) = kept.and_then(|store| list.iter().position(|&item| item == store)) {
            self.current = at;
        }
    }

    pub fn remap_lighthouse(&mut self, moved: impl Fn(u32) -> Option<u32>) {
        let state = &mut self.lighthouse;
        let before = state.entries.len();
        state.entries = state
            .entries
            .iter()
            .filter_map(|entry| moved(entry.store).map(|store| Entry { store, ..*entry }))
            .collect();
        if state.entries.len() == before {
            state.list = state.list.iter().filter_map(|&store| moved(store)).collect();
        } else {
            state.list.clear();
        }
        state.picked_store = state.picked_store.and_then(moved);
    }

    pub(super) fn tick_lighthouse(&mut self, now: Instant, dt: f32, count: usize) {
        self.tick_glide(now, count);
        let dt = dt.min(MAX_STEP);
        self.lighthouse.opening.tween.tick(dt);
        self.tick_look(dt);
        if let Some(swap) = self.lighthouse.swap.as_mut() {
            swap.clock.tick(dt);
            if swap.clock.settled() {
                self.lighthouse.swap = None;
            }
        }
        if self.lighthouse.presence_settled() {
            return;
        }
        for entry in &mut self.lighthouse.entries {
            entry.presence = presence_step(entry.presence, entry.want, dt);
        }
        self.lighthouse.entries.retain(|entry| entry.want > 0.0 || entry.presence > 0.0);
    }

    pub(super) fn start_lighthouse_opening(&mut self) {
        let tween = self
            .motion
            .profile
            .override_tween(0.0, OPENING.seconds * MS_PER_SECOND * self.motion.scale);
        self.lighthouse.opening = Start { tween, pending: true, steered: false };
        self.lighthouse.glide = None;
        self.lighthouse.look = Look::default();
        self.lighthouse.swap = None;
        self.lighthouse.hub = Hub::REST;
        self.reset_exit();
        self.sharpen_now();
    }

    pub fn open_lighthouse_first(&mut self, count: usize) -> bool {
        let start = &self.lighthouse.opening;
        let opening = start.pending || !start.tween.settled();
        if self.mode != Mode::Lighthouse || !opening || start.steered {
            return false;
        }
        self.user_engaged = true;
        self.reset_to_index(0, count);
        self.lighthouse.picked_store = None;
        self.sharpen_now();
        log::debug!("lighthouse: opens on the applied wallpaper");
        true
    }

    pub(super) fn release_lighthouse_opening(&mut self) {
        if std::mem::take(&mut self.lighthouse.opening.pending) {
            self.lighthouse.opening.tween.retarget(1.0);
            self.motion.needs_frame = true;
        }
    }

    pub(super) fn lighthouse_reason(&self) -> Option<&'static str> {
        if !self.lighthouse.opening.tween.settled() {
            Some(OPENING_REASON)
        } else if !self.glide_resting() {
            Some(GLIDE_REASON)
        } else if self.lighthouse.swap.is_some() {
            Some(SWAP_REASON)
        } else if self.lighthouse.look.busy(self.xp.lighthouse.look) {
            Some(LOOK_REASON)
        } else if !self.lighthouse.presence_settled() {
            Some(PRESENCE_REASON)
        } else {
            None
        }
    }

    fn brace_lighthouse(&mut self) {
        self.drop_glide();
        self.lighthouse.swap = None;
    }

    pub(super) fn exit_clock(&self) -> Option<Clock> {
        let state = &self.exit;
        (state.phase != Exit::Idle).then_some(Clock {
            windup: state.windup.x,
            reveal: state.reveal.x,
            revealing: matches!(state.phase, Exit::Reveal | Exit::Due | Exit::Done),
        })
    }

    #[cfg(test)]
    pub fn lighthouse_course(&self) -> (Vec<f32>, f32, Option<usize>, Vec<u32>) {
        let state = &self.lighthouse;
        let stores = state.entries.iter().map(|entry| entry.store).collect();
        (state.weights(), state.scroll, state.entry_of(self.current), stores)
    }

    #[cfg(test)]
    pub fn lighthouse_camera(&self) -> f32 {
        self.camera.x
    }

    #[cfg(test)]
    pub fn lighthouse_picked(&self) -> Option<u32> {
        self.lighthouse.picked_store
    }

    #[cfg(test)]
    pub fn lighthouse_store(&self, filtered: usize) -> Option<u32> {
        self.lighthouse.entry_of(filtered).map(|entry| self.lighthouse.entries[entry].store)
    }

    pub fn lighthouse_dial(&self) -> Option<Dial> {
        (self.mode == Mode::Lighthouse).then_some(Dial {
            opening: self.lighthouse.opening.tween.x,
            scroll: self.lighthouse.swap.as_ref().map_or(self.lighthouse.scroll, |swap| {
                SWAP.dial(swap.kind, swap.clock.x, [swap.scroll, self.lighthouse.scroll])
            }),
            aim: self.lighthouse.aim,
            speed: self.camera.v + self.lighthouse.glide.as_ref().map_or(0.0, Glide::speed),
            hub: self.lighthouse.hub,
            wait: self.exit.wait,
        })
    }
}
