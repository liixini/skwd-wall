#![cfg(test)]

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use skwd_config::keys::selector as sel;
use skwd_config::picker_layout::{ROOT, Size};

use super::*;

const RELEASES: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../skwd-deck/crates/skwd-config/fixtures/releases");
const OUTPUTS: &str = "outputs";
const VIEWPORT: &str = "viewport";
const EDITED_COUNT: u32 = 9;
const MODES: [&str; 2] = ["crescents", "bias"];

fn releases() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(RELEASES)
        .expect("release fixtures")
        .map(|entry| entry.expect("fixture").path())
        .collect();
    found.sort();
    assert!(!found.is_empty(), "no release fixtures");
    found
}

fn monitors(fixture: &Path) -> Vec<(String, Size)> {
    let document: Value = serde_json::from_str(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let outputs = document[ROOT][OUTPUTS].as_object().expect("profiles");
    let size =
        |profile: &Value| serde_json::from_value(profile[VIEWPORT].clone()).expect("viewport");
    outputs.iter().map(|(name, profile)| (name.clone(), size(profile))).collect()
}

fn opened(fixture: &Path, dir: &Path) -> Config {
    let path = dir.join("config.json");
    std::fs::copy(fixture, &path).unwrap();
    Config::open(path, dir.join("picker.json"))
}

#[test]
fn releases_open() {
    for fixture in releases() {
        let dir = tempfile::tempdir().unwrap();
        let config = opened(&fixture, dir.path());
        for (output, viewport) in monitors(&fixture) {
            let profile = config.layout_profile(&output, viewport);
            profile.unwrap_or_else(|error| panic!("{} {output}: {error}", fixture.display()));
        }
    }
}

#[test]
fn releases_take_edits() {
    for fixture in releases() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = opened(&fixture, dir.path());
        for (output, viewport) in monitors(&fixture) {
            config.select_layout_output(Some(output.clone()), viewport);
            let edit = config.set_keys(&[(sel::VISIBLE_COUNT, json!(EDITED_COUNT))]);
            edit.unwrap_or_else(|error| panic!("{} {output}: {error}", fixture.display()));
        }
        config.persist();
        let mut config =
            Config::open(dir.path().join("config.json"), dir.path().join("picker.json"));
        for (output, viewport) in monitors(&fixture) {
            config.select_layout_output(Some(output.clone()), viewport);
            let profile = config.layout_profile(&output, viewport).expect("profile");
            assert_eq!(profile.values[sel::VISIBLE_COUNT], Some(json!(EDITED_COUNT)), "{output}");
        }
    }
}

#[test]
fn releases_keep_modes() {
    for fixture in releases() {
        for mode in MODES {
            let dir = tempfile::tempdir().unwrap();
            let mut config = opened(&fixture, dir.path());
            let (output, viewport) = monitors(&fixture).remove(0);
            config.select_layout_output(Some(output.clone()), viewport);
            let edit = config.set_keys(&[(sel::DISPLAY_MODE, json!(mode))]);
            edit.unwrap_or_else(|error| panic!("{} {mode}: {error}", fixture.display()));
            config.persist();
            let path = dir.path().join("config.json");
            let mut config = Config::open(path, dir.path().join("picker.json"));
            config.select_layout_output(Some(output), viewport);
            assert_eq!(config.display_mode(), mode, "{}", fixture.display());
        }
    }
}
