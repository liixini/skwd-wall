use super::settings_sweep::{centre, moved, opened, pressed, released};
use super::*;
use crate::contracts::picker::Mode as DisplayMode;
use crate::frontend::components::touch::{LONG_PRESS, TAP_SLOP};
use crate::frontend::headless::Session;
use crate::frontend::ui::probe::Gesture;
use iced::{Point, touch};

const VIEWPORT: (f32, f32) = (1280.0, 720.0);
const SETTLE: usize = 20;
const SWIPE: f32 = 360.0;
const SWIPE_STEPS: usize = 12;
const TILT: f32 = 90.0;

fn finger(event: touch::Event) -> iced::Event {
    iced::Event::Touch(event)
}

fn down(at: (f32, f32)) -> iced::Event {
    finger(touch::Event::FingerPressed { id: touch::Finger(0), position: at.into() })
}

fn slid(at: (f32, f32)) -> iced::Event {
    finger(touch::Event::FingerMoved { id: touch::Finger(0), position: at.into() })
}

fn up(at: (f32, f32)) -> iced::Event {
    finger(touch::Event::FingerLifted { id: touch::Finger(0), position: at.into() })
}

fn picker_in(mode: Mode) -> (App, Live) {
    let mut app = test_app();
    let walls: Vec<Value> =
        (0..8).map(|idx| static_wall(&format!("w{idx}.png"), idx * 20)).collect();
    seed(&mut app, &walls);
    app.scene.mode = mode;
    app.scene.viewport = VIEWPORT;
    app.scene.set_visible(true);
    let mut live = live_ui();
    for _ in 0..SETTLE {
        live.frames(&mut app);
    }
    (app, live)
}

fn card(app: &App, index: usize) -> (f32, f32) {
    let hit = app.scene.render.hits.iter().find(|hit| hit.index == index).expect("card hit");
    (hit.cx, hit.cy)
}

fn tap(live: &mut Live, app: &mut App, at: (f32, f32)) {
    live.event(app, at, down(at));
    live.event(app, at, up(at));
}

fn swipe(live: &mut Live, app: &mut App, from: (f32, f32), by: (f32, f32)) -> (f32, f32) {
    live.event(app, from, down(from));
    let mut at = from;
    for step in 1..=SWIPE_STEPS {
        let part = step as f32 / SWIPE_STEPS as f32;
        at = (from.0 + by.0 * part, from.1 + by.1 * part);
        live.event(app, at, slid(at));
    }
    at
}

fn applied(app: &App) -> bool {
    drain_calls(app).iter().any(|(method, _)| method == "wall.apply")
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn tap_selects_then_applies() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Slices);
    let target = card(&app, 2);
    tap(&mut live, &mut app, target);
    assert_eq!(app.scene.current, 2);
    assert!(!applied(&app), "first tap selects");
    for _ in 0..SETTLE {
        live.frames(&mut app);
    }
    let target = card(&app, 2);
    tap(&mut live, &mut app, target);
    assert!(applied(&app), "second tap applies");
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn swipe_never_applies() {
    let _wheel = crate::frontend::components::wheel_test_guard();
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Slices);
    let start = card(&app, app.scene.current);
    let end = swipe(&mut live, &mut app, start, (-SWIPE, 0.0));
    live.event(&mut app, end, up(end));
    assert!(app.scene.current > 0, "swipe stepped forward");
    assert!(!applied(&app));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn bias_tap_applies() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Bias);
    let band = super::bias::inside(crate::contracts::picker::BiasOrigin::BottomRight, 2.0);
    tap(&mut live, &mut app, band);
    assert_eq!(app.scene.current, 2);
    assert!(!applied(&app), "first tap selects");
    for _ in 0..SETTLE {
        live.frames(&mut app);
    }
    tap(&mut live, &mut app, super::bias::CORNER);
    assert!(applied(&app), "desktop tap applies");
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn bias_swipe_steps() {
    let _wheel = crate::frontend::components::wheel_test_guard();
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Bias);
    let start = (VIEWPORT.0 * 0.5, VIEWPORT.1 * 0.5);
    let end = swipe(&mut live, &mut app, start, (-SWIPE, 0.0));
    live.event(&mut app, end, up(end));
    assert!(app.scene.current > 0, "swipe stepped forward");
    assert!(!applied(&app));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn hold_flips_card() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Slices);
    let at = card(&app, app.scene.current);
    live.event(&mut app, at, down(at));
    assert!(app.scene.flipped().is_none());
    let due = Instant::now() + LONG_PRESS;
    live.event(&mut app, at, iced::Event::Window(iced::window::Event::RedrawRequested(due)));
    assert_eq!(app.scene.flipped(), Some(app.scene.current));
    live.event(&mut app, at, up(at));
    assert_eq!(app.scene.flipped(), Some(app.scene.current), "lift keeps it");
    assert!(!applied(&app));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn tap_outside_clicks() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (app, mut live) = picker_in(Mode::Slices);
    let corner = Point::new(TAP_SLOP, TAP_SLOP);
    assert!(!app.scene.render.hits.iter().any(|hit| hit.contains(corner.x, corner.y)));
    let screen = Live::screen(&app);
    let (messages, _) =
        live.session.gesture(screen, crate::app::view::view_single(&app), &touch_tap(corner));
    assert_eq!(
        format!("{messages:?}"),
        format!(
            "{:?}",
            [Message::Click(corner.x, corner.y, crate::domain::input::MouseButton::Left)]
        )
    );
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn blind_tap_clicks() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (app, mut live) = picker_in(Mode::Slices);
    let corner = Point::new(TAP_SLOP, TAP_SLOP);
    let screen = Live::screen(&app);
    let view = crate::app::view::view_single(&app);
    let (messages, _) = live.session.blind_gesture(screen, view, &touch_tap(corner));
    assert_eq!(
        format!("{messages:?}"),
        format!(
            "{:?}",
            [Message::Click(corner.x, corner.y, crate::domain::input::MouseButton::Left)]
        )
    );
}

