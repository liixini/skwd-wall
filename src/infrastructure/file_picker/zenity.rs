use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::{Command, Output};

use super::dialog::Request;

const FILE_SELECTION: &str = "--file-selection";
const DIRECTORY: &str = "--directory";
const SAVE: &str = "--save";
const CONFIRM_OVERWRITE: &str = "--confirm-overwrite";
const TITLE: &str = "--title";
const FILTER: &str = "--file-filter";
const FILENAME: &str = "--filename";
const CANCELLED: i32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Error {
    Missing,
    Failed(String),
}

pub(super) fn pick(program: &OsStr, request: &Request<'_>) -> Result<Option<PathBuf>, Error> {
    match command(program, request).output() {
        Ok(output) => selected(output),
        Err(error) if error.kind() == ErrorKind::NotFound => Err(Error::Missing),
        Err(error) => Err(Error::Failed(format!("start file picker: {error}"))),
    }
}

fn command(program: &OsStr, request: &Request<'_>) -> Command {
    let mut command = Command::new(program);
    crate::infrastructure::own_env::restore(&mut command).args(arguments(request));
    command
}

fn arguments(request: &Request<'_>) -> Vec<String> {
    let mut args = vec![FILE_SELECTION.to_owned()];
    match request {
        Request::Open(spec) => {
            args.push(format!("{TITLE}={}", spec.title));
            if spec.directory {
                args.push(DIRECTORY.to_owned());
            }
            for filter in spec.filters {
                args.push(format!("{FILTER}={} | {}", filter.name, filter.patterns.join(" ")));
            }
            if let Some(start) = spec.start {
                args.push(format!("{FILENAME}={}/", start.display()));
            }
        }
        Request::Save { title, suggested } => {
            args.extend([SAVE.to_owned(), CONFIRM_OVERWRITE.to_owned()]);
            args.push(format!("{TITLE}={title}"));
            args.push(format!("{FILENAME}={}", suggested.display()));
        }
    }
    args
}

fn selected(output: Output) -> Result<Option<PathBuf>, Error> {
    if output.status.code() == Some(CANCELLED) {
        return Ok(None);
    }
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(Error::Failed(if error.is_empty() {
            format!("file picker exited: {}", output.status)
        } else {
            error
        }));
    }
    let path = String::from_utf8(output.stdout).map_err(|err| Error::Failed(err.to_string()))?;
    let path = path.strip_suffix('\n').unwrap_or(&path);
    Ok((!path.is_empty()).then(|| PathBuf::from(path)))
}

#[cfg(all(test, unix))]
mod tests;
