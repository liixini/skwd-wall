#![cfg(test)]

use super::*;

const EPS: f32 = 1e-4;
const VARIANTS: [LighthouseSlices; 2] = [LighthouseSlices::Wide, LighthouseSlices::Even];
const ALL_VARIANTS: [LighthouseSlices; 3] =
    [LighthouseSlices::Wide, LighthouseSlices::Even, LighthouseSlices::Few];
const SMALL: usize = 12;
const LARGE: [usize; 3] = [24, 59, 1000];
const SHIFTS: [f32; 8] = [0.0, 0.1, 0.25, 0.4, 0.5, 0.6, 0.75, 0.9];
const SWEEP: usize = 1000;
const STEP_LIMIT: f32 = 3.0 * DEG;
const WEIGHTED_LIMIT: f32 = 8.0 * DEG;
const SCALE: f32 = 1.5;
const LEVELS: [f32; 4] = [0.0, 0.05, 0.5, 1.0];
const LIVE_LEVELS: [f32; 4] = [0.05, 0.2, 0.6, 1.0];
const FADE_LEVELS: [f32; 2] = [0.3, 1.0];
const OFFSETS: [f32; 3] = [-0.45, 0.0, 0.45];
const LOOP_STEPS: usize = 40;
const GRID: std::ops::RangeInclusive<usize> = 2..=6;
const SWEPT: std::ops::RangeInclusive<usize> = 2..=4;
const ROWS: [(&[f32], f32, usize); 4] = [
    (&[0.629_205_9, 0.458_549_26, 0.124_132_9], 0.6292, 1),
    (&[0.629_205_9, 0.458_549_26, 0.124_132_9], 0.6293, 1),
    (&[0.2, 0.9], 0.0, 0),
    (&[1.0, 0.05], 1.05, 1),
];

fn fan_full(weights: &[f32], scroll: f32, picked: usize, variant: LighthouseSlices) -> Vec<Slice> {
    let total: f32 = weights.iter().sum();
    let live: Vec<_> = (0..weights.len()).filter(|at| weights[*at] > 0.0).collect();
    if live.len() == 1 {
        let only = live[0];
        let a0 = -FAN.half;
        return vec![Slice {
            entry: only,
            turn: 0,
            a0,
            a1: FAN.half,
            focus: 1.0,
            picked: only == picked,
            speed: [0.0; 2],
        }];
    }
    let warp = Warp::new(total, variant);
    let scroll = scroll.rem_euclid(total);
    let far = scroll + total * 0.5;
    let mut kept = Vec::new();
    let mut from = -total;
    for turn in [-1, 0, 1] {
        for (entry, &weight) in weights.iter().enumerate() {
            let (x0, x1) = (from, from + weight);
            from = x1;
            let span = Span { idx: entry, x0, x1, weight };
            if x0 < far && far < x1 {
                let (right, shown) = handover(span, far, total);
                if right {
                    kept.push((entry, turn, x0, x0 + shown * weight));
                }
            } else if x0 < far - total && far - total < x1 {
                let (right, shown) = handover(span, far - total, total);
                if !right {
                    kept.push((entry, turn, x1 - shown * weight, x1));
                }
            } else if x0 >= far - total && x1 <= far {
                kept.push((entry, turn, x0, x1));
            }
        }
    }
    let high = kept.iter().map(|item| item.3).fold(f32::MIN, f32::max);
    let low = kept.iter().map(|item| item.2).fold(f32::MAX, f32::min);
    let right = warp.side(Some(high - scroll));
    let left = warp.side(Some(scroll - low));
    let bend = |side: &Side, away: f32| {
        if away <= side.pivot {
            warp.u * warp.of(away)
        } else {
            side.at + side.unit * (warp.of(away) - warp.of(side.pivot))
        }
    };
    let angle = |x: f32| {
        let away = x - scroll;
        if away >= 0.0 { bend(&right, away) } else { -bend(&left, -away) }
    };
    kept.into_iter()
        .filter(|&(_, _, x0, x1)| x1 > x0)
        .filter_map(|(entry, turn, x0, x1)| {
            let (a0, a1) = (angle(x0), angle(x1));
            if a1 < -FAN.visible || a0 > FAN.visible {
                return None;
            }
            let reach = ((x0 + x1) * 0.5 - scroll) / FAN.sigma;
            Some(Slice {
                entry,
                turn,
                a0,
                a1,
                focus: (-reach * reach).exp(),
                picked: entry == picked,
                speed: [0.0; 2],
            })
        })
        .collect()
}

