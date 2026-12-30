use std::time::{Duration, Instant};

use crate::frontend::animation::{EASE, LINEAR, Timing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Dismiss,
    Alternative,
    Confirm,
}

#[derive(Clone, Copy)]
pub struct Choreography {
    pub backdrop: Timing,
    pub header: Timing,
    pub body: Timing,
    pub topic: u32,
}

const PERCENT: u32 = 100;

impl Choreography {
    pub fn end(&self) -> Duration {
        self.backdrop.end().max(self.header.end()).max(self.body.end())
    }

    fn topic_turns(&self, elapsed: Duration) -> bool {
        elapsed >= self.header.delay + self.header.duration * self.topic / PERCENT
    }
}

pub const OPEN: Choreography = Choreography {
    backdrop: Timing::new(Duration::from_millis(480), LINEAR),
    header: Timing::new(Duration::from_millis(480), EASE),
    body: Timing::new(Duration::from_millis(480), EASE).after(Duration::from_millis(480)),
    topic: 70,
};

pub const CLOSE: Choreography = Choreography {
    backdrop: Timing::new(Duration::from_millis(640), LINEAR).after(Duration::from_millis(160)),
    header: Timing::new(Duration::from_millis(400), EASE).after(Duration::from_millis(160)),
    body: Timing::new(Duration::from_millis(400), EASE),
    topic: 40,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub backdrop: f32,
    pub header: f32,
    pub topic: bool,
    pub body: f32,
    pub chosen: Option<Choice>,
}

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    opened: Instant,
    closing: Option<(Instant, Choice)>,
}

impl Motion {
    pub fn open(now: Instant) -> Self {
        Self { opened: now, closing: None }
    }

    pub fn close(&mut self, now: Instant, choice: Choice) {
        self.closing.get_or_insert((now, choice));
    }

    pub fn pose(&self, now: Instant) -> Pose {
        let shown = now.saturating_duration_since(self.opened);
        let opening = Pose {
            backdrop: OPEN.backdrop.at(shown),
            header: OPEN.header.at(shown),
            topic: OPEN.topic_turns(shown),
            body: OPEN.body.at(shown),
            chosen: None,
        };
        let Some((at, choice)) = self.closing else { return opening };
        let gone = now.saturating_duration_since(at);
        Pose {
            backdrop: opening.backdrop.min(1.0 - CLOSE.backdrop.at(gone)),
            header: opening.header.min(1.0 - CLOSE.header.at(gone)),
            topic: opening.topic && !CLOSE.topic_turns(gone),
            body: opening.body.min(1.0 - CLOSE.body.at(gone)),
            chosen: Some(choice),
        }
    }

    pub fn moving(&self, now: Instant) -> bool {
        self.closing.is_some() || now.saturating_duration_since(self.opened) < OPEN.end()
    }

    pub fn finished(&self, now: Instant) -> Option<Choice> {
        let (at, choice) = self.closing?;
        (now.saturating_duration_since(at) >= CLOSE.end()).then_some(choice)
    }
}
