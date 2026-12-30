use crate::frontend::animation::{MS_PER_SECOND, ease_in_out_cubic};

use super::model::SceneCore;

const PEEK_REASON: &str = "peek";

pub struct PeekSpec {
    pub seconds: f32,
    pub chrome: f32,
}

pub const PEEK: PeekSpec = PeekSpec { seconds: 0.3, chrome: 1.6 };

impl SceneCore {
    pub fn peek(&mut self, held: bool) -> bool {
        let target = if held { 1.0 } else { 0.0 };
        if self.motion.peek.target == target {
            return false;
        }
        let ms = PEEK.seconds * MS_PER_SECOND * self.motion.scale;
        let mut tween = self.motion.profile.override_tween(self.motion.peek.x, ms);
        tween.retarget(target);
        self.motion.peek = tween;
        self.motion.needs_frame = true;
        true
    }

    pub fn peek_held(&self) -> bool {
        self.motion.peek.target > 0.0
    }

    pub(super) fn peeked(&self) -> f32 {
        ease_in_out_cubic(self.motion.peek.x)
    }

    pub fn scene_peek(&self) -> f32 {
        if self.mode.nests() { 1.0 } else { 1.0 - self.peeked() }
    }

    pub fn chrome_fade(&self) -> f32 {
        let peek = 1.0 - ease_in_out_cubic((self.motion.peek.x * PEEK.chrome).min(1.0));
        self.chrome_open_fade() * peek * self.nest_chrome()
    }

    pub fn chrome_settled(&self) -> bool {
        self.fades_settled() && self.motion.peek.settled() && self.exit.windup.settled()
    }

    pub(super) fn peek_reason(&self) -> Option<&'static str> {
        (!self.motion.peek.settled()).then_some(PEEK_REASON)
    }
}
