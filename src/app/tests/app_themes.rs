use super::*;
use crate::contracts::daemon::{AppThemeRefreshTarget, AppThemeTarget};
use crate::frontend::components::modal::Choice;
use crate::frontend::settings::{ActionId, SettingsMsg};

fn status() -> Value {
    json!({"apps": [{"id": "kitty", "name": "Kitty", "installed": true,
        "config_found": true, "config_path": "/config/kitty/kitty.conf",
        "output_path": "/config/kitty/skwd-colors.conf", "enabled": false,
        "state": "ready", "detail": "", "can_enable": true, "can_disable": false,
        "can_adopt": false}]})
}

#[test]
fn switch_waits_for_service_confirmation_and_prevents_duplicate_requests() {
    let mut app = test_app();
    app.on_result(Pending::AppThemes, &status());
    let _ = drain_calls(&app);
    let action = Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true)));
    let _ = update(&mut app, action.clone());
    let _ = update(&mut app, action);
    let calls = drain_calls(&app);
    let changes: Vec<_> = calls.iter().filter(|(method, _)| method == "theme.app.set").collect();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].1, json!({"id": "kitty", "enabled": true, "adopt": false}));
    let row = &app.daemon.app_themes.as_ref().unwrap().apps[0];
    assert!(!row.enabled);
    assert_eq!(row.state, "busy");
    let mut confirmed = status();
    confirmed["apps"][0]["enabled"] = json!(true);
    confirmed["apps"][0]["state"] = json!("reload-sent");
    app.on_result(Pending::AppThemeSet, &confirmed);
    assert!(app.daemon.app_themes.as_ref().unwrap().apps[0].enabled);
}

#[test]
fn failed_setup_refreshes_status_and_unavailable_apps_cannot_be_enabled() {
    let mut app = test_app();
    let mut unavailable = status();
    unavailable["apps"][0]["can_enable"] = json!(false);
    app.on_result(Pending::AppThemes, &unavailable);
    let _ = drain_calls(&app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == "theme.app.set"));
    app.rpc_error(Pending::AppThemeSet, "config changed".into());
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "theme.apps"));
}

#[test]
fn app_search_targets_the_runtime_row_and_migration_is_explicit() {
    let mut app = test_app();
    let mut result = status();
    result["apps"][0]["can_enable"] = json!(false);
    result["apps"][0]["can_adopt"] = json!(true);
    result["apps"][0]["state"] = json!("conflict");
    app.on_result(Pending::AppThemes, &result);
    let found = crate::frontend::settings::search_settings("Kitty", &app.place_source());
    assert_eq!(found[0].tab, "colours-app-themes");
    assert_eq!(found[0].row, 1);
    let _ = drain_calls(&app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::AdoptAppTheme(0))));
    assert!(
        drain_calls(&app)
            .iter()
            .any(|(method, params)| method == "theme.app.set" && params["adopt"] == true)
    );
}

#[test]
fn refresh_uses_the_managed_reload_without_toggling_the_app_off() {
    let mut app = test_app();
    let mut result = status();
    result["apps"][0]["enabled"] = json!(true);
    result["apps"][0]["can_enable"] = json!(false);
    result["apps"][0]["can_disable"] = json!(true);
    result["apps"][0]["state"] = json!("reload-needed");
    app.on_result(Pending::AppThemes, &result);
    let _ = drain_calls(&app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::RefreshAppTheme(0))));
    assert!(drain_calls(&app).iter().any(|(method, params)| method == "theme.app.set"
        && params["enabled"] == true
        && params["adopt"] == false));
    assert!(app.daemon.app_themes.as_ref().unwrap().apps[0].enabled);
    assert_eq!(app.daemon.app_themes.as_ref().unwrap().apps[0].state, "busy");
}

#[test]
fn changed_themes_offer_explicit_recovery_without_using_the_restore_switch() {
    let mut app = test_app();
    let mut result = status();
    result["apps"][0]["enabled"] = json!(true);
    result["apps"][0]["state"] = json!("changed");
    result["apps"][0]["can_enable"] = json!(false);
    result["apps"][0]["can_disable"] = json!(false);
    result["apps"][0]["can_disconnect"] = json!(true);
    result["apps"][0]["can_reconnect"] = json!(true);
    result["apps"][0]["template_path"] = json!("/config/skwd-wall-v2/app-themes/kitty.template");
    app.on_result(Pending::AppThemes, &result);
    let _ = drain_calls(&app);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::CustomizeAppTheme(0, "disconnect"))),
    );
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == "theme.app.customize"
        && params == &json!({"id":"kitty", "action":"disconnect"})));
    assert!(!calls.iter().any(|(method, _)| method == "theme.app.set"));
    result["apps"][0]["state"] = json!("disconnected");
    result["apps"][0]["enabled"] = json!(false);
    result["apps"][0]["can_disconnect"] = json!(false);
    app.daemon.pending.clear();
    app.on_result(Pending::AppThemeSet, &result);
    let _ = drain_calls(&app);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::CustomizeAppTheme(0, "reconnect"))),
    );
    assert!(
        drain_calls(&app)
            .iter()
            .any(|(method, params)| method == "theme.app.customize"
                && params["action"] == "reconnect")
    );
}