fn hold(
    app: &App,
    at: Point,
    mut step: impl FnMut(iced::Element<'_, Message>, iced::Event) -> Vec<Message>,
) -> Vec<Message> {
    let mut messages = step(crate::app::view::view_single(app), down((at.x, at.y)));
    let due = Instant::now() + LONG_PRESS;
    let wake = iced::Event::Window(iced::window::Event::RedrawRequested(due));
    messages.extend(step(crate::app::view::view_single(app), wake));
    messages
}

fn right_click(at: Point) -> String {
    let button = crate::domain::input::MouseButton::Right;
    format!("{:?}", [Message::Click(at.x, at.y, button)])
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn blind_hold_flips_card() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (app, mut live) = picker_in(Mode::Slices);
    let corner = Point::new(TAP_SLOP, TAP_SLOP);
    let messages = hold(&app, corner, |view, event| {
        live.session.blind_gesture(Live::screen(&app), view, &[(corner, event)]).0
    });
    assert_eq!(format!("{messages:?}"), right_click(corner));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn hold_clicks_at_finger() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (app, mut live) = picker_in(Mode::Slices);
    let finger = Point::new(TAP_SLOP, TAP_SLOP);
    let mouse = Point::new(SWIPE, SWIPE);
    let messages = hold(&app, finger, |view, event| {
        live.session.gesture(Live::screen(&app), view, &[(mouse, event)]).0
    });
    assert_eq!(format!("{messages:?}"), right_click(finger));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn hand_drag_tilts() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Hand);
    let rig = app.scene.hand_rig();
    let start = card(&app, 1);
    let end = swipe(&mut live, &mut app, start, (TILT, TILT));
    assert!(app.scene.hand_dragging());
    assert_ne!(app.scene.hand_rig(), rig);
    live.event(&mut app, end, up(end));
    assert!(!app.scene.hand_dragging());
    assert_eq!(app.scene.current, 0, "drag never selects");
    assert!(!applied(&app));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn hand_swipe_off_cards() {
    let _wheel = crate::frontend::components::wheel_test_guard();
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut live) = picker_in(Mode::Hand);
    let start = (VIEWPORT.0 - TAP_SLOP, TAP_SLOP);
    assert!(!app.scene.render.hits.iter().any(|hit| hit.contains(start.0, start.1)));
    let end = swipe(&mut live, &mut app, start, (-SWIPE, 0.0));
    assert!(!app.scene.hand_dragging());
    live.event(&mut app, end, up(end));
    assert!(app.scene.current > 0, "swipe stepped forward");
    assert!(!app.scene.exiting());
}

