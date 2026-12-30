use super::*;
use crate::domain::strand::Rect;
use crate::frontend::arrange::{ArrangeMsg, Object, Pointer, StudioMsg, Target, Zoom};

const VIEWPORT: (f32, f32) = (1280.0, 720.0);
const TICK: f32 = 1.0 / 60.0;
const SETTLE: usize = 240;

fn edit(app: &mut App, message: ArrangeMsg) {
    let _ = update(app, Message::Arrange(message));
    refresh_arrange_outputs(app);
}

fn settle(app: &mut App) {
    run_frames(app, SETTLE);
}

fn begin() -> App {
    let mut app = test_app();
    app.scene.viewport = VIEWPORT;
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    app
}

fn point(app: &mut App, pointer: Pointer) {
    edit(app, ArrangeMsg::Pointer(pointer));
}

fn click(app: &mut App, at: [f32; 2]) {
    point(app, Pointer::Press(at));
    point(app, Pointer::Release(at));
    settle(app);
}

fn drag(app: &mut App, from: [f32; 2], to: [f32; 2]) {
    let editor = &app.panels.arrange.as_ref().unwrap().editor;
    let [from, to] = crate::frontend::arrange::tests::held(editor, from, to);
    point(app, Pointer::Press(from));
    for step in 1..=8 {
        let share = step as f32 / 8.0;
        let at = [from[0] + (to[0] - from[0]) * share, from[1] + (to[1] - from[1]) * share];
        point(app, Pointer::Move(at));
        crate::app::update::arrange::tick(app, TICK);
    }
    point(app, Pointer::Release(to));
    settle(app);
}

fn next_style(app: &mut App, forward: bool) {
    let glyph = if forward { "]" } else { "[" };
    key(app, iced::keyboard::Key::Character(glyph.into()), iced::keyboard::Modifiers::empty());
}

fn rect(app: &App, target: Target) -> Rect {
    let rect = crate::app::update::arrange::placement::rect(app, target);
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

fn steps(app: &App) -> Vec<String> {
    let session = app.panels.arrange.as_ref().unwrap();
    session.history.entries().iter().map(|entry| entry.label.clone()).collect()
}

fn key(app: &mut App, key: iced::keyboard::Key, modifiers: iced::keyboard::Modifiers) {
    let _ = update(app, Message::KeyPressed(key.clone(), modifiers, None));
    let _ = update(app, Message::KeyReleased(key));
    settle(app);
}

fn select(app: &mut App, target: Target) {
    let centre = rect(app, target).centre();
    click(app, centre);
    assert_eq!(app.panels.arrange.as_ref().unwrap().editor.selected(), Some(target));
}

fn button(app: &App, index: usize) -> (String, [f32; 2]) {
    let (model, bar) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let item = model.items.iter().filter(|item| item.edit_id().is_some()).nth(index).unwrap();
    let at = [bar.x + item.x + item.w / 2.0, bar.y + item.y + item.h / 2.0];
    (item.edit_id().unwrap(), at)
}

#[test]
fn tab_cycles_targets() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    for target in Target::ALL.into_iter().skip(1).chain([Target::Picker]) {
        key(&mut app, Key::Named(Named::Tab), Modifiers::empty());
        assert_eq!(app.panels.arrange.as_ref().unwrap().editor.selected(), Some(target));
    }
    key(&mut app, Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(app.panels.arrange.as_ref().unwrap().editor.selected(), Some(Target::Swatch));
    assert_eq!(steps(&app).len(), 1);
}

#[test]
fn session_cancels_exactly() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = test_app();
    let before = crate::app::update::arrange::snapshot(&app);
    app.scene.viewport = VIEWPORT;
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    select(&mut app, Target::Picker);
    next_style(&mut app, true);
    let picker = rect(&app, Target::Picker).centre();
    drag(&mut app, picker, [picker[0] - 90.0, picker[1] - 40.0]);
    assert_ne!(crate::app::update::arrange::snapshot(&app), before);
    key(&mut app, Key::Named(Named::Escape), Modifiers::empty());
    assert!(app.panels.arrange.is_none());
    assert_eq!(crate::app::update::arrange::snapshot(&app), before);
    assert!(!app.config.is_transient());
}