fn kitty() -> AppThemeTarget {
    AppThemeTarget::App("kitty".into())
}

fn writing() -> Value {
    let mut reply = status();
    reply["in_progress"] = json!(true);
    reply["apps"][0]["write"] = json!({"state": "writing"});
    reply
}

fn written(write: &Value, enabled: bool) -> Value {
    let mut result = status();
    result["apps"][0]["enabled"] = json!(enabled);
    result["apps"][0]["state"] = json!(if enabled { "reload-sent" } else { "ready" });
    result["apps"][0]["write"] = write.clone();
    json!({"id": "kitty", "write": write, "result": result})
}

fn stalled(app: &mut App) {
    app.on_result(Pending::AppThemes, &status());
    let _ = update(app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    let _ = drain_calls(app);
    app.daemon.pending.clear();
    app.on_result(Pending::AppThemeSet, &writing());
}

fn sets(app: &App) -> usize {
    drain_calls(app).iter().filter(|(method, _)| method == "theme.app.set").count()
}

#[test]
fn pending_reply_stays_busy() {
    let mut app = test_app();
    stalled(&mut app);
    assert_eq!(app.daemon.app_theme_write, Some(kitty()));
    assert_eq!(app.daemon.app_themes.as_ref().unwrap().apps[0].state, "busy");
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "theme.apps"));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert_eq!(sets(&app), 0);
    app.daemon.pending.clear();
    let mut still = writing();
    still["in_progress"] = json!(false);
    app.on_result(Pending::AppThemes, &still);
    let row = &app.daemon.app_themes.as_ref().unwrap().apps[0];
    assert_eq!(row.state, "busy");
    assert!(!row.can_enable);
}

#[test]
fn written_event_settles() {
    let mut app = test_app();
    stalled(&mut app);
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &written(&json!({"state": "written"}), true));
    assert_eq!(app.daemon.app_theme_write, None);
    let row = &app.daemon.app_themes.as_ref().unwrap().apps[0];
    assert!(row.enabled);
    assert_eq!(row.state, "reload-sent");
    assert!(app.runtime_state.toast.is_none());
}

#[test]
fn failed_event_shows_error() {
    let mut app = test_app();
    stalled(&mut app);
    let _ = drain_calls(&app);
    let failure = json!({"state": "failed", "error": "Niri rejected the theme setup"});
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &written(&failure, false));
    assert_eq!(app.daemon.app_theme_write, None);
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "theme.apps"));
    let mut expected = test_app();
    expected.rpc_error(Pending::AppThemeSet, "Niri rejected the theme setup".into());
    let toast = |app: &App| app.runtime_state.toast.as_ref().map(|(text, _)| text.clone());
    assert_eq!(toast(&app), toast(&expected));
    assert!(toast(&app).unwrap().contains("Niri rejected the theme setup"));
}

#[test]
fn status_settles_early() {
    let mut app = test_app();
    stalled(&mut app);
    app.daemon.pending.clear();
    let mut done = status();
    done["apps"][0]["enabled"] = json!(true);
    done["apps"][0]["write"] = json!({"state": "written"});
    app.on_result(Pending::AppThemes, &done);
    assert_eq!(app.daemon.app_theme_write, None);
    assert!(app.daemon.app_themes.as_ref().unwrap().apps[0].enabled);
}

#[test]
fn other_writes_ignored() {
    let mut app = test_app();
    stalled(&mut app);
    let mut other = written(&json!({"state": "written"}), true);
    other["id"] = json!("foot");
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &other);
    assert_eq!(app.daemon.app_theme_write, Some(kitty()));
    assert_eq!(app.daemon.app_themes.as_ref().unwrap().apps[0].state, "busy");
}

