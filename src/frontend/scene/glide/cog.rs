use std::f32::consts::TAU;

use super::drive::{DT, Fan, Input, SPEED_CAP, aged, nearest, sign};

const FRICTION: f32 = 6.0;
const DETENT_W: f32 = 24.0;
const DETENT_Z: f32 = 0.5;
const DETENT_PULL: f32 = DETENT_W * DETENT_W / TAU;
const EDDY: f32 = 2.0 * DETENT_Z * DETENT_W;
const FADE_SPEED: f32 = 4.0;
const HAND_W: f32 = 28.0;
const HAND_Z: f32 = 0.7;
const HAND_LEAD: f32 = 3.0;
const TRACK: f32 = 40.0;
const KEY_RATE: f32 = 15.0;
const RATE_MIN: f32 = 5.0;
const RATE_MAX: f32 = 60.0;
const RATE_BLEND: f32 = 0.5;
const SNAP: f32 = 0.002;
const SNAP_SPEED: f32 = SNAP * DETENT_W;
const LAND_STEPS: usize = 960;
const SOLVE_STEPS: usize = 12;
const CATCH_LOSS: f32 = 0.65;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Free,
    Hand,
    Drive,
    Cruise,
}

pub(super) struct Cog {
    phase: Phase,
    aim: f32,
    goal: f32,
    chase: f32,
    rate: f32,
    repeat_at: Option<f32>,
}

impl Default for Cog {
    fn default() -> Self {
        Self {
            phase: Phase::Free,
            aim: 0.0,
            goal: 0.0,
            chase: 0.0,
            rate: KEY_RATE,
            repeat_at: None,
        }
    }
}

fn clamp_speed(v: f32) -> f32 {
    v.clamp(-SPEED_CAP, SPEED_CAP)
}

fn detent(p: f32, v: f32) -> f32 {
    let fade = (-(v / FADE_SPEED).powi(2)).exp();
    -fade * (DETENT_PULL * (TAU * p).sin() + EDDY * v)
}

fn settle(p: &mut f32, v: &mut f32) -> bool {
    let at = nearest(*p);
    if *v == 0.0 && *p == at {
        return true;
    }
    *v = clamp_speed(*v + (detent(*p, *v) - FRICTION * *v) * DT);
    *p += *v * DT;
    if (*p - at).abs() >= SNAP || v.abs() >= SNAP_SPEED {
        return false;
    }
    *p = at;
    *v = 0.0;
    true
}

fn land(p: f32, v: f32) -> f32 {
    let (mut p, mut v) = (p, v);
    for _ in 0..LAND_STEPS {
        if settle(&mut p, &mut v) {
            return p;
        }
    }
    nearest(p)
}

fn first_reaching(p: f32, goal: f32) -> f32 {
    let (mut lo, mut hi) = (-SPEED_CAP, SPEED_CAP);
    for _ in 0..SOLVE_STEPS {
        let mid = (lo + hi) * 0.5;
        if land(p, mid) >= goal {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

fn solve(p: f32, goal: f32) -> f32 {
    (first_reaching(p, goal) + first_reaching(p, goal + 1.0)) * 0.5
}

fn reachable(p: f32, goal: f32) -> bool {
    let dir = sign(goal - p);
    dir == 0.0 || dir * (land(p, dir * SPEED_CAP) - goal) >= 0.0
}

impl Cog {
    fn aimed(&self) -> bool {
        matches!(self.phase, Phase::Drive | Phase::Cruise)
    }

    fn throw(&mut self, fan: &mut Fan) {
        fan.target = self.goal;
        if reachable(fan.p, self.goal) {
            fan.v = solve(fan.p, self.goal);
            self.phase = Phase::Free;
        } else {
            fan.v = sign(self.goal - fan.p) * SPEED_CAP;
            self.phase = Phase::Cruise;
        }
    }

    fn drive(&mut self, fan: &mut Fan) {
        let gap = self.goal - self.chase;
        let run = sign(gap) * self.rate;
        self.chase = if gap.abs() <= self.rate * DT { self.goal } else { self.chase + run * DT };
        let want = FRICTION * (self.chase + sign(self.goal - fan.p) * CATCH_LOSS - fan.p);
        let capped = clamp_speed(want);
        let lead = if capped == want { FRICTION * (run - fan.v) } else { 0.0 };
        let pull = lead + TRACK * (capped - fan.v) + detent(fan.p, fan.v);
        fan.v = clamp_speed(fan.v + pull * DT);
        fan.p += fan.v * DT;
        if !fan.held && self.chase == self.goal {
            self.throw(fan);
        }
    }

    fn hold(&self, fan: &mut Fan) {
        let pull = HAND_W * HAND_W * (self.aim - fan.p) - 2.0 * HAND_Z * HAND_W * fan.v;
        fan.v = clamp_speed(fan.v + (pull + detent(fan.p, fan.v)) * DT);
        fan.p += fan.v * DT;
    }

    fn cruise(&mut self, fan: &mut Fan) {
        fan.p += fan.v * DT;
        if reachable(fan.p, self.goal) {
            self.throw(fan);
        }
    }

    fn repeat(&mut self, fan: &mut Fan, dir: f32, t: f32) {
        if self.phase != Phase::Drive {
            self.goal = if self.aimed() { self.goal } else { fan.target };
            self.chase = fan.p + fan.v / FRICTION;
            self.phase = Phase::Drive;
        }
        self.rate = match self.repeat_at {
            None => KEY_RATE,
            Some(at) => {
                let measured = 1.0 / (t - at).max(1.0 / RATE_MAX);
                self.rate + (measured.max(RATE_MIN) - self.rate) * RATE_BLEND
            }
        };
        self.repeat_at = Some(t);
        self.goal += dir;
        fan.target = self.goal;
    }

    pub(super) fn input(&mut self, fan: &mut Fan, input: Input, t: f32) {
        match input {
            Input::Touch(delta) => {
                if self.phase != Phase::Hand {
                    self.aim = fan.p;
                }
                self.phase = Phase::Hand;
                self.aim = (self.aim + delta).clamp(fan.p - HAND_LEAD, fan.p + HAND_LEAD);
            }
            Input::Lift if self.phase == Phase::Hand => {
                self.phase = Phase::Free;
                self.goal = land(self.aim, fan.v);
                self.throw(fan);
            }
            Input::Lift => fan.target = land(fan.p, fan.v),
            Input::Repeat(dir) => self.repeat(fan, dir, t),
            Input::Key(dir) => {
                self.goal = (if self.aimed() { self.goal } else { fan.target }) + dir;
                self.repeat_at = None;
                self.throw(fan);
            }
            Input::Up => {}
        }
    }

    pub(super) fn step(&mut self, fan: &mut Fan) {
        match self.phase {
            Phase::Hand => self.hold(fan),
            Phase::Drive => self.drive(fan),
            Phase::Cruise => self.cruise(fan),
            Phase::Free => {
                settle(&mut fan.p, &mut fan.v);
            }
        }
        if self.phase == Phase::Hand {
            fan.target = land(fan.p, fan.v);
        }
    }

    pub(super) fn shift(&mut self, by: f32) {
        self.aim -= by;
        self.goal -= by;
        self.chase -= by;
    }

    pub(super) fn age(&mut self, by: f32) {
        self.repeat_at = self.repeat_at.map(|at| aged(at, by));
    }

    pub(super) fn rest(&self, fan: &Fan) -> bool {
        self.phase == Phase::Free && fan.v == 0.0 && fan.p == nearest(fan.p)
    }
}
