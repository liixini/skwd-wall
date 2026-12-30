use super::*;
use crate::app::runtime::APPLY_FAILED;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::frontend::browser::BrowserMsg;
use crate::frontend::settings::SettingsMsg;

const MISSING: &str = "image /wp/a.png: No such file or directory (os error 2)";

fn tracked(app: &App) -> Option<u64> {
    let found = app.daemon.pending.iter().find(|(_, kind)| matches!(kind, Pending::Apply { .. }));
    found.map(|(id, _)| *id)
}

fn apply(app: &mut App) -> u64 {
    seed(app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    let _ = update(app, Message::ApplyCurrent);
    app.runtime_state.toast = None;
    tracked(app).expect("apply tracked")
}

fn browser_app(source: Source, item: BrowserItem) -> App {
    let mut app = test_app();
    let mut browser = Browser::new(source);
    browser.session.items.push(item);
    app.source_browser.browser = Some(browser);
    app
}

fn output_app() -> App {
    let mut app = test_app();
    app.daemon.output_statuses = vec![OutputStatus {
        name: "DP-1".into(),
        kind: MediaKind::Static,
        path: "/wp/a.png".into(),
        ..Default::default()
    }];
    app
}

fn toast(app: &App) -> Option<&str> {
    app.runtime_state.toast.as_ref().map(|(text, _)| text.as_str())
}

#[test]
fn error_reply_toasts() {
    let mut app = test_app();
    let id = apply(&mut app);
    reject_with_code(&mut app, id, -32602, "Plasma D-Bus call failed");
    let expected = apply_error_message(APPLY_FAILED, "Plasma D-Bus call failed");
    assert_eq!(toast(&app), Some(expected.as_str()));
    assert!(app.daemon.pending.is_empty());
}

#[test]
fn success_reply_quiet() {
    let mut app = test_app();
    let id = apply(&mut app);
    respond(&mut app, id, json!({"applied": "/wp/a.png"}));
    assert_eq!(toast(&app), None);
    assert!(app.daemon.pending.is_empty());
}

#[test]
fn event_keeps_kind() {
    let mut app = test_app();
    let id = apply(&mut app);
    app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({
            "request_id": id, "ok": false, "output": "*", "apply_token": apply_token(&app, id),
            "error_kind": "file_missing", "detail": MISSING
        }),
    );
    reject_with_code(&mut app, id, -1, MISSING);
    assert_eq!(toast(&app), Some(apply_error_message("file_missing", MISSING).as_str()));
}

#[test]
fn browser_apply_tracked() {
    let mut item = browser_item("w1");
    item.downloaded_path = Some("/wp/w1.jpg".into());
    let mut app = browser_app(Source::Wallhaven, item);
    let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
    assert!(tracked(&app).is_some());
}

#[test]
fn steam_apply_tracked() {
    let mut item = browser_item("w1");
    item.downloaded = true;
    let mut app = browser_app(Source::Steam, item);
    let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
    assert!(tracked(&app).is_some());
}

#[test]
fn download_apply_tracked() {
    let mut app = browser_app(Source::Wallhaven, browser_item("w1"));
    let browser = app.source_browser.browser.as_mut().unwrap();
    browser.session.pending_apply = Some("w1".into());
    app.on_event(
        wall_proto::ev::DOWNLOAD,
        &json!({"id": "w1", "status": "done", "path": "/wp/w1.jpg"}),
    );
    assert!(tracked(&app).is_some());
}

#[test]
fn commit_apply_tracked() {
    let mut app = test_app();
    let id = app.call_tracked("effects.commit", json!({}), Pending::EffectsCommit { apply: true });
    respond(&mut app, id, json!({"output": "/wp/a.png"}));
    assert!(tracked(&app).is_some());
}

#[test]
fn fill_pick_tracked() {
    let mut app = output_app();
    let pick = SettingsMsg::Pick("display.fillModes.DP-1".into(), "fit".into());
    let _ = update(&mut app, Message::Settings(pick));
    assert!(tracked(&app).is_some());
}

#[test]
fn background_commit_tracked() {
    let mut app = output_app();
    let commit = SettingsMsg::BackgroundCommit(String::new());
    let _ = update(&mut app, Message::Settings(commit));
    assert!(tracked(&app).is_some());
}

#[test]
fn disconnect_drain_quiet() {
    let mut app = test_app();
    apply(&mut app);
    app.daemon.connected = false;
    app.handle_ipc(IpcMsg::Disconnected);
    assert_eq!(toast(&app), None);
}

#[test]
fn foreign_event_ignored() {
    let mut app = test_app();
    let id = apply(&mut app);
    app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({"request_id": id, "ok": false, "output": "*", "apply_token": "other-client", "error_kind": "file_missing"}),
    );
    assert!(app.daemon.pending.contains_key(&id));
}

