#![cfg(test)]

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use skwd_config::keys::{filter_bar, selector as sel};
use skwd_config::picker_layout::Size;

use super::*;

const VIEWPORT: Size = Size { width: 1280.0, height: 720.0 };
const OUTPUT: &str = "DP-1";

fn globals() -> Value {
    json!({
        "components": {"wallpaperSelector": {
            "gridLayout": "uniform",
            "hexShape": "hexagon",
            "gridStageX": 10,
            "visibleCount": 5
        }},
        "filterBar": {"orientation": "horizontal"}
    })
}

fn saved(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn edit(path: &Path, key: &str, value: Value) {
    let mut document = saved(path);
    skwd_config::set(&mut document, key, value);
    std::fs::write(path, document.to_string()).unwrap();
}

fn profiled(dir: &Path) -> (Config, PathBuf) {
    let path = dir.join("config.json");
    std::fs::write(&path, globals().to_string()).unwrap();
    let mut config = Config::open(path.clone(), dir.join("picker.json"));
    config.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    config.set_key(sel::VISIBLE_COUNT, json!(9));
    config.persist();
    (config, path)
}

fn reads(config: &Config, key: &str) -> String {
    match key {
        sel::GRID_LAYOUT => config.grid_layout(),
        sel::HEX_SHAPE => config.hex_shape(),
        sel::GRID_STAGE_X => config.str_path(key),
        _ => config.filter_bar_orientation().to_owned(),
    }
}

const EDITS: [(&str, &str); 4] = [
    (sel::GRID_LAYOUT, "masonry"),
    (sel::HEX_SHAPE, "diamond"),
    (sel::GRID_STAGE_X, "40"),
    (filter_bar::ORIENTATION, "vertical"),
];

fn edited(text: &str) -> Value {
    text.parse::<f64>().map_or_else(|_| json!(text), |num| json!(num))
}

#[test]
fn outside_edit_reloads() {
    for (key, text) in EDITS {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, path) = profiled(dir.path());
        edit(&path, key, edited(text));
        assert!(config.reload(), "{key}");
        assert_eq!(reads(&config, key), text, "{key}");
        assert_eq!(config.num_path(sel::VISIBLE_COUNT), 9.0);
        config.set_key(sel::GRID_COLUMNS, json!(7));
        assert_eq!(config.num_path(sel::GRID_COLUMNS), 7.0);
        assert!(skwd_config::get(config.document(), sel::GRID_COLUMNS).is_none());
    }
}

#[test]
fn cold_edit_honoured() {
    for (key, text) in EDITS {
        let dir = tempfile::tempdir().unwrap();
        let (config, path) = profiled(dir.path());
        drop(config);
        edit(&path, key, edited(text));
        let mut config = Config::open(path, dir.path().join("picker.json"));
        config.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
        assert_eq!(reads(&config, key), text, "{key}");
        assert_eq!(config.num_path(sel::VISIBLE_COUNT), 9.0);
    }
}

#[test]
fn own_global_write_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (mut config, path) = profiled(dir.path());
    config.set_key(sel::GRID_LAYOUT, json!("brick"));
    config.persist();
    config.select_layout_output(None, VIEWPORT);
    config.save_key(sel::GRID_LAYOUT, json!("masonry"));
    assert!(!config.reload());
    config.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    assert_eq!(config.grid_layout(), "brick");
    let mut reopened = Config::open(path, dir.path().join("picker.json"));
    reopened.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    assert_eq!(reopened.grid_layout(), "brick");
}

#[test]
fn profile_edit_not_outside() {
    let dir = tempfile::tempdir().unwrap();
    let (mut config, path) = profiled(dir.path());
    config.set_key(sel::HEX_SHAPE, json!("triangle"));
    config.persist();
    assert!(!config.reload());
    let mut reopened = Config::open(path, dir.path().join("picker.json"));
    reopened.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    assert_eq!(reopened.hex_shape(), "triangle");
    reopened.select_layout_output(None, VIEWPORT);
    assert_eq!(reopened.hex_shape(), "hexagon");
}

#[test]
fn mode_style_pins() {
    let dir = tempfile::tempdir().unwrap();
    let (mut config, path) = profiled(dir.path());
    let second = String::from("HDMI-A-1");
    config.select_layout_output(Some(second.clone()), VIEWPORT);
    config.set_key(sel::VISIBLE_COUNT, json!(7));
    config.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    config.set_key(sel::DISPLAY_MODE, json!("crescents"));
    config.set_key(filter_bar::STYLE_CRESCENTS, json!("hex"));
    config.persist();
    assert_eq!(config.filter_bar_visual_style(), "hex");
    let mut other = Config::open(path.clone(), dir.path().join("picker.json"));
    other.select_layout_output(Some(second), VIEWPORT);
    assert_ne!(other.str_path(filter_bar::STYLE_CRESCENTS), "hex");
    let mut again = Config::open(path, dir.path().join("picker.json"));
    again.select_layout_output(Some(OUTPUT.to_owned()), VIEWPORT);
    assert_eq!(again.filter_bar_visual_style(), "hex");
}
