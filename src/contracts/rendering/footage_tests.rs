use std::time::{Duration, Instant};

use paper_geom::{Background, FillMode};

use super::{Canvas, FEED_LAG, Feed, FrameLayout, Span};

#[test]
fn idle_feed_waits() {
    assert_eq!(Feed::default().redraw_at(Instant::now()), None);
}

#[test]
fn redraws_after_next() {
    let now = Instant::now();
    let next = now + Duration::from_millis(30);
    let mut feed = Feed::default();
    feed.route(1, Canvas::Card).next = Some(next);
    assert_eq!(feed.redraw_at(now), Some(next + FEED_LAG));
    assert_eq!(feed.redraw_at(next + FEED_LAG), Some(next + FEED_LAG * 2));
}

#[test]
fn earliest_lane_redraws() {
    let now = Instant::now();
    let soon = now + Duration::from_millis(10);
    let mut feed = Feed::default();
    feed.route(1, Canvas::Card).next = Some(now + Duration::from_millis(30));
    feed.route(2, Canvas::Outgoing).next = Some(soon);
    assert_eq!(feed.redraw_at(now), Some(soon + FEED_LAG));
}

#[test]
fn stop_clears_lane() {
    let mut feed = Feed::default();
    feed.route(7, Canvas::Layer(2));
    feed.route(8, Canvas::Outgoing);
    assert!(!feed.stop(|token| token == 7 || token == 8));
    assert!(feed.stop(|token| token == 8));
    assert!(feed.lane(7).is_none());
    assert!(feed.lane(8).is_some());
}

#[test]
fn route_replaces_canvas() {
    let mut feed = Feed::default();
    feed.route(1, Canvas::Card);
    feed.route(1, Canvas::Outgoing);
    feed.route(2, Canvas::Card);
    feed.route(3, Canvas::Card);
    let lanes: Vec<_> = feed.lanes.iter().map(|lane| (lane.token, lane.canvas)).collect();
    assert_eq!(lanes, [(1, Canvas::Outgoing), (3, Canvas::Card)]);
}

#[test]
fn showed_needs_lane() {
    let shown = paper_control::VideoStart { start_ms: 6_120, anchor_ms: Some(81_000) };
    let mut feed = Feed::default();
    feed.showed(4, Duration::from_micros(6_120_900), 81_000);
    assert_eq!(feed.shown(4), None);
    feed.route(4, Canvas::Card);
    assert_eq!(feed.shown(4), None);
    feed.showed(4, Duration::from_micros(6_120_900), 81_000);
    assert_eq!(feed.shown(4), Some(shown));
    feed.stop(|_| false);
    assert_eq!(feed.shown(4), None);
}

#[test]
fn card_shown_once_drawn() {
    let mut feed = Feed::default();
    feed.route(5, Canvas::Outgoing);
    feed.showed(5, Duration::ZERO, 0);
    feed.route(6, Canvas::Card);
    assert_eq!(feed.card_shown(), None);
    feed.showed(6, Duration::ZERO, 0);
    assert_eq!(feed.card_shown(), Some(6));
}

fn layout(fill: FillMode, size: [u32; 2], span: Option<Span>) -> FrameLayout {
    FrameLayout { size, fill, background: Background::default(), span }
}

#[test]
fn crops_like_compose() {
    let screen = [2560, 1440];
    assert_eq!(layout(FillMode::Stretch, screen, None).crop([3840, 1600]), [0, 0, 3840, 1600]);
    assert_eq!(layout(FillMode::Fill, screen, None).crop([3840, 1600]), [498, 0, 2844, 1600]);
    let side = layout(FillMode::Fill, [1920, 1080], None);
    assert_eq!(side.crop([1080, 1920]), [0, 656, 1080, 608]);
    let span = Span { bounds: (0, 0, 16, 4), output: (8, 0, 8, 4) };
    assert_eq!(layout(FillMode::Span, [8, 4], Some(span)).crop([16, 8]), [8, 2, 8, 4]);
}
