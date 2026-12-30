use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::pin::pin;

use futures_util::StreamExt;
use futures_util::future::{Either, join, select};
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, Guid, Message, MessageStream, ObjectPath, OwnedVariant, Variant, fdo};

use super::dialog::{FilePicker, Filter, Request, settle};
use super::portal::{self, Failure};
use super::zenity;

const SENDER: &str = ":1.42";
const BUS: &str = "org.freedesktop.DBus";
const PATTERNS: &[&str] = &["*.json"];

enum Reply {
    Respond(u32, &'static [&'static str]),
    Refuse,
    Hangup,
    Vanish,
}

struct Fake {
    version: u32,
    missing: bool,
    reply: Reply,
}

const CHOSEN: Fake = Fake {
    version: 4,
    missing: false,
    reply: Reply::Respond(0, &["file:///walls/my%20pack.skwdpack"]),
};

async fn serve(conn: Connection, fake: &Fake) -> zbus::Result<()> {
    let mut calls = MessageStream::from(&conn);
    while let Some(call) = calls.next().await {
        let call = call?;
        if call.message_type() != Type::MethodCall {
            continue;
        }
        let header = call.header();
        if header.member().is_some_and(|member| member == "Get") {
            if fake.missing {
                conn.reply_dbus_error(&header, fdo::Error::ServiceUnknown(String::new())).await?;
            } else {
                conn.reply(&header, &Variant::from(fake.version)).await?;
            }
            continue;
        }
        let (_, _, options): (String, String, HashMap<String, OwnedVariant>) =
            call.body().deserialize()?;
        assert!(options.contains_key("handle_token"), "handle token");
        let handle = portal::request_path(SENDER);
        let handle = ObjectPath::try_from(handle.as_str())?;
        match fake.reply {
            Reply::Refuse => {
                conn.reply_dbus_error(&header, fdo::Error::Failed(String::new())).await?;
            }
            Reply::Hangup => {
                conn.reply(&header, &handle).await?;
                return conn.close().await;
            }
            Reply::Respond(code, uris) => {
                conn.reply(&header, &handle).await?;
                let results = HashMap::from([("uris", Variant::from(uris.to_vec()))]);
                let response = (code, results);
                conn.emit_signal(
                    None::<&str>,
                    &handle,
                    "org.freedesktop.portal.Request",
                    "Response",
                    &response,
                )
                .await?;
            }
            Reply::Vanish => {
                conn.reply(&header, &handle).await?;
                let lost = Message::signal("/org/freedesktop/DBus", BUS, "NameOwnerChanged")
                    .sender(BUS)
                    .build(&("org.freedesktop.portal.Desktop", ":1.3", ""))?;
                conn.send(&lost).await?;
            }
        }
    }
    Ok(())
}

fn ask(fake: &Fake, request: &Request<'_>) -> Result<Option<PathBuf>, Failure> {
    zbus::block_on(async {
        let (client, server) = UnixStream::pair().expect("socket pair");
        let (client, server) = join(
            Builder::unix_stream(client).p2p().build(),
            Builder::unix_stream(server).p2p().server(Guid::generate()).build(),
        )
        .await;
        let asking = pin!(portal::ask(client.as_ref().expect("client"), SENDER, request));
        let serving = pin!(serve(server.expect("server"), fake));
        match select(asking, serving).await {
            Either::Left((answer, _)) => answer,
            Either::Right((served, asking)) => {
                served.expect("fake portal");
                asking.await
            }
        }
    })
}

fn open(directory: bool) -> FilePicker<'static> {
    FilePicker { title: "Pick", directory, filters: &[], start: Some(Path::new("/walls")) }
}

#[test]
fn portal_chosen() {
    let spec = open(false);
    assert_eq!(
        ask(&CHOSEN, &Request::Open(&spec)),
        Ok(Some(PathBuf::from("/walls/my pack.skwdpack")))
    );
}

#[test]
fn portal_cancelled() {
    let fake = Fake { reply: Reply::Respond(1, &[]), ..CHOSEN };
    let request = Request::Save { title: "Export", suggested: Path::new("/home/me/pack.skwdpack") };
    assert_eq!(ask(&fake, &request), Ok(None));
}

#[test]
fn old_portal_folders() {
    let fake = Fake { version: 2, ..CHOSEN };
    let spec = open(true);
    assert_eq!(ask(&fake, &Request::Open(&spec)), Err(Failure::Unavailable));
    let spec = open(false);
    assert!(ask(&fake, &Request::Open(&spec)).is_ok_and(|path| path.is_some()));
}

#[test]
fn failures_run_zenity() {
    let filters = [Filter { name: "Packs", patterns: PATTERNS }];
    let spec = FilePicker { filters: &filters, ..open(false) };
    let request = Request::Open(&spec);
    let argv = PathBuf::from(
        "--file-selection --title=Pick --file-filter=Packs | *.json --filename=/walls/",
    );
    let fakes = [
        Fake { missing: true, ..CHOSEN },
        Fake { reply: Reply::Respond(2, &[]), ..CHOSEN },
        Fake { reply: Reply::Refuse, ..CHOSEN },
        Fake { reply: Reply::Hangup, ..CHOSEN },
        Fake { reply: Reply::Vanish, ..CHOSEN },
    ];
    for fake in &fakes {
        let picked = settle(ask(fake, &request), || zenity::pick(OsStr::new("echo"), &request));
        assert_eq!(picked, Ok(Some(argv.clone())));
    }
}

#[test]
fn cancel_skips_zenity() {
    let unused = || -> Result<Option<PathBuf>, zenity::Error> { panic!("zenity ran") };
    assert_eq!(settle(Ok(None), unused), Ok(None));
}

#[test]
fn owner_loss_ends_wait() {
    let spec = open(false);
    let fake = Fake { reply: Reply::Vanish, ..CHOSEN };
    let lost = Failure::Failed("file chooser portal left the bus".into());
    assert_eq!(ask(&fake, &Request::Open(&spec)), Err(lost));
}

#[test]
fn unusable_choice_final() {
    let spec = open(false);
    let request = Request::Open(&spec);
    let unused = || -> Result<Option<PathBuf>, zenity::Error> { panic!("zenity ran") };
    let not_local = crate::i18n::tr("status-file-picker-not-local");
    for uris in [&[][..], &["https://walls/pack.skwdpack"], &["file://host/pack.skwdpack"]] {
        let fake = Fake { reply: Reply::Respond(0, uris), ..CHOSEN };
        assert_eq!(settle(ask(&fake, &request), unused), Err(not_local.to_owned()), "{uris:?}");
    }
}

#[test]
fn failed_portal_text_kept() {
    let spec = open(false);
    let request = Request::Open(&spec);
    let fake = Fake { reply: Reply::Refuse, ..CHOSEN };
    let Err(Failure::Failed(portal)) = ask(&fake, &request) else { panic!("portal call error") };
    let picked = settle(Err(Failure::Failed(portal.clone())), || {
        zenity::pick(OsStr::new("skwd-no-such-zenity"), &request)
    });
    assert_eq!(picked, Err(portal));
}

#[test]
fn no_portal_no_zenity() {
    let spec = open(false);
    let request = Request::Open(&spec);
    let fake = Fake { missing: true, ..CHOSEN };
    let picked =
        settle(ask(&fake, &request), || zenity::pick(OsStr::new("skwd-no-such-zenity"), &request));
    assert_eq!(picked, Err(crate::i18n::tr("status-file-picker-unavailable").to_owned()));
}
