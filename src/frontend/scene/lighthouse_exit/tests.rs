#![cfg(test)]

use super::*;
use crate::contracts::picker::LighthouseSlices;
use crate::frontend::scene::lighthouse::{Lens, centre, fan, place};

const TAKES: [LighthouseExit; 3] =
    [LighthouseExit::Lamp, LighthouseExit::Louvre, LighthouseExit::Tumblers];
const COUNTS: [usize; 7] = [1, 2, 3, 5, 8, 24, 59];
const STEPS: usize = 24;
const RADII: [f32; 5] = [40.0, 230.0, 420.0, 700.0, 960.0];
const ANGLE_STEP: f32 = 0.5 * DEG;
const EDGE_MARGIN: f32 = 0.25 * DEG;

fn placed(count: usize, picked: usize, variant: LighthouseSlices) -> Vec<Placed> {
    let weights = vec![1.0; count];
    place(&fan(&weights, centre(&weights, picked), picked, variant, &Lens::PLAIN), 1.0, 0.0)
}

fn room() -> Room {
    Room { reach: 1700.0, far: 640.0_f32.hypot(720.0), hub: 216.0, half_edge: 640.0, seam: 2.5 }
}

fn pieces(pose: &Pose) -> impl Iterator<Item = &Piece> {
    pose.draws.iter().filter_map(|draw| match draw {
        Draw::Piece(piece) => Some(piece),
        Draw::Underlay | Draw::Cut(_) => None,
    })
}

fn holds(piece: &Piece, angle: f32, radius: f32) -> bool {
    (piece.a0..=piece.a1).contains(&angle) && (piece.inner..=piece.reach).contains(&radius)
}

fn entry_at(pose: &Pose, angle: f32, radius: f32) -> Option<usize> {
    pieces(pose)
        .filter(|piece| piece.picture && holds(piece, angle, radius))
        .last()
        .map(|piece| piece.entry)
}

fn angles() -> impl Iterator<Item = f32> {
    let span = 2.0 * (FAN.half - EDGE_MARGIN);
    let steps = (span / ANGLE_STEP) as usize;
    (0..=steps).map(move |step| -FAN.half + EDGE_MARGIN + step as f32 * ANGLE_STEP)
}

fn cases(mut check: impl FnMut(LighthouseExit, &[Placed], String)) {
    for take in TAKES {
        for variant in [LighthouseSlices::Wide, LighthouseSlices::Even] {
            for count in COUNTS {
                for picked in [0, count / 2] {
                    let fan = placed(count, picked, variant);
                    check(take, &fan, format!("{take:?} {variant:?} {count} {picked}"));
                }
            }
        }
    }
}

fn clock(windup: f32, reveal: f32, revealing: bool) -> Clock {
    Clock { windup, reveal, revealing }
}

#[test]
fn windup_covers_screen() {
    cases(|take, fan, what| {
        for step in 0..=STEPS {
            let windup = step as f32 / STEPS as f32;
            let pose = pose(take, clock(windup, 0.0, false), fan, &room());
            assert_eq!(pose.draws.first(), Some(&Draw::Underlay), "{what}");
            for radius in RADII {
                for angle in angles() {
                    let hit = entry_at(&pose, angle, radius);
                    assert!(hit.is_some(), "{what} w {windup} at {}° r {radius}", angle / DEG);
                }
            }
        }
    });
}

#[test]
fn rest_matches_fan() {
    cases(|take, fan, what| {
        let pose = pose(take, clock(0.0, 0.0, false), fan, &room());
        for radius in RADII {
            for angle in angles() {
                let want = fan.iter().find(|slice| (slice.a0..slice.a1).contains(&angle));
                let near = |slice: &&Placed| (angle - slice.a0).min(slice.a1 - angle) < ANGLE_STEP;
                if want.is_none_or(|slice| near(&slice)) {
                    continue;
                }
                let got = entry_at(&pose, angle, radius);
                assert_eq!(
                    got,
                    want.map(|slice| slice.entry),
                    "{what} {}° r {radius}",
                    angle / DEG
                );
            }
        }
        assert_eq!(Hub { counter: false, ..pose.hub }, Hub::REST, "{what}");
    });
}

#[test]
fn picked_leaves_on_reveal() {
    cases(|take, fan, what| {
        let Some(picked) = fan.iter().find(|slice| slice.picked).filter(|_| fan.len() > 2) else {
            return;
        };
        let twins = fan.iter().filter(|slice| slice.entry == picked.entry).count();
        if twins > 1 {
            return;
        }
        let pose = pose(take, clock(1.0, 0.0, true), fan, &room());
        assert!(!pose.draws.contains(&Draw::Underlay), "{what}");
        let shown = pieces(&pose).any(|piece| {
            piece.picture
                && piece.entry == picked.entry
                && piece.a1 > -FAN.half
                && piece.a0 < FAN.half
        });
        assert!(!shown, "{what}");
    });
}