fn assert_same(got: &[Slice], want: &[Slice], what: &str) {
    let inside = |slices: &[Slice]| -> Vec<Slice> {
        let edge = FAN.visible - EPS;
        slices.iter().copied().filter(|slice| slice.a1 >= -edge && slice.a0 <= edge).collect()
    };
    let (got, want) = (inside(got), inside(want));
    assert_eq!(got.len(), want.len(), "{what}");
    for (new, old) in got.iter().zip(&want) {
        assert_eq!((new.entry, new.turn, new.picked), (old.entry, old.turn, old.picked), "{what}");
        for (left, right) in [(new.a0, old.a0), (new.a1, old.a1), (new.focus, old.focus)] {
            assert!((left - right).abs() < EPS, "{what} {new:?} {old:?}");
        }
    }
}

fn resting(count: usize, picked: usize, variant: LighthouseSlices) -> Vec<Slice> {
    let weights = vec![1.0; count];
    fan(&weights, centre(&weights, picked), picked, variant, &Lens::PLAIN)
}

fn counts() -> impl Iterator<Item = usize> {
    (1..=SMALL).chain(LARGE)
}

fn picks(count: usize) -> Vec<usize> {
    if count <= SMALL { (0..count).collect() } else { vec![0, count / 2, count - 1] }
}

fn each_case(mut check: impl FnMut(&[f32], f32, usize, LighthouseSlices, String)) {
    for variant in ALL_VARIANTS {
        for count in counts() {
            let weights = vec![1.0; count];
            for from in picks(count) {
                for shift in SHIFTS {
                    let picked = if shift > 0.0 { (from + 1) % count } else { from };
                    let scroll = centre(&weights, from) + shift;
                    check(
                        &weights,
                        scroll,
                        picked,
                        variant,
                        format!("{variant:?} {count} {from} {shift}"),
                    );
                }
            }
        }
    }
}

fn shown(slices: &[Slice]) -> Vec<(usize, f32, f32)> {
    let mut spans: Vec<_> = slices
        .iter()
        .map(|slice| (slice.entry, slice.a0.max(-FAN.half), slice.a1.min(FAN.half)))
        .filter(|(_, a0, a1)| a1 - a0 > EPS)
        .collect();
    spans.sort_by(|a, b| a.1.total_cmp(&b.1));
    spans
}

fn grid(levels: &[f32], count: usize) -> Vec<Vec<f32>> {
    let mut rows = vec![Vec::new()];
    for _ in 0..count {
        rows = rows
            .into_iter()
            .flat_map(|row| levels.iter().map(move |level| [row.clone(), vec![*level]].concat()))
            .collect();
    }
    rows.retain(|row| row.iter().any(|weight| *weight > 0.0));
    rows
}

fn under(weights: &[f32], scroll: f32) -> usize {
    let total: f32 = weights.iter().sum();
    let at = scroll.rem_euclid(total);
    let mut origin = 0.0;
    for (entry, weight) in weights.iter().enumerate() {
        if *weight > 0.0 && origin + weight > at {
            return entry;
        }
        origin += weight;
    }
    weights.iter().rposition(|weight| *weight > 0.0).unwrap_or(0)
}

fn each_weighted(mut check: impl FnMut(&[f32], f32, usize, LighthouseSlices, String)) {
    for variant in ALL_VARIANTS {
        for (weights, scroll, picked) in ROWS {
            check(
                weights,
                scroll,
                picked,
                variant,
                format!("{variant:?} row {weights:?} {scroll}"),
            );
        }
        for count in GRID {
            for weights in grid(&LEVELS, count) {
                let total: f32 = weights.iter().sum();
                for step in 0..LOOP_STEPS {
                    let scroll = total * step as f32 / LOOP_STEPS as f32;
                    for picked in [under(&weights, scroll), 0] {
                        check(
                            &weights,
                            scroll,
                            picked,
                            variant,
                            format!("{variant:?} {weights:?} {scroll}"),
                        );
                    }
                }
            }
        }
    }
}

