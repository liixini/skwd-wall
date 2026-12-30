use serde_json::{Value, json};
use skwd_config::keys::paper::WALLPAPER_LAYER;

use super::{App, answer, app_from, asked, test_app};
use crate::app::helpers::layer_notice::ASKED;
use crate::frontend::components::modal::Choice;
use crate::infrastructure::ipc::IpcMsg;

const BETA_29: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../skwd-deck/crates/skwd-config/fixtures/releases/v1.0.0-beta.29.json"
);
const TITLE: &str = "Move videos to the Background layer?";

fn upgraded() -> App {
    let mut config: Value =
        serde_json::from_str(&std::fs::read_to_string(BETA_29).unwrap()).unwrap();
    config.as_object_mut().unwrap().remove("paths");
    shown(app_from(config))
}

fn shown(mut app: App) -> App {
    app.runtime_state.overlay = Some(iced::window::Id::unique());
    app
}

fn beta_29() -> App {
    let mut app = upgraded();
    app.handle_ipc(IpcMsg::Connected { list_id: 0 });
    app
}

fn reopen(app: &mut App) {
    app.runtime_state.stashed = true;
    let _ = crate::app::warm::reappear(app);
}

fn saved_asked(app: &App) -> bool {
    let saved: Value =
        serde_json::from_slice(&std::fs::read(&app.config.state.path).unwrap()).unwrap();
    skwd_config::bool_at(&saved, ASKED, false)
}

#[test]
fn beta_29_bottom_asks() {
    let app = beta_29();
    assert_eq!(asked(&app), Some(TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: Video and scene wallpapers"), "{}", ask.prose());
    assert_eq!(ask.dismiss.as_ref().map(|keep| keep.label.as_str()), Some("Keep Bottom"));
    assert_eq!(ask.confirm.label, "Switch to Background");
}

#[test]
fn switch_moves_to_background() {
    let mut app = beta_29();
    answer(&mut app, Choice::Confirm);
    assert_eq!(app.config.str_path(WALLPAPER_LAYER), "background");
    assert!(saved_asked(&app));
    reopen(&mut app);
    assert_eq!(asked(&app), None);
}

#[test]
fn keep_stays_bottom_once() {
    let mut app = beta_29();
    answer(&mut app, Choice::Dismiss);
    assert_eq!(app.config.str_path(WALLPAPER_LAYER), "bottom");
    assert!(saved_asked(&app));
    reopen(&mut app);
    app.handle_ipc(IpcMsg::Connected { list_id: 0 });
    assert_eq!(asked(&app), None);
}

fn never_asked(app: App) {
    let mut app = shown(app);
    app.handle_ipc(IpcMsg::Connected { list_id: 0 });
    reopen(&mut app);
    assert_eq!(asked(&app), None);
}

#[test]
fn others_never_asked() {
    never_asked(test_app());
    never_asked(app_from(json!({ "paper": { "wallpaperLayer": "top" } })));
}

#[test]
fn waits_for_show() {
    let mut app = upgraded();
    app.runtime_state.stashed = true;
    app.handle_ipc(IpcMsg::Connected { list_id: 0 });
    assert_eq!(asked(&app), None);
    let _ = crate::app::warm::reappear(&mut app);
    assert_eq!(asked(&app), Some(TITLE));
}
