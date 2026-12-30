use crate::frontend::scene::layout::sheared_contains;

use super::{BIAS, BiasOrigin, Lines, closing, ratio};

const SCREEN: [f32; 2] = [1280.0, 720.0];
const LINE: [f32; 2] = [0.882_947_6, 0.469_471_57];

fn lines() -> Lines {
    Lines::new(SCREEN, ratio(0), BiasOrigin::BottomRight)
}

fn distance(lines: &Lines, [x, y]: [f32; 2]) -> f32 {
    let [sin, cos] = LINE;
    -(x - lines.corner[0]) * sin - (y - lines.corner[1]) * cos
}

#[test]
fn rest_matches_design() {
    let lines = lines();
    assert!((lines.corner[0] - 1_283.531_8).abs() < 1e-2);
    assert!((lines.corner[1] - 721.877_9).abs() < 1e-2);
    let first = lines.line(1.0, 1.0);
    assert!((first - (4.0 + 0.36 * (1472.217 - 4.0))).abs() < 0.1, "{first}");
    assert!((lines.line(2.0, 1.0) / first - 0.62).abs() < 1e-4);
}

#[test]
fn zoom_ratios() {
    assert_eq!([ratio(-2), ratio(-1), ratio(0), ratio(1)], BIAS.ratios);
    assert_eq!(ratio(-5), BIAS.ratios[0]);
    assert_eq!(ratio(4), BIAS.ratios[3]);
}

fn bands(lines: &Lines) -> usize {
    (1..64).take_while(|&depth| !lines.ends(lines.line(depth as f32, 1.0), true)).count()
}

#[test]
fn band_counts() {
    assert_eq!(bands(&Lines::new(SCREEN, ratio(0), BiasOrigin::BottomRight)), 7);
    assert_eq!(bands(&Lines::new(SCREEN, ratio(-2), BiasOrigin::BottomRight)), 10);
    assert!(bands(&Lines::new(SCREEN, ratio(1), BiasOrigin::BottomRight)) < 7);
}

#[test]
fn ramp_is_continuous() {
    let lines = lines();
    let floor = BIAS.floor * SCREEN[1] / BIAS.design_height;
    assert_eq!(lines.ramp(floor), 0.0);
    assert!((lines.ramp(2.0 * floor) - 2.0 * floor).abs() < 1e-3);
    let steps: Vec<f32> =
        (0..=400).map(|step| lines.ramp(floor * (1.0 + step as f32 / 200.0))).collect();
    assert!(steps.windows(2).all(|pair| pair[1] >= pair[0] && pair[1] - pair[0] < floor * 0.03));
}

#[test]
fn slant_hugs_line() {
    let lines = lines();
    let at = lines.line(1.0, 1.0);
    let slant = lines.slant(at);
    let [cx, cy, hw, hh] = slant.rect;
    let edge = at + lines.seam * 0.5;
    for y in [0.0, 360.0, 720.0] {
        let [sin, cos] = LINE;
        let x = lines.corner[0] - (edge + cos * (y - lines.corner[1])) / sin;
        assert!((distance(&lines, [x, y]) - edge).abs() < 1e-2);
        let inside = |x: f32| sheared_contains(cx, cy, hw, hh, slant.skew, 0.0, x, y);
        assert!(inside(x + 1.0), "{y}");
        assert!(!inside(x - 1.0), "{y}");
        assert!(inside(SCREEN[0]), "{y}");
    }
}

#[test]
fn seam_reads_perpendicular() {
    let lines = lines();
    assert!((lines.border() * LINE[0] - lines.seam).abs() < 1e-4);
}

#[test]
fn covers_whole_screen() {
    let lines = lines();
    assert!(lines.covers(lines.line(0.0, 1.0)));
    assert!(!lines.covers(lines.line(1.0, 1.0)));
    assert!(lines.ends(lines.line(1.0, 0.0), false));
}

#[test]
fn list_close_shape() {
    assert_eq!(closing(-0.1), 0.0);
    assert_eq!(closing(0.0), 0.0);
    assert_eq!(closing(BIAS.list_close), 1.0);
    assert_eq!(closing(BIAS.list_close + BIAS.list_hold * 0.5), 1.0);
    assert_eq!(closing(BIAS.list_close + BIAS.list_hold + BIAS.list_open), 0.0);
}

