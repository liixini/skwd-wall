use std::os::unix::fs::MetadataExt;
use std::path::Path;

use serde_json::{Value, json};
use skwd_config::keys::{filter_bar, selector};

use super::super::Config;
use super::{PickerState, STATE_FILE};

fn read(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn legacy() -> Value {
    json!({
        "filterBar": {"sticky": true, "last": {"sort": "date", "kind": "video", "showHiddenFolders": false}},
        "components": {"wallpaperSelector": {
            "startPosition": "applied",
            "lastAppliedKey": "static:old",
            "lastBrowsePosition": {"selection": "static:a"}
        }}
    })
}

#[test]
fn legacy_keys_move() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let state_path = dir.path().join(STATE_FILE);
    std::fs::write(&config_path, legacy().to_string()).unwrap();

    let config = Config::open(config_path.clone(), state_path.clone());

    assert_eq!(config.state.last_filter_sort(), "date");
    assert_eq!(config.state.last_applied_key(), "static:old");
    let state = read(&state_path);
    assert_eq!(
        state["filterBar"]["last"],
        json!({"sort": "date", "kind": "video", "showHiddenFolders": false})
    );
    assert_eq!(
        state["components"]["wallpaperSelector"]["lastBrowsePosition"]["selection"],
        "static:a"
    );
    let saved = read(&config_path);
    assert_eq!(saved["filterBar"], json!({"sticky": true}));
    assert_eq!(saved["components"]["wallpaperSelector"], json!({"startPosition": "applied"}));
    assert!(!config.state.hidden_folders_shown());
}

#[test]
fn state_beats_legacy() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let state_path = dir.path().join(STATE_FILE);
    std::fs::write(&config_path, legacy().to_string()).unwrap();
    std::fs::write(&state_path, json!({"filterBar": {"last": {"sort": "name"}}}).to_string())
        .unwrap();

    let config = Config::open(config_path.clone(), state_path);

    assert_eq!(config.state.last_filter_sort(), "name");
    assert_eq!(config.state.last_filter_kind(), "video");
    assert!(read(&config_path)["components"]["wallpaperSelector"].get("lastAppliedKey").is_none());
}

#[test]
fn clean_config_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let state_path = dir.path().join(STATE_FILE);
    let text = json!({"filterBar": {"sticky": true}}).to_string();
    std::fs::write(&config_path, &text).unwrap();

    let _ = Config::open(config_path.clone(), state_path.clone());

    assert_eq!(std::fs::read_to_string(&config_path).unwrap(), text);
    assert!(!state_path.exists());
}

#[test]
fn failed_migration_keeps_keys() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, "").unwrap();
    std::fs::write(&config_path, legacy().to_string()).unwrap();

    let mut config = Config::open(config_path.clone(), blocker.join(STATE_FILE));
    config.save_key(skwd_config::keys::launch::ANIMATION, json!("slide"));

    assert_eq!(config.state.last_applied_key(), "static:old");
    let saved = read(&config_path);
    assert_eq!(saved["filterBar"]["last"]["sort"], "date");
    assert_eq!(saved["components"]["wallpaperSelector"]["lastAppliedKey"], "static:old");
}

#[test]
fn reload_adopts_legacy() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let state_path = dir.path().join(STATE_FILE);
    std::fs::write(&config_path, json!({"filterBar": {"sticky": true}}).to_string()).unwrap();
    let mut config = Config::open(config_path.clone(), state_path.clone());
    std::fs::write(&config_path, legacy().to_string()).unwrap();

    assert!(config.reload());

    assert_eq!(config.state.last_applied_key(), "static:old");
    assert_eq!(read(&state_path)["filterBar"]["last"]["kind"], "video");
    for path in super::MOVED {
        assert!(skwd_config::get(config.document(), path).is_none(), "{path}");
    }
}

#[test]
fn transient_state_restored() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::from_data(json!({}));
    config.state.path = dir.path().join(STATE_FILE);
    config.save_state(selector::LAST_APPLIED_KEY, json!("static:a"));
    let snapshot = config.begin_transient();

    config.save_state(selector::LAST_APPLIED_KEY, json!("static:b"));
    assert_eq!(config.state.last_applied_key(), "static:b");
    assert_eq!(
        read(&config.state.path)["components"]["wallpaperSelector"]["lastAppliedKey"],
        "static:a"
    );

    config.restore_transient(snapshot);
    assert_eq!(config.state.last_applied_key(), "static:a");
}

#[test]
fn identical_save_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::from_data(json!({}));
    config.state.path = dir.path().join(STATE_FILE);
    config.save_state(selector::LAST_APPLIED_KEY, json!("static:a"));
    let inode = std::fs::metadata(&config.state.path).unwrap().ino();

    config.save_state(selector::LAST_APPLIED_KEY, json!("static:a"));

    assert_eq!(std::fs::metadata(&config.state.path).unwrap().ino(), inode);
    assert_eq!(PickerState::load(config.state.path.clone()).last_applied_key(), "static:a");
}

#[test]
fn hidden_folders_flag_clears() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::from_data(json!({}));
    config.state.path = dir.path().join(STATE_FILE);
    assert!(config.state.hidden_folders_shown());
    config.save_state(filter_bar::LAST_SHOW_HIDDEN_FOLDERS, json!(false));
    assert!(!config.state.hidden_folders_shown());

    config.clear_state(filter_bar::LAST_SHOW_HIDDEN_FOLDERS);

    assert!(config.state.hidden_folders_shown());
    assert!(read(&config.state.path)["filterBar"]["last"].get("showHiddenFolders").is_none());
}

#[test]
fn legacy_stays_gone() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let state_path = dir.path().join(STATE_FILE);
    std::fs::write(&config_path, legacy().to_string()).unwrap();
    let mut config = Config::open(config_path.clone(), state_path);

    config.save_key(skwd_config::keys::launch::ANIMATION, json!("slide"));

    let saved = read(&config_path);
    for path in super::MOVED {
        assert!(skwd_config::get(&saved, path).is_none(), "{path}");
    }
    assert!(!config.reload());
    assert_eq!(config.state.last_applied_key(), "static:old");
}

#[test]
fn save_retries_migration() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, "").unwrap();
    std::fs::write(&config_path, legacy().to_string()).unwrap();
    let mut config = Config::open(config_path.clone(), blocker.join(STATE_FILE));
    config.save_state(filter_bar::LAST_SORT, json!("name"));
    std::fs::remove_file(&blocker).unwrap();

    config.save_state(selector::LAST_APPLIED_KEY, json!("static:new"));

    let state = read(&blocker.join(STATE_FILE));
    assert_eq!(state["filterBar"]["last"]["sort"], "name");
    assert_eq!(state["filterBar"]["last"]["kind"], "video");
    let saved = read(&config_path);
    for path in super::MOVED {
        assert!(skwd_config::get(&saved, path).is_none(), "{path}");
    }
    assert!(!config.reload());
}

#[test]
fn layout_strips_legacy() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, "").unwrap();
    std::fs::write(&config_path, legacy().to_string()).unwrap();
    let mut config = Config::open(config_path.clone(), blocker.join(STATE_FILE));
    let original = config.begin_layout();

    config.drop_layout(&original);

    for path in super::MOVED {
        assert!(skwd_config::get(config.document(), path).is_none(), "{path}");
    }
    assert_eq!(config.state.last_applied_key(), "static:old");
}
