use iced::widget::tooltip::Position;
use iced::{Rectangle, Size};

use super::inward;

const SCREEN: Size = Size::new(1600.0, 1000.0);

#[test]
fn faces_into_screen() {
    let cases = [
        (Rectangle::new([40.0, 20.0].into(), [900.0, 24.0].into()), Position::Bottom),
        (Rectangle::new([40.0, 950.0].into(), [900.0, 24.0].into()), Position::Top),
        (Rectangle::new([0.0, 100.0].into(), [146.0, 700.0].into()), Position::Right),
        (Rectangle::new([1450.0, 100.0].into(), [146.0, 700.0].into()), Position::Left),
        (Rectangle::new([0.0, 0.0].into(), [24.0, 24.0].into()), Position::Bottom),
    ];
    for (region, side) in cases {
        assert_eq!(inward(region, SCREEN), side, "{region:?}");
    }
}