#[test]
fn reveal_leaves_nothing() {
    cases(|take, fan, what| {
        let pose = pose(take, clock(1.0, 1.0, true), fan, &room());
        let left = pieces(&pose).find(|piece| {
            let inked = piece.picture || piece.alpha > 0.0;
            let open = piece.reach > piece.inner && piece.a1 > piece.a0;
            inked && open && piece.a1 > -FAN.half && piece.a0 < FAN.half
        });
        assert_eq!(left, None, "{what}");
        assert_eq!((pose.hub.rings, pose.hub.sink, pose.hub.ink), (0.0, 1.0, 0.0), "{what}");
    });
}

#[test]
fn timings_follow_design() {
    let table = [
        (LighthouseExit::Lamp, 0.32, 1.05),
        (LighthouseExit::Louvre, 0.3, 1.25),
        (LighthouseExit::Tumblers, 0.42, 1.2),
    ];
    for (take, windup, reveal) in table {
        let timing = timing(take);
        assert_eq!((timing.windup, timing.reveal), (windup, reveal), "{take:?}");
    }
}

#[test]
fn lamp_winds_back() {
    let fan = placed(24, 0, LighthouseSlices::Wide);
    let rest = pose(LighthouseExit::Lamp, clock(0.0, 0.0, false), &fan, &room());
    let wound = pose(LighthouseExit::Lamp, clock(1.0, 0.0, false), &fan, &room());
    let first = |pose: &Pose| pieces(pose).find(|piece| piece.picture).map(|piece| piece.a0);
    let turned = first(&wound).zip(first(&rest)).map(|(wound, rest)| wound - rest);
    assert!(turned.is_some_and(|turn| (turn - LAMP.wind_back).abs() < 1e-5), "{turned:?}");
    assert!((wound.hub.aim - LAMP.wind_back).abs() < 1e-5);
}

#[test]
fn lamp_trail_glows() {
    let fan = placed(24, 0, LighthouseSlices::Wide);
    let glow = |reveal: f32| {
        let pose = pose(LighthouseExit::Lamp, clock(1.0, reveal, true), &fan, &room());
        pieces(&pose)
            .find(|piece| !piece.picture && piece.seams == [true, false])
            .map(|piece| piece.alpha)
    };
    assert_eq!(glow(0.0), None);
    assert!(glow(0.3).is_some_and(|alpha| alpha > 0.5));
    assert_eq!(glow(0.95), None);
}

fn cut_spans(pose: &Pose) -> Vec<(f32, f32)> {
    pose.draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Cut(cut) => Some((cut.radius, cut.a1 - cut.a0)),
            Draw::Underlay | Draw::Piece(_) => None,
        })
        .collect()
}

#[test]
fn tumbler_cuts_outer_first() {
    let fan = placed(24, 0, LighthouseSlices::Wide);
    let early = pose(LighthouseExit::Tumblers, clock(0.1, 0.0, false), &fan, &room());
    let spans = cut_spans(&early);
    assert!(!spans.is_empty() && spans.len() < TUMBLERS.bands - 1, "{spans:?}");
    let outer = spans.iter().map(|span| span.0).fold(0.0, f32::max);
    let longest =
        spans.iter().fold((0.0, 0.0), |best, span| if span.1 > best.1 { *span } else { best });
    assert_eq!(longest.0, outer);
    let wound = pose(LighthouseExit::Tumblers, clock(1.0, 0.0, false), &fan, &room());
    assert_eq!(cut_spans(&wound).len(), TUMBLERS.bands - 1);
}