#[test]
fn lost_daemon_clears_write() {
    let mut app = test_app();
    stalled(&mut app);
    app.handle_ipc(crate::infrastructure::ipc::IpcMsg::Disconnected);
    assert_eq!(app.daemon.app_theme_write, None);
    assert!(!crate::app::helpers::app_theme_busy(&app));
}

#[test]
fn profile_refresh_waits() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = test_app();
    app.config.path = directory.path().join("config.json");
    let mut both = status();
    let mut foot = both["apps"][0].clone();
    foot["id"] = json!("foot");
    foot["name"] = json!("Foot");
    foot["enabled"] = json!(true);
    foot["state"] = json!("applied");
    both["apps"].as_array_mut().unwrap().push(foot);
    app.on_result(Pending::AppThemes, &both);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert_eq!(sets(&app), 1);
    app.daemon.pending.clear();
    let mut reply = both.clone();
    reply["in_progress"] = json!(true);
    reply["apps"][0]["write"] = json!({"state": "writing"});
    app.on_result(Pending::AppThemeSet, &reply);
    let pick = SettingsMsg::Pick("theme.appProfiles.foot".into(), "nord".into());
    let _ = update(&mut app, Message::Settings(pick));
    assert_eq!(sets(&app), 0);
    let mut result = both;
    result["apps"][0]["enabled"] = json!(true);
    result["apps"][0]["write"] = json!({"state": "written"});
    let event = json!({"id": "kitty", "write": {"state": "written"}, "result": result});
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &event);
    let calls = drain_calls(&app);
    let sent: Vec<_> = calls.iter().filter(|(method, _)| method == "theme.app.set").collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, json!({"id": "foot", "enabled": true, "adopt": false}));
}

fn integration_app(directory: &std::path::Path) -> App {
    let mut app = test_app();
    app.config.path = directory.join("config.json");
    app.config.set_key("integrations", json!([{"name": "custom", "enabled": true}]));
    app.on_result(Pending::AppThemes, &status());
    app
}

fn refreshes(app: &App) -> usize {
    drain_calls(app).iter().filter(|(method, _)| method == "theme.apps.refresh").count()
}

fn refreshed(write: &Value) -> Value {
    json!({"request": {"integration": 0}, "write": write, "result": status()})
}

fn refresh_stalled(app: &mut App) {
    let pick = SettingsMsg::Pick("integrations.0.profile".into(), "nord".into());
    let _ = update(app, Message::Settings(pick));
    assert_eq!(refreshes(app), 1);
    app.daemon.pending.clear();
    let mut reply = status();
    reply["in_progress"] = json!(true);
    reply["refresh"] = json!({"request": {"integration": 0}, "write": {"state": "writing"}});
    app.on_result(Pending::AppThemeSet, &reply);
}

#[test]
fn refresh_reply_waits() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = integration_app(directory.path());
    refresh_stalled(&mut app);
    let target = AppThemeRefreshTarget { integration: Some(0), profile: None };
    assert_eq!(app.daemon.app_theme_write, Some(AppThemeTarget::Refresh(target)));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert_eq!(sets(&app), 0);
    app.on_event(wall_proto::ev::APP_THEMES_REFRESHED, &refreshed(&json!({"state": "written"})));
    assert_eq!(app.daemon.app_theme_write, None);
    assert!(app.runtime_state.toast.is_none());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert_eq!(sets(&app), 1);
}

#[test]
fn refresh_failure_shows_error() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = integration_app(directory.path());
    refresh_stalled(&mut app);
    let failure = json!({"state": "failed", "error": "custom: template missing"});
    app.on_event(wall_proto::ev::APP_THEMES_REFRESHED, &refreshed(&failure));
    assert_eq!(app.daemon.app_theme_write, None);
    let mut expected = test_app();
    expected.rpc_error(Pending::AppThemeSet, "custom: template missing".into());
    let toast = |app: &App| app.runtime_state.toast.as_ref().map(|(text, _)| text.clone());
    assert_eq!(toast(&app), toast(&expected));
}

#[test]
fn refresh_waits_behind_write() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = integration_app(directory.path());
    stalled(&mut app);
    let pick = SettingsMsg::Pick("integrations.0.profile".into(), "nord".into());
    let _ = update(&mut app, Message::Settings(pick));
    assert_eq!(refreshes(&app), 0);
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &written(&json!({"state": "written"}), true));
    assert_eq!(refreshes(&app), 1);
}

