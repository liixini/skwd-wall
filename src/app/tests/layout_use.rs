use super::*;
use crate::frontend::arrange::{ArrangeMsg, Object, Pointer, StudioMsg, Target};
use crate::frontend::settings::Control;
use crate::frontend::ui::{BarAction, BarIntent, Clause};
use iced::mouse::{Button, Event as Mouse};
use keyboard::key::Named;
use skwd_config::keys::filter_bar;
use std::collections::BTreeSet;

const SCREEN: (f32, f32) = (1920.0, 1080.0);
const SETTLE: usize = 240;

fn opened(mode: Mode, bar: Option<&str>) -> App {
    let mut app = test_app();
    app.scene.viewport = SCREEN;
    let walls: Vec<Value> = (0..12)
        .map(|at| wall(&format!("w{at}.png"), ["static", "video"][at % 2], at as i64 * 30, 0))
        .collect();
    seed(&mut app, &walls);
    if let Some(style) = bar {
        app.config.set_key(filter_bar::VISUAL_STYLE, json!(style));
    }
    let _ = update(&mut app, Message::SetViewMode(mode.as_key().to_owned()));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    app
}

fn tag_at(live: &mut Live, app: &App, name: &str) -> Option<(f32, f32)> {
    let found = live.session.probe(Live::screen(app), crate::app::view::view_single(app));
    let tag = found.iter().find(|tag| tag.instance == name && tag.visible)?;
    let middle = tag.bounds.center();
    Some((middle.x, middle.y))
}

fn typed(live: &mut Live, app: &mut App, at: (f32, f32), text: &str) {
    for letter in text.chars() {
        live.key(app, at, keyboard::Key::Character(letter.to_string().into()));
    }
}

fn numbers(app: &App) -> Vec<String> {
    let studio = &app.panels.arrange.as_ref().unwrap().editor.studio;
    let shown = studio.cards[studio.topic()].settings.iter();
    shown
        .filter(|setting| setting.reason.is_none())
        .filter_map(|setting| match &setting.row.control {
            Control::Number { key, .. } => Some(key.clone()),
            _ => None,
        })
        .collect()
}

fn retyped(app: &mut App, live: &mut Live, key: &str) -> Option<bool> {
    let at = tag_at(live, app, key)?;
    live.click(app, at);
    for _ in 0..app.panels.settings.inputs[key].len() {
        live.key(app, at, keyboard::Key::Named(Named::Backspace));
    }
    typed(live, app, at, "12");
    let kept = app.panels.settings.inputs[key] == "12";
    live.key(app, at, keyboard::Key::Named(Named::Escape));
    Some(kept)
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn erased_numbers_retype() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut lost = Vec::new();
    let mut tried = 0;
    for (mode, object) in [
        (Mode::Slices, Object::Picker),
        (Mode::Hand, Object::Picker),
        (Mode::Slices, Object::Bar),
        (Mode::Slices, Object::Search),
        (Mode::Slices, Object::Transitions),
    ] {
        let mut app = opened(mode, None);
        let mut live = live_ui();
        live.send(&mut app, Message::Arrange(ArrangeMsg::Studio(StudioMsg::Object(object))));
        for topic in 0..app.panels.arrange.as_ref().unwrap().editor.studio.cards.len() {
            live.send(&mut app, Message::Arrange(ArrangeMsg::Studio(StudioMsg::Topic(topic))));
            for key in numbers(&app) {
                let Some(kept) = retyped(&mut app, &mut live, &key) else { continue };
                tried += 1;
                if !kept {
                    lost.push(key);
                }
            }
        }
    }
    assert!(tried > 40, "{tried} rows");
    assert!(lost.is_empty(), "{} of {tried}: {lost:#?}", lost.len());
}

fn on_stage(app: &App, at: [f32; 2]) -> (f32, f32) {
    app.panels.arrange.as_ref().unwrap().editor.screen_point(at).into()
}

fn type_buttons(app: &App) -> Vec<(String, (f32, f32))> {
    let (model, bar) = crate::app::view::filter_bar_target(app, SCREEN.0, SCREEN.1);
    let ready = model.items.iter().filter(|item| item.enabled);
    let kinds = ready.filter_map(|item| match &item.action {
        Some(BarAction::SetType { key, .. }) => Some((
            (*key).to_owned(),
            on_stage(app, [bar.x + item.x + item.w / 2.0, bar.y + item.y + item.h / 2.0]),
        )),
        _ => None,
    });
    kinds.collect()
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn selected_bar_filters() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    for style in ["slices", "hex", "wall", "facets"] {
        let mut app = opened(Mode::Slices, Some(style));
        let mut live = live_ui();
        let mut seen = Vec::new();
        for _ in 0..3 {
            for (kind, at) in type_buttons(&app) {
                live.click(&mut app, at);
                seen.push(app.library_session.filters.kind == kind);
            }
        }
        assert!(seen.len() >= 6 && seen.iter().all(|changed| *changed), "{style} {seen:?}");
    }
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn dragged_button_keeps_filter() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = opened(Mode::Slices, None);
    let mut live = live_ui();
    live.send(&mut app, Message::Arrange(ArrangeMsg::Studio(StudioMsg::Object(Object::Bar))));
    run_frames(&mut app, SETTLE);
    let buttons = type_buttons(&app);
    let ((_, from), (_, to)) = (buttons[0].clone(), buttons[2].clone());
    let before = app.library_session.filters.kind.clone();
    live.event(&mut app, from, iced::Event::Mouse(Mouse::CursorMoved { position: from.into() }));
    live.event(&mut app, from, iced::Event::Mouse(Mouse::ButtonPressed(Button::Left)));
    live.event(&mut app, to, iced::Event::Mouse(Mouse::CursorMoved { position: to.into() }));
    live.event(&mut app, to, iced::Event::Mouse(Mouse::ButtonReleased(Button::Left)));
    assert_eq!(app.library_session.filters.kind, before);
    assert!(!app.config.filter_bar_order().is_empty(), "order saved");
}