#[test]
fn apply_sends_token() {
    let mut app = test_app();
    let id = apply(&mut app);
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .rev()
        .find(|(method, _)| method == wall_proto::rpc::WALL_APPLY)
        .expect("apply sent");
    assert_eq!(params[wall_proto::apply_fields::APPLY_TOKEN], json!(apply_token(&app, id)));
}

#[test]
fn tokenless_event_toasts() {
    let mut app = test_app();
    let id = apply(&mut app);
    app.on_event(
        wall_proto::ev::APPLY_RESULT,
        &json!({"request_id": id, "ok": false, "output": "*", "error_kind": "file_missing", "detail": MISSING}),
    );
    assert!(app.daemon.pending.contains_key(&id));
    assert_eq!(toast(&app), Some(apply_error_message("file_missing", MISSING).as_str()));
}

fn apply_scene(assets: &std::path::Path, video: &str) -> App {
    let mut app = test_app();
    let scene = tempfile::tempdir().unwrap();
    app.config.set_key(skwd_config::keys::paths::STEAM_WE_ASSETS, json!(assets));
    let mut item = wall("scene", "we", 1, 0);
    item["we_id"] = json!("w1");
    item["path"] = json!(scene.path());
    item["video_file"] = json!(video);
    seed(&mut app, &[item]);
    warm_assets(&mut app);
    let _ = update(&mut app, Message::ApplyCurrent);
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.apply"));
    app
}

#[test]
fn scene_without_assets() {
    let assets = tempfile::tempdir().unwrap();
    let app = apply_scene(assets.path(), "");
    let expected = crate::i18n::tr("status-we-assets-missing");
    assert_eq!(toast(&app), Some(expected));
}

#[test]
fn scene_with_assets() {
    let assets = tempfile::tempdir().unwrap();
    std::fs::create_dir(assets.path().join("shaders")).unwrap();
    assert_eq!(toast(&apply_scene(assets.path(), "")), None);
}

#[test]
fn env_assets_quiet() {
    let assets = tempfile::tempdir().unwrap();
    std::fs::create_dir(assets.path().join("shaders")).unwrap();
    let mut app = workshop_item("Scene", true);
    app.runtime_state.we_assets_env = Some(assets.path().to_string_lossy().into_owned());
    warm_assets(&mut app);
    let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
    assert_eq!(toast(&app), None);
}

#[test]
fn we_video_quiet() {
    let assets = tempfile::tempdir().unwrap();
    assert_eq!(toast(&apply_scene(assets.path(), "/steam/clip.mp4")), None);
}

fn workshop_item(tags: &str, downloaded: bool) -> App {
    let mut item = browser_item("w1");
    item.category = tags.into();
    item.downloaded = downloaded;
    browser_app(Source::Steam, item)
}

#[test]
fn workshop_apply_warns() {
    let warning = crate::i18n::tr("status-we-assets-missing");
    for (tags, expected) in [("Anime, Scene", Some(warning)), ("Video", None)] {
        let mut app = workshop_item(tags, true);
        warm_assets(&mut app);
        let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
        assert!(tracked(&app).is_some());
        assert_eq!(toast(&app), expected, "{tags}");
    }
}

#[test]
fn workshop_download_warns() {
    let warning = crate::i18n::tr("status-we-assets-missing");
    for (tags, expected) in [("Scene", Some(warning)), ("Video", None)] {
        let mut app = workshop_item(tags, false);
        warm_assets(&mut app);
        let browser = app.source_browser.browser.as_mut().unwrap();
        browser.session.pending_apply = Some("w1".into());
        app.on_event(wall_proto::ev::DOWNLOAD, &json!({"id": "w1", "status": "done"}));
        assert!(tracked(&app).is_some());
        assert_eq!(toast(&app), expected, "{tags}");
    }
}

#[test]
fn scanned_scene_library() {
    let library = tempfile::tempdir().unwrap();
    let scene = library.path().join("steamapps/workshop/content/431960/w1");
    std::fs::create_dir_all(&scene).unwrap();
    let shaders = library.path().join("steamapps/common/wallpaper_engine/assets/shaders");
    std::fs::create_dir_all(shaders).unwrap();
    let mut app = workshop_item("Scene", true);
    let mut item = wall("scene", "we", 1, 0);
    item["we_id"] = json!("w1");
    item["path"] = json!(scene);
    seed(&mut app, &[item]);
    warm_assets(&mut app);
    let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
    assert_eq!(toast(&app), None);
}

