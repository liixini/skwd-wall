use std::os::unix::process::ExitStatusExt;

use std::path::Path;

use super::super::dialog::{FilePicker, Filter};
use super::*;

#[test]
fn preserves_path_spaces() {
    let output = Output {
        status: std::process::ExitStatus::from_raw(0),
        stdout: b"/walls/ padded folder /\n".to_vec(),
        stderr: Vec::new(),
    };
    assert_eq!(selected(output).unwrap(), Some(PathBuf::from("/walls/ padded folder /")));
}

#[test]
fn cancel_leaves_selection_empty() {
    let output = Output {
        status: std::process::ExitStatus::from_raw(1 << 8),
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    assert_eq!(selected(output).unwrap(), None);
}

#[test]
fn open_arguments() {
    let filters = [Filter { name: "JSON manifest", patterns: &["*.json", "*.JSON"] }];
    let spec = FilePicker {
        title: "Pick",
        directory: true,
        filters: &filters,
        start: Some(Path::new("/w")),
    };
    assert_eq!(
        arguments(&Request::Open(&spec)),
        [
            "--file-selection",
            "--title=Pick",
            "--directory",
            "--file-filter=JSON manifest | *.json *.JSON",
            "--filename=/w/",
        ]
    );
}

#[test]
fn save_arguments() {
    let request = Request::Save { title: "Export", suggested: Path::new("/h/s.skwdpack") };
    assert_eq!(
        arguments(&request),
        [
            "--file-selection",
            "--save",
            "--confirm-overwrite",
            "--title=Export",
            "--filename=/h/s.skwdpack"
        ]
    );
}

#[test]
fn missing_zenity_explains() {
    let request = Request::Save { title: "Export", suggested: Path::new("/h/s") };
    let error = pick(OsStr::new("skwd-no-such-zenity"), &request).expect_err("missing zenity");
    assert_eq!(error, Error::Missing);
}

#[test]
fn zenity_restores_env() {
    const PINNED: &str = "SKWD_OWN_ENV_ZENITY";
    crate::infrastructure::own_env::set(PINNED, "picker");
    let request = Request::Save { title: "Export", suggested: Path::new("/h/s.skwdpack") };
    let command = command(OsStr::new("zenity"), &request);
    assert!(command.get_envs().any(|(name, value)| name == PINNED && value.is_none()));
}