fn word_spot(app: &App) -> (f32, f32) {
    let (model, bar) = crate::app::view::filter_bar_target(app, SCREEN.0, SCREEN.1);
    let mut items = model.items.iter();
    let word = items.find(|item| matches!(item.action, Some(BarAction::Clause(Clause::Kind))));
    let word = word.expect("word");
    on_stage(app, [bar.x + word.x + word.w / 2.0, bar.y + word.y + word.h / 2.0])
}

fn row_spots(app: &App) -> Vec<(f32, f32)> {
    let geometry = crate::app::view::filter_bar_target(app, SCREEN.0, SCREEN.1);
    let (bar, bounds) = crate::app::view::filter_bar_program(app, SCREEN.0, SCREEN.1, geometry);
    let mut choices = Vec::new();
    let mut spots = Vec::new();
    for y in (0..SCREEN.1 as i32).step_by(6) {
        for x in (0..SCREEN.0 as i32).step_by(12) {
            let at = iced::Point::new(x as f32 - bounds.x, y as f32 - bounds.y);
            if let Some(BarIntent::Choose(action)) = bar.pressed(at)
                && !choices.contains(&format!("{action:?}"))
            {
                choices.push(format!("{action:?}"));
                spots.push(on_stage(app, [x as f32, y as f32]));
            }
        }
    }
    spots
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn bar_menus_choose() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = opened(Mode::Slices, Some("sentence"));
    let mut live = live_ui();
    let mut kinds = BTreeSet::new();
    for row in [1, 2, 0] {
        let word = word_spot(&app);
        live.click(&mut app, word);
        assert!(app.chrome.bar.menu.is_some(), "menu opens");
        let choice = row_spots(&app)[row];
        live.click(&mut app, choice);
        assert!(app.chrome.bar.menu.is_none(), "menu closes");
        kinds.insert(app.library_session.filters.kind.clone());
    }
    assert_eq!(kinds.len(), 3, "{kinds:?}");
}

#[test]
fn canvas_pick_swaps_topics() {
    let mut app = opened(Mode::Slices, None);
    let (_, bar) = crate::app::view::filter_bar_target(&app, SCREEN.0, SCREEN.1);
    let at = [bar.center_x(), bar.center_y()];
    for pointer in [Pointer::Press(at), Pointer::Release(at)] {
        let _ = update(&mut app, Message::Arrange(ArrangeMsg::Pointer(pointer)));
    }
    let studio = &app.panels.arrange.as_ref().unwrap().editor.studio;
    assert_eq!(studio.object, Object::Bar);
    assert!(studio.cards.iter().any(|card| card.key == "studio-card-buttons"), "bar topics");
}

#[test]
fn picker_drag_needs_frame() {
    for mode in Mode::ALL {
        let mut app = opened(mode, None);
        let picker = crate::app::update::arrange::placement::rect(&app, Target::Picker);
        let from = [picker.x + 2.0, picker.center_y()];
        let to = [from[0] + 80.0, from[1] + 40.0];
        for pointer in [Pointer::Press(from), Pointer::Move(to), Pointer::Release(to)] {
            let _ = update(&mut app, Message::Arrange(ArrangeMsg::Pointer(pointer)));
        }
        let framed = app.config.picker_frame().is_some();
        let moves = !mode.fullscreen() && !matches!(mode, Mode::Sandy | Mode::Hand);
        assert_eq!(framed, moves, "{mode:?}");
    }
}

#[test]
fn escape_closes_menu() {
    let mut app = opened(Mode::Slices, Some("sentence"));
    let _ = update(&mut app, Message::ClauseMenu(Clause::Kind));
    assert!(app.chrome.bar.menu.is_some(), "menu opens");
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Escape));
    assert!(app.chrome.bar.menu.is_none(), "menu closes");
    assert!(app.panels.arrange.as_ref().unwrap().closing.is_none(), "still in Layout");
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Escape));
    assert!(app.panels.arrange.as_ref().is_none_or(|session| session.closing.is_some()), "leaves");
}
