use std::collections::VecDeque;

use crate::contracts::picker::LighthouseLook;
use crate::frontend::animation::{Spring, lerp};
use crate::frontend::scene::glide::DT;

use super::dial::{DEG, FAN, Layout, Spot};

pub struct LookSpec {
    pub bend_omega: f32,
    pub bend_zeta: f32,
    pub bend_gain: f32,
    pub bend_max: f32,
    pub profile: f32,
    pub snap: f32,
    pub deal: f32,
    pub deal_max: f32,
    pub pile: f32,
    pub reach: usize,
    pub held: f32,
    pub sheen_from: f32,
    pub sheen_full: f32,
    pub sheen_alpha: f32,
    pub sheen_width: f32,
    pub sheen_span: f32,
}

const HISTORY_SLACK: usize = 2;

pub const LOOK: LookSpec = LookSpec {
    bend_omega: 24.0,
    bend_zeta: 0.55,
    bend_gain: 1.5 * DEG,
    bend_max: 22.0 * DEG,
    profile: 1.6,
    snap: 0.0006,
    deal: 0.03,
    deal_max: 0.17,
    pile: 0.6,
    reach: 30,
    held: 1e-6,
    sheen_from: 0.4,
    sheen_full: 4.0,
    sheen_alpha: 0.7,
    sheen_width: 1.0,
    sheen_span: 1.0 / 60.0,
};

impl LookSpec {
    pub fn still(&self) -> f32 {
        self.snap * 0.5
    }

    pub fn limit_pad(&self) -> f32 {
        self.bend_max * 2.0
    }

    pub fn history(&self) -> usize {
        ((self.deal_max + self.sheen_span) / DT).ceil() as usize + HISTORY_SLACK
    }

    pub fn delay(&self, away: f32) -> f32 {
        self.deal_max.min(self.deal * (away.abs() - FAN.core).max(0.0))
    }

    pub fn lift(&self, speed: f32) -> f32 {
        ((speed - self.sheen_from) / (self.sheen_full - self.sheen_from)).clamp(0.0, 1.0)
    }

