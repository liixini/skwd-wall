use super::super::nest::{RIPPLE, closed, ripple};
use super::{CRESCENTS, Rings, place};

const SCREEN: [f32; 2] = [1280.0, 720.0];

#[test]
fn rest_matches_design() {
    let rings = Rings::new(SCREEN);
    let outer = rings.disc(1.0).expect("outer");
    assert!((outer.radius - 0.42 * 720.0).abs() < 0.01);
    assert!((outer.centre[0] - (0.903 * 1280.0 - 0.78 * outer.radius)).abs() < 0.01);
    let inner = rings.disc(3.0).expect("inner");
    assert!((inner.radius / outer.radius - 0.42).abs() < 1e-4);
}

#[test]
fn ratio_constant() {
    let rings = Rings::new(SCREEN);
    let step = rings.radius(2.0) / rings.radius(1.0);
    assert!((rings.radius(3.0) / rings.radius(2.0) - step).abs() < 1e-5);
}

#[test]
fn step_ends_as_start() {
    for pos in [0.0, 5.0] {
        let placed = place(pos, 24, 0.0, 0.0);
        let depths: Vec<f32> = placed.iter().map(|ring| ring.depth).collect();
        assert_eq!(depths, [1.0, 2.0, 3.0]);
    }
}

#[test]
fn growing_ring_covers() {
    let rings = Rings::new(SCREEN);
    let disc = rings.disc(1e-4).expect("ring");
    let far = [0.0_f32, 0.0];
    let gap = ((far[0] - disc.centre[0]).powi(2) + (far[1] - disc.centre[1]).powi(2)).sqrt();
    assert!(disc.radius > gap);
}

#[test]
fn radius_continuous() {
    let rings = Rings::new(SCREEN);
    let rings_at = CRESCENTS.rings as f32;
    for edge in [1.0, rings_at] {
        let below = rings.radius(edge - 1e-3);
        let above = rings.radius(edge + 1e-3);
        assert!((below - above).abs() / above < 0.01, "{edge}");
    }
    assert!(rings.radius(rings_at + 1.0 - 1e-3) < 1.0);
}

#[test]
fn opening_closes_all() {
    assert!(place(0.0, 24, (CRESCENTS.rings + 1) as f32, 0.0).is_empty());
    assert_eq!(closed(1.0), 0.0);
    assert_eq!(closed(0.0), 1.0);
}

#[test]
fn short_lists_never_repeat() {
    assert!(place(0.0, 1, 0.0, 0.0).is_empty());
    let pair = place(0.0, 2, 0.0, 0.0);
    let slots: Vec<i64> = pair.iter().map(|ring| ring.step.rem_euclid(2)).collect();
    assert!(slots.windows(2).all(|pair| pair[0] != pair[1]));
}

const FROM: [(u32, f32); 4] = [(10, 0.0), (11, 1.0), (12, 2.0), (13, 3.0)];
const TO: [(u32, f32); 4] = [(10, 0.0), (12, 1.0), (14, 2.0), (15, 3.0)];

fn depth_of(map: &[(u32, f32)], store: u32) -> f32 {
    map.iter().find(|(key, _)| *key == store).map(|(_, depth)| *depth).expect("store")
}

#[test]
fn ripple_starts_at_from() {
    let out = ripple(&FROM, &TO, 0.0, CRESCENTS.rings as f32 + 1.0);
    let far = CRESCENTS.rings as f32 + 1.0;
    assert_eq!(depth_of(&out, 12), 2.0);
    assert_eq!(depth_of(&out, 14), far);
    assert_eq!(depth_of(&out, 11), 1.0);
    assert_eq!(depth_of(&out, 13), 3.0);
}

#[test]
fn ripple_lands_on_target() {
    let out = ripple(&FROM, &TO, 1.0, CRESCENTS.rings as f32 + 1.0);
    for (store, depth) in TO {
        assert_eq!(depth_of(&out, store), depth);
    }
    assert_eq!(depth_of(&out, 11), 1.0 - RIPPLE.yields);
    let far = CRESCENTS.rings as f32 + 1.0;
    assert_eq!(depth_of(&out, 13), far - RIPPLE.yields);
}

#[test]
fn leaving_selection_hides() {
    let out = ripple(&FROM, &TO[1..], 0.5, CRESCENTS.rings as f32 + 1.0);
    assert_eq!(depth_of(&out, 10), -RIPPLE.behind);
}

#[test]
fn ripple_never_jumps() {
    let steps = 200;
    let mut last = ripple(&FROM, &TO, 0.0, CRESCENTS.rings as f32 + 1.0);
    for step in 1..=steps {
        let out = ripple(&FROM, &TO, step as f32 / steps as f32, CRESCENTS.rings as f32 + 1.0);
        for (store, depth) in &out {
            assert!((depth - depth_of(&last, *store)).abs() < 0.05, "{store} at {step}");
        }
        last = out;
    }
}
