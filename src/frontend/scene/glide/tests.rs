#![cfg(test)]

use std::time::{Duration, Instant};

use crate::contracts::picker::LighthouseScroll;
use crate::frontend::animation::ease_in_out_cubic;

use super::drive::{DT, Glide, Input, LIFT_GAP, REST_LIFT_GAP, SPEED_CAP};

const FEELS: [LighthouseScroll; 3] =
    [LighthouseScroll::Silk, LighthouseScroll::Coast, LighthouseScroll::Cog];
const FRAMES: [f32; 3] = [30.0, 60.0, 144.0];
const CADENCES: [f32; 2] = [60.0, 125.0];
const TAIL: f32 = 4.0;
const SETTLE_SLACK: f32 = 0.05;
const PLAIN: f32 = 1.0;
const SCALES: [f32; 3] = [0.1, 0.5, 2.0];
const SCALE_FRAME: f32 = 240.0;
const LAST_TOUCH: f32 = 0.6;
const LIFT_AFTER: f32 = 0.01;
const BURST: usize = 40;
const TICK_JITTER: f32 = 2.0 * DT;

struct Expect {
    drag: f32,
    fling: f32,
    fast: f32,
    hold: f32,
    hold30: f32,
    settle: [f32; 7],
}

const SILK: Expect = Expect {
    drag: 1.0,
    fling: 3.0,
    fast: 18.0,
    hold: 12.0,
    hold30: 42.0,
    settle: [0.525, 0.525, 0.671, 0.626, 0.596, 1.113, 1.710],
};
const COAST: Expect = Expect {
    drag: 1.0,
    fling: 5.0,
    fast: 20.0,
    hold: 12.0,
    hold30: 84.0,
    settle: [0.542, 0.542, 0.608, 0.634, 0.633, 1.429, 1.643],
};
const COG: Expect = Expect {
    drag: 1.0,
    fling: 3.0,
    fast: 11.0,
    hold: 12.0,
    hold30: 84.0,
    settle: [0.458, 0.458, 0.554, 0.447, 0.546, 0.913, 1.827],
};

fn expect(scroll: LighthouseScroll) -> &'static Expect {
    match scroll {
        LighthouseScroll::Coast => &COAST,
        LighthouseScroll::Cog => &COG,
        LighthouseScroll::Silk | LighthouseScroll::Steps => &SILK,
    }
}

struct Run {
    landed: f32,
    resting: bool,
    settled: Option<f32>,
    top: f32,
    excess: f32,
}

fn smooth(scroll: LighthouseScroll, base: Instant) -> Glide {
    Glide::new(scroll, base, PLAIN).expect("smooth feel")
}

fn replay(scroll: LighthouseScroll, scale: f32, events: &[(f32, Input)], frame: f32) -> Run {
    let base = Instant::now();
    let at = |secs: f32| base + Duration::from_secs_f32(secs);
    let last = events.iter().map(|(t, _)| *t).fold(0.0, f32::max);
    let mut glide = Glide::new(scroll, base, scale).expect("smooth feel");
    let (mut crossed, mut top, mut settled, mut next) = (0, 0.0_f32, None, 0);
    let (mut was, mut excess, mut low, mut high) = (0.0, 0.0_f32, 0.0_f32, 0.0_f32);
    let frames = ((last + TAIL) * frame).ceil() as u32;
    for idx in 1..=frames {
        let now = idx as f32 / frame;
        while next < events.len() && events[next].0 <= now {
            glide.feed(events[next].1, at(events[next].0));
            next += 1;
        }
        glide.advance(at(now));
        crossed += glide.take_whole();
        top = top.max(glide.speed().abs());
        let place = crossed as f32 + glide.offset();
        let clock = now / scale;
        excess = excess.max(place - SPEED_CAP * clock - low).max(high - place - SPEED_CAP * clock);
        low = low.min(place - SPEED_CAP * clock);
        high = high.max(place + SPEED_CAP * clock);
        was = place;
        let calm = next == events.len() && glide.resting();
        settled = if calm { settled.or(Some(now - last)) } else { None };
    }
    Run { landed: was, resting: glide.resting(), settled, top, excess }
}

fn touches(from: f32, to: f32, rate: f32, shape: impl Fn(f32) -> f32) -> Vec<(f32, Input)> {
    let mut was = 0.0;
    let count = ((to - from) * rate).round() as u32;
    (1..=count)
        .map(|idx| {
            let t = from + idx as f32 / rate;
            let now = shape(((t - from) / (to - from)).clamp(0.0, 1.0));
            let delta = now - was;
            was = now;
            (t, Input::Touch(delta))
        })
        .collect()
}

fn presses(times: &[f32], dir: f32, kind: fn(f32) -> Input) -> Vec<(f32, Input)> {
    times.iter().map(|&t| (t, kind(dir))).collect()
}

fn keys() -> Vec<(f32, Input)> {
    presses(&[0.1, 0.4, 0.7], 1.0, Input::Key)
}

