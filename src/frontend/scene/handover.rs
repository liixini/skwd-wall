use crate::frontend::animation::ease_in_out_cubic;

use super::ExitTiming;
use super::lighthouse::DEG;
use super::lighthouse_exit::Span;

pub struct HandoverSpec {
    pub lighthouse: ExitTiming,
    pub crescents: ExitTiming,
    pub bias: ExitTiming,
    pub picker: ExitTiming,
    pub chrome: f32,
    pub hub: Span,
    pub cruise: f32,
    pub horizon: f32,
    pub overrun: f32,
}

pub const HANDOVER: HandoverSpec = HandoverSpec {
    lighthouse: ExitTiming { windup: 0.46, reveal: 0.0 },
    crescents: ExitTiming { windup: 0.54, reveal: 0.0 },
    bias: ExitTiming { windup: 0.48, reveal: 0.0 },
    picker: ExitTiming { windup: 0.2, reveal: 0.0 },
    chrome: 0.2,
    hub: Span { from: 0.14, to: 0.42 },
    cruise: 1.4,
    horizon: 97.0 * DEG,
    overrun: 1.02,
};

pub fn leave(share: f32) -> f32 {
    let top = ease_in_out_cubic(HANDOVER.cruise.recip());
    (ease_in_out_cubic(share / HANDOVER.cruise) / top).min(1.0)
}

#[cfg(test)]
#[path = "handover_tests.rs"]
mod tests;
