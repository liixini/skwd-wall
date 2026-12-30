use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use std::pin::pin;

use futures_util::StreamExt;
use futures_util::future::{Either, select};
use percent_encoding::percent_decode_str;
use zbus::fdo;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant, Variant};

use super::dialog::{Filter, Request};

const DESTINATION: &str = "org.freedesktop.portal.Desktop";
const OBJECT: &str = "/org/freedesktop/portal/desktop";
const FILE_CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";
const REQUEST_ROOT: &str = "/org/freedesktop/portal/desktop/request";
const RESPONSE: &str = "Response";
const BUS: &str = "org.freedesktop.DBus";
const NAME_OWNER_CHANGED: &str = "NameOwnerChanged";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const GET: &str = "Get";
const VERSION: &str = "version";
const OPEN_FILE: &str = "OpenFile";
const SAVE_FILE: &str = "SaveFile";
const HANDLE_TOKEN: &str = "handle_token";
const DIRECTORY: &str = "directory";
const FILTERS: &str = "filters";
const CURRENT_FOLDER: &str = "current_folder";
const CURRENT_NAME: &str = "current_name";
const URIS: &str = "uris";
const TOKEN: &str = "skwd_wall";
const UNIQUE_PREFIX: char = ':';
const NAME_DOT: char = '.';
const PATH_DOT: &str = "_";
const PARENT_WINDOW: &str = "";
const FILE_SCHEME: &str = "file://";
const CLOSED: &str = "file chooser portal closed the request";
const VANISHED: &str = "file chooser portal left the bus";
const FOLDER_VERSION: u32 = 3;
const GLOB: u32 = 0;
const NOT_LOCAL: &str = "status-file-picker-not-local";
const CHOSEN: u32 = 0;
const CANCELLED: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Unavailable,
    Failed(String),
    Rejected(String),
}

impl From<zbus::Error> for Failure {
    fn from(error: zbus::Error) -> Self {
        Self::Failed(format!("file chooser portal: {error}"))
    }
}

pub(super) async fn pick(request: &Request<'_>) -> Result<Option<PathBuf>, Failure> {
    let conn = Connection::session().await.map_err(|_| Failure::Unavailable)?;
    let sender = conn.unique_name().ok_or(Failure::Unavailable)?.to_string();
    ask(&conn, &sender, request).await
}

pub(super) async fn ask(
    conn: &Connection,
    sender: &str,
    request: &Request<'_>,
) -> Result<Option<PathBuf>, Failure> {
    let version = version(conn).await?;
    if matches!(request, Request::Open(spec) if spec.directory) && version < FOLDER_VERSION {
        return Err(Failure::Unavailable);
    }
    let handle = request_path(sender);
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(DESTINATION)
        .interface(REQUEST)
        .member(RESPONSE)
        .path(handle.as_str())
        .build()?;
    let mut responses = MessageStream::for_match_rule(rule, conn, None).await?;
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .interface(BUS)
        .member(NAME_OWNER_CHANGED)
        .arg(0, DESTINATION)
        .build()?;
    let mut owners = MessageStream::for_match_rule(owner, conn, None).await?;
    let (method, title, options) = call(request);
    let reply = conn
        .call_method(
            Some(DESTINATION),
            OBJECT,
            Some(FILE_CHOOSER),
            method,
            &(PARENT_WINDOW, title, options),
        )
        .await?;
    let answered: OwnedObjectPath = reply.body().deserialize()?;
    if answered.as_str() != handle {
        return Err(Failure::Failed(format!(
            "file chooser portal answered on {}",
            answered.as_str()
        )));
    }
    let signal = match select(pin!(responses.next()), pin!(owners.next())).await {
        Either::Left((Some(signal), _)) => signal?,
        Either::Left((None, _)) => return Err(Failure::Failed(CLOSED.to_owned())),
        Either::Right(_) => return Err(Failure::Failed(VANISHED.to_owned())),
    };
    let (code, results) = signal.body().deserialize()?;
    outcome(code, results)
}