fn notches() -> Vec<(f32, Input)> {
    let mut events = presses(&[0.1, 0.22, 0.34], 1.0, Input::Key);
    events.push((1.0, Input::Key(-1.0)));
    events
}

fn drag(rate: f32) -> Vec<(f32, Input)> {
    let mut events = touches(0.1, 0.65, rate, |u| 1.6 * u * u * (3.0 - 2.0 * u));
    events.extend(touches(0.85, 1.05, rate, |u| -0.45 * ease_in_out_cubic(u)));
    events
}

fn fling(rate: f32) -> Vec<(f32, Input)> {
    touches(0.1, 0.32, rate, |u| 24.0 * 0.22 * u * u * 0.5)
}

fn fast(rate: f32) -> Vec<(f32, Input)> {
    touches(0.1, 0.4, rate, |u| 18.0 * u)
}

fn hold(from: f32, until: f32, rate: f32) -> Vec<(f32, Input)> {
    let mut events = vec![(0.1, Input::Key(1.0))];
    let count = ((until - from) * rate + 1e-3).floor() as u32;
    events.extend((0..=count).map(|idx| (from + idx as f32 / rate, Input::Repeat(1.0))));
    events.push((until + DT, Input::Up));
    events
}

fn wheel_burst() -> Vec<(f32, Input)> {
    (0..30).map(|idx| (0.1 + idx as f32 / 100.0, Input::Key(1.0))).collect()
}

fn notch_burst() -> Vec<(f32, Input)> {
    vec![(0.1, Input::Key(1.0)); BURST]
}

fn scenarios(scroll: LighthouseScroll, rate: f32) -> [(Vec<(f32, Input)>, f32); 7] {
    let want = expect(scroll);
    [
        (keys(), 3.0),
        (notches(), 2.0),
        (drag(rate), want.drag),
        (fling(rate), want.fling),
        (hold(0.6, 1.3, 15.0), want.hold),
        (fast(rate), want.fast),
        (wheel_burst(), 30.0),
    ]
}

#[test]
fn steps_has_none() {
    assert!(Glide::new(LighthouseScroll::Steps, Instant::now(), PLAIN).is_none());
}

#[test]
fn starts_at_rest() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = smooth(scroll, base);
        glide.advance(base + Duration::from_secs(5));
        assert!(glide.resting(), "{scroll:?}");
        assert_eq!(glide.offset(), 0.0);
    }
}

#[test]
fn keys_land_counted() {
    for scroll in FEELS {
        for (events, want) in [(keys(), 3.0), (notches(), 2.0), (wheel_burst(), 30.0)] {
            let run = replay(scroll, PLAIN, &events, 60.0);
            assert!(run.resting, "{scroll:?}");
            assert_eq!(run.landed, want, "{scroll:?}");
        }
    }
}

#[test]
fn gestures_match_prototype() {
    for scroll in FEELS {
        for (events, want) in scenarios(scroll, 125.0) {
            let run = replay(scroll, PLAIN, &events, 60.0);
            assert_eq!(run.landed, want, "{scroll:?}");
            assert_eq!(run.landed, run.landed.round(), "{scroll:?}");
        }
    }
}

#[test]
fn speed_stays_capped() {
    for scroll in FEELS {
        for events in [fast(125.0), hold(0.35, 3.1, 30.0), wheel_burst()] {
            let run = replay(scroll, PLAIN, &events, 144.0);
            assert!(run.top <= SPEED_CAP + 1e-3, "{scroll:?} {}", run.top);
        }
        let held = replay(scroll, PLAIN, &hold(0.35, 3.1, 30.0), 60.0);
        assert_eq!(held.landed, expect(scroll).hold30, "{scroll:?}");
    }
}

#[test]
fn visible_rate_capped() {
    for scroll in FEELS {
        let bursts = [notch_burst(), wheel_burst(), hold(0.35, 3.1, 30.0), fast(125.0)];
        for (at, events) in bursts.iter().enumerate() {
            for frame in FRAMES {
                let run = replay(scroll, PLAIN, events, frame);
                assert!(run.excess <= SPEED_CAP * TICK_JITTER, "{scroll:?} {at} {}", run.excess);
            }
        }
        let run = replay(scroll, PLAIN, &notch_burst(), 60.0);
        assert!(run.resting, "{scroll:?}");
        assert_eq!(run.landed, BURST as f32, "{scroll:?}");
    }
}

#[test]
fn rate_independent() {
    for scroll in FEELS {
        for rate in CADENCES {
            for (events, want) in scenarios(scroll, rate) {
                for frame in FRAMES {
                    let run = replay(scroll, PLAIN, &events, frame);
                    assert_eq!(run.landed, want, "{scroll:?} {rate} {frame}");
                }
            }
        }
    }
}

#[test]
fn still_finger_waits() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = smooth(scroll, base);
        let mut crossed = 0;
        for (t, input) in touches(0.1, 0.6, 125.0, |u| 0.4 * u) {
            glide.feed(input, base + Duration::from_secs_f32(t));
            crossed += glide.take_whole();
        }
        glide.advance(base + Duration::from_secs_f32(0.85));
        crossed += glide.take_whole();
        let at = crossed as f32 + glide.offset();
        assert!(!glide.resting(), "{scroll:?}");
        assert!(at > 0.2 && at < 0.5, "{scroll:?} {at}");
    }
}

