use crate::frontend::animation::{lerp, smoothstep, smoothstep_slope};

use super::drive::{
    DT, FINGER_SPAN, Fan, Input, NEVER, SPEED_CAP, age_trail, aged, nearest, trail_speed,
};

const FRICTION: f32 = 8.0;
const SHAPE: f32 = 4.0;
const SETTLE_TIME: f32 = 0.3;
const CRUISE_FROM: f32 = 4.0;
const FLICK_MIN: f32 = 1.0;
const LAND_PACE: f32 = 1.5;
const FINGER_SMOOTH: f32 = 0.012;
const FINGER_GAP: f32 = 0.04;
const FEED: f32 = 0.1;

#[derive(Clone, Copy)]
struct Plan {
    from: f32,
    v0: f32,
    cruise: f32,
    span: f32,
    trim: f32,
    length: f32,
    age: f32,
}

#[derive(Clone, Copy)]
enum Phase {
    Rest,
    Track,
    Glide,
    Run,
    Plan(Plan),
}

pub(super) struct Coast {
    phase: Phase,
    finger: bool,
    owed: f32,
    est: f32,
    trail: Vec<(f32, f32)>,
    last_touch: f32,
}

impl Default for Coast {
    fn default() -> Self {
        Self {
            phase: Phase::Rest,
            finger: false,
            owed: 0.0,
            est: 0.0,
            trail: Vec::new(),
            last_touch: NEVER,
        }
    }
}

fn cap(v: f32) -> f32 {
    v.clamp(-SPEED_CAP, SPEED_CAP)
}

fn tail() -> f32 {
    (-SHAPE).exp()
}

fn reach() -> f32 {
    1.0 / SHAPE - tail() / (1.0 - tail())
}

impl Plan {
    fn follow(&mut self, fan: &mut Fan) -> bool {
        self.age += DT;
        if self.age >= self.length {
            fan.p = fan.target;
            fan.v = 0.0;
            return true;
        }
        let mut at = self.v0 * self.age.min(self.cruise);
        let mut vel = self.v0;
        if self.age > self.cruise {
            let u = ((self.age - self.cruise) / self.span).min(1.0);
            let fall = (-SHAPE * u).exp();
            let tail = tail();
            at += self.v0 * self.span * ((1.0 - fall) / SHAPE - u * tail) / (1.0 - tail);
            vel = if u < 1.0 { self.v0 * (fall - tail) / (1.0 - tail) } else { 0.0 };
        }
        let w = self.age / self.length;
        fan.p = self.from + at + self.trim * smoothstep(w);
        fan.v = vel + self.trim * smoothstep_slope(w) / self.length;
        false
    }
}

impl Coast {
    fn ahead(&self, fan: &Fan) -> f32 {
        nearest(fan.p + self.owed + fan.v / FRICTION)
    }

    fn launch(&mut self, fan: &mut Fan, target: f32) {
        let v0 = cap(fan.v);
        let gap = target - fan.p;
        let coast_time = 1.0 / (FRICTION * reach());
        let span = lerp(SETTLE_TIME, coast_time, (v0.abs() / FRICTION).min(1.0));
        let coast = v0 * span * reach();
        let cruise = if v0 * gap > 0.0 && v0.abs() >= CRUISE_FROM && gap.abs() > coast.abs() {
            (gap.abs() - coast.abs()) / v0.abs()
        } else {
            0.0
        };
        let trim = gap - v0 * cruise - coast;
        let length = (cruise + span).max(LAND_PACE * trim.abs() / SPEED_CAP);
        fan.target = target;
        self.owed = 0.0;
        self.phase = Phase::Plan(Plan { from: fan.p, v0, cruise, span, trim, length, age: 0.0 });
    }

    fn touch(&mut self, fan: &mut Fan, delta: f32, t: f32) {
        if !self.finger {
            self.finger = true;
            fan.v = 0.0;
            self.est = 0.0;
            self.trail.clear();
        }
        let gap = (t - self.last_touch).min(FINGER_SPAN);
        self.phase = Phase::Track;
        self.owed += delta;
        let raw = trail_speed(&mut self.trail, t, delta, self.last_touch);
        self.last_touch = t;
        self.est += (raw - self.est) * (1.0 - (-gap / FINGER_SMOOTH).exp());
    }

    fn pay(&mut self, fan: &mut Fan, room: f32) {
        let paid = self.owed.clamp(-room, room);
        fan.p += paid;
        self.owed -= paid;
    }

    pub(super) fn input(&mut self, fan: &mut Fan, input: Input, t: f32) {
        match input {
            Input::Touch(delta) => self.touch(fan, delta, t),
            Input::Lift => {
                self.finger = false;
                if matches!(self.phase, Phase::Track | Phase::Glide) {
                    let landing = self.ahead(fan);
                    self.launch(fan, landing);
                }
            }
            Input::Key(dir) => {
                let from = if matches!(self.phase, Phase::Plan(_) | Phase::Run) {
                    fan.target
                } else {
                    self.ahead(fan)
                };
                fan.v = cap(fan.v + dir * FRICTION);
                self.launch(fan, from + dir);
            }
            Input::Repeat(dir) => {
                if !matches!(self.phase, Phase::Run) {
                    if !matches!(self.phase, Phase::Plan(_)) {
                        fan.target = self.ahead(fan);
                    }
                    self.phase = Phase::Run;
                }
                fan.target += dir;
            }
            Input::Up => {
                if matches!(self.phase, Phase::Run) {
                    self.launch(fan, fan.target);
                }
            }
        }
    }

    pub(super) fn step(&mut self, fan: &mut Fan, t: f32) {
        if matches!(self.phase, Phase::Track) {
            let stale = t - self.last_touch > FINGER_GAP;
            if stale && self.est.abs() >= FLICK_MIN {
                self.phase = Phase::Glide;
                fan.v = cap(self.est);
            } else {
                if stale {
                    self.est = 0.0;
                }
                self.pay(fan, SPEED_CAP * DT);
                fan.v = cap(self.est);
                fan.target = self.ahead(fan);
                return;
            }
        }
        match self.phase {
            Phase::Glide => {
                self.pay(fan, (SPEED_CAP - fan.v.abs()).max(0.0) * DT);
                fan.v *= (-FRICTION * DT).exp();
                fan.p += fan.v * DT;
                fan.target = self.ahead(fan);
            }
            Phase::Run => {
                let thrust = FRICTION * (fan.target - fan.p - fan.v / FRICTION) / FEED;
                fan.v = cap(fan.v + (thrust - FRICTION * fan.v) * DT);
                fan.p += fan.v * DT;
            }
            Phase::Plan(mut plan) => {
                self.phase = if plan.follow(fan) { Phase::Rest } else { Phase::Plan(plan) };
            }
            Phase::Rest | Phase::Track => fan.v = 0.0,
        }
    }

    pub(super) fn shift(&mut self, by: f32) {
        if let Phase::Plan(plan) = &mut self.phase {
            plan.from -= by;
        }
    }

    pub(super) fn age(&mut self, by: f32) {
        self.last_touch = aged(self.last_touch, by);
        age_trail(&mut self.trail, by);
    }

    pub(super) fn rest(&self) -> bool {
        matches!(self.phase, Phase::Rest)
    }
}
