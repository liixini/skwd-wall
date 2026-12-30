use std::path::Path;

use super::*;

#[test]
fn adds_pack_extension_once() {
    assert_eq!(pack_path(PathBuf::from("settings")), Path::new("settings.skwdpack"));
    assert_eq!(pack_path(PathBuf::from("settings.skwdpack")), Path::new("settings.skwdpack"));
}

#[test]
fn export_names_screen() {
    let mut target = Target {
        output: String::from("Dell U2723QE"),
        connector: Some(String::from("DP-1")),
        viewport: Size { width: 2560.0, height: 1440.0 },
    };
    let args = ["--output", "Dell U2723QE", "--connector", "DP-1", "--viewport", "2560x1440"];
    assert_eq!(screen_args(Some(&target)), args);
    target.connector = None;
    target.viewport.width = 0.0;
    assert_eq!(screen_args(Some(&target)), ["--output", "Dell U2723QE"]);
    assert!(screen_args(None).is_empty());
}
