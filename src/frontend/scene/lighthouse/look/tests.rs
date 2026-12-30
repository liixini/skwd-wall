#![cfg(test)]

use super::*;
use crate::contracts::picker::LighthouseSlices;
use crate::frontend::scene::lighthouse::{Lens, Slice, centre, fan};

const FRAME: f32 = 1.0 / 60.0;
const COUNT: usize = 24;
const TOTAL: f32 = COUNT as f32;
const SETTLE_FRAMES: usize = 60;
const FLING: f32 = 30.0;
const EPS: f32 = 1e-4;

fn step(look: &mut Look, kind: LighthouseLook, scroll: f32, speed: f32) {
    look.advance(kind, &Motion { dt: FRAME, scroll, speed, total: TOTAL });
}

fn width(slice: &Slice) -> f32 {
    slice.a1 - slice.a0
}

#[test]
fn rest_never_bends() {
    let mut look = Look::default();
    for _ in 0..SETTLE_FRAMES {
        step(&mut look, LighthouseLook::Whip, 3.5, 0.0);
    }
    assert_eq!(look.bend(), 0.0);
    assert!(!look.busy(LighthouseLook::Whip));
}

#[test]
fn fling_bends_capped() {
    let mut look = Look::default();
    let mut scroll = 0.0;
    for _ in 0..SETTLE_FRAMES {
        scroll += FLING * FRAME;
        step(&mut look, LighthouseLook::Whip, scroll, FLING);
    }
    assert!(look.bend() > 0.0);
    assert!(look.bend() < LOOK.bend_max);
}

#[test]
fn whip_settles() {
    let mut look = Look::default();
    let mut scroll = 0.0;
    for _ in 0..SETTLE_FRAMES {
        scroll += FLING * FRAME;
        step(&mut look, LighthouseLook::Whip, scroll, FLING);
    }
    let mut frames = 0;
    while look.busy(LighthouseLook::Whip) {
        step(&mut look, LighthouseLook::Whip, scroll, 0.0);
        frames += 1;
        assert!(frames < SETTLE_FRAMES, "still bending");
    }
    assert_eq!(look.bend(), 0.0);
}

#[test]
fn delay_caps() {
    assert_eq!(LOOK.delay(0.0), 0.0);
    assert_eq!(LOOK.delay(-FAN.core), 0.0);
    assert!((LOOK.delay(1.5) - LOOK.deal).abs() < EPS);
    assert!((LOOK.delay(-3.5) - 3.0 * LOOK.deal).abs() < EPS);
    assert_eq!(LOOK.delay(40.0), LOOK.deal_max);
}

#[test]
fn cascade_settles() {
    let mut look = Look::default();
    step(&mut look, LighthouseLook::Cascade, 0.0, 0.0);
    step(&mut look, LighthouseLook::Cascade, 2.0, 0.0);
    assert!(look.dealing());
    let mut frames = 0;
    while look.dealing() {
        step(&mut look, LighthouseLook::Cascade, 2.0, 0.0);
        frames += 1;
        assert!(frames as f32 * FRAME <= LOOK.history() as f32 * DT + FRAME, "still dealing");
    }
}

#[test]
fn past_lags_far_seams() {
    let mut look = Look::default();
    step(&mut look, LighthouseLook::Cascade, 0.0, 0.0);
    step(&mut look, LighthouseLook::Cascade, 1.0, 0.0);
    assert!((look.past(0.0) - 1.0).abs() < EPS);
    assert!(look.past(LOOK.deal_max) < look.past(DT));
    assert!((look.past(1.0) - look.past(LOOK.deal_max + LOOK.sheen_span)).abs() < EPS);
}

#[test]
fn wrap_keeps_history() {
    let mut look = Look::default();
    step(&mut look, LighthouseLook::Cascade, TOTAL - 0.25, 0.0);
    step(&mut look, LighthouseLook::Cascade, 0.25, 0.0);
    assert!((look.past(0.0) - 0.25).abs() < EPS);
    assert!((look.past(LOOK.deal_max) - (TOTAL - 0.25)).abs() > TOTAL * 0.5);
    assert!((look.past(LOOK.deal_max) - -0.25).abs() < 0.5 + EPS);
}

#[test]
fn beams_keep_floor() {
    let weights = vec![1.0; COUNT];
    let picked = 6;
    let scroll = centre(&weights, picked);
    let mut look = Look::default();
    step(&mut look, LighthouseLook::Cascade, scroll - 4.0, 0.0);
    step(&mut look, LighthouseLook::Cascade, scroll, 0.0);
    let lens = Lens { limit: FAN.visible, look: Some(&look) };
    let dealt = fan(&weights, scroll, picked, LighthouseSlices::Wide, &lens);
    let rest = fan(&weights, scroll, picked, LighthouseSlices::Wide, &Lens::PLAIN);
    let mut moved = false;
    for slice in &dealt {
        let Some(base) =
            rest.iter().find(|base| (base.entry, base.turn) == (slice.entry, slice.turn))
        else {
            continue;
        };
        assert!(width(slice) >= LOOK.pile * width(base) - EPS, "{slice:?} {base:?}");
        moved |= (slice.a0 - base.a0).abs() > EPS;
    }
    assert!(moved);
}

#[test]
fn moving_seams_shine() {
    let weights = vec![1.0; COUNT];
    let scroll = centre(&weights, 0);
    let mut look = Look::default();
    let mut at = scroll - 1.0;
    for _ in 0..SETTLE_FRAMES {
        at += FRAME * 3.0;
        step(&mut look, LighthouseLook::Cascade, at.min(scroll), 3.0);
    }
    let lens = Lens { limit: FAN.visible, look: Some(&look) };
    let still = fan(&weights, scroll, 0, LighthouseSlices::Wide, &lens);
    assert!(still.iter().all(|slice| slice.speed == [0.0; 2]));
    let mut look = Look::default();
    let mut at = scroll;
    for _ in 0..SETTLE_FRAMES / 2 {
        at += FRAME * FLING;
        step(&mut look, LighthouseLook::Cascade, at, FLING);
    }
    let lens = Lens { limit: FAN.visible, look: Some(&look) };
    let moving = fan(&weights, at, 0, LighthouseSlices::Wide, &lens);
    assert!(moving.iter().any(|slice| LOOK.lift(slice.speed[0]) > 0.0));
}

#[test]
fn plain_forgets() {
    let mut look = Look::default();
    step(&mut look, LighthouseLook::WhipCascade, 0.0, FLING);
    step(&mut look, LighthouseLook::WhipCascade, 1.0, FLING);
    assert!(look.busy(LighthouseLook::WhipCascade));
    step(&mut look, LighthouseLook::Plain, 1.0, FLING);
    assert!(!look.busy(LighthouseLook::WhipCascade));
    assert_eq!(look.bend(), 0.0);
}

#[test]
fn bend_profile() {
    let bend = Bend { angle: LOOK.bend_max, span: 900.0 };
    assert_eq!(bend.at(0.0), 0.0);
    assert!((bend.at(900.0) - LOOK.bend_max).abs() < EPS);
    assert!(bend.at(450.0) < LOOK.bend_max * 0.5);
    assert_eq!(Bend::NONE.at(900.0), 0.0);
}

#[test]
fn bend_snaps_at_design() {
    let mut look = Look::default();
    look.bend.v = 20.0 * LOOK.snap;
    step(&mut look, LighthouseLook::Whip, 0.0, 0.0);
    assert_eq!(look.bend.v, 0.0);
    assert!(!look.bending());
}
