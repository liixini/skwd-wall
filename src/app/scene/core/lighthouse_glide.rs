use std::time::Instant;

use crate::contracts::picker::LighthouseScroll;
use crate::frontend::nav::wrap;
use crate::frontend::scene::glide::{Glide, Input};
use crate::frontend::scene::layout::Mode;
use crate::frontend::scene::lighthouse::centre;

use super::model::SceneCore;

impl SceneCore {
    pub fn lighthouse_glides(&self) -> bool {
        self.mode == Mode::Lighthouse
            && self.xp.lighthouse.scroll != LighthouseScroll::Steps
            && !self.exiting()
    }

    pub fn glide(&mut self, input: Input, at: Instant, count: usize) {
        if count == 0 || !self.lighthouse_glides() {
            return;
        }
        self.user_engaged = true;
        self.start_held = false;
        self.lighthouse.opening.steered = true;
        if let Some(glide) = self.sync_glide(at) {
            glide.feed(input, at);
        }
        self.cross_glide(count);
        self.motion.needs_frame = true;
    }

    pub fn lift_glide(&mut self, at: Instant, count: usize) -> bool {
        let lifted = count > 0
            && self.lighthouse_glides()
            && self.lighthouse.glide.as_mut().is_some_and(|glide| glide.lift(at));
        if lifted {
            self.cross_glide(count);
            self.motion.needs_frame = true;
        }
        lifted
    }

    pub fn acting(&self, count: usize) -> usize {
        let moving = self.lighthouse.glide.as_ref().filter(|glide| !glide.resting());
        match moving.map(Glide::target) {
            Some(whole) if count > 0 && whole != 0 => self.slice_after(whole, count),
            _ => self.current,
        }
    }

    pub fn land_glide(&mut self, count: usize) {
        let acting = self.acting(count);
        if acting != self.current {
            self.set_current(acting, count);
        }
    }

    pub fn take_glided(&mut self) -> bool {
        std::mem::take(&mut self.lighthouse.glided)
    }

    pub(super) fn glide_offset(&self) -> f32 {
        self.lighthouse.glide.as_ref().map_or(0.0, Glide::offset)
    }

    pub fn glide_resting(&self) -> bool {
        self.lighthouse.glide.as_ref().is_none_or(Glide::resting)
    }

    pub fn glide_owed(&self) -> f32 {
        self.lighthouse.glide.as_ref().map_or(0.0, Glide::owed)
    }

    pub(super) fn drop_glide(&mut self) {
        if let Some(glide) = self.lighthouse.glide.take() {
            self.camera.x += glide.offset();
        }
    }

    pub(super) fn tick_glide(&mut self, now: Instant, count: usize) {
        if count == 0 || !self.lighthouse_glides() {
            self.drop_glide();
            return;
        }
        if let Some(glide) = self.sync_glide(now) {
            glide.advance(now);
        }
        self.cross_glide(count);
    }

    fn sync_glide(&mut self, at: Instant) -> Option<&mut Glide> {
        let scroll = self.xp.lighthouse.scroll;
        if self.lighthouse.glide.as_ref().map(Glide::scroll) != Some(scroll) {
            self.drop_glide();
            self.lighthouse.glide = Glide::new(scroll, at, self.motion.scale);
        }
        self.lighthouse.glide.as_mut()
    }

    fn cross_glide(&mut self, count: usize) {
        let Some(whole) = self.lighthouse.glide.as_mut().map(Glide::take_whole) else { return };
        if whole == 0 {
            return;
        }
        let to = self.slice_after(whole, count);
        let state = &self.lighthouse;
        if let (Some(from), Some(entry)) = (state.entry_of(self.current), state.entry_of(to)) {
            let weights = state.weights();
            let shift = centre(&weights, from) - centre(&weights, entry) + whole as f32;
            self.camera.x += wrap(shift, weights.iter().sum());
            self.lighthouse.picked_store = Some(self.lighthouse.entries[entry].store);
        }
        self.hover = None;
        self.scroll_vel += whole.unsigned_abs() as f32;
        self.current = to;
        self.lighthouse.glided = true;
        self.motion.needs_frame = true;
    }

    fn slice_after(&self, whole: i32, count: usize) -> usize {
        (self.current as i64 + i64::from(whole)).rem_euclid(count as i64) as usize
    }
}
