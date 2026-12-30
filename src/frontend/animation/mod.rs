mod motion;
mod tests;
mod transition;
mod tween;

pub use motion::{MotionProfile, MotionTier};
pub use transition::{CALM, CSS_EASE, LINEAR, Timing, Transition};
pub use tween::{
    Bezier, EASE, MS_PER_SECOND, Spring, Timeline, Tween, approach, approach_k, ease_in_cubic,
    ease_in_out_cubic, ease_out_back, ease_out_cubic, eased, lerp, linear, smoothstep,
    smoothstep_slope, spring_duration_ms, window,
};