fn assert_covers(slices: &[Slice], what: &str) {
    let mut spans: Vec<_> = slices
        .iter()
        .map(|slice| (slice.a0.max(-FAN.half), slice.a1.min(FAN.half)))
        .filter(|(a0, a1)| a1 > a0)
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(!spans.is_empty(), "empty {what}");
    assert!((spans[0].0 + FAN.half).abs() < EPS, "left edge {what} {spans:?}");
    assert!((spans[spans.len() - 1].1 - FAN.half).abs() < EPS, "right edge {what} {spans:?}");
    for pair in spans.windows(2) {
        assert!((pair[0].1 - pair[1].0).abs() < EPS, "seam {pair:?} {what}");
    }
}

fn assert_tiles(slices: &[Slice], what: &str) {
    let spans = shown(slices);
    assert!((spans[0].1 + FAN.half).abs() < EPS, "left edge {what}");
    assert!((spans[spans.len() - 1].2 - FAN.half).abs() < EPS, "right edge {what}");
    for pair in spans.windows(2) {
        assert!((pair[0].2 - pair[1].1).abs() < EPS, "seam {pair:?} {what}");
    }
}

#[test]
fn picked_slice_centred() {
    for variant in ALL_VARIANTS {
        for count in counts().filter(|count| *count != 2) {
            for picked in picks(count) {
                let slices = resting(count, picked, variant);
                let hit: Vec<_> = slices.iter().filter(|slice| slice.picked).collect();
                assert_eq!(hit.len(), 1, "{count} {picked} {variant:?}");
                assert_eq!(hit[0].entry, picked);
                assert!((hit[0].a0 + hit[0].a1).abs() < EPS, "{count} {picked} {variant:?}");
            }
        }
    }
}

#[test]
fn pair_widens_picked() {
    for variant in ALL_VARIANTS {
        for picked in 0..2 {
            let slices = resting(2, picked, variant);
            let hit = slices.iter().find(|slice| slice.picked).expect("picked");
            assert!((hit.a0 + FAN.half).abs() < EPS, "{variant:?} {hit:?}");
            assert!(hit.a1 > 0.0 && hit.a1 < FAN.half, "{variant:?} {hit:?}");
        }
    }
}

#[test]
fn slices_tile_half_plane() {
    each_case(|weights, scroll, picked, variant, what| {
        assert_tiles(&fan(weights, scroll, picked, variant, &Lens::PLAIN), &what);
    });
    each_weighted(|weights, scroll, picked, variant, what| {
        assert_covers(&fan(weights, scroll, picked, variant, &Lens::PLAIN), &what);
    });
}

#[test]
fn filter_change_tiles() {
    for variant in VARIANTS {
        for count in [5, 24] {
            let mut weights = vec![1.0; count];
            weights[1] = 0.5;
            weights[3] = 0.25;
            weights[count - 1] = 0.7;
            let scroll = centre(&weights, 2) + 0.3;
            assert_tiles(
                &fan(&weights, scroll, 2, variant, &Lens::PLAIN),
                &format!("{variant:?} {count}"),
            );
        }
    }
}

#[test]
fn no_wallpaper_twice() {
    let once = |weights: &[f32], scroll, picked, variant, what: String| {
        let spans = shown(&fan(weights, scroll, picked, variant, &Lens::PLAIN));
        let unique: HashSet<_> = spans.iter().map(|span| span.0).collect();
        assert_eq!(unique.len(), spans.len(), "{what} {spans:?}");
    };
    each_case(once);
    each_weighted(once);
}

#[test]
fn filtering_never_repeats() {
    for variant in ALL_VARIANTS {
        for count in (3..=SMALL).chain(LARGE) {
            let mut weights = vec![1.0; count];
            weights[1] = 0.5;
            weights[count - 1] = 0.3;
            weights[count / 2] = 0.0;
            for shift in SHIFTS {
                let scroll = centre(&weights, 0) + shift;
                let spans = shown(&fan(&weights, scroll, 0, variant, &Lens::PLAIN));
                let unique: HashSet<_> = spans.iter().map(|span| span.0).collect();
                assert_eq!(unique.len(), spans.len(), "{variant:?} {count} {shift} {spans:?}");
            }
        }
    }
}

