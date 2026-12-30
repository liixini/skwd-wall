use super::*;
use crate::frontend::settings::SettingsMsg;
use crate::infrastructure::runtime::Wake;
use skwd_config::keys::{general::SETTINGS_WALLPAPER, system::MONITOR};

const THUMB_A: &str = "/thumbs/a.png.png";
const THUMB_B: &str = "/thumbs/b.png.png";

fn placed(name: &str) -> Value {
    let mut item = static_wall(name, 1);
    item["path"] = json!(format!("/wall/{name}"));
    item
}

fn output(name: &str, path: &str) -> Value {
    json!({"name": name, "type": "static", "path": path})
}

fn seeded(mode: &str) -> App {
    let mut app = test_app();
    seed(&mut app, &[placed("a.png"), placed("b.png")]);
    app.config.set_key(SETTINGS_WALLPAPER, json!(mode));
    app
}

fn with_outputs(app: &mut App, outputs: &[Value]) {
    app.on_result(Pending::Outputs, &json!({ "outputs": outputs }));
}

#[test]
fn applied_uses_picker_output() {
    let mut app = seeded("applied");
    with_outputs(&mut app, &[output("DP-1", "/wall/a.png"), output("DP-2", "/wall/b.png")]);
    app.runtime_state.picker_output = Some("DP-2".into());

    assert_eq!(app.settings_preview_path(), THUMB_B);
}

#[test]
fn applied_falls_back_main() {
    for (picker, monitor, current, expected) in [
        (None, "DP-2", 0, THUMB_B),
        (Some("DP-3"), "DP-2", 0, THUMB_B),
        (None, "", 1, THUMB_A),
        (Some("DP-3"), "", 1, THUMB_A),
    ] {
        let mut app = seeded("applied");
        app.config.set_key(MONITOR, json!(monitor));
        with_outputs(&mut app, &[output("DP-1", "/wall/a.png"), output("DP-2", "/wall/b.png")]);
        app.runtime_state.picker_output = picker.map(String::from);
        app.scene.set_current(current, app.library_session.filtered.len());

        assert_eq!(app.settings_preview_path(), expected, "{picker:?} {monitor}");
    }
}

#[test]
fn applied_skips_raw_files() {
    let mut app = seeded("applied");
    with_outputs(&mut app, &[output("DP-2", "/wall/b.png"), output("DP-1", "/elsewhere/raw.png")]);
    app.runtime_state.picker_output = Some("DP-1".into());

    assert_eq!(
        app.daemon.output_wallpaper_art.get("DP-1").and_then(|art| art.image.as_deref()),
        Some("/elsewhere/raw.png")
    );
    assert_eq!(app.settings_preview_path(), THUMB_A);
}

#[test]
fn selected_by_default() {
    for mode in [Value::Null, json!("selected"), json!("hovered")] {
        let mut app = test_app();
        seed(&mut app, &[placed("a.png"), placed("b.png")]);
        if !mode.is_null() {
            app.config.set_key(SETTINGS_WALLPAPER, mode.clone());
        }
        with_outputs(&mut app, &[output("DP-1", "/wall/b.png")]);
        app.runtime_state.picker_output = Some("DP-1".into());

        assert_eq!(app.settings_preview_path(), THUMB_A, "{mode}");
    }
}

#[test]
fn outputs_follow_open_settings() {
    let mut app = seeded("applied");
    app.runtime_state.picker_output = Some("DP-1".into());
    let _ = update(&mut app, Message::ToggleSettings);
    assert_eq!(app.panels.settings.preview_desired_path, THUMB_A);

    app.daemon.pending.insert(7, Pending::Outputs);
    let result = json!({ "outputs": [output("DP-1", "/wall/b.png")] });
    let reply = IpcMsg::Response { id: 7, result: Some(result), error: None };
    let _ = update(&mut app, Message::Daemon(Wake::Ipc(reply)));

    assert_eq!(app.panels.settings.preview_desired_path, THUMB_B);
}

#[test]
fn pick_switches_live() {
    let mut app = seeded("selected");
    with_outputs(&mut app, &[output("DP-1", "/wall/b.png")]);
    app.runtime_state.picker_output = Some("DP-1".into());
    let _ = update(&mut app, Message::ToggleSettings);
    assert_eq!(app.panels.settings.preview_desired_path, THUMB_A);

    let pick = SettingsMsg::Pick(SETTINGS_WALLPAPER.into(), "applied".into());
    let _ = update(&mut app, Message::Settings(pick));

    assert_eq!(app.panels.settings.preview_desired_path, THUMB_B);
}

fn library_reply(app: &mut App, walls: &[Value]) {
    app.request_library_list();
    let id = *app.daemon.pending.iter().find(|(_, kind)| **kind == Pending::List).unwrap().0;
    let reply = IpcMsg::Response { id, result: Some(json!({ "wallpapers": walls })), error: None };
    let _ = update(app, Message::Daemon(Wake::Ipc(reply)));
}

#[test]
fn library_after_outputs() {
    let mut app = test_app();
    app.config.set_key(SETTINGS_WALLPAPER, json!("applied"));
    with_outputs(&mut app, &[output("DP-1", "/wall/b.png")]);
    app.runtime_state.picker_output = Some("DP-1".into());
    library_reply(&mut app, &[placed("a.png"), placed("b.png")]);

    assert_eq!(app.settings_preview_path(), THUMB_B);
}

#[test]
fn library_arrives_settings_open() {
    let mut app = test_app();
    app.config.set_key(SETTINGS_WALLPAPER, json!("applied"));
    with_outputs(&mut app, &[output("DP-1", "/wall/b.png")]);
    app.runtime_state.picker_output = Some("DP-1".into());
    let _ = update(&mut app, Message::ToggleSettings);
    library_reply(&mut app, &[placed("a.png"), placed("b.png")]);

    assert_eq!(app.panels.settings.preview_desired_path, THUMB_B);
}

const THUMB_NEW: &str = "/thumbs/new.png";

#[test]
fn replaced_thumbnail_shows() {
    let mut app = seeded("applied");
    with_outputs(&mut app, &[output("DP-1", "/wall/b.png")]);
    app.runtime_state.picker_output = Some("DP-1".into());
    assert_eq!(app.settings_preview_path(), THUMB_B);

    app.on_event(
        wall_proto::ev::THUMBNAIL_UPDATED,
        &json!({"key": "static:b.png", "thumb": THUMB_NEW}),
    );

    assert_eq!(app.settings_preview_path(), THUMB_NEW);
}

#[test]
fn library_fills_video_art() {
    let mut app = test_app();
    let mut clip = wall("clip.mp4", "video", 1, 0);
    clip["video_file"] = json!("/wall/clip.mp4");
    let video = json!({"name": "DP-1", "type": "video", "path": "/wall/clip.mp4"});
    with_outputs(&mut app, &[video]);
    assert!(app.daemon.output_wallpaper_art["DP-1"].image.is_none());
    library_reply(&mut app, &[clip]);

    assert_eq!(
        app.daemon.output_wallpaper_art.get("DP-1").and_then(|art| art.image.as_deref()),
        Some("/thumbs/clip.mp4.png")
    );
}