#[test]
fn done_persists_draft() {
    let mut app = test_app();
    app.scene.viewport = VIEWPORT;
    app.config.persist();
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    let saved = std::fs::read(&app.config.path).unwrap();
    select(&mut app, Target::Picker);
    next_style(&mut app, true);
    let mode = app.config.str_path(skwd_config::keys::selector::DISPLAY_MODE);
    assert_eq!(std::fs::read(&app.config.path).unwrap(), saved);
    edit(&mut app, ArrangeMsg::Done);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
    let written: Value = serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
    assert_eq!(
        skwd_config::get(&written, skwd_config::keys::selector::DISPLAY_MODE),
        Some(&json!(mode))
    );
}

#[test]
fn control_enter_saves() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    select(&mut app, Target::Search);
    key(&mut app, Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    key(&mut app, Key::Named(Named::Enter), Modifiers::CTRL);
    assert!(app.panels.arrange.is_none());
    assert!(!app.config.is_transient());
}

#[test]
fn drag_records_once() {
    let mut app = begin();
    let picker = rect(&app, Target::Picker);
    let from = picker.centre();
    drag(&mut app, from, [from[0] - 120.0, from[1] + 30.0]);
    assert_eq!(steps(&app), ["arrange-step-start", "arrange-step-move"]);
    let moved = rect(&app, Target::Picker);
    assert!((moved.x - (picker.x - 120.0)).abs() < 1.0);
    assert_eq!(app.scene.picker_frame_bounds(), app.scene.configured_frame_bounds());
}

#[test]
fn frame_follows_springs() {
    let mut app = begin();
    let picker = rect(&app, Target::Picker);
    let from = [picker.x + 1.0, picker.centre()[1]];
    point(&mut app, Pointer::Press(from));
    point(&mut app, Pointer::Move([from[0] - 200.0, from[1]]));
    crate::app::update::arrange::tick(&mut app, TICK);
    let shown = app.scene.picker_frame_bounds().unwrap();
    let target = app.scene.configured_frame_bounds().unwrap();
    assert!(shown.x > target.x + 1.0);
    point(&mut app, Pointer::Release([from[0] - 200.0, from[1]]));
    settle(&mut app);
    assert_eq!(app.scene.picker_frame_bounds(), app.scene.configured_frame_bounds());
}

#[test]
fn leaving_abandons_drag() {
    let mut app = begin();
    let before = crate::app::update::arrange::snapshot(&app);
    let from = rect(&app, Target::Search).centre();
    point(&mut app, Pointer::Press(from));
    point(&mut app, Pointer::Move([from[0] - 80.0, from[1] + 60.0]));
    point(&mut app, Pointer::Leave);
    settle(&mut app);
    assert_eq!(crate::app::update::arrange::snapshot(&app), before);
    assert_eq!(steps(&app).len(), 1);
}

#[test]
fn undo_and_branch() {
    use iced::keyboard::{Key, Modifiers};
    let mut app = begin();
    let from = rect(&app, Target::Search).centre();
    drag(&mut app, from, [from[0] - 70.0, from[1] + 50.0]);
    let first = rect(&app, Target::Search);
    let from = first.centre();
    drag(&mut app, from, [from[0] - 70.0, from[1] + 50.0]);
    key(&mut app, Key::Character("z".into()), Modifiers::CTRL);
    assert_eq!(rect(&app, Target::Search), first);
    assert_eq!(app.panels.arrange.as_ref().unwrap().editor.selected(), Some(Target::Search));
    let from = first.centre();
    drag(&mut app, from, [from[0] + 40.0, from[1] + 20.0]);
    assert_eq!(steps(&app).len(), 3);
    key(&mut app, Key::Character("y".into()), Modifiers::CTRL);
    assert_eq!(steps(&app).len(), 3);
}

#[test]
fn reorder_commits_on_drop() {
    let mut app = begin();
    let original = app.config.filter_bar_order();
    select(&mut app, Target::Bar);
    let (first, from) = button(&app, 0);
    let (_, to) = button(&app, 2);
    drag(&mut app, from, [to[0] + 10.0, to[1]]);
    assert_ne!(app.config.filter_bar_order(), original);
    assert!(app.config.filter_bar_order().iter().position(|id| *id == first) > Some(0));
    assert_eq!(steps(&app).last().map(String::as_str), Some("arrange-step-order"));
}

#[test]
fn reorder_noop_keeps_history() {
    let mut app = begin();
    select(&mut app, Target::Bar);
    let (_, at) = button(&app, 1);
    drag(&mut app, at, [at[0] + 2.0, at[1]]);
    assert_eq!(steps(&app).len(), 1);
    assert!(app.chrome.bar.reorder.is_none());
}

