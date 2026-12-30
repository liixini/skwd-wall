use iced::{Point, Size};

use super::*;
use crate::frontend::ui::bar::model::DIAL;

const EDGES: [LighthouseEdge; 4] =
    [LighthouseEdge::Bottom, LighthouseEdge::Top, LighthouseEdge::Left, LighthouseEdge::Right];
const SCREEN: Size = Size::new(1366.0, 768.0);
const SHORT: &str = "Apply failed: file missing";
const SENTENCE: &str = "Apply failed: the renderer could not open the video because the media capability it needs is missing from this build of the daemon and nothing else can play it";

fn long() -> String {
    [SENTENCE; 3].join(" ")
}

fn hub_of(edge: LighthouseEdge) -> Point {
    let [x, y] = EdgeFrame::new(edge, [SCREEN.width, SCREEN.height]).along(0.0, DIAL.hub_inset);
    Point::new(x, y)
}

#[test]
fn clears_hub() {
    for edge in EDGES {
        let plate = toast_plate(edge, SCREEN, 1.0, SHORT);
        let hub = hub_of(edge);
        let nearest = Point::new(
            hub.x.clamp(plate.rect.x, plate.rect.x + plate.rect.width),
            hub.y.clamp(plate.rect.y, plate.rect.y + plate.rect.height),
        );
        assert!(hub.distance(nearest) >= DIAL.reach(), "{edge:?}");
    }
}

#[test]
fn centred_on_axis() {
    for edge in EDGES {
        let plate = toast_plate(edge, SCREEN, 1.0, SHORT);
        let vertical = matches!(edge, LighthouseEdge::Left | LighthouseEdge::Right);
        let reach = DIAL.reach()
            + TOAST.gap * 2.0
            + span(vertical, TOAST.room, TOAST.nameplate) * 2.0
            + span(vertical, plate.rect.width, plate.rect.height);
        let [dx, dy] = EdgeFrame::new(edge, [SCREEN.width, SCREEN.height]).ray(0.0);
        let hub = hub_of(edge);
        let centre = plate.rect.center();
        assert!((centre.x - (hub.x + dx * reach)).abs() < 0.01, "{edge:?}");
        assert!((centre.y - (hub.y + dy * reach)).abs() < 0.01, "{edge:?}");
    }
}

#[test]
fn plate_height() {
    let plate = toast_plate(LighthouseEdge::Bottom, SCREEN, 1.0, SHORT);
    assert_eq!(plate.lines.len(), 1);
    assert_eq!(plate.rect.height, TOAST.height);
}

#[test]
fn wraps_long() {
    for edge in EDGES {
        let text = long();
        let plate = toast_plate(edge, SCREEN, 1.0, &text);
        assert!(plate.lines.len() > 1, "{edge:?}");
        assert_eq!(plate.lines.join(" "), text);
        assert_eq!(plate.rect.height, TOAST.height + TOAST.line * (plate.lines.len() - 1) as f32);
        let screen = Rectangle::with_size(SCREEN);
        assert!(screen.contains(plate.rect.position()), "{edge:?}");
        let far = Point::new(plate.rect.x + plate.rect.width, plate.rect.y + plate.rect.height);
        assert!(far.x <= SCREEN.width - TOAST.margin, "{edge:?}");
        assert!(far.y <= SCREEN.height, "{edge:?}");
    }
}

#[test]
fn splits_long_word() {
    let word = "x".repeat(400);
    let plate = toast_plate(LighthouseEdge::Bottom, SCREEN, 1.0, &word);
    assert!(plate.lines.len() > 1);
    assert_eq!(plate.lines.concat(), word);
}
