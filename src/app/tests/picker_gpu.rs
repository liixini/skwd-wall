use serde_json::json;
use skwd_config::keys::performance::GPU_DEVICE;

use iced::keyboard::{Key, Modifiers, key::Named};

use super::{App, CLOSE_FRAMES, Message, answer, app_from, test_app, tick_frames, update};
use crate::contracts::capabilities::{GraphicsDevice, PickerGpu};
use crate::frontend::components::modal::Choice;
use crate::frontend::settings::SettingsMsg;

const NVIDIA: &str = "pci:0000:01:00.0";
const RADEON: &str = "pci:0000:c5:00.0";
const GEFORCE: &str = "NVIDIA GeForce RTX 4070 Max-Q / Mobile";
const RADEON_NAME: &str = "AMD Phoenix1";
const ADAPTER: &str = "AMD Radeon 780M (RADV PHOENIX)";
const FIRST_FRAME: usize = 1;
const POLLS: usize = 3;

fn listed() -> Vec<GraphicsDevice> {
    vec![
        GraphicsDevice { id: NVIDIA.into(), name: GEFORCE.into() },
        GraphicsDevice { id: RADEON.into(), name: RADEON_NAME.into() },
    ]
}

fn adapter() -> String {
    ADAPTER.into()
}

fn picker(wanted: &str, held: Option<&str>, pinned: bool) -> App {
    let mut app = app_from(json!({ "performance": { "gpuDevice": wanted } }));
    app.runtime_state.gpu.picker = PickerGpu { device: held.map(str::to_owned), pinned };
    app.runtime_state.gpu.adapter = adapter;
    app.runtime_state.gpu.devices = listed;
    app
}

fn pick(app: &mut App, device: &str) {
    let _ = update(app, Message::Settings(SettingsMsg::Pick(GPU_DEVICE.into(), device.into())));
}

fn prompt(app: &App) -> Option<String> {
    crate::app::helpers::modal::shown(app).map(crate::app::helpers::modal::Ask::prose)
}

fn press(app: &mut App, key: Key) {
    let _ = update(app, Message::KeyPressed(key, Modifiers::empty(), None));
}

fn restarts() -> usize {
    crate::shell::RESTARTS.with(std::cell::Cell::get)
}

#[test]
fn pinned_names_held() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, NVIDIA);
    let text = prompt(&app).expect("restart prompt");
    assert!(text.contains(GEFORCE), "{text}");
    assert!(text.contains(RADEON_NAME), "{text}");
    assert!(!text.contains(ADAPTER), "{text}");
}

#[test]
fn unpinned_names_adapter() {
    let mut app = picker("auto", None, false);
    pick(&mut app, RADEON);
    let text = prompt(&app).expect("restart prompt");
    assert!(text.contains(RADEON_NAME), "{text}");
    assert!(text.contains(ADAPTER), "{text}");
}

#[test]
fn automatic_prompts() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, "auto");
    let text = prompt(&app).expect("restart prompt");
    assert!(text.contains(RADEON_NAME), "{text}");
}

#[test]
fn unplugged_counts_automatic() {
    let mut app = picker("auto", None, false);
    pick(&mut app, "pci:0000:09:00.0");
    assert_eq!(prompt(&app), None);
}

#[test]
fn matching_stays_quiet() {
    let mut app = picker("auto", Some(NVIDIA), false);
    pick(&mut app, NVIDIA);
    assert_eq!(prompt(&app), None);
}

#[test]
fn high_never_prompts() {
    let mut app = picker("auto", None, true);
    pick(&mut app, RADEON);
    assert_eq!(prompt(&app), None);
}

#[test]
fn outside_edit_prompts() {
    let mut app = picker(RADEON, Some(RADEON), false);
    let mut saved = app.config.document().clone();
    skwd_config::set(&mut saved, GPU_DEVICE, json!(NVIDIA));
    std::fs::write(&app.config.path, saved.to_string()).unwrap();
    assert!(app.adopt_external_config());
    assert!(prompt(&app).is_some());
}

#[test]
fn confirm_restarts() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, NVIDIA);
    let before = restarts();
    answer(&mut app, Choice::Confirm);
    assert_eq!(prompt(&app), None);
    assert_eq!(restarts(), before + 1);
}

#[test]
fn later_holds_off() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, NVIDIA);
    let before = restarts();
    answer(&mut app, Choice::Dismiss);
    assert_eq!(prompt(&app), None);
    assert_eq!(restarts(), before);
    pick(&mut app, NVIDIA);
    assert_eq!(prompt(&app), None);
}

#[test]
fn keys_blocked() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, NVIDIA);
    let help = iced::keyboard::Key::Character("?".into());
    let _ = update(&mut app, Message::KeyPressed(help, iced::keyboard::Modifiers::SHIFT, None));
    assert!(!app.input.help_open);
    assert!(prompt(&app).is_some());
}

#[test]
fn keys_answer() {
    for (key, choice, restarted) in
        [(Named::Escape, Choice::Dismiss, 0), (Named::Enter, Choice::Confirm, 1)]
    {
        let mut app = picker(RADEON, Some(RADEON), false);
        pick(&mut app, NVIDIA);
        let before = restarts();
        press(&mut app, Key::Named(key));
        assert_eq!(crate::app::helpers::modal::chosen(&app), Some(choice));
        let mut now = app.runtime_state.clock.now();
        tick_frames(&mut app, &mut now, FIRST_FRAME);
        assert!(prompt(&app).is_some(), "closing plays");
        tick_frames(&mut app, &mut now, CLOSE_FRAMES);
        assert_eq!(prompt(&app), None);
        assert_eq!(restarts(), before + restarted);
    }
}

#[test]
fn other_keys_wait() {
    let mut app = picker(RADEON, Some(RADEON), false);
    pick(&mut app, NVIDIA);
    for key in [Key::Named(Named::Space), Key::Named(Named::Tab), Key::Character("q".into())] {
        press(&mut app, key);
        assert_eq!(crate::app::helpers::modal::chosen(&app), None);
    }
    assert!(prompt(&app).is_some());
}

#[test]
fn studio_answers_restart() {
    let mut app = picker(RADEON, Some(RADEON), false);
    let _ = update(&mut app, Message::Arrange(crate::frontend::arrange::ArrangeMsg::Begin));
    assert!(app.panels.arrange.is_some());
    pick(&mut app, NVIDIA);
    let before = restarts();
    answer(&mut app, Choice::Confirm);
    assert!(prompt(&app).is_none());
    assert_eq!(restarts(), before + 1);
}

fn lookups() -> usize {
    crate::infrastructure::capabilities::NAME_LOOKUPS.with(std::cell::Cell::get)
}

#[test]
fn settings_name_gpus_once() {
    let mut app = test_app();
    let before = lookups();
    let open = crate::infrastructure::runtime::Wake::Command("tab layout".into());
    let _ = update(&mut app, Message::Daemon(open));
    for _ in 0..POLLS {
        let _ = crate::app::update::ui_state_json(&app);
    }
    assert!(app.panels.settings.open);
    assert!(lookups() - before <= 1, "{} name lookups", lookups() - before);
}