fn reply_to_set(app: &mut App, result: Option<Value>, error: Option<wall_proto::ErrorInfo>) {
    let id = app
        .daemon
        .pending
        .iter()
        .find(|(_, kind)| matches!(kind, Pending::AppThemeSet))
        .map(|(id, _)| *id)
        .expect("pending set");
    app.handle_ipc(crate::infrastructure::ipc::IpcMsg::Response { id, result, error });
}

#[test]
fn event_before_reply() {
    let mut app = test_app();
    app.on_result(Pending::AppThemes, &status());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    app.on_event(wall_proto::ev::APP_THEME_WRITTEN, &written(&json!({"state": "written"}), true));
    assert_eq!(app.daemon.app_themes.as_ref().unwrap().apps[0].state, "busy");
    reply_to_set(&mut app, Some(writing()), None);
    assert_eq!(app.daemon.app_theme_write, Some(kitty()));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "theme.apps"));
    let mut done = status();
    done["apps"][0]["enabled"] = json!(true);
    done["apps"][0]["write"] = json!({"state": "written"});
    app.daemon.pending.clear();
    app.on_result(Pending::AppThemes, &done);
    assert_eq!(app.daemon.app_theme_write, None);
    assert!(app.daemon.app_themes.as_ref().unwrap().apps[0].enabled);
}

#[test]
fn write_errors_toast() {
    for (code, message) in [
        (-32000, "another app theme change is still being written; try again when it finishes"),
        (1, "Niri rejected the theme setup"),
    ] {
        let mut app = test_app();
        app.on_result(Pending::AppThemes, &status());
        let run = Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true)));
        let _ = update(&mut app, run);
        let error = wall_proto::ErrorInfo { code, message: message.into() };
        reply_to_set(&mut app, None, Some(error));
        let mut expected = test_app();
        expected.rpc_error(Pending::AppThemeSet, message.into());
        let toast = |app: &App| app.runtime_state.toast.as_ref().map(|(text, _)| text.clone());
        assert_eq!(toast(&app), toast(&expected));
        assert!(!crate::app::helpers::app_theme_busy(&app));
    }
}

#[test]
fn confirms_reviewed_colours() {
    let mut app = test_app();
    let mut result = status();
    result["apps"][0]["state"] = json!(wall_proto::APP_THEME_CONFIRM);
    result["apps"][0]["review_matches"] = json!([{"marker": "matugen", "line": 2}]);
    result["apps"][0]["confirmation"] = json!("snapshot");
    result["apps"][0]["can_enable"] = json!(false);
    app.on_result(Pending::AppThemes, &result);
    let _ = drain_calls(&app);
    let row = &app.daemon.app_themes.as_ref().unwrap().apps[0];
    assert_eq!(row.review_matches.len(), 1);
    assert_eq!(row.review_matches[0].marker, "matugen");
    assert_eq!(row.review_matches[0].line, 2);

    let review = Message::Settings(SettingsMsg::Run(ActionId::ReviewAppTheme(0)));
    let _ = update(&mut app, review.clone());
    assert!(asked(&app).is_some());
    answer(&mut app, Choice::Dismiss);
    assert_eq!(asked(&app), None);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SetAppTheme(0, true))));
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == "theme.app.set"));

    let _ = update(&mut app, review);
    answer(&mut app, Choice::Confirm);
    assert!(drain_calls(&app).iter().any(|(method, params)| method == "theme.app.set"
        && params == &json!({"id":"kitty", "enabled":true, "adopt":false, "confirm":"snapshot"})));
}

#[test]
fn review_modal_copy() {
    crate::i18n::with_language("en-US", || {
        let mut app = test_app();
        let mut result = status();
        result["apps"][0]["state"] = json!(wall_proto::APP_THEME_CONFIRM);
        result["apps"][0]["review_matches"] = json!([{"marker": "matugen", "line": 2}]);
        result["apps"][0]["confirmation"] = json!("snapshot");
        app.on_result(Pending::AppThemes, &result);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ReviewAppTheme(0))));
        let ask = crate::app::helpers::modal::shown(&app).expect("modal");
        assert_eq!(
            (ask.topic.as_str(), ask.title.as_str()),
            ("Kitty", "Use Skwd colours in Kitty?")
        );
        let prose = ask.prose();
        let lines: Vec<&str> = prose.lines().collect();
        assert_eq!(lines[0], "Found matugen on line 2.");
        assert!(lines[1].ends_with("/config/kitty/kitty.conf"));
        assert_eq!(
            (ask.dismiss.as_ref().map(|answer| answer.label.as_str()), ask.confirm.label.as_str()),
            (Some("Keep current setup"), "Use Skwd colours")
        );
    });
}
