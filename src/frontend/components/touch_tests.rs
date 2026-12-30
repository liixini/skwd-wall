use std::time::Instant;

use iced::{Event, Point, Rectangle, Size, mouse, touch, window};

use super::{Gesture, LONG_PRESS, TAP_SLOP, Touch};

const AREA: Rectangle = Rectangle { x: 0.0, y: 0.0, width: 400.0, height: 300.0 };
const START: Point = Point::new(100.0, 100.0);

fn press(id: u64, position: Point) -> Event {
    Event::Touch(touch::Event::FingerPressed { id: touch::Finger(id), position })
}

fn moved(id: u64, position: Point) -> Event {
    Event::Touch(touch::Event::FingerMoved { id: touch::Finger(id), position })
}

fn lifted(id: u64, position: Point) -> Event {
    Event::Touch(touch::Event::FingerLifted { id: touch::Finger(id), position })
}

fn lost(id: u64, position: Point) -> Event {
    Event::Touch(touch::Event::FingerLost { id: touch::Finger(id), position })
}

fn redraw(at: Instant) -> Event {
    Event::Window(window::Event::RedrawRequested(at))
}

fn run(touch: &mut Touch, events: &[Event]) -> Vec<Gesture> {
    events.iter().filter_map(|event| touch.gesture(event, AREA)).collect()
}

#[test]
fn tap_on_lift() {
    let mut touch = Touch::default();
    assert_eq!(run(&mut touch, &[press(0, START)]), []);
    assert_eq!(run(&mut touch, &[lifted(0, START)]), [Gesture::Tap]);
}

#[test]
fn slop_keeps_tap() {
    let nudge = Point::new(START.x + TAP_SLOP * 0.5, START.y);
    let mut touch = Touch::default();
    let gestures = run(&mut touch, &[press(0, START), moved(0, nudge), lifted(0, nudge)]);
    assert_eq!(gestures, [Gesture::Tap]);
}

#[test]
fn swipe_never_taps() {
    let far = Point::new(START.x - TAP_SLOP * 2.0, START.y);
    let further = Point::new(far.x - TAP_SLOP, START.y);
    let mut touch = Touch::default();
    let gestures =
        run(&mut touch, &[press(0, START), moved(0, far), moved(0, further), lifted(0, further)]);
    assert_eq!(
        gestures,
        [
            Gesture::Pan { from: START, to: far, start: true },
            Gesture::Pan { from: far, to: further, start: false },
            Gesture::Lift,
        ]
    );
}

#[test]
fn hold_replaces_tap() {
    let mut touch = Touch::default();
    run(&mut touch, &[press(0, START)]);
    let due = touch.deadline().expect("long press deadline");
    assert_eq!(run(&mut touch, &[redraw(due.checked_sub(LONG_PRESS / 2).expect("earlier"))]), []);
    assert_eq!(run(&mut touch, &[redraw(due)]), [Gesture::Hold]);
    assert_eq!(touch.deadline(), None);
    assert_eq!(run(&mut touch, &[lifted(0, START)]), []);
}

#[test]
fn second_finger_cancels() {
    let other = Point::new(200.0, 200.0);
    let mut touch = Touch::default();
    let gestures = run(&mut touch, &[press(0, START), press(1, other), lifted(1, other)]);
    assert_eq!(gestures, []);
    assert_eq!(run(&mut touch, &[lifted(0, START)]), []);
}

#[test]
fn second_finger_ends_pan() {
    let far = Point::new(START.x, START.y + TAP_SLOP * 3.0);
    let mut touch = Touch::default();
    run(&mut touch, &[press(0, START), moved(0, far)]);
    assert_eq!(run(&mut touch, &[press(1, START)]), [Gesture::Lift]);
    assert_eq!(run(&mut touch, &[moved(0, START), lifted(0, START)]), []);
}

#[test]
fn outside_press_ignored() {
    let outside = Point::new(AREA.width + 10.0, START.y);
    let mut touch = Touch::default();
    assert_eq!(run(&mut touch, &[press(0, outside), lifted(0, outside)]), []);
}

#[test]
fn gestures_become_mouse() {
    let _guard = crate::frontend::components::wheel_test_guard();
    let to = Point::new(START.x - 30.0, START.y + 5.0);
    let cases = [
        (Gesture::Tap, mouse::Event::ButtonPressed(mouse::Button::Left)),
        (Gesture::Hold, mouse::Event::ButtonPressed(mouse::Button::Right)),
        (
            Gesture::Pan { from: START, to, start: true },
            mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: -30.0, y: 5.0 } },
        ),
        (
            Gesture::Lift,
            mouse::Event::WheelScrolled { delta: crate::frontend::components::FINGER_LIFT },
        ),
    ];
    for (gesture, expected) in cases {
        assert_eq!(gesture.mouse(), Event::Mouse(expected), "{gesture:?}");
    }
}