fn slow_drag(scroll: LighthouseScroll, base: Instant) -> Glide {
    let mut glide = smooth(scroll, base);
    for (t, input) in touches(0.1, LAST_TOUCH, CADENCES[1], |u| 0.4 * u) {
        glide.feed(input, base + Duration::from_secs_f32(t));
        glide.take_whole();
    }
    glide
}

fn run_out(glide: &mut Glide, base: Instant, from: f32, until: f32) -> (f32, f32) {
    let mut now = from;
    let mut crossed = 0;
    while !glide.resting() && now < until {
        now += DT;
        glide.advance(base + Duration::from_secs_f32(now));
        crossed += glide.take_whole();
    }
    (now, crossed as f32 + glide.offset())
}

fn rests_at(scroll: LighthouseScroll, lift: bool) -> f32 {
    let base = Instant::now();
    let mut glide = slow_drag(scroll, base);
    if lift {
        let at = base + Duration::from_secs_f32(LAST_TOUCH + LIFT_AFTER);
        assert!(glide.lift(at), "{scroll:?}");
    }
    run_out(&mut glide, base, LAST_TOUCH, TAIL).0
}

#[test]
fn lift_skips_wait() {
    for scroll in FEELS {
        let lifted = rests_at(scroll, true);
        let waited = rests_at(scroll, false);
        assert!(lifted + LIFT_GAP <= waited, "{scroll:?} {lifted} {waited}");
    }
}

#[test]
fn lift_counts_once() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = slow_drag(scroll, base);
        let at = base + Duration::from_secs_f32(LAST_TOUCH + LIFT_AFTER);
        assert!(glide.lift(at), "{scroll:?}");
        assert!(!glide.lift(at), "{scroll:?}");
    }
}

#[test]
fn timeout_still_lifts() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = slow_drag(scroll, base);
        let late = LAST_TOUCH + REST_LIFT_GAP + LIFT_AFTER;
        let (now, _) = run_out(&mut glide, base, LAST_TOUCH, late);
        assert!(!glide.lift(base + Duration::from_secs_f32(now)), "{scroll:?}");
        run_out(&mut glide, base, now, TAIL);
        assert!(glide.resting(), "{scroll:?}");
    }
}

#[test]
fn lift_needs_finger() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = smooth(scroll, base);
        assert!(!glide.lift(base), "{scroll:?}");
        assert!(glide.resting(), "{scroll:?}");
        glide.feed(Input::Key(1.0), base);
        assert!(!glide.lift(base + Duration::from_secs_f32(LIFT_AFTER)), "{scroll:?}");
        assert_eq!(run_out(&mut glide, base, LIFT_AFTER, TAIL).1, 1.0, "{scroll:?}");
    }
}

#[test]
fn settles_in_bound() {
    for scroll in FEELS {
        let bounds = expect(scroll).settle;
        for ((events, _), bound) in scenarios(scroll, 125.0).into_iter().zip(bounds) {
            let settled = replay(scroll, PLAIN, &events, 60.0).settled.expect("settles");
            assert!(settled <= bound + SETTLE_SLACK, "{scroll:?} {settled} > {bound}");
        }
    }
}

#[test]
fn crossing_keeps_place() {
    let base = Instant::now();
    let mut glide = smooth(LighthouseScroll::Coast, base);
    glide.feed(Input::Key(1.0), base);
    glide.advance(base + Duration::from_millis(120));
    let before = glide.offset();
    let whole = glide.take_whole();
    assert_eq!(whole as f32 + glide.offset(), before);
    assert!(glide.offset().abs() <= 0.5);
}

#[test]
fn scale_retimes_keys() {
    let press = [(0.1, Input::Key(1.0))];
    for scroll in FEELS {
        let plain = replay(scroll, PLAIN, &press, SCALE_FRAME);
        let took = plain.settled.expect("settles");
        for scale in SCALES {
            let run = replay(scroll, scale, &press, SCALE_FRAME);
            let settled = run.settled.expect("settles");
            assert_eq!(run.landed, plain.landed, "{scroll:?} {scale}");
            assert!((settled - took * scale).abs() <= 2.0 / SCALE_FRAME, "{scroll:?} {scale}");
        }
    }
}

#[test]
fn scale_keeps_lift() {
    for scroll in FEELS {
        let base = Instant::now();
        let mut glide = Glide::new(scroll, base, SCALES[0]).unwrap();
        for (t, input) in touches(0.1, 0.6, CADENCES[0], |u| 0.4 * u) {
            let at = base + Duration::from_secs_f32(t);
            glide.advance(at);
            glide.feed(input, at);
        }
        glide.advance(base + Duration::from_secs_f32(0.85));
        assert!(!glide.resting(), "{scroll:?}");
    }
}
