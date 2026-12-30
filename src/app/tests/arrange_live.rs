use super::*;
use crate::frontend::arrange::ArrangeMsg;

fn begin() -> App {
    let mut app = test_app();
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    for _ in 0..240 {
        crate::app::update::arrange::tick(&mut app, 1.0 / 60.0);
    }
    app
}

#[test]
fn live_blocks_side_effects() {
    let mut app = begin();
    let _ = drain_calls(&app);
    for message in [
        Message::ApplyCurrent,
        Message::ApplyRandom,
        Message::ToggleRandomRotate,
        Message::KeyFavourite,
        Message::KeyFlip,
        Message::ToggleAudioPanel,
        Message::OpenPlaylists,
    ] {
        let _ = update(&mut app, message);
    }
    assert!(drain_calls(&app).is_empty());
    assert!(!app.scene.flip_open());
}

#[test]
fn cancel_preserves_external() {
    let mut app = begin();
    let original = app.config.root().clone();
    app.config.set_key("filterBar.position.x", json!(25));
    let mut external = original.clone();
    external["unrelated"] = json!("external");
    std::fs::write(&app.config.path, serde_json::to_vec(&external).unwrap()).unwrap();
    app.config.drop_layout(&original);
    assert_eq!(app.config.root()["unrelated"], "external");
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(&app.config.path).unwrap()).unwrap(),
        external
    );
}

#[test]
fn done_merges_external() {
    let mut app = begin();
    let original = app.config.root().clone();
    app.config.set_key("filterBar.position.x", json!(25));
    let mut external = original.clone();
    external["unrelated"] = json!("external");
    std::fs::write(&app.config.path, serde_json::to_vec(&external).unwrap()).unwrap();
    finish_layout(&mut app, &original).unwrap();
    assert_eq!(app.config.root()["unrelated"], "external");
    assert_eq!(app.config.root()["filterBar"]["position"]["x"], 25);
}

#[test]
fn done_rejects_conflict() {
    let mut app = begin();
    let original = app.config.root().clone();
    app.config.set_key("filterBar.position.x", json!(25));
    let mut external = app.config.root().clone();
    external["filterBar"]["position"]["x"] = json!(75);
    std::fs::write(&app.config.path, serde_json::to_vec(&external).unwrap()).unwrap();
    assert!(finish_layout(&mut app, &original).is_err());
    assert!(app.config.is_transient());
    assert_eq!(app.config.root()["filterBar"]["position"]["x"], 25);
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(&app.config.path).unwrap()).unwrap(),
        external
    );
}

#[test]
fn stage_click_selects() {
    let mut app = test_app();
    app.scene.viewport = (1280.0, 720.0);
    seed(&mut app, &[wall("first", "static", 0, 0), wall("second", "static", 1, 1)]);
    let _ = update(&mut app, Message::SetViewMode(String::from("wall")));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 120);
    let hit = app.scene.render.hits.iter().find(|hit| hit.index == 1).unwrap();
    let (x, y) = (hit.cx, hit.cy);
    let _ = drain_calls(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    assert_eq!(app.scene.current, 1);
    assert!(drain_calls(&app).is_empty());
    assert!(app.panels.arrange.is_some());
}

#[test]
fn malformed_config_stays_transient() {
    let mut app = begin();
    let original = app.config.root().clone();
    std::fs::write(&app.config.path, "{").unwrap();
    assert!(finish_layout(&mut app, &original).is_err());
    assert!(app.config.is_transient());
    assert_eq!(std::fs::read_to_string(&app.config.path).unwrap(), "{");
}

#[test]
fn done_merges_sibling_keys() {
    let mut app = begin();
    let original = app.config.root().clone();
    app.config.set_key("filterBar.position.x", json!(25));
    let mut external = original.clone();
    external["filterBar"] = json!({"position": {"y": 75}});
    std::fs::write(&app.config.path, serde_json::to_vec(&external).unwrap()).unwrap();
    finish_layout(&mut app, &original).unwrap();
    assert_eq!(app.config.root()["filterBar"]["position"], json!({"x": 25, "y": 75}));
}

#[test]
fn slow_save_holds_studio() {
    use crate::app::state::arrange::Closing;
    let (release, held) = std::sync::mpsc::channel::<()>();
    let writer = crate::infrastructure::config::Writer::spawned();
    writer.run(move || {
        let _ = held.recv();
    });
    let mut app = begin();
    app.config.save_through(writer);
    app.config.set_key("filterBar.position.x", json!(25));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    refresh_arrange_outputs(&mut app);
    assert_eq!(app.panels.arrange.as_ref().unwrap().closing, Some(Closing::Saving));
    app.config.set_key("filterBar.position.y", json!(40));

    drop(release);
    writer.drain();
    let _ = update(&mut app, Message::Daemon(crate::infrastructure::runtime::Wake::Saved));
    assert_eq!(app.panels.arrange.as_ref().unwrap().closing, Some(Closing::Saved));
    writer.drain();
    let saved: Value = serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
    assert_eq!(saved["filterBar"]["position"], json!({"x": 25, "y": 40}));
}

#[test]
fn late_failure_keeps_studio() {
    let writer = crate::infrastructure::config::Writer::spawned();
    let mut app = begin();
    app.config.save_through(writer);
    app.config.set_key("filterBar.position.x", json!(25));
    std::fs::write(&app.config.path, "{").unwrap();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    refresh_arrange_outputs(&mut app);
    writer.drain();
    let _ = update(&mut app, Message::Daemon(crate::infrastructure::runtime::Wake::Saved));
    assert!(app.panels.arrange.as_ref().unwrap().closing.is_none());
    assert!(app.config.is_transient());
    assert!(app.runtime_state.toast.is_some());
}