fn touch_tap(at: Point) -> Vec<(Point, iced::Event)> {
    let at_pair = (at.x, at.y);
    vec![(at, down(at_pair)), (at, up(at_pair))]
}

fn touch_drag(at: Point, by: f32) -> Vec<(Point, iced::Event)> {
    let mut steps = vec![(at, down((at.x, at.y)))];
    let end = Point::new(at.x + by, at.y);
    for step in 1..=SWIPE_STEPS {
        let to = Point::new(at.x + by * step as f32 / SWIPE_STEPS as f32, at.y);
        steps.push((to, slid((to.x, to.y))));
    }
    steps.push((end, up((end.x, end.y))));
    steps
}

fn mouse_drag(at: Point, by: f32) -> Vec<(Point, iced::Event)> {
    let mut steps = vec![(at, moved(at)), (at, pressed())];
    let end = Point::new(at.x + by, at.y);
    for step in 1..=SWIPE_STEPS {
        let to = Point::new(at.x + by * step as f32 / SWIPE_STEPS as f32, at.y);
        steps.push((to, moved(to)));
    }
    steps.push((end, released()));
    steps
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn settings_touch_matches_mouse() {
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let places = super::functions::picker().place_source().places();
    let mut checked = 0;
    for place in &places {
        let app = opened(DisplayMode::Slices, place.key, 0);
        let screen = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
        let mut session = Session::default();
        let found = session.probe(screen, crate::app::view::view_single(&app));
        for probe in found.iter().filter(|probe| probe.visible && !probe.covered) {
            let at = centre(probe);
            let (mouse, touch) = match probe.gesture {
                Gesture::Press | Gesture::Choose => {
                    (vec![(at, moved(at)), (at, pressed()), (at, released())], touch_tap(at))
                }
                Gesture::Drag => (mouse_drag(at, SWIPE / 4.0), touch_drag(at, SWIPE / 4.0)),
                Gesture::Type | Gesture::Secondary => continue,
            };
            let view = || crate::app::view::view_single(&app);
            let (by_mouse, _) = Session::default().gesture(screen, view(), &mouse);
            let (by_touch, _) = Session::default().gesture(screen, view(), &touch);
            assert!(!by_mouse.is_empty(), "{} mouse silent", probe.instance);
            assert_eq!(format!("{by_touch:?}"), format!("{by_mouse:?}"), "{}", probe.instance);
            checked += 1;
        }
    }
    assert!(checked > 0, "controls checked");
}

fn same_as_mouse(view: impl Fn() -> iced::Element<'static, Message>, at: Point, by: f32) {
    let screen = iced::Size::new(VIEWPORT.0, VIEWPORT.1);
    let (by_mouse, _) = Session::default().gesture(screen, view(), &mouse_drag(at, by));
    let (by_touch, _) = Session::default().gesture(screen, view(), &touch_drag(at, by));
    assert!(by_mouse.len() > 2, "mouse drag publishes");
    assert_eq!(format!("{by_touch:?}"), format!("{by_mouse:?}"));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn slider_drags() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let pal = crate::frontend::theme::Palette::default();
    let view = move || {
        let slider = crate::frontend::ui::folio_slider(
            0.0,
            100.0,
            50.0,
            1.0,
            |value| Message::Wheel(value as f32),
            Message::Lift,
            &pal,
        );
        iced::widget::container(slider).width(SWIPE).into()
    };
    same_as_mouse(view, Point::new(TAP_SLOP, TAP_SLOP), SWIPE / 2.0);
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn colour_wheel_drags() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let view = || {
        crate::frontend::theme_designer::wheel::marked((0.0, 1.0, 1.0), SWIPE, |message| message)
    };
    let ring = Point::new(SWIPE / 2.0, TAP_SLOP / 2.0);
    same_as_mouse(view, ring, SWIPE / 4.0);
}

#[test]
fn lift_releases_drags() {
    let window = iced::window::Id::unique();
    let lost = finger(touch::Event::FingerLost { id: touch::Finger(0), position: Point::ORIGIN });
    for event in [up((0.0, 0.0)), lost] {
        let routed = on_event(event, iced::event::Status::Ignored, window);
        assert!(matches!(routed, Some(Message::PointerUp)));
    }
}