#[test]
fn custom_steam_found() {
    let steam = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(steam.path().join("steamapps/workshop/content/431960")).unwrap();
    let shaders = steam.path().join("steamapps/common/wallpaper_engine/assets/shaders");
    std::fs::create_dir_all(shaders).unwrap();
    let mut app = workshop_item("Scene", true);
    app.config.set_key(skwd_config::keys::paths::STEAM, json!(steam.path()));
    warm_assets(&mut app);
    let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
    assert_eq!(toast(&app), None);
    app.check_we_assets();
    assert!(!app.panels.settings.we_assets_missing);
}

fn handed(app: &App) -> Option<wall_proto::transitions::Notice> {
    let calls = drain_calls(app);
    let (_, params) = calls.iter().find(|(method, _)| method == wall_proto::rpc::WALL_APPLY)?;
    let notice = params.get(wall_proto::apply_fields::NOTICE)?.clone();
    Some(serde_json::from_value(notice).expect("notice"))
}

fn closes_on_apply(app: &mut App) {
    app.config.set_key(skwd_config::keys::general::CLOSE_ON_SELECTION, json!(true));
}

#[test]
fn closing_pick_hands() {
    let warning = crate::i18n::tr("status-we-assets-missing");
    for (video, expected) in [("", Some(warning)), ("/steam/clip.mp4", None)] {
        let assets = tempfile::tempdir().unwrap();
        let mut app = test_app();
        closes_on_apply(&mut app);
        app.config.set_key(skwd_config::keys::paths::STEAM_WE_ASSETS, json!(assets.path()));
        let mut item = wall("scene", "we", 1, 0);
        item["we_id"] = json!("w1");
        item["video_file"] = json!(video);
        seed(&mut app, &[item]);
        warm_assets(&mut app);
        let _ = update(&mut app, Message::ApplyCurrent);
        let notice = handed(&app).expect("handed");
        assert_eq!(notice.assets_warning(), expected, "{video}");
        assert_eq!(toast(&app), None);
    }
}

#[test]
fn closing_browser_hands() {
    let warning = crate::i18n::tr("status-we-assets-missing");
    for (tags, expected) in [("Scene", Some(warning)), ("Video", None)] {
        for downloaded in [true, false] {
            let mut app = workshop_item(tags, downloaded);
            closes_on_apply(&mut app);
            warm_assets(&mut app);
            if downloaded {
                let _ = update(&mut app, Message::Browser(BrowserMsg::Apply("w1".into())));
            } else {
                let browser = app.source_browser.browser.as_mut().unwrap();
                browser.session.pending_apply = Some("w1".into());
                app.on_event(wall_proto::ev::DOWNLOAD, &json!({"id": "w1", "status": "done"}));
            }
            let notice = handed(&app);
            let sent = notice.as_ref().and_then(|notice| notice.assets_warning());
            assert_eq!(sent, expected, "{tags} {downloaded}");
            assert_eq!(notice.is_some(), expected.is_some(), "{tags} {downloaded}");
            assert_eq!(toast(&app), None);
        }
    }
}

#[test]
fn exit_pick_hands() {
    let dir = tempfile::tempdir().unwrap();
    let assets = tempfile::tempdir().unwrap();
    let (mut app, _rx) = crescents::nest_app(&dir, "we", "crescents", 3);
    app.config.set_key(skwd_config::keys::paths::STEAM_WE_ASSETS, json!(assets.path()));
    warm_assets(&mut app);
    let _ = update(&mut app, Message::ApplyCurrent);
    assert!(app.scene.exiting());
    let notice = handed(&app).expect("handed");
    assert_eq!(notice.assets_warning(), Some(crate::i18n::tr("status-we-assets-missing")));
    assert_eq!(toast(&app), None);
}

#[test]
fn handed_notice_resets() {
    let mut app = super::test_app();
    let mut closing = serde_json::json!({});
    app.hand_notice(&mut closing);
    app.call_apply(closing);
    assert!(app.runtime_state.notice_handed);
    app.call_apply(serde_json::json!({}));
    assert!(!app.runtime_state.notice_handed);
}

#[test]
fn cold_apply_warns_later() {
    let assets = tempfile::tempdir().unwrap();
    let scene = tempfile::tempdir().unwrap();
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::paths::STEAM_WE_ASSETS, json!(assets.path()));
    let mut item = wall("scene", "we", 1, 0);
    item["we_id"] = json!("w1");
    item["path"] = json!(scene.path());
    seed(&mut app, &[item]);
    let mut woken = assets_channel(&mut app);
    let locates = crate::infrastructure::capabilities::LOCATES.with(std::cell::Cell::get);
    let _ = update(&mut app, Message::ApplyCurrent);
    assert_eq!(crate::infrastructure::capabilities::LOCATES.with(std::cell::Cell::get), locates);
    assert_eq!(toast(&app), None);
    settle_assets(&mut app, &mut woken);
    assert_eq!(toast(&app), Some(crate::i18n::tr("status-we-assets-missing")));
}
