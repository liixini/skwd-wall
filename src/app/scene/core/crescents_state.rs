use crate::contracts::picker::LighthousePreview;
use crate::domain::library::catalog::Catalog;
use crate::frontend::scene::crescents::{CRESCENTS_SHARPEN, timing};
use crate::frontend::scene::nest::RIPPLE;

use super::model::SceneCore;
use super::sharp_state::Stance;

const RIPPLE_REASON: &str = "crescents_ripple";

pub(super) struct Ripple {
    pub(super) from: Vec<(u32, f32)>,
    pub(super) age: f32,
    pub(super) hold: f32,
}

impl Ripple {
    pub(super) fn progress(&self) -> f32 {
        (self.age - self.hold) / RIPPLE.time
    }
}

#[derive(Default)]
pub(super) struct CrescentsState {
    pub(super) ripple: Option<Ripple>,
    pub(super) shown: Vec<(u32, f32)>,
}

impl SceneCore {
    pub(super) fn crescents_stance(&self) -> Stance {
        let sides = self.xp.crescents.preview == LighthousePreview::Everything;
        self.nest_stance(&CRESCENTS_SHARPEN, timing(self.crescents_take()), sides)
    }

    pub(super) fn tick_crescents(&mut self, dt: f32) {
        let scale = self.motion.scale;
        if let Some(ripple) = self.crescents.ripple.as_mut() {
            ripple.age += dt / scale;
            if ripple.progress() >= 1.0 {
                self.crescents.ripple = None;
            }
        }
    }

    pub(super) fn crescents_reason(&self) -> Option<&'static str> {
        self.crescents.ripple.is_some().then_some(RIPPLE_REASON)
    }

    pub(super) fn sync_crescents(&mut self, catalog: &Catalog, list: &[u32]) {
        let Some(swapped) = self.sync_nest(catalog, list) else { return };
        if !swapped.storm || swapped.before.is_empty() || self.exiting() {
            self.crescents.ripple = None;
            return;
        }
        let from = match self.crescents.ripple.take() {
            Some(ripple) if ripple.age < RIPPLE.settle => ripple.from,
            _ => std::mem::take(&mut self.crescents.shown),
        };
        let hold = if swapped.typed { RIPPLE.settle } else { 0.0 };
        self.crescents.ripple = Some(Ripple { from, age: 0.0, hold });
        self.motion.needs_frame = true;
    }
}