#[test]
fn press_waits_for_hold() {
    let (down, up) = (press(0, START), lifted(0, START));
    let mut touch = Touch::default();
    assert!(touch.mouse::<()>(&down, AREA).is_err(), "wake requested");
    let tapped = touch.mouse::<()>(&up, AREA).expect("tap");
    assert_eq!(*tapped, Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)));
}

#[test]
fn pointer_drags_primary() {
    let far = Point::new(300.0, 120.0);
    let mut touch = Touch::default();
    let steps = [press(0, START), press(1, far), moved(1, far), moved(0, far), lifted(1, far)];
    let mapped: Vec<Event> =
        steps.iter().map(|event| touch.pointer(event, AREA).into_owned()).collect();
    assert_eq!(
        mapped,
        [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            press(1, far),
            moved(1, far),
            Event::Mouse(mouse::Event::CursorMoved { position: far }),
            lifted(1, far),
        ]
    );
    let released = touch.pointer(&lifted(0, far), AREA).into_owned();
    assert_eq!(released, Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)));
}

#[test]
fn split_follows_contact() {
    let list = Rectangle::new(Point::ORIGIN, Size::new(AREA.width, AREA.height / 2.0));
    let slider = Point::new(START.x, AREA.height - 10.0);
    let mut touch = Touch::default();
    let mut split = |event: Event| {
        touch
            .translate::<()>(&event, AREA, |at| !list.contains(at))
            .map(std::borrow::Cow::into_owned)
            .ok()
    };
    assert_eq!(
        split(press(0, slider)),
        Some(Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)))
    );
    assert_eq!(
        split(lifted(0, slider)),
        Some(Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)))
    );
    assert_eq!(split(press(0, START)), None);
    assert_eq!(
        split(lifted(0, START)),
        Some(Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)))
    );
}

#[test]
fn lost_ends_pan() {
    let far = Point::new(START.x, START.y + TAP_SLOP * 3.0);
    let mut touch = Touch::default();
    run(&mut touch, &[press(0, START), moved(0, far)]);
    assert_eq!(run(&mut touch, &[lost(0, far)]), [Gesture::Lift]);
    assert_eq!(run(&mut touch, &[lifted(0, far)]), []);
}

#[test]
fn lost_drops_tap() {
    let mut touch = Touch::default();
    run(&mut touch, &[press(0, START)]);
    assert_eq!(run(&mut touch, &[lost(0, START)]), []);
    assert_eq!(touch.deadline(), None);
    assert_eq!(run(&mut touch, &[lifted(0, START)]), []);
}

#[test]
fn lost_releases_drag() {
    let mut touch = Touch::default();
    touch.pointer(&press(0, START), AREA);
    let released = touch.pointer(&lost(0, START), AREA).into_owned();
    assert_eq!(released, Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)));
    let after = touch.pointer(&moved(0, START), AREA).into_owned();
    assert_eq!(after, moved(0, START));
}

#[test]
fn repress_replaces_contact() {
    let mut touch = Touch::default();
    run(&mut touch, &[press(0, START)]);
    let due = touch.deadline().expect("deadline");
    assert_eq!(run(&mut touch, &[press(0, START), redraw(due)]), []);
    assert_eq!(run(&mut touch, &[lifted(0, START)]), [Gesture::Tap]);
}

#[test]
fn cursor_follows_finger() {
    let at = Point::new(30.0, 40.0);
    let real = mouse::Cursor::Available(Point::new(1.0, 2.0));
    let touch = Touch::default();
    for event in [press(0, at), moved(0, at), lifted(0, at), lost(0, at)] {
        assert_eq!(touch.cursor(&event, mouse::Cursor::Unavailable), mouse::Cursor::Available(at));
        assert_eq!(touch.cursor(&event, real), mouse::Cursor::Available(at));
    }
}

#[test]
fn cursor_holds_press() {
    let real = mouse::Cursor::Unavailable;
    let mut touch = Touch::default();
    let wake = redraw(Instant::now());
    assert_eq!(touch.cursor(&wake, real), real);
    run(&mut touch, &[press(0, START)]);
    assert_eq!(touch.cursor(&wake, real), mouse::Cursor::Available(START));
    let due = touch.deadline().expect("deadline");
    assert_eq!(run(&mut touch, &[redraw(due)]), [Gesture::Hold]);
    assert_eq!(touch.cursor(&wake, real), real);
}

#[test]
fn cursor_keeps_mouse() {
    let real = mouse::Cursor::Available(Point::new(5.0, 6.0));
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: Point::new(9.0, 9.0) });
    assert_eq!(Touch::default().cursor(&moved, real), real);
}
