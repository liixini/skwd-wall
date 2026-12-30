use super::{Curve, closed, stack};

const CURVE: Curve = Curve { first: 500.0, reach: 1600.0, ratio: 0.62 };

#[test]
fn curve_ends_meet() {
    assert_eq!(CURVE.at(0.0), CURVE.reach);
    assert_eq!(CURVE.at(-1.0), CURVE.reach);
    assert_eq!(CURVE.at(1.0), CURVE.first);
    assert!((CURVE.at(1.0 - 1e-4) - CURVE.first).abs() < 0.5);
    assert!((CURVE.at(1e-4) - CURVE.reach).abs() < 1.0);
}

#[test]
fn curve_falls_geometrically() {
    for depth in [1.0, 2.0, 5.0, 9.0] {
        let step = CURVE.at(depth + 1.0) / CURVE.at(depth);
        assert!((step - CURVE.ratio).abs() < 1e-5, "{depth}");
    }
}

#[test]
fn curve_never_rises() {
    let mut last = f32::MAX;
    for step in 0..=400 {
        let here = CURVE.at(step as f32 / 40.0);
        assert!(here <= last, "{step}");
        last = here;
    }
}

#[test]
fn stack_skips_behind() {
    let steps: Vec<i64> = stack(3, 4, Some(3)).collect();
    assert_eq!(steps, [4, 5, 6]);
    let steps: Vec<i64> = stack(1, 4, Some(0)).collect();
    assert_eq!(steps, [1, 2, 3, 4]);
    assert_eq!(stack(0, 0, None).count(), 0);
}

#[test]
fn closed_eases_out() {
    assert_eq!(closed(0.0), 1.0);
    assert_eq!(closed(1.0), 0.0);
    assert!(closed(0.5) < 0.5);
}
