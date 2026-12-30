use std::time::{Duration, Instant};

use crate::contracts::picker::LighthouseScroll;

use super::coast::Coast;
use super::cog::Cog;
use super::silk::Silk;

pub const DT: f32 = 1.0 / 240.0;
pub const SPEED_CAP: f32 = 20.0;
const BACKLOG_TIME: Duration = Duration::from_secs(1);
pub const BACKLOG: f32 = SPEED_CAP * BACKLOG_TIME.as_secs_f32();
pub(super) const FINGER_SPAN: f32 = 0.05;
pub(super) const NEVER: f32 = -10.0;
pub(super) const LIFT_GAP: f32 = 0.09;
pub const REST_LIFT_GAP: f32 = 0.3;
const SLOW_FINGER: f32 = 1.0;
const MAX_FRAME: f32 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    Touch(f32),
    Lift,
    Key(f32),
    Repeat(f32),
    Up,
}

impl Input {
    fn dir(self) -> f32 {
        match self {
            Self::Touch(delta) => sign(delta),
            Self::Key(dir) | Self::Repeat(dir) => dir,
            Self::Lift | Self::Up => 0.0,
        }
    }
}

pub(super) struct Fan {
    pub(super) p: f32,
    pub(super) v: f32,
    pub(super) target: f32,
    pub(super) last: f32,
    pub(super) last_dir: f32,
    pub(super) held: bool,
    pub(super) touching: bool,
}

enum Model {
    Silk(Silk),
    Coast(Coast),
    Cog(Cog),
}

impl Model {
    fn new(scroll: LighthouseScroll) -> Option<Self> {
        match scroll {
            LighthouseScroll::Steps => None,
            LighthouseScroll::Silk => Some(Self::Silk(Silk::default())),
            LighthouseScroll::Coast => Some(Self::Coast(Coast::default())),
            LighthouseScroll::Cog => Some(Self::Cog(Cog::default())),
        }
    }

    fn input(&mut self, fan: &mut Fan, input: Input, t: f32) {
        match self {
            Self::Silk(silk) => silk.input(fan, input),
            Self::Coast(coast) => coast.input(fan, input, t),
            Self::Cog(cog) => cog.input(fan, input, t),
        }
    }

    fn step(&mut self, fan: &mut Fan, t: f32) {
        match self {
            Self::Silk(silk) => silk.step(fan, t),
            Self::Coast(coast) => coast.step(fan, t),
            Self::Cog(cog) => cog.step(fan),
        }
    }

    fn shift(&mut self, by: f32) {
        match self {
            Self::Silk(silk) => silk.shift(by),
            Self::Coast(coast) => coast.shift(by),
            Self::Cog(cog) => cog.shift(by),
        }
    }

    fn age(&mut self, by: f32) {
        match self {
            Self::Silk(_) => {}
            Self::Coast(coast) => coast.age(by),
            Self::Cog(cog) => cog.age(by),
        }
    }

    fn rest(&self, fan: &Fan) -> bool {
        match self {
            Self::Silk(silk) => silk.rest(fan),
            Self::Coast(coast) => coast.rest(),
            Self::Cog(cog) => cog.rest(fan),
        }
    }
}

pub struct Glide {
    scroll: LighthouseScroll,
    model: Model,
    fan: Fan,
    scale: f32,
    epoch: Instant,
    ticks: u32,
    trail: Vec<(f32, f32)>,
    finger: f32,
    touch_at: f32,
}

impl Glide {
    pub fn new(scroll: LighthouseScroll, at: Instant, scale: f32) -> Option<Self> {
        Some(Self {
            scroll,
            model: Model::new(scroll)?,
            fan: Fan {
                p: 0.0,
                v: 0.0,
                target: 0.0,
                last: NEVER,
                last_dir: 0.0,
                held: false,
                touching: false,
            },
            scale,
            epoch: at,
            ticks: 0,
            trail: Vec::new(),
            finger: 0.0,
            touch_at: NEVER,
        })
    }

    pub fn scroll(&self) -> LighthouseScroll {
        self.scroll
    }

    pub fn offset(&self) -> f32 {
        self.fan.p
    }

    pub fn speed(&self) -> f32 {
        self.fan.v / self.scale
    }

    pub fn owed(&self) -> f32 {
        self.fan.target - self.fan.p
    }

    pub fn target(&self) -> i32 {
        nearest(self.fan.target) as i32
    }