async fn version(conn: &Connection) -> Result<u32, Failure> {
    let reply = conn
        .call_method(Some(DESTINATION), OBJECT, Some(PROPERTIES), GET, &(FILE_CHOOSER, VERSION))
        .await
        .map_err(|error| if missing(&error) { Failure::Unavailable } else { error.into() })?;
    let value: OwnedVariant = reply.body().deserialize()?;
    Ok(u32::try_from(value)?)
}

fn missing(error: &zbus::Error) -> bool {
    let zbus::Error::FDO(error) = error else { return false };
    matches!(
        **error,
        fdo::Error::ServiceUnknown(_)
            | fdo::Error::NameHasNoOwner(_)
            | fdo::Error::UnknownInterface(_)
            | fdo::Error::UnknownMethod(_)
            | fdo::Error::UnknownProperty(_)
            | fdo::Error::InvalidArgs(_)
    )
}

pub(super) fn request_path(sender: &str) -> String {
    let sender = sender.trim_start_matches(UNIQUE_PREFIX).replace(NAME_DOT, PATH_DOT);
    format!("{REQUEST_ROOT}/{sender}/{TOKEN}")
}

fn call<'a>(
    request: &'a Request<'a>,
) -> (&'static str, &'a str, HashMap<&'static str, Variant<'a>>) {
    let mut options = HashMap::from([(HANDLE_TOKEN, Variant::from(TOKEN))]);
    match request {
        Request::Open(spec) => {
            options.insert(DIRECTORY, Variant::from(spec.directory));
            if !spec.filters.is_empty() {
                options.insert(FILTERS, Variant::from(filters(spec.filters)));
            }
            if let Some(start) = spec.start {
                options.insert(CURRENT_FOLDER, Variant::from(folder(start)));
            }
            (OPEN_FILE, spec.title, options)
        }
        Request::Save { title, suggested } => {
            if let Some(name) = suggested.file_name() {
                options.insert(CURRENT_NAME, Variant::from(name.to_string_lossy().into_owned()));
            }
            if let Some(parent) = suggested.parent() {
                options.insert(CURRENT_FOLDER, Variant::from(folder(parent)));
            }
            (SAVE_FILE, title, options)
        }
    }
}

pub(super) fn filters<'a>(filters: &[Filter<'a>]) -> Vec<(&'a str, Vec<(u32, &'a str)>)> {
    filters
        .iter()
        .map(|filter| {
            (filter.name, filter.patterns.iter().map(|pattern| (GLOB, *pattern)).collect())
        })
        .collect()
}

fn folder(path: &Path) -> Vec<u8> {
    let mut bytes = path.as_os_str().as_bytes().to_vec();
    bytes.push(0);
    bytes
}

pub(super) fn outcome(
    code: u32,
    mut results: HashMap<String, OwnedVariant>,
) -> Result<Option<PathBuf>, Failure> {
    match code {
        CHOSEN => {
            let rejected = || Failure::Rejected(crate::i18n::tr(NOT_LOCAL).to_owned());
            let uri = results
                .remove(URIS)
                .and_then(|uris| Vec::<String>::try_from(uris).ok())
                .and_then(|uris| uris.into_iter().next())
                .ok_or_else(rejected)?;
            file_path(&uri).map(Some).map_err(|_| rejected())
        }
        CANCELLED => Ok(None),
        code => Err(Failure::Failed(format!("file chooser portal failed with response {code}"))),
    }
}

pub(super) fn file_path(uri: &str) -> Result<PathBuf, String> {
    let path = uri
        .strip_prefix(FILE_SCHEME)
        .filter(|path| path.starts_with('/'))
        .ok_or_else(|| format!("file chooser portal returned {uri}, not a local file"))?;
    Ok(Path::new(&OsString::from_vec(percent_decode_str(path).collect())).components().collect())
}

#[cfg(test)]
mod tests;
