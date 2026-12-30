#![cfg(test)]

#[test]
fn chip_width_grows() {
    let short = super::chip_width("Hi", 12.0, 26.0);
    let long = super::chip_width("Much longer label", 12.0, 26.0);
    assert!(long > short);
    assert!(short >= 16.0);
}

#[test]
fn chip_skew_cap() {
    assert_eq!(super::chip_skew(34.0), 10.0);
    assert_eq!(super::chip_skew(46.0), 10.0);
    assert_eq!(super::chip_skew(20.0), 8.0);
    assert!(super::chip_skew(10.0) < 10.0);
}

#[test]
fn chip_hit_edges() {
    let hit = |px, py| super::chip_contains(0.0, 0.0, 100.0, 30.0, 10.0, px, py);
    assert!(!hit(9.0, 0.0));
    assert!(hit(11.0, 0.0));
    assert!(hit(99.0, 0.0));
    assert!(hit(1.0, 30.0));
    assert!(!hit(91.0, 30.0));
    assert!(hit(89.0, 30.0));
    assert!(!hit(50.0, 30.5));
    assert!(!hit(50.0, -0.5));
}

#[test]
fn chips_layout_scroll() {
    let pal = crate::frontend::theme::Palette::default();
    let entries: Vec<crate::domain::library::search::TagEntry> = (0..50)
        .map(|i| crate::domain::library::search::TagEntry {
            tag: format!("tag-number-{i}"),
            count: i + 1,
            selected: false,
            excluded: false,
        })
        .collect();
    let chips = super::TagChips {
        entries: std::rc::Rc::new(entries),
        pal: &pal,
        width: 300.0,
        max_h: 100.0,
        scale: 1.0,
        entrance: 1.0,
        scroll: f32::MAX,
        scroll_target: f32::MAX,
    };
    let (rects, total) = chips.layout();
    assert_eq!(rects.len(), 50);
    assert!(total > chips.max_h);
    assert_eq!(chips.eff_scroll(total), total - chips.max_h);
    let short = super::TagChips { scroll: 40.0, ..chips };
    assert_eq!(short.eff_scroll(50.0), 0.0);
}

#[test]
fn tag_cloud_body_cap() {
    let entries: Vec<crate::domain::library::search::TagEntry> = (0..20)
        .map(|i| crate::domain::library::search::TagEntry {
            tag: format!("tag-{i}"),
            count: i + 1,
            selected: false,
            excluded: false,
        })
        .collect();
    assert!(super::tag_cloud_row_count(&entries, 260.0, 1.0) > 3);
    assert_eq!(super::tag_cloud_body_height(1, 1.0), 27.0);
    assert_eq!(super::tag_cloud_body_height(2, 1.0), 60.0);
    assert_eq!(super::tag_cloud_body_height(3, 1.0), 93.0);
    assert_eq!(super::tag_cloud_body_height(20, 1.0), 93.0);
}

fn nature_chips(pal: &crate::frontend::theme::Palette) -> super::TagChips<'_> {
    super::TagChips {
        entries: std::rc::Rc::new(vec![crate::domain::library::search::TagEntry {
            tag: "nature".into(),
            count: 1,
            selected: false,
            excluded: false,
        }]),
        pal,
        width: 300.0,
        max_h: 100.0,
        scale: 1.0,
        entrance: 1.0,
        scroll: 0.0,
        scroll_target: 0.0,
    }
}

#[test]
fn tag_chip_click_emits_consumer_intent_and_captures() {
    let pal = crate::frontend::theme::Palette::default();
    let chips = nature_chips(&pal);
    let event = iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
    let cursor = iced::mouse::Cursor::Available(iced::Point::new(10.0, 10.0));
    let action = iced::widget::canvas::Program::update(
        &chips,
        &mut (),
        &event,
        iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(300.0, 100.0)),
        cursor,
    )
    .expect("tag click");
    let (message, _, status) = action.into_inner();
    assert!(matches!(
        message,
        Some(crate::frontend::tagcloud::TagIntent::Update(
            crate::frontend::tagcloud::TagMsg::CloudClick(tag, false)
        )) if tag == "nature"
    ));
    assert_eq!(status, iced::event::Status::Captured);
}

