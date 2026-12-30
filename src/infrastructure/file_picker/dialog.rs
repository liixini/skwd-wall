use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::portal::{self, Failure};
use super::zenity::{self, Error};
use crate::infrastructure::handoff::{self, Handoff};

const ZENITY: &str = "zenity";
const NO_CHOOSER: &str = "status-file-picker-unavailable";

pub struct Filter<'a> {
    pub name: &'a str,
    pub patterns: &'a [&'a str],
}

pub struct FilePicker<'a> {
    pub title: &'a str,
    pub directory: bool,
    pub filters: &'a [Filter<'a>],
    pub start: Option<&'a Path>,
}

pub(super) enum Request<'a> {
    Open(&'a FilePicker<'a>),
    Save { title: &'a str, suggested: &'a Path },
}

pub fn choose(spec: &FilePicker<'_>) -> Result<Option<PathBuf>, String> {
    let handoff = if spec.directory { Handoff::ChooseFolder } else { Handoff::ChooseFile };
    if handoff::intercepted(handoff) {
        return Ok(None);
    }
    pick(&Request::Open(spec))
}

pub fn save(title: &str, suggested: &Path) -> Result<Option<PathBuf>, String> {
    if handoff::intercepted(Handoff::SaveFile) {
        return Ok(None);
    }
    pick(&Request::Save { title, suggested })
}

fn pick(request: &Request<'_>) -> Result<Option<PathBuf>, String> {
    let answer = zbus::block_on(portal::pick(request));
    settle(answer, || zenity::pick(OsStr::new(ZENITY), request))
}

pub(super) fn settle(
    answer: Result<Option<PathBuf>, Failure>,
    fallback: impl FnOnce() -> Result<Option<PathBuf>, Error>,
) -> Result<Option<PathBuf>, String> {
    let portal = match answer {
        Ok(path) => return Ok(path),
        Err(Failure::Rejected(error)) => return Err(error),
        Err(Failure::Unavailable) => {
            log::info!("file picker: no portal file chooser, using zenity");
            None
        }
        Err(Failure::Failed(error)) => {
            log::warn!("file picker: {error}, using zenity");
            Some(error)
        }
    };
    fallback().map_err(|error| match (error, portal) {
        (Error::Missing, Some(portal)) => portal,
        (Error::Missing, None) => crate::i18n::tr(NO_CHOOSER).to_owned(),
        (Error::Failed(error), _) => error,
    })
}