    fn drag(&self, speed: f32) -> f32 {
        self.bend_max * (self.bend_gain * speed / self.bend_max).tanh()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend {
    pub angle: f32,
    pub span: f32,
}

impl Bend {
    pub const NONE: Self = Self { angle: 0.0, span: 1.0 };

    pub fn at(self, radius: f32) -> f32 {
        if self.angle == 0.0 {
            return 0.0;
        }
        self.angle * (radius / self.span).powf(LOOK.profile)
    }
}

pub struct Look {
    bend: Spring,
    hist: VecDeque<f32>,
    carry: f32,
    last: Option<[f32; 2]>,
    offset: f32,
}

impl Default for Look {
    fn default() -> Self {
        let omega = LOOK.bend_omega;
        Self {
            bend: Spring::new(0.0, omega * omega, 2.0 * LOOK.bend_zeta * omega),
            hist: VecDeque::new(),
            carry: 0.0,
            last: None,
            offset: 0.0,
        }
    }
}

pub struct Motion {
    pub dt: f32,
    pub scroll: f32,
    pub speed: f32,
    pub total: f32,
}

impl Look {
    pub fn advance(&mut self, look: LighthouseLook, motion: &Motion) {
        if !look.whips() {
            self.bend.snap(0.0);
        }
        if !look.cascades() {
            self.hist.clear();
        }
        if look == LighthouseLook::Plain || motion.total <= 0.0 {
            self.last = None;
            self.carry = 0.0;
            return;
        }
        let now = self.last.map_or(motion.scroll, |[was, _]| {
            motion.scroll + motion.total * ((was - motion.scroll) / motion.total).round()
        });
        let [from, was] = self.last.unwrap_or([now, motion.speed]);
        let start = self.carry;
        self.carry += motion.dt;
        let mut step = 1.0;
        while self.carry >= DT {
            self.carry -= DT;
            let at = ((step * DT - start) / motion.dt).clamp(0.0, 1.0);
            step += 1.0;
            if look.whips() {
                self.bend.retarget(LOOK.drag(lerp(was, motion.speed, at)));
                self.bend.tick_with_precision(DT, 0.0);
                self.settle();
            }
            if look.cascades() {
                self.remember(lerp(from, now, at));
            }
        }
        self.last = Some([now, motion.speed]);
        self.offset = now - motion.scroll;
    }

    fn settle(&mut self) {
        let bend = &mut self.bend;
        if (bend.x - bend.target).abs() < LOOK.snap && bend.v.abs() < LOOK.snap * LOOK.bend_omega {
            bend.x = bend.target;
            bend.v = 0.0;
        }
    }

    fn remember(&mut self, scroll: f32) {
        let keep = LOOK.history();
        if self.hist.is_empty() {
            self.hist.resize(keep, scroll);
        }
        self.hist.push_back(scroll);
        while self.hist.len() > keep {
            self.hist.pop_front();
        }
    }

    pub fn bend(&self) -> f32 {
        if self.bend.x.abs() >= LOOK.still() { self.bend.x } else { 0.0 }
    }

    pub fn bending(&self) -> bool {
        self.bend.x.abs() >= LOOK.still() || self.bend.v.abs() >= LOOK.still() * LOOK.bend_omega
    }

    pub fn dealing(&self) -> bool {
        let Some([now, _]) = self.last else { return false };
        self.hist.iter().any(|scroll| (scroll - now).abs() > LOOK.held)
    }

    pub fn busy(&self, look: LighthouseLook) -> bool {
        (look.whips() && self.bending()) || (look.cascades() && self.dealing())
    }

    pub fn past(&self, delay: f32) -> f32 {
        let Some(last) = self.hist.len().checked_sub(1) else {
            return self.last.map_or(0.0, |[now, _]| now) - self.offset;
        };
        let at = (last as f32 - delay / DT).max(0.0);
        let idx = at.floor() as usize;
        let scroll = if idx >= last {
            self.hist[last]
        } else {
            lerp(self.hist[idx], self.hist[idx + 1], at - idx as f32)
        };
        scroll - self.offset
    }
}

pub(super) fn deal(rest: &Layout<'_>, look: &Look) -> Vec<Spot> {
    let edges = rest.edges();
    let base: Vec<f32> = edges.iter().map(|&x| rest.angle(x)).collect();
    let mut seen = Vec::new();
    let now = table(rest, look, &edges, &base, 0.0, &mut seen);
    let before = table(rest, look, &edges, &base, LOOK.sheen_span, &mut seen);
    now.iter()
        .zip(&before)
        .map(|(&angle, &was)| Spot { angle, speed: (angle - was).abs() / LOOK.sheen_span })
        .collect()
}

fn table<'a>(
    rest: &Layout<'a>,
    look: &Look,
    edges: &[f32],
    base: &[f32],
    extra: f32,
    seen: &mut Vec<(u32, Layout<'a>)>,
) -> Vec<f32> {
    let scroll = rest.scroll();
    let mut out: Vec<f32> = edges
        .iter()
        .map(|&x| {
            let delay = LOOK.delay(x - scroll) + extra;
            let at =
                seen.iter().position(|(bits, _)| *bits == delay.to_bits()).unwrap_or_else(|| {
                    let past = scroll + look.past(delay) - look.past(0.0);
                    seen.push((delay.to_bits(), rest.moved(past)));
                    seen.len() - 1
                });
            seen[at].1.angle(x)
        })
        .collect();
    let Some(centre) = edges
        .iter()
        .enumerate()
        .min_by(|left, right| (left.1 - scroll).abs().total_cmp(&(right.1 - scroll).abs()))
        .map(|(at, _)| at)
    else {
        return out;
    };
    let room = |at: usize| LOOK.pile * (base[at + 1] - base[at]);
    for at in centre + 1..out.len() {
        out[at] = out[at].max(out[at - 1] + room(at - 1));
    }
    for at in (0..centre).rev() {
        out[at] = out[at].min(out[at + 1] - room(at));
    }
    out
}

mod prototype_tests;
mod tests;