#[test]
fn tag_chip_touch() {
    use crate::frontend::components::touch::LONG_PRESS;
    use iced::touch::{Event as Finger, Finger as Id};
    let pal = crate::frontend::theme::Palette::default();
    let chips = crate::frontend::components::touch::Touched::taps(nature_chips(&pal));
    let at = iced::Point::new(10.0, 10.0);
    let bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(300.0, 100.0));
    let mut touch = Default::default();
    let mut feed = |event: Finger| {
        let event = iced::Event::Touch(event);
        let cursor = iced::mouse::Cursor::Available(at);
        iced::widget::canvas::Program::update(&chips, &mut touch, &event, bounds, cursor)
            .and_then(|action| action.into_inner().0)
    };
    let clicked = |right| {
        move |message: Option<crate::frontend::tagcloud::TagIntent>| {
            matches!(message, Some(crate::frontend::tagcloud::TagIntent::Update(
                crate::frontend::tagcloud::TagMsg::CloudClick(tag, pressed_right)
            )) if tag == "nature" && pressed_right == right)
        }
    };
    assert!(feed(Finger::FingerPressed { id: Id(0), position: at }).is_none());
    assert!(clicked(false)(feed(Finger::FingerLifted { id: Id(0), position: at })));
    assert!(feed(Finger::FingerPressed { id: Id(0), position: at }).is_none());
    let due = iced::Event::Window(iced::window::Event::RedrawRequested(
        std::time::Instant::now() + LONG_PRESS,
    ));
    let held = iced::widget::canvas::Program::update(
        &chips,
        &mut touch,
        &due,
        bounds,
        iced::mouse::Cursor::Available(at),
    );
    assert!(clicked(true)(held.and_then(|action| action.into_inner().0)));
}

#[test]
fn tag_cloud_chips_flow_from_the_right_under_rtl() {
    let entries: Vec<crate::domain::library::search::TagEntry> = (0..12)
        .map(|i| crate::domain::library::search::TagEntry {
            tag: format!("tag-{i}"),
            count: i + 1,
            selected: false,
            excluded: false,
        })
        .collect();
    let width = 260.0;
    let (ltr, ltr_total) = super::tag_cloud_chip_layout(&entries, width, 1.0, false);
    let (rtl, rtl_total) = super::tag_cloud_chip_layout(&entries, width, 1.0, true);
    assert_eq!(ltr_total, rtl_total);
    assert_eq!(ltr.len(), rtl.len());
    assert_eq!(ltr[0].0, 0.0);
    assert!((rtl[0].0 + rtl[0].2 - width).abs() < 1e-4);
    for (a, b) in ltr.iter().zip(&rtl) {
        assert_eq!(a.1, b.1);
        assert_eq!(a.2, b.2);
        assert!((b.0 - (width - a.0 - a.2)).abs() < 1e-4);
    }
    let same_row = ltr.iter().zip(&rtl).filter(|(a, _)| a.1 == ltr[0].1).count();
    assert!(same_row > 1);
    assert!(rtl[1].0 + rtl[1].2 < rtl[0].0);
    assert!(ltr.iter().any(|r| r.1 > 0.0));
}

#[test]
fn mirrored_tag_chip_hit_resolves_same_entry() {
    let entries: Vec<crate::domain::library::search::TagEntry> = (0..6)
        .map(|i| crate::domain::library::search::TagEntry {
            tag: format!("tag-{i}"),
            count: 1,
            selected: false,
            excluded: false,
        })
        .collect();
    let width = 240.0;
    let h = super::CLOUD_CHIPS.h;
    let (ltr, _) = super::tag_cloud_chip_layout(&entries, width, 1.0, false);
    let (rtl, _) = super::tag_cloud_chip_layout(&entries, width, 1.0, true);
    let hit = |rects: &[(f32, f32, f32)], px: f32, py: f32| {
        rects.iter().position(|&(x, y, w)| super::chip_contains(x, y, w, h, 0.0, px, py))
    };
    for (index, &(x, y, w)) in ltr.iter().enumerate() {
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        assert_eq!(hit(&ltr, cx, cy), Some(index));
        assert_eq!(hit(&rtl, width - cx, cy), Some(index));
    }
}