    pub fn retime(&mut self, scale: f32) {
        self.rewind(self.epoch + Duration::from_secs_f32(self.clock() * self.scale));
        self.scale = scale;
    }

    pub fn resting(&self) -> bool {
        !self.fan.touching && !self.fan.held && self.model.rest(&self.fan)
    }

    pub fn feed(&mut self, input: Input, at: Instant) {
        self.run_to(at);
        let t = self.clock();
        if let Input::Touch(delta) = input {
            if !self.fan.touching {
                self.trail.clear();
            }
            self.finger = trail_speed(&mut self.trail, t, delta, self.touch_at);
            self.touch_at = t;
        }
        self.apply(input, t);
    }

    pub fn lift(&mut self, at: Instant) -> bool {
        self.run_to(at);
        let touching = self.fan.touching;
        if touching {
            self.apply(Input::Lift, self.clock());
        }
        touching
    }

    pub fn advance(&mut self, now: Instant) {
        if self.resting() {
            return;
        }
        let to = self.catch_up(now);
        while self.clock() + DT <= to && !self.resting() {
            self.tick();
        }
    }

    pub fn take_whole(&mut self) -> i32 {
        let whole = nearest(self.fan.p);
        if whole == 0.0 {
            return 0;
        }
        self.fan.p -= whole;
        self.fan.target -= whole;
        self.model.shift(whole);
        whole as i32
    }

    fn clock(&self) -> f32 {
        self.ticks as f32 * DT
    }

    fn seconds(&self, at: Instant) -> f32 {
        at.saturating_duration_since(self.epoch).as_secs_f32() / self.scale
    }

    fn run_to(&mut self, at: Instant) {
        if self.resting() {
            self.rewind(at);
        }
        let to = self.catch_up(at);
        while self.clock() < to {
            self.tick();
        }
    }

    fn catch_up(&mut self, at: Instant) -> f32 {
        let lag = self.seconds(at) - self.clock() - MAX_FRAME / self.scale;
        if lag > 0.0 {
            self.epoch += Duration::from_secs_f32(lag * self.scale);
        }
        self.seconds(at)
    }

    fn rewind(&mut self, at: Instant) {
        let by = self.seconds(at);
        self.fan.last = aged(self.fan.last, by);
        self.touch_at = aged(self.touch_at, by);
        age_trail(&mut self.trail, by);
        self.model.age(by);
        self.epoch = at;
        self.ticks = 0;
    }

    fn tick(&mut self) {
        let t = self.clock();
        let gap =
            if self.finger.abs() < SLOW_FINGER * self.scale { REST_LIFT_GAP } else { LIFT_GAP };
        if self.fan.touching && (t - self.touch_at) * self.scale > gap {
            self.apply(Input::Lift, t);
        }
        self.model.step(&mut self.fan, t);
        self.ticks += 1;
    }

    fn apply(&mut self, input: Input, t: f32) {
        match input {
            Input::Up => self.fan.held = false,
            Input::Lift => self.fan.touching = false,
            Input::Touch(_) | Input::Key(_) | Input::Repeat(_) => {
                self.fan.last = t;
                self.fan.last_dir = input.dir();
                self.fan.held = matches!(input, Input::Repeat(_));
                self.fan.touching = matches!(input, Input::Touch(_));
            }
        }
        self.model.input(&mut self.fan, input, t);
    }
}

pub(super) fn nearest(x: f32) -> f32 {
    (x + 0.5).floor()
}

pub(super) fn sign(x: f32) -> f32 {
    if x == 0.0 { 0.0 } else { x.signum() }
}

pub(super) fn aged(time: f32, by: f32) -> f32 {
    (time - by).max(NEVER)
}

pub(super) fn age_trail(trail: &mut [(f32, f32)], by: f32) {
    for (time, _) in trail.iter_mut() {
        *time = aged(*time, by);
    }
}

pub(super) fn trail_speed(trail: &mut Vec<(f32, f32)>, t: f32, delta: f32, last_touch: f32) -> f32 {
    trail.retain(|&(at, _)| at > t - FINGER_SPAN);
    trail.push((t, delta));
    let along = t - trail[0].0;
    if along > 0.0 {
        trail[1..].iter().map(|&(_, moved)| moved).sum::<f32>() / along
    } else {
        delta / (t - last_touch).clamp(DT, FINGER_SPAN)
    }
}