const CORNERS: [(BiasOrigin, [f32; 2]); 4] = [
    (BiasOrigin::BottomRight, [1280.0, 720.0]),
    (BiasOrigin::BottomLeft, [0.0, 720.0]),
    (BiasOrigin::TopLeft, [0.0, 0.0]),
    (BiasOrigin::TopRight, [1280.0, 0.0]),
];

fn along(lines: &Lines, [x, y]: [f32; 2]) -> f32 {
    (x - lines.corner[0]) * lines.normal[0] + (y - lines.corner[1]) * lines.normal[1]
}

#[test]
fn corners_mirror() {
    let held = lines();
    for (corner, near) in CORNERS {
        let lines = Lines::new(SCREEN, ratio(0), corner);
        assert!((along(&lines, near) - held.out).abs() < 1e-3, "{corner:?}");
        assert!((lines.line(1.0, 1.0) - held.line(1.0, 1.0)).abs() < 1e-3, "{corner:?}");
        let far = [SCREEN[0] - near[0], SCREEN[1] - near[1]];
        assert!((along(&lines, far) - (lines.full - lines.seam)).abs() < 1e-2, "{corner:?}");
    }
}

#[test]
fn corner_bands_hug() {
    for (corner, near) in CORNERS {
        let lines = Lines::new(SCREEN, ratio(0), corner);
        let slant = lines.slant(lines.line(1.0, 1.0));
        let [cx, cy, hw, hh] = slant.rect;
        let inside = |[x, y]: [f32; 2]| sheared_contains(cx, cy, hw, hh, slant.skew, 0.0, x, y);
        let far = [SCREEN[0] - near[0], SCREEN[1] - near[1]];
        assert!(inside([near[0].clamp(1.0, 1279.0), near[1].clamp(1.0, 719.0)]), "{corner:?}");
        assert!(!inside([far[0].clamp(1.0, 1279.0), far[1].clamp(1.0, 719.0)]), "{corner:?}");
        let edge = lines.line(1.0, 1.0) + lines.seam * 0.5;
        for y in [10.0, 360.0, 710.0] {
            let [nx, ny] = lines.normal;
            let x = lines.corner[0] + (edge - ny * (y - lines.corner[1])) / nx;
            let toward = -lines.normal[0].signum();
            assert!(inside([x + toward, y]), "{corner:?} {y}");
            assert!(!inside([x - toward, y]), "{corner:?} {y}");
        }
    }
}

const SIDES: [(BiasOrigin, [f32; 2], f32); 4] = [
    (BiasOrigin::Right, [1279.0, 360.0], 1280.0),
    (BiasOrigin::Left, [1.0, 360.0], 1280.0),
    (BiasOrigin::Top, [640.0, 1.0], 720.0),
    (BiasOrigin::Bottom, [640.0, 719.0], 720.0),
];

#[test]
fn sides_run_straight() {
    for (side, near, span) in SIDES {
        let lines = Lines::new(SCREEN, ratio(0), side);
        let out = BIAS.out;
        let first = out + BIAS.first * (span + out - out);
        assert!((lines.line(1.0, 1.0) - first).abs() < 1e-2, "{side:?}");
        assert!((lines.border() - lines.seam).abs() < 1e-6, "{side:?}");
        let slant = lines.slant(lines.line(1.0, 1.0));
        assert_eq!(slant.skew, 0.0, "{side:?}");
        let [cx, cy, hw, hh] = slant.rect;
        let inside = |[x, y]: [f32; 2]| sheared_contains(cx, cy, hw, hh, 0.0, 0.0, x, y);
        let far = [SCREEN[0] - near[0], SCREEN[1] - near[1]];
        assert!(inside(near), "{side:?}");
        assert!(!inside(far), "{side:?}");
        let edge = lines.line(1.0, 1.0) + lines.seam * 0.5;
        assert!((along(&lines, lines.point(edge)) - edge).abs() < 1e-3, "{side:?}");
    }
}

#[test]
fn side_band_counts() {
    assert_eq!(bands(&Lines::new(SCREEN, ratio(0), BiasOrigin::Right)), 7);
    assert_eq!(bands(&Lines::new(SCREEN, ratio(0), BiasOrigin::Top)), 5);
    assert_eq!(bands(&Lines::new(SCREEN, ratio(-2), BiasOrigin::Right)), 9);
}