#[test]
fn off_bar_hides_buttons() {
    use iced::keyboard::{Key, Modifiers};
    let mut app = begin();
    select(&mut app, Target::Bar);
    let (id, at) = button(&app, 1);
    let below = [at[0], at[1] + 200.0];
    point(&mut app, Pointer::Press(at));
    point(&mut app, Pointer::Move([at[0], at[1] + 40.0]));
    point(&mut app, Pointer::Move(below));
    point(&mut app, Pointer::Release(below));
    for _ in 0..45 {
        crate::app::update::arrange::tick(&mut app, TICK);
    }
    assert!(app.config.filter_bar_hidden_buttons().contains(&id));
    assert_eq!(steps(&app).last().map(String::as_str), Some("arrange-step-button"));
    key(&mut app, Key::Character("z".into()), Modifiers::CTRL);
    assert!(!app.config.filter_bar_hidden_buttons().contains(&id));
}

#[test]
fn style_keys_cycle_mode() {
    let mut app = begin();
    let start = app.scene.mode;
    select(&mut app, Target::Picker);
    next_style(&mut app, true);
    assert_ne!(app.scene.mode, start);
    next_style(&mut app, false);
    assert_eq!(app.scene.mode, start);
    assert_eq!(steps(&app).len(), 3);
}

#[test]
fn picker_keeps_bar_fixed() {
    let mut app = begin();
    let bar = rect(&app, Target::Bar);
    let from = rect(&app, Target::Picker).centre();
    drag(&mut app, from, [from[0] + 60.0, from[1] + 40.0]);
    let after = rect(&app, Target::Bar);
    assert!((after.x - bar.x).abs() < 0.01 && (after.y - bar.y).abs() < 0.01);
    assert!(app.config.filter_bar_position().is_some());
}

#[test]
fn reset_keeps_other_object() {
    let mut app = begin();
    app.config.set_key(skwd_config::keys::selector::SLICE_HEIGHT, json!(300));
    let search = rect(&app, Target::Search);
    let from = search.centre();
    drag(&mut app, from, [from[0] - 90.0, from[1] + 70.0]);
    let from = rect(&app, Target::Picker).centre();
    drag(&mut app, from, [from[0] + 50.0, from[1] + 30.0]);
    let picker = rect(&app, Target::Picker);
    select(&mut app, Target::Search);
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Reset));
    settle(&mut app);
    assert_eq!(rect(&app, Target::Search), search);
    assert_eq!(rect(&app, Target::Picker), picker);
    assert_eq!(app.config.num_path(skwd_config::keys::selector::SLICE_HEIGHT), 300.0);
    assert_eq!(steps(&app).last().map(String::as_str), Some("arrange-step-reset"));
}

#[test]
fn browse_inputs_are_blocked() {
    let mut app = begin();
    let before = app.config.root().clone();
    let index = app.scene.current;
    let _ = update(&mut app, Message::Click(10.0, 10.0, crate::domain::input::MouseButton::Left));
    let _ = update(&mut app, Message::Wheel(5.0));
    let _ = update(&mut app, Message::KeyNext);
    assert!(app.panels.arrange.is_some());
    assert_eq!(app.scene.current, index);
    assert_eq!(app.config.root(), &before);
}

#[test]
fn exit_cancels_session() {
    let mut app = begin();
    let before = crate::app::update::arrange::snapshot(&app);
    let from = rect(&app, Target::Search).centre();
    drag(&mut app, from, [from[0] - 50.0, from[1] + 50.0]);
    let _ = update(&mut app, Message::Exit);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
    assert_eq!(crate::app::update::arrange::snapshot(&app), before);
}

#[test]
fn state_lists_plates() {
    let app = begin();
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    let plates = state["arrange"]["plates"].as_array().unwrap();
    let listed = app.panels.arrange.as_ref().unwrap().editor.plates();
    assert_eq!(plates.len(), listed.len());
    for (id, _) in listed {
        assert!(plates.iter().any(|plate| plate["id"] == id.as_str()), "{id}");
    }
    assert_eq!(state["arrange"]["ready"], json!(true));
}