#[test]
fn few_spreads_evenly() {
    let slices = resting(5, 2, LighthouseSlices::Few);
    let spans = shown(&slices);
    assert_eq!(spans.iter().map(|span| span.0).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    for (idx, span) in spans.iter().enumerate() {
        assert!((span.1 - (-FAN.half + idx as f32 * 36.0 * DEG)).abs() < EPS, "{span:?}");
        assert!((span.2 - span.1 - 36.0 * DEG).abs() < EPS, "{span:?}");
    }
}

fn edges(slices: &[Slice]) -> HashMap<usize, (f32, f32)> {
    slices
        .iter()
        .map(|slice| (slice.entry, (slice.a0.max(-FAN.half), slice.a1.min(FAN.half))))
        .filter(|(_, (a0, a1))| a1 > a0)
        .collect()
}

fn moved(before: &HashMap<usize, (f32, f32)>, now: &HashMap<usize, (f32, f32)>) -> f32 {
    before
        .keys()
        .chain(now.keys())
        .map(|key| match (before.get(key), now.get(key)) {
            (Some(old), Some(new)) => {
                let shift = (old.0 - new.0).abs().max((old.1 - new.1).abs());
                shift.min((old.1 - old.0) + (new.1 - new.0))
            }
            (Some(only), None) | (None, Some(only)) => only.1 - only.0,
            (None, None) => 0.0,
        })
        .fold(0.0, f32::max)
}

fn sweep(weights: &[f32], variant: LighthouseSlices, limit: f32, what: &str) {
    let total: f32 = weights.iter().sum();
    let steps = SWEEP * weights.len();
    let mut last = None;
    for step in 0..=steps {
        let scroll = total * step as f32 / steps as f32;
        let now = edges(&fan(weights, scroll, under(weights, scroll), variant, &Lens::PLAIN));
        if let Some(before) = &last {
            let jump = moved(before, &now);
            assert!(jump < limit, "{what} {variant:?} {weights:?} {step} {jump}");
        }
        last = Some(now);
    }
}

#[test]
fn turn_never_jumps() {
    for variant in ALL_VARIANTS {
        for count in 2..=SMALL {
            sweep(&vec![1.0; count], variant, STEP_LIMIT, "equal");
        }
        for (weights, _, _) in ROWS {
            sweep(weights, variant, WEIGHTED_LIMIT, "row");
        }
        for count in SWEPT {
            for weights in grid(&LIVE_LEVELS, count) {
                sweep(&weights, variant, WEIGHTED_LIMIT, "weighted");
            }
        }
    }
}

#[test]
fn fading_never_jumps() {
    for variant in ALL_VARIANTS {
        for count in SWEPT {
            for base in grid(&FADE_LEVELS, count) {
                for fading in 0..count {
                    for picked in (0..count).filter(|picked| *picked != fading) {
                        for offset in OFFSETS {
                            let mut last = None;
                            for step in 0..=2 * SWEEP {
                                let mut weights = base.clone();
                                let away = (step as f32 - SWEEP as f32).abs() / SWEEP as f32;
                                weights[fading] = base[fading] * away;
                                let scroll = centre(&weights, picked) + offset * base[picked];
                                let slices = fan(&weights, scroll, picked, variant, &Lens::PLAIN);
                                let what = format!("{variant:?} {weights:?} {picked} {offset}");
                                assert_covers(&slices, &what);
                                let now = edges(&slices);
                                if let Some(before) = &last {
                                    let jump = moved(before, &now);
                                    assert!(jump < WEIGHTED_LIMIT, "{what} {step} {jump}");
                                }
                                last = Some(now);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn few_loops_when_many() {
    assert_eq!(resting(24, 4, LighthouseSlices::Few), resting(24, 4, LighthouseSlices::Wide));
}

#[test]
fn top_right_mirror() {
    let screen = [1000.0, 600.0];
    let ray = |edge| EdgeFrame::new(edge, screen).ray(30.0 * DEG);
    assert!(ray(LighthouseEdge::Bottom)[0] > 0.0);
    assert!(ray(LighthouseEdge::Top)[0] < 0.0);
    assert!(ray(LighthouseEdge::Left)[1] > 0.0);
    assert!(ray(LighthouseEdge::Right)[1] < 0.0);
    assert!(ray(LighthouseEdge::Top)[1] > 0.0);
    assert!(ray(LighthouseEdge::Right)[0] < 0.0);
}

#[test]
fn erf_reference_values() {
    for (x, want) in [
        (0.0, 0.0),
        (0.25, 0.276_326_4),
        (0.5, 0.520_499_9),
        (1.0, 0.842_700_8),
        (2.0, 0.995_322_3),
        (-1.0, -0.842_700_8),
    ] {
        assert!((erf(x) - want).abs() < 1e-6, "erf({x})");
    }
}

#[test]
fn presence_finishes() {
    let mut presence = 1.0;
    let mut steps = 0;
    while presence != 0.0 {
        presence = presence_step(presence, 0.0, 1.0 / 120.0);
        steps += 1;
        assert!(steps < 240, "never settles");
    }
    assert_eq!(presence_step(0.4, 0.4, 1.0 / 60.0), 0.4);
}

#[test]
fn merge_keeps_departures() {
    let merged = merge(&roster(&[1, 2, 3, 4]), &[1, 3, 5]);
    let stores: Vec<_> = merged.iter().map(|entry| entry.store).collect();
    let wants: Vec<_> = merged.iter().map(|entry| entry.want).collect();
    assert_eq!(stores, [1, 2, 3, 4, 5]);
    assert_eq!(wants, [1.0, 0.0, 1.0, 0.0, 1.0]);
    assert_eq!(merged[4].presence, 0.0);
    assert_eq!(merged[2].filtered, Some(1));
    assert_eq!(merged[1].filtered, None);
}

#[test]
fn merge_drops_gone() {
    let mut old = merge(&roster(&[1, 2]), &[1]);
    old[1].presence = 0.0;
    let stores: Vec<_> = merge(&old, &[1]).iter().map(|entry| entry.store).collect();
    assert_eq!(stores, [1]);
}

#[test]
fn wedge_hit_shape() {
    let frame = EdgeFrame::new(LighthouseEdge::Bottom, [1000.0, 600.0]);
    let narrow = Wedge {
        frame,
        a0: -10.0 * DEG,
        a1: 10.0 * DEG,
        inner: 0.0,
        reach: f32::MAX,
        bend: Bend::NONE,
    };
    assert!(narrow.contains(500.0, 100.0));
    assert!(!narrow.contains(800.0, 300.0));
    let open = Wedge { frame, a0: -FAN.visible, a1: FAN.visible, ..narrow };
    assert!(open.contains(10.0, 599.0));
    assert!(open.contains(990.0, 599.0));
    let short = Wedge { reach: 50.0, ..narrow };
    assert!(!short.contains(500.0, 100.0));
    let band = Wedge { inner: 200.0, ..narrow };
    assert!(band.contains(500.0, 100.0));
    assert!(!band.contains(500.0, 500.0));
}

#[test]
fn wedge_bounds_clip() {
    let screen = [1000.0, 600.0];
    let frame = EdgeFrame::new(LighthouseEdge::Bottom, screen);
    let narrow = Wedge {
        frame,
        a0: -10.0 * DEG,
        a1: 10.0 * DEG,
        inner: 0.0,
        reach: f32::MAX,
        bend: Bend::NONE,
    };
    let [cx, cy, hw, hh] = narrow.bounds(screen, 0.0).expect("visible");
    assert!((cx - 500.0).abs() < 0.01 && (cy - 300.0).abs() < 0.01);
    assert!((hh - 300.0).abs() < 0.01);
    assert!((hw - 600.0 * (10.0 * DEG).tan()).abs() < 0.01);
    let below = Wedge { frame, a0: 91.0 * DEG, a1: 96.0 * DEG, ..narrow };
    assert_eq!(below.bounds(screen, 0.0), None);
    let [_, cy, hw, hh] = Wedge { inner: 400.0, ..narrow }.bounds(screen, 2.0).expect("band");
    let rim = 600.0 - 400.0 * (10.0 * DEG).cos();
    assert!((cy - rim * 0.5).abs() < 0.01 && (hh - rim * 0.5 - 2.0).abs() < 0.01, "{cy} {hh}");
    assert!((hw - 600.0 * (10.0 * DEG).tan() - 2.0).abs() < 0.01, "{hw}");
    let ray = Wedge { a0: 0.0, a1: 0.0, ..narrow };
    assert!(ray.bounds(screen, 0.0).is_none());
    assert!(ray.bounds(screen, 1.0).is_some());
}

#[test]
fn opening_ends_open() {
    let screen = OPENING.design_frame;
    let start = opening(0.0, screen, 1.0);
    assert_eq!(start.opened, 0.0);
    assert_eq!(start.beam, 1.0);
    assert_eq!(start.reach, CORE_RADIUS);
    let end = opening(1.0, screen, 1.0);
    assert_eq!(end.opened, 1.0);
    assert_eq!(end.beam, 0.0);
    assert!((end.reach - OPENING.reach).abs() < 0.01);
    assert!(end.seams);
}

#[test]
fn opening_starts_on_hub() {
    let start = opening(0.0, OPENING.design_frame, SCALE);
    assert_eq!(start.reach, CORE_RADIUS * SCALE);
    let end = opening(1.0, OPENING.design_frame, SCALE);
    assert!((end.reach - OPENING.reach).abs() < 0.01);
}

#[test]
fn walk_matches_full() {
    each_case(|weights, scroll, picked, variant, what| {
        assert_same(
            &fan(weights, scroll, picked, variant, &Lens::PLAIN),
            &fan_full(weights, scroll, picked, variant),
            &what,
        );
    });
}

#[test]
fn walk_matches_filtering() {
    for variant in ALL_VARIANTS {
        for count in counts().filter(|count| *count >= 5) {
            let mut weights = vec![1.0; count];
            weights[1] = 0.5;
            weights[3] = 0.25;
            weights[count - 1] = 0.7;
            weights[count / 2] = 0.0;
            for picked in [0, 2, count / 2 + 1, count - 1] {
                let scroll = centre(&weights, picked) + 0.3;
                let what = format!("{variant:?} {count} {picked}");
                assert_same(
                    &fan(&weights, scroll, picked, variant, &Lens::PLAIN),
                    &fan_full(&weights, scroll, picked, variant),
                    &what,
                );
            }
        }
    }
}

const EDGES: [LighthouseEdge; 4] =
    [LighthouseEdge::Bottom, LighthouseEdge::Top, LighthouseEdge::Left, LighthouseEdge::Right];
const SCREENS: [[f32; 2]; 5] =
    [[1366.0, 768.0], [2560.0, 1440.0], [3840.0, 2160.0], [1080.0, 1920.0], [3440.0, 1440.0]];
const SCALES: [f32; 2] = [1.0, 1.5];

#[test]
fn reach_covers_corners() {
    for screen in SCREENS {
        for scale in SCALES {
            let reach = opening(1.0, screen, scale).reach;
            for edge in EDGES {
                let frame = EdgeFrame::new(edge, screen);
                assert!(frame.farthest(screen) <= reach, "{edge:?} {screen:?} {scale}");
                let (a0, a1) = (-FAN.visible, FAN.visible);
                let wedge = Wedge { frame, a0, a1, inner: 0.0, reach, bend: Bend::NONE };
                let [sw, sh] = screen;
                for [x, y] in [[0.0, 0.0], [sw, 0.0], [0.0, sh], [sw, sh]] {
                    assert!(wedge.contains(x, y), "{edge:?} {screen:?} {scale} ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn scroll_wraps() {
    for variant in ALL_VARIANTS {
        for count in [2, 3, 7] {
            let weights = vec![1.0; count];
            let total = count as f32;
            for turns in [-3.0, 2.0, 5.0] {
                let scroll = centre(&weights, 1) + 0.3 + turns * total;
                let slices = fan(&weights, scroll, 1, variant, &Lens::PLAIN);
                assert_covers(&slices, &format!("{variant:?} {count} {turns}"));
                assert_same(
                    &slices,
                    &fan(&weights, scroll - turns * total, 1, variant, &Lens::PLAIN),
                    "wrapped",
                );
            }
        }
    }
}

const NARROW: f32 = FAN.arc_min * 0.5;
const CUT: f32 = -0.4;

fn cut(entry: usize, a0: f32, a1: f32) -> Slice {
    Slice { entry, turn: 0, a0, a1, focus: 0.0, picked: false, speed: [0.0; 2] }
}

#[test]
fn placing_tiles() {
    let rows = [
        [cut(0, -FAN.half, CUT), cut(1, CUT, CUT + NARROW), cut(2, CUT + NARROW, FAN.half)],
        [
            cut(0, -FAN.half, NARROW - FAN.half),
            cut(1, NARROW - FAN.half, CUT),
            cut(2, CUT, FAN.half),
        ],
        [
            cut(0, -FAN.half, CUT),
            cut(1, CUT, FAN.half - NARROW),
            cut(2, FAN.half - NARROW, FAN.half),
        ],
    ];
    for (row, slices) in rows.iter().enumerate() {
        let open = place(slices, 1.0, 0.0);
        assert_eq!(open.len(), 2, "row {row}");
        assert!((open[0].a0 + FAN.half).abs() < EPS, "row {row} left");
        assert!((open[1].a1 - FAN.half).abs() < EPS, "row {row} right");
        assert!((open[0].a1 - open[1].a0).abs() < EPS, "row {row} gap");
    }
}

const BENDS: [f32; 2] = [-22.0 * DEG, 22.0 * DEG];
const RINGS: [f32; 2] = [0.0, 100.0];
const PROBE_ANGLES: usize = 40;
const PROBE_RADII: usize = 30;
const PROBE_MARGIN: f32 = 0.5 * DEG;
const BOUND_SLACK: f32 = 1.0;

#[test]
fn bent_wedge_contains() {
    let screen = SCREENS[0];
    for edge in EDGES {
        let frame = EdgeFrame::new(edge, screen);
        for angle in BENDS {
            for inner in RINGS {
                let bend = Bend { angle, span: frame.farthest(screen) };
                let wedge =
                    Wedge { frame, a0: -10.0 * DEG, a1: 20.0 * DEG, reach: 1200.0, inner, bend };
                for step in 0..PROBE_RADII {
                    let radius = 20.0 + step as f32 * 40.0;
                    let shift = bend.at(radius);
                    for at in 0..PROBE_ANGLES {
                        let ray = (at as f32 / PROBE_ANGLES as f32 - 0.5) * 120.0 * DEG;
                        let [x, y] = frame.along(ray, radius);
                        let off = (ray - shift - wedge.a0).min(wedge.a1 - ray + shift);
                        let near = off.abs() < PROBE_MARGIN
                            || (radius - inner).abs() < 1.0
                            || (radius - wedge.reach).abs() < 1.0;
                        if near {
                            continue;
                        }
                        let want = off > 0.0 && radius > inner && radius < wedge.reach;
                        assert_eq!(
                            wedge.contains(x, y),
                            want,
                            "{edge:?} {angle} {inner} {radius} {ray}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn bent_wedge_bounds() {
    let screen = SCREENS[0];
    for edge in EDGES {
        let frame = EdgeFrame::new(edge, screen);
        for angle in BENDS {
            for inner in RINGS {
                let bend = Bend { angle, span: frame.farthest(screen) };
                let wedge =
                    Wedge { frame, a0: -10.0 * DEG, a1: 20.0 * DEG, reach: 1700.0, inner, bend };
                let [cx, cy, hw, hh] = wedge.bounds(screen, 0.0).expect("visible");
                for x in (0..screen[0] as usize).step_by(10) {
                    for y in (0..screen[1] as usize).step_by(10) {
                        let (x, y) = (x as f32, y as f32);
                        if wedge.contains(x, y) {
                            let inside = (x - cx).abs() <= hw + BOUND_SLACK
                                && (y - cy).abs() <= hh + BOUND_SLACK;
                            assert!(inside, "{edge:?} {angle} {inner} ({x}, {y})");
                        }
                    }
                }
            }
        }
    }
}
