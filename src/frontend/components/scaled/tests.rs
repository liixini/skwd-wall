use iced::{Point, Rectangle, Size};

use super::placed;

#[test]
fn origin_stays_put() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let moved = Point::new(40.0, 20.0) * placed(bounds, 0.5);
    assert_eq!(moved, Point::new(40.0, 20.0));
}

#[test]
fn far_corner_shrinks() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let moved = Point::new(1040.0, 620.0) * placed(bounds, 0.5);
    assert_eq!(moved, Point::new(540.0, 320.0));
}

#[test]
fn pointer_maps_inward() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let at = super::inward(bounds, 0.5, Point::new(540.0, 320.0));
    assert_eq!(at, Point::new(1040.0, 620.0));
    assert_eq!(at * placed(bounds, 0.5), Point::new(540.0, 320.0));
}

#[test]
fn outside_hides_pointer() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let cursor = iced::mouse::Cursor::Available(Point::new(5.0, 5.0));
    assert_eq!(super::seen(bounds, 0.5, cursor), iced::mouse::Cursor::Unavailable);
}

#[test]
fn overlay_pointer_reaches() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let cursor = iced::mouse::Cursor::Available(Point::new(5.0, 5.0));
    let reached = super::reached(bounds, 0.5, cursor);
    assert_eq!(reached, iced::mouse::Cursor::Available(Point::new(-30.0, -10.0)));
}

#[test]
fn clip_follows_zoom() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let clip = Rectangle::new(Point::new(100.0, 100.0), Size::new(200.0, 100.0));
    let shown = super::shown(bounds, 0.5, Some(clip), &bounds);
    assert_eq!(shown, Some(Rectangle::new(Point::new(90.0, 70.0), Size::new(100.0, 50.0))));
}

#[test]
fn unclipped_shows_bounds() {
    let bounds = Rectangle::new(Point::new(40.0, 20.0), Size::new(500.0, 300.0));
    let viewport = Rectangle::new(Point::ORIGIN, Size::new(300.0, 200.0));
    let shown = super::shown(bounds, 0.5, None, &viewport);
    assert_eq!(shown, bounds.intersection(&viewport));
}