#[test]
fn blind_tap_selects() {
    use crate::frontend::components::touch::Touched;
    use iced::touch::{Event as Finger, Finger as Id};
    let pal = crate::frontend::theme::Palette::default();
    let chips = Touched::taps(nature_chips(&pal));
    let at = iced::Point::new(10.0, 10.0);
    let bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(300.0, 100.0));
    let mut touch = Default::default();
    let mut feed = |event: Finger| {
        let event = iced::Event::Touch(event);
        let cursor = iced::mouse::Cursor::Unavailable;
        iced::widget::canvas::Program::update(&chips, &mut touch, &event, bounds, cursor)
            .and_then(|action| action.into_inner().0)
    };
    assert!(feed(Finger::FingerPressed { id: Id(0), position: at }).is_none());
    let tapped = feed(Finger::FingerLifted { id: Id(0), position: at });
    assert!(matches!(
        tapped,
        Some(crate::frontend::tagcloud::TagIntent::Update(
            crate::frontend::tagcloud::TagMsg::CloudClick(tag, false)
        )) if tag == "nature"
    ));
}

#[test]
fn chip_tap_spares_scene() {
    use crate::frontend::components::touch::{Gesture, LONG_PRESS, Touch, Touched};
    use iced::touch::{Event as Finger, Finger as Id};
    let pal = crate::frontend::theme::Palette::default();
    let chips = Touched::taps(nature_chips(&pal));
    let chip_bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(300.0, 100.0));
    let scene_bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(1000.0, 1000.0));
    let mut chip_state = Default::default();
    let mut scene = Touch::default();
    let mut dispatch = |event: iced::Event, at: iced::Point| -> Option<Gesture> {
        let cursor = iced::mouse::Cursor::Available(at);
        let action = iced::widget::canvas::Program::update(
            &chips,
            &mut chip_state,
            &event,
            chip_bounds,
            cursor,
        );
        let captured =
            action.is_some_and(|action| action.into_inner().2 == iced::event::Status::Captured);
        if captured { None } else { scene.gesture(&event, scene_bounds) }
    };
    let on_chip = iced::Point::new(10.0, 10.0);
    let off_chip = iced::Point::new(500.0, 500.0);
    let touch = |event| iced::Event::Touch(event);
    let mut seen = Vec::new();
    seen.extend(dispatch(touch(Finger::FingerPressed { id: Id(0), position: on_chip }), on_chip));
    seen.extend(dispatch(touch(Finger::FingerLifted { id: Id(0), position: on_chip }), on_chip));
    let due = iced::Event::Window(iced::window::Event::RedrawRequested(
        std::time::Instant::now() + LONG_PRESS,
    ));
    seen.extend(dispatch(due, on_chip));
    seen.extend(dispatch(touch(Finger::FingerPressed { id: Id(0), position: off_chip }), off_chip));
    seen.extend(dispatch(touch(Finger::FingerLifted { id: Id(0), position: off_chip }), off_chip));
    assert_eq!(seen, [Gesture::Tap]);
}

#[test]
fn gap_pan_spares_scene() {
    use crate::frontend::components::touch::{Gesture, LONG_PRESS, Touch, Touched};
    use iced::touch::{Event as Finger, Finger as Id};
    let pal = crate::frontend::theme::Palette::default();
    let chips = Touched::scrolls(nature_chips(&pal));
    let chip_bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(300.0, 100.0));
    let scene_bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(1000.0, 1000.0));
    let mut chip_state = Default::default();
    let mut scene = Touch::default();
    let mut dispatch = |event: iced::Event, at: iced::Point| -> Option<Gesture> {
        let cursor = iced::mouse::Cursor::Available(at);
        let action = iced::widget::canvas::Program::update(
            &chips,
            &mut chip_state,
            &event,
            chip_bounds,
            cursor,
        );
        let captured =
            action.is_some_and(|action| action.into_inner().2 == iced::event::Status::Captured);
        if captured { None } else { scene.gesture(&event, scene_bounds) }
    };
    let gap = iced::Point::new(250.0, 50.0);
    let far = iced::Point::new(250.0, 50.0 + crate::frontend::components::touch::TAP_SLOP * 3.0);
    let touch = iced::Event::Touch;
    let mut seen = Vec::new();
    for (event, at) in [
        (touch(Finger::FingerPressed { id: Id(0), position: gap }), gap),
        (touch(Finger::FingerMoved { id: Id(0), position: far }), far),
        (touch(Finger::FingerLifted { id: Id(0), position: far }), far),
    ] {
        seen.extend(dispatch(event, at));
    }
    let due = std::time::Instant::now() + LONG_PRESS;
    seen.extend(dispatch(iced::Event::Window(iced::window::Event::RedrawRequested(due)), far));
    assert!(!seen.contains(&Gesture::Hold), "{seen:?}");
}
