use super::*;
use crate::contracts::picker::{BiasExit, CrescentsExit, LighthouseExit, LighthouseSlices};
use crate::frontend::scene::lighthouse::{FAN, Lens, Placed, centre, fan, place};
use crate::frontend::scene::lighthouse_exit::{self, Clock, Draw, Piece, Pose, Room};
use crate::frontend::scene::{bias, crescents};

const ANGLE_EPS: f32 = 0.01 * DEG;
const SHARE_EPS: f32 = 1e-3;
const COUNTS: [usize; 6] = [1, 2, 3, 5, 24, 59];

fn placed(count: usize) -> Vec<Placed> {
    let weights = vec![1.0; count];
    let fanned = fan(&weights, centre(&weights, 0), 0, LighthouseSlices::Wide, &Lens::PLAIN);
    place(&fanned, 1.0, 0.0)
}

fn posed(take: LighthouseExit, slices: &[Placed], windup: f32) -> Pose {
    let room = Room { reach: 1700.0, far: 963.0, hub: 216.0, half_edge: 640.0, seam: 2.5 };
    lighthouse_exit::pose(take, Clock { windup, reveal: 0.0, revealing: false }, slices, &room)
}

fn pieces(pose: &Pose) -> Vec<Piece> {
    let piece = |draw: &Draw| match draw {
        Draw::Piece(piece) => Some(*piece),
        Draw::Underlay | Draw::Cut(_) => None,
    };
    pose.draws.iter().filter_map(piece).collect()
}

#[test]
fn leads_match_design() {
    let leads = [
        lighthouse_exit::timing(LighthouseExit::Home),
        crescents::timing(CrescentsExit::Home),
        bias::timing(BiasExit::Home),
        lighthouse_exit::timing(LighthouseExit::Picker),
        crescents::timing(CrescentsExit::Picker),
        bias::timing(BiasExit::Picker),
    ];
    assert_eq!(leads.map(|timing| timing.windup), [0.46, 0.54, 0.48, 0.2, 0.2, 0.2]);
    assert!(leads.iter().all(|timing| timing.reveal == 0.0));
}

#[test]
fn leave_matches_design() {
    let design = [(0.0, 0.0), (0.25, 0.025_121), (0.5, 0.200_965), (0.75, 0.661_375), (1.0, 1.0)];
    for (share, want) in design {
        let got = leave(share);
        assert!((got - want).abs() < SHARE_EPS, "{share}: {got}");
    }
}

#[test]
fn fan_splits_at_pick() {
    for count in COUNTS {
        let slices = placed(count);
        let picked = slices.iter().find(|slice| slice.picked).expect("picked");
        for share in [0.3, 0.6, 0.9] {
            let gone = leave(share);
            let shown = pieces(&posed(LighthouseExit::Home, &slices, share));
            let left = (picked.a1 + 97.0 * DEG) * gone;
            let right = (97.0 * DEG - picked.a1) * gone;
            for piece in &shown {
                assert!(
                    piece.a1 <= picked.a1 - left + ANGLE_EPS
                        || piece.a0 >= picked.a1 + right - ANGLE_EPS,
                    "{count} at {share}: {} to {}",
                    piece.a0 / DEG,
                    piece.a1 / DEG
                );
            }
        }
    }
}

#[test]
fn fan_starts_at_rest() {
    let slices = placed(24);
    let shown = pieces(&posed(LighthouseExit::Home, &slices, 0.0));
    assert_eq!(shown.len(), slices.len());
    for slice in &slices {
        assert!(shown.iter().any(|piece| (piece.a0, piece.a1) == (slice.a0, slice.a1)));
    }
}

#[test]
fn home_never_underlays() {
    for count in COUNTS {
        let slices = placed(count);
        for step in 0..=20 {
            let pose = posed(LighthouseExit::Home, &slices, step as f32 / 20.0);
            assert!(!pose.draws.contains(&Draw::Underlay), "{count} at {step}");
        }
        let end = posed(LighthouseExit::Home, &slices, 1.0);
        assert!(end.draws.is_empty(), "{count}");
        assert_eq!(end.hub.sink, 1.0);
    }
}

#[test]
fn hub_sinks_on_time() {
    let slices = placed(24);
    let sink = |seconds: f32| {
        posed(LighthouseExit::Home, &slices, seconds / HANDOVER.lighthouse.windup).hub.sink
    };
    assert_eq!(sink(0.14), 0.0);
    assert!((sink(0.28) - 0.125).abs() < SHARE_EPS, "{}", sink(0.28));
    assert!(sink(0.421) >= 1.0 - SHARE_EPS, "{}", sink(0.421));
}

#[test]
fn picker_holds_the_fan() {
    let slices = placed(24);
    let rest = posed(LighthouseExit::Picker, &slices, 0.0);
    let late = posed(LighthouseExit::Picker, &slices, 1.0);
    assert_eq!(rest.draws, late.draws);
    assert_eq!(rest.draws.first(), Some(&Draw::Underlay));
    assert_eq!((rest.hub.sink, late.hub.sink), (0.0, 1.0));
    let widest = pieces(&rest).iter().map(|piece| piece.a1).fold(f32::MIN, f32::max);
    assert!(widest >= FAN.half - ANGLE_EPS);
}
