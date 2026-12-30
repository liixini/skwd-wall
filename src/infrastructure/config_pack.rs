use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use skwd_config::picker_layout::{Size, Target};
use wall_proto::helm::{EXPORT_CONNECTOR, EXPORT_OUTPUT, EXPORT_VIEWPORT, VIEWPORT_SEPARATOR};

use super::config::Writer;
use super::handoff::{Handoff, INTERCEPTED, intercepted};

const HELM_NAME: &str = "skwd-helm";
const PACK_EXTENSION: &str = "skwdpack";

const PACK_FILENAME: &str = "skwd-settings.skwdpack";

fn helm() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(HELM_NAME)))
        .filter(|path| super::executable::is_executable(path))
        .unwrap_or_else(|| PathBuf::from(HELM_NAME))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|path| !path.is_empty()).map(PathBuf::from)
}

fn checked(output: &Output, operation: &str) -> Result<(), String> {
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(if detail.is_empty() { format!("cannot {operation}") } else { detail })
}

fn pack_path(path: PathBuf) -> PathBuf {
    if path.extension().and_then(|extension| extension.to_str()) == Some(PACK_EXTENSION) {
        path
    } else {
        let mut name = path.into_os_string();
        name.push(format!(".{PACK_EXTENSION}"));
        PathBuf::from(name)
    }
}

fn screen_args(target: Option<&Target>) -> Vec<String> {
    let Some(target) = target else { return Vec::new() };
    let mut args = vec![String::from(EXPORT_OUTPUT), target.output.clone()];
    if let Some(connector) = &target.connector {
        args.extend([String::from(EXPORT_CONNECTOR), connector.clone()]);
    }
    if target.viewport.valid() {
        let Size { width, height } = target.viewport;
        args.extend([
            String::from(EXPORT_VIEWPORT),
            format!("{width}{VIEWPORT_SEPARATOR}{height}"),
        ]);
    }
    args
}

pub fn save(title: &str) -> Result<Option<PathBuf>, String> {
    let suggested = home().unwrap_or_else(|| PathBuf::from(".")).join(PACK_FILENAME);
    super::file_picker::save(title, &suggested)
}

pub fn export(destination: PathBuf, target: Option<&Target>) -> Result<PathBuf, String> {
    let destination = pack_path(destination);
    if intercepted(Handoff::HelmExport) {
        return Err(INTERCEPTED.to_owned());
    }
    Writer::shared().drain();
    let output = Command::new(helm())
        .arg("export")
        .arg("--out")
        .arg(&destination)
        .arg("--name")
        .arg("Skwd settings")
        .args(screen_args(target))
        .output()
        .map_err(|error| format!("start configuration export: {error}"))?;
    checked(&output, "export configuration")?;
    Ok(destination)
}

pub fn choose(title: &str) -> Result<Option<PathBuf>, String> {
    super::file_picker::choose(&super::file_picker::FilePicker {
        title,
        directory: true,
        filters: &[],
        start: home().as_deref(),
    })
}

pub fn import(source: &Path) -> Result<PathBuf, String> {
    if intercepted(Handoff::HelmImport) {
        return Err(INTERCEPTED.to_owned());
    }
    Writer::shared().drain();
    let output = Command::new(helm())
        .arg("import")
        .arg(source)
        .arg("--merge")
        .output()
        .map_err(|error| format!("start configuration import: {error}"))?;
    checked(&output, "import configuration")?;
    Ok(source.to_path_buf())
}

#[cfg(test)]
#[path = "config_pack_tests.rs"]
mod tests;
