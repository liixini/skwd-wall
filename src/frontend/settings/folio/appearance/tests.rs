use iced::Point;

use super::{EMBLEM, METRICS, divider};

#[test]
fn divider_mirrors_rtl() {
    assert_eq!(
        divider(false, 318.0, 1180.0, 700.0),
        [Point::new(318.0, 0.0), Point::new(318.0, 700.0)]
    );
    assert_eq!(
        divider(true, 318.0, 1180.0, 700.0),
        [Point::new(862.0, 0.0), Point::new(862.0, 700.0)]
    );
}

#[test]
fn emblem_fits() {
    let half = METRICS.emblem / 2.0;
    for (radius, width) in EMBLEM.diamonds {
        assert!(radius + width / 2.0 <= half);
    }
    let [x, y, w, h] = EMBLEM.screen;
    assert!(x >= 0.0 && y >= 0.0 && x + w <= METRICS.emblem && y + h <= METRICS.emblem);
}
