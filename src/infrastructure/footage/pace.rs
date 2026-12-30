use std::time::{Duration, Instant};

const SLACK: Duration = Duration::from_millis(250);
pub const SEAM_FRAMES: u32 = 8;

#[derive(Debug, Clone, Copy)]
pub struct Pace {
    anchor: Instant,
    origin: Duration,
    carried: Duration,
    last: Duration,
}

impl Pace {
    pub fn new(origin: Duration, anchor: Instant) -> Self {
        Self { anchor, origin, carried: Duration::ZERO, last: origin }
    }

    pub fn due(&mut self, at: Duration, now: Instant) -> Instant {
        self.last = at;
        let due = self.anchor + self.carried + at.saturating_sub(self.origin);
        if now.saturating_duration_since(due) > SLACK {
            self.anchor += now - due;
            return now;
        }
        due
    }

    pub fn wrap(&mut self, period: Duration) {
        self.carried += self.last.saturating_sub(self.origin) + period;
        self.origin = Duration::ZERO;
        self.last = Duration::ZERO;
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Cap {
    gap: Duration,
    next: Duration,
}

impl Cap {
    pub fn new(fps: u32) -> Self {
        let gap = if fps == 0 { Duration::ZERO } else { Duration::from_secs(1) / fps };
        Self { gap, next: Duration::ZERO }
    }

    pub fn admit(&mut self, at: Duration, period: Duration) -> bool {
        if at + period / 2 < self.next {
            return false;
        }
        self.next = if at > self.next + self.gap { at } else { self.next } + self.gap;
        true
    }

    pub fn reset(&mut self) {
        self.next = Duration::ZERO;
    }
}

pub fn seam_blend(left: u32) -> f32 {
    let done = SEAM_FRAMES.saturating_sub(left) + 1;
    (done as f32 / (SEAM_FRAMES + 1) as f32).min(1.0)
}

#[cfg(test)]
#[path = "pace_tests.rs"]
mod tests;
