#![cfg(test)]

use super::*;
use crate::contracts::picker::LighthouseEdge;
use crate::frontend::scene::lighthouse::DEG;
use crate::frontend::ui::DIAL;

const EDGES: [LighthouseEdge; 4] =
    [LighthouseEdge::Bottom, LighthouseEdge::Right, LighthouseEdge::Top, LighthouseEdge::Left];
const SCREENS: [[f32; 2]; 2] = [[1366.0, 768.0], [768.0, 1366.0]];
const STEPS: usize = 50;
const FAR_RANK: usize = 40;
const EPS: f32 = 1e-3;

#[test]
fn nearest_folds_first() {
    for step in 0..=STEPS {
        let progress = step as f32 / STEPS as f32;
        let folds: Vec<f32> = (0..FAR_RANK).map(|rank| FOLD.slice(progress, rank)).collect();
        assert!(folds.windows(2).all(|pair| pair[0] >= pair[1]), "{progress}");
    }
}

#[test]
fn every_slice_folds() {
    assert!((0..FAR_RANK).all(|rank| FOLD.slice(1.0, rank) == 1.0));
    assert!((0..FAR_RANK).all(|rank| FOLD.slice(0.0, rank) == 0.0));
}

#[test]
fn back_waits_for_fold() {
    assert_eq!(FOLD.rise(FOLD.rise_from), 0.0);
    assert_eq!(FOLD.rise(1.0), 1.0);
}

#[test]
fn dock_clears_hub() {
    let hub = DIAL.reach();
    for screen in SCREENS {
        for edge in EDGES {
            let frame = EdgeFrame::new(edge, screen);
            let [cx, cy, hw, hh] = dock(&frame, screen, hub, 1.0).full;
            assert!(cx - hw >= 0.0 && cy - hh >= 0.0, "{edge:?} {screen:?}");
            assert!(cx + hw <= screen[0] && cy + hh <= screen[1], "{edge:?} {screen:?}");
            let [hx, hy] = frame.origin;
            let near = (hx - hx.clamp(cx - hw, cx + hw)).hypot(hy - hy.clamp(cy - hh, cy + hh));
            assert!(near >= hub, "{edge:?} {screen:?} {near}");
        }
    }
}

#[test]
fn dock_unfurls_outward() {
    let screen = SCREENS[0];
    let frame = EdgeFrame::new(LighthouseEdge::Bottom, screen);
    let low = dock(&frame, screen, DIAL.reach(), 0.0).shown;
    let full = dock(&frame, screen, DIAL.reach(), 1.0);
    assert!((low[1] + low[3] - (full.full[1] + full.full[3])).abs() < EPS);
    assert!(low[3] < full.full[3]);
    assert_eq!(full.shown, full.full);
}

#[test]
fn extent_meets_corner() {
    let screen = SCREENS[0];
    let frame = EdgeFrame::new(LighthouseEdge::Bottom, screen);
    let up = frame.extent(-DEG, DEG, screen);
    assert!((up - screen[1] / DEG.cos()).abs() < EPS);
    let corner = frame.extent(-89.0 * DEG, -DEG, screen);
    assert!((corner - (screen[0] * 0.5).hypot(screen[1])).abs() < EPS);
}

#[test]
fn folded_slice_vanishes() {
    let fold = Fold { progress: 1.0, ranks: HashMap::new() };
    assert!(fold.reach(0, 1.0, || 1.0).is_none());
    let rest = Fold::new(&[], 0.0);
    assert_eq!(rest.reach(0, 5.0, || 1.0), Some(5.0));
}
