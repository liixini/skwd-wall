#![cfg(test)]

use super::*;
use crate::contracts::picker::{LighthouseEdge, LighthouseSlices};
use crate::frontend::scene::lighthouse::{EdgeFrame, Lens, OPENING, centre, fan, opening};
use crate::frontend::ui::DIAL;

const EPS: f32 = 1e-4;
const HUB: f32 = 216.0;
const FULL: f32 = 1500.0;

fn resting(count: usize, picked: usize) -> Vec<Slice> {
    let weights = vec![1.0; count];
    fan(&weights, centre(&weights, picked), picked, LighthouseSlices::Wide, &Lens::PLAIN)
}

fn shown(slices: &[Slice]) -> Vec<Slice> {
    let edge = FAN.half + SWAP.pad;
    slices.iter().copied().filter(|slice| slice.a1 > -edge && slice.a0 < edge).collect()
}

#[test]
fn page_starts_old() {
    let (old, new) = (resting(24, 3), resting(9, 1));
    let [left, right] = SWAP.turned(0.0, [&old, &new]);
    assert_eq!(left, shown(&old));
    assert!(right.iter().all(|slice| slice.a1 >= FAN.half - SWAP.pad - EPS));
}

#[test]
fn page_ends_new() {
    let (old, new) = (resting(24, 3), resting(9, 1));
    let [left, right] = SWAP.turned(1.0, [&old, &new]);
    assert!(left.iter().all(|slice| slice.a0 <= SWAP.pad - FAN.half + EPS));
    assert_eq!(right, shown(&new));
}

#[test]
fn page_rolls_left() {
    let (old, new) = (resting(24, 3), resting(9, 1));
    let [left, right] = SWAP.turned(0.5, [&old, &new]);
    let picked = old.iter().find(|slice| slice.picked).expect("picked");
    let rolled = left.iter().find(|slice| slice.picked).map_or(-FAN.visible, |slice| slice.a0);
    assert!(rolled < picked.a0 - SWAP.turn * 0.25);
    assert!(right.iter().all(|slice| slice.a1 > -FAN.visible));
}

#[test]
fn grow_spans_hub() {
    assert!((SWAP.radius(0.0, [HUB, FULL]) - (HUB + SWAP.grow_gap)).abs() < EPS);
    assert!((SWAP.radius(1.0, [HUB, FULL]) - FULL * SWAP.grow_ratio()).abs() < EPS);
    assert!(SWAP.radius(0.5, [HUB, FULL]) > (HUB + FULL) * 0.5);
}

const DESIGN_FULL: f32 = 1000.0;
const DESIGN_HUB: [f32; 2] = [640.0, 720.0];
const DESIGN_RING_HUB: f32 = 216.0;
const RING_TABLE: [(f32, f32, f32); 3] =
    [(0.15, 521.0, 0.54), (0.3, 732.5, 0.76), (0.6, 950.1, 0.99)];
const FRACTION_TOLERANCE: f32 = 0.01;
const EDGES: [LighthouseEdge; 3] =
    [LighthouseEdge::Bottom, LighthouseEdge::Left, LighthouseEdge::Top];
const SCREENS: [[f32; 2]; 3] = [[1280.0, 720.0], [1366.0, 768.0], [1920.0, 1080.0]];

#[test]
fn grow_ratio_is_design() {
    let farthest = DESIGN_HUB[0].hypot(DESIGN_HUB[1]);
    assert!((SWAP.grow_ratio() - DESIGN_FULL / farthest).abs() < EPS);
    assert!(SWAP.grow_ratio() >= 1.0);
}

#[test]
fn grow_ring_follows_table() {
    let hub = DIAL.reach();
    assert!((hub - DESIGN_RING_HUB).abs() < EPS);
    let design_far =
        EdgeFrame::new(LighthouseEdge::Bottom, OPENING.design_frame).farthest(OPENING.design_frame);
    for edge in EDGES {
        for screen in SCREENS {
            let far = EdgeFrame::new(edge, screen).farthest(screen);
            let end = SWAP.grow_ratio() * far;
            for (clock, design_px, fraction) in RING_TABLE {
                let ring = SWAP.radius(clock, [hub, far]);
                let travel = (ring - hub - SWAP.grow_gap) / (end - hub - SWAP.grow_gap);
                let design_travel = (design_px - DESIGN_RING_HUB - SWAP.grow_gap)
                    / (DESIGN_FULL - DESIGN_RING_HUB - SWAP.grow_gap);
                assert!(
                    (travel - design_travel).abs() < FRACTION_TOLERANCE,
                    "{edge:?} {screen:?} {clock}"
                );
                if edge == LighthouseEdge::Bottom && screen == OPENING.design_frame {
                    assert!((ring / design_far - fraction).abs() < FRACTION_TOLERANCE, "{clock}");
                }
            }
        }
    }
}

#[test]
fn grow_hands_off_offscreen() {
    for edge in
        [LighthouseEdge::Bottom, LighthouseEdge::Left, LighthouseEdge::Top, LighthouseEdge::Right]
    {
        for screen in SCREENS {
            let far = EdgeFrame::new(edge, screen).farthest(screen);
            let ring = SWAP.radius(1.0, [DIAL.reach(), far]);
            let full = opening(1.0, screen, 1.0).reach;
            assert!(ring >= far, "{edge:?} {screen:?} {ring} {far}");
            assert!(full >= far, "{edge:?} {screen:?} {full} {far}");
        }
    }
}

#[test]
fn picks_switch() {
    let cases = [
        (LighthouseSwap::Page, 0.49, false),
        (LighthouseSwap::Page, 0.5, true),
        (LighthouseSwap::Grow, 0.29, false),
        (LighthouseSwap::Grow, 0.3, true),
        (LighthouseSwap::Classic, 0.0, true),
    ];
    for (swap, clock, switched) in cases {
        assert_eq!(SWAP.switched(swap, clock), switched, "{swap:?} {clock}");
    }
}

#[test]
fn dial_turns_page() {
    let scroll = [4.5, 1.5];
    assert_eq!(SWAP.dial(LighthouseSwap::Page, 0.0, scroll), 4.5);
    assert!((SWAP.dial(LighthouseSwap::Page, 1.0, scroll) - (4.5 + SWAP.aim)).abs() < EPS);
    assert_eq!(SWAP.dial(LighthouseSwap::Grow, 0.2, scroll), 1.5);
}

#[test]
fn swaps_last() {
    assert_eq!(SWAP.seconds(LighthouseSwap::Page), 1.0);
    assert_eq!(SWAP.seconds(LighthouseSwap::Grow), 0.85);
    assert_eq!(SWAP.seconds(LighthouseSwap::Classic), 0.0);
}
