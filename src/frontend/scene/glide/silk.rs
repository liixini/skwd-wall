use crate::frontend::animation::approach_k;

use super::drive::{DT, Fan, Input, SPEED_CAP, nearest};

const RATE: f32 = 12.0;
const SETTLE_AFTER: f32 = 0.12;
const ARRIVED: f32 = 0.002;
const GLIDE: f32 = 15.0;

#[derive(Default)]
pub(super) struct Silk {
    aim: f32,
}

impl Silk {
    pub(super) fn input(&mut self, fan: &mut Fan, input: Input) {
        match input {
            Input::Touch(delta) => self.aim += delta,
            Input::Key(dir) => self.aim = nearest(self.aim) + dir,
            Input::Repeat(_) | Input::Lift | Input::Up => {}
        }
        fan.target = nearest(self.aim);
    }

    pub(super) fn step(&mut self, fan: &mut Fan, t: f32) {
        if fan.held {
            self.aim += fan.last_dir * GLIDE * DT;
        } else if !fan.touching && t - fan.last > SETTLE_AFTER {
            self.aim = nearest(self.aim);
        }
        fan.target = nearest(self.aim);
        let before = fan.p;
        let reach = SPEED_CAP * DT;
        fan.p += ((self.aim - fan.p) * approach_k(DT, 1.0 / RATE)).clamp(-reach, reach);
        if (self.aim - fan.p).abs() < ARRIVED && self.aim == fan.target {
            fan.p = self.aim;
        }
        fan.v = (fan.p - before) / DT;
    }

    pub(super) fn shift(&mut self, by: f32) {
        self.aim -= by;
    }

    pub(super) fn rest(&self, fan: &Fan) -> bool {
        fan.v == 0.0 && fan.p == self.aim && self.aim == nearest(self.aim)
    }
}