#[test]
fn plates_on_screen() {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::selector::DISPLAY_MODE, json!("wall"));
    app.scene.viewport = VIEWPORT;
    app.apply_layout();
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    select(&mut app, Target::Picker);
    let editor = &app.panels.arrange.as_ref().unwrap().editor;
    let frame = editor.framed().expect("frame");
    let scale = app.config.ui_scale();
    let stage = crate::frontend::arrange::stage([VIEWPORT.0, VIEWPORT.1], &editor.studio, scale);
    let top = stage.at[1];
    let drawn = |at: [f32; 2]| [stage.at[0] + at[0] * stage.zoom, top + at[1] * stage.zoom];
    let corners = [[frame.x, frame.y], [frame.right(), frame.bottom()]].map(drawn);
    let gems: Vec<[f32; 2]> = editor
        .plates()
        .into_iter()
        .filter(|(id, _)| id.starts_with("gem:"))
        .map(|(_, rect)| rect.centre())
        .collect();
    assert!(!gems.is_empty(), "no gems");
    for corner in corners {
        let near =
            |gem: &[f32; 2]| (gem[0] - corner[0]).abs() < 0.5 && (gem[1] - corner[1]).abs() < 0.5;
        assert!(gems.iter().any(near), "{corner:?} not in {gems:?}");
    }
}

#[test]
fn held_escape_closes_once() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    select(&mut app, Target::Picker);
    let press = || Message::KeyPressed(Key::Named(Named::Escape), Modifiers::empty(), None);
    let _ = update(&mut app, press());
    let steps = app.panels.arrange.as_ref().map(|session| session.history.entries().len());
    let _ = update(&mut app, press());
    let session = app.panels.arrange.as_ref().expect("editor closing");
    assert_eq!(session.closing, Some(crate::app::state::arrange::Closing::Cancelled));
    assert_eq!(Some(session.history.entries().len()), steps);
}

#[test]
fn escape_closes_selected() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    select(&mut app, Target::Picker);
    assert!(app.panels.arrange.as_ref().unwrap().editor.selected().is_some());
    let _ =
        update(&mut app, Message::KeyPressed(Key::Named(Named::Escape), Modifiers::empty(), None));
    let session = app.panels.arrange.as_ref().expect("editor closing");
    assert_eq!(session.closing, Some(crate::app::state::arrange::Closing::Cancelled));
}

#[test]
fn lighthouse_pins_bar() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::selector::DISPLAY_MODE, json!("lighthouse"));
    app.scene.viewport = VIEWPORT;
    app.apply_layout();
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    while app.panels.arrange.as_ref().unwrap().editor.selected() != Some(Target::Bar) {
        key(&mut app, Key::Named(Named::Tab), Modifiers::empty());
    }
    let bar = rect(&app, Target::Bar);
    let from = bar.centre();
    drag(&mut app, from, [from[0] - 120.0, from[1] - 60.0]);
    assert_eq!(rect(&app, Target::Bar), bar);
    assert!(app.config.filter_bar_position().is_none());
    assert_eq!(steps(&app), ["arrange-step-start"]);
    let (_, at) = button(&app, 0);
    drag(&mut app, at, [at[0] + 40.0, at[1] - 200.0]);
    assert!(app.chrome.bar.reorder.is_none());
    assert!(app.config.filter_bar_hidden_buttons().is_empty());
}

#[test]
fn cancel_counts_changes() {
    let mut app = begin();
    let before = crate::app::update::arrange::snapshot(&app);
    assert_eq!(app.panels.arrange.as_ref().unwrap().changes, 0);
    let from = rect(&app, Target::Search).centre();
    drag(&mut app, from, [from[0] - 60.0, from[1] + 40.0]);
    assert!(app.panels.arrange.as_ref().unwrap().changes > 0);
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Cancel));
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
    assert_eq!(crate::app::update::arrange::snapshot(&app), before);
}

#[test]
fn object_buttons_select() {
    let mut app = begin();
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Bar)));
    let editor = &app.panels.arrange.as_ref().unwrap().editor;
    assert_eq!(editor.selected(), Some(Target::Bar));
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Transitions)));
    let editor = &app.panels.arrange.as_ref().unwrap().editor;
    assert_eq!(editor.selected(), None);
    assert_eq!(editor.studio.object, Object::Transitions);
}

#[test]
fn zoom_follows_stage() {
    let mut app = begin();
    let fitted = app.panels.arrange.as_ref().unwrap().editor.zoom;
    assert!(fitted < 1.0);
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Panel));
    let wider = app.panels.arrange.as_ref().unwrap().editor.zoom;
    assert!(wider > fitted);
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Zoom(Zoom::Full)));
    assert_eq!(app.panels.arrange.as_ref().unwrap().editor.zoom, 1.0);
}

#[test]
fn play_replays_opening() {
    let mut app = begin();
    assert!(app.scene.open_fade_settled());
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Play));
    assert!(!app.scene.open_fade_settled() || app.scene.open_fade_ms() <= 0.0);
    settle(&mut app);
    assert!(app.scene.open_fade_settled());
}