#[test]
fn tumbler_bands_click() {
    let held = bands(clock(1.0, 0.0, false), &room());
    for (at, band) in held.iter().enumerate() {
        let sign = if at % 2 == 1 { 1.0 } else { -1.0 };
        assert!((band.turn - sign * TUMBLERS.click).abs() < 1e-5, "{at} {}", band.turn);
        assert_eq!(band.thin, 1.0);
    }
    assert_eq!(held[0].r0, 0.0);
    assert!(held[TUMBLERS.bands - 1].r1 >= room().far);
    let shot =
        bands(clock(1.0, 0.0, false), &room()).iter().map(|band| band.r1).collect::<Vec<_>>();
    assert!(shot.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn tumblers_release_outer_first() {
    let list = bands(clock(1.0, 0.2, true), &room());
    let thin: Vec<f32> = list.iter().map(|band| band.thin).collect();
    assert!(thin.windows(2).all(|pair| pair[0] >= pair[1]), "{thin:?}");
    assert!(thin[TUMBLERS.bands - 1] < 1.0 && thin[0] == 1.0, "{thin:?}");
    assert!(bands(clock(1.0, 1.0, true), &room()).iter().all(|band| band.thin == 0.0));
}

#[test]
fn tumbler_bands_overlap_held() {
    let fan = placed(24, 0, LighthouseSlices::Wide);
    let reach = |revealing: bool| {
        let pose = pose(LighthouseExit::Tumblers, clock(1.0, 0.0, revealing), &fan, &room());
        let band = pieces(&pose).find(|piece| piece.inner == 0.0).map(|piece| piece.reach);
        band.zip(bands(clock(1.0, 0.0, revealing), &room()).first().map(|band| band.r1))
    };
    assert_eq!(reach(false).map(|(piece, band)| piece - band), Some(TUMBLERS.overlap));
    assert_eq!(reach(true).map(|(piece, band)| piece - band), Some(0.0));
}

fn louvre(windup: f32, reveal: f32, revealing: bool) -> (Vec<Placed>, Pose) {
    let fan = placed(24, 0, LighthouseSlices::Wide);
    let pose = pose(LighthouseExit::Louvre, clock(windup, reveal, revealing), &fan, &room());
    (fan, pose)
}

fn halves(pose: &Pose) -> impl Iterator<Item = &Piece> {
    pieces(pose).filter(|piece| piece.squeeze.is_some())
}

#[test]
fn louvre_bank_eases_back() {
    let (fan, pose) = louvre(1.0, 0.0, false);
    let squeeze = |side: f32| lean(LOUVRE.wound_tilt, side) / lean(LOUVRE.rest_tilt, side);
    for piece in halves(&pose) {
        let Some(Squeeze { ray, scale }) = piece.squeeze else { continue };
        let mid = |slice: &&Placed| ((slice.a0 + slice.a1) * 0.5 - ray).abs() < 1e-6;
        let Some(slice) = fan.iter().find(mid) else { continue };
        if piece.a1 == ray {
            assert!((scale - squeeze(-1.0)).abs() < 1e-5 && piece.a0 < slice.a0, "{piece:?}");
            assert!(!piece.seams[1]);
        } else {
            assert!((scale - squeeze(1.0)).abs() < 1e-5 && piece.a1 < slice.a1, "{piece:?}");
            assert!((piece.a0 - (ray - LOUVRE.join)).abs() < 1e-6);
        }
        assert_eq!(piece.rib, Some(room().seam));
    }
}

#[test]
fn louvre_far_halves_first() {
    let (_, pose) = louvre(1.0, 0.3, true);
    let far: Vec<bool> = halves(&pose)
        .map(|piece| piece.squeeze.is_some_and(|squeeze| piece.a1 == squeeze.ray))
        .collect();
    let first_near = far.iter().position(|far| !far).expect("near halves");
    assert!(first_near > 0 && far[first_near..].iter().all(|far| !far), "{far:?}");
}

#[test]
fn louvre_shades_turning() {
    let rest = louvre(0.0, 0.0, false).1;
    let dims = |pose: &Pose| halves(pose).map(|piece| piece.dim).fold(0.0, f32::max);
    assert!(dims(&rest) <= FAN.dim);
    let turned = louvre(1.0, 0.5, true).1;
    let tilt = lerp(LOUVRE.wound_tilt, LOUVRE.edge_on, smoothstep(0.5 / LOUVRE.turn_to));
    let shade = LOUVRE.shade * (1.0 - tilt.cos() / LOUVRE.rest_tilt.cos());
    let darkest = halves(&turned).map(|piece| piece.dim).fold(f32::MAX, f32::min);
    assert!((darkest - shade).abs() < 1e-4, "{darkest} {shade}");
}

#[test]
fn louvre_leaves_ribs() {
    let (_, pose) = louvre(1.0, 0.75, true);
    assert_eq!(halves(&pose).count(), 0);
    let ribs: Vec<&Piece> =
        pieces(&pose).filter(|piece| !piece.picture && piece.a0 == piece.a1).collect();
    assert!(!ribs.is_empty());
    let reach = room().far * LOUVRE.reach_pad * (1.0 - ease_in_out_cubic(LOUVRE.ribs.at(0.75)));
    for rib in ribs {
        assert_eq!(rib.rib, Some(LOUVRE.rib));
        assert!((rib.reach - reach).abs() < 1e-3);
    }
}

#[test]
fn louvre_picked_rib() {
    let (_, pose) = louvre(1.0, 0.2, true);
    let picked = pieces(&pose).find(|piece| piece.accent > 0.0).expect("picked");
    let turned = lerp(room().seam, LOUVRE.rib, smoothstep(0.2 / LOUVRE.turn_to));
    assert_eq!(picked.rib, Some(turned));
    assert!(halves(&pose).all(|piece| piece.rib == picked.rib));
}
