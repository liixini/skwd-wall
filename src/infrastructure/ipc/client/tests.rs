#![cfg(test)]

use super::*;
use crate::infrastructure::mirror::tests::ShortDir;

#[test]
fn wait_for_socket_binds() {
    let dir = ShortDir::new();
    let sock = dir.path().join("wall.sock");
    let sock2 = sock.clone();
    let server = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        let listener = std::os::unix::net::UnixListener::bind(&sock2).unwrap();
        let _ = listener.accept();
    });
    let start = std::time::Instant::now();
    assert!(wait_for_socket(&sock, Duration::from_secs(30)));
    assert!(start.elapsed() < Duration::from_secs(5));
    let _ = server.join();
}

#[test]
fn preview_ready_forwarded() {
    let path = "/tmp/remote-preview-original.png";
    let (tx, mut rx) = futures_channel::mpsc::unbounded();
    let line = serde_json::json!({
        "event": wall_proto::ev::PREVIEW_READY,
        "data": {"id": "remote-1", "path": path},
    })
    .to_string();
    dispatch_line(&line, &tx);
    let IpcMsg::Event { name, data } = next_msg(&mut rx, "preview ready") else {
        panic!("expected prepared preview event");
    };
    assert_eq!(name, wall_proto::ev::PREVIEW_READY);
    assert_eq!(data["id"], "remote-1");
    assert_eq!(data["path"], path);
}

#[test]
fn wait_for_socket_timeout() {
    assert!(!wait_for_socket(
        std::path::Path::new("/nonexistent-skwd/wall.sock"),
        Duration::from_millis(30)
    ));
}

#[test]
fn spawn_throttle() {
    assert!(may_spawn_walld(false, None));
    assert!(!may_spawn_walld(true, None));
    assert!(!may_spawn_walld(true, Some(Duration::from_secs(120))));
    assert!(!may_spawn_walld(false, Some(Duration::from_secs(29))));
    assert!(may_spawn_walld(false, Some(Duration::from_secs(30))));
}

fn next_msg(rx: &mut futures_channel::mpsc::UnboundedReceiver<Wake>, stage: &str) -> IpcMsg {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        match rx.try_recv() {
            Ok(Wake::Ipc(msg)) => return msg,
            Ok(_) => {}
            Err(futures_channel::mpsc::TryRecvError::Closed) => {
                panic!("wake channel closed")
            }
            Err(_) => {
                assert!(std::time::Instant::now() < deadline, "timed out at {stage}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

#[test]
fn reader_loop_dispatch() {
    let dir = ShortDir::new();
    let sock = dir.path().join("wall.sock");
    let listener = std::os::unix::net::UnixListener::bind(&sock).unwrap();
    let (tx, mut rx) = futures_channel::mpsc::unbounded();
    let handle = IpcHandle::disconnected();
    let reader_handle = handle.clone();
    let sock2 = sock.clone();
    std::thread::spawn(move || reader_loop(&reader_handle, &tx, Some(sock2.as_path())));

    let (conn, _) = listener.accept().unwrap();
    let mut reader = BufReader::new(conn.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert!(line.starts_with(r#"{"method":"subscribe","params":"#), "outbound frame = {line}");
    let sub: wall_proto::Request =
        serde_json::from_str(&line).expect("outbound frame decodes as wall_proto::Request");
    assert_eq!(sub.method, "subscribe");
    assert_eq!(sub.params["events"], serde_json::json!(["skwd."]));
    line.clear();
    reader.read_line(&mut line).unwrap();
    let list: wall_proto::Request =
        serde_json::from_str(&line).expect("outbound frame decodes as wall_proto::Request");
    assert_eq!(list.method, "wall.list");
    assert_eq!(list.params["favourites"], serde_json::json!(false));
    let wire_list_id = list.id;

    let IpcMsg::Connected { list_id } = next_msg(&mut rx, "connected") else {
        panic!("first message must be Connected");
    };
    assert_eq!(list_id, wire_list_id);

    let mut writer = conn.try_clone().unwrap();
    writeln!(writer, r#"{{"id":{wire_list_id},"result":{{"wallpapers":[]}}}}"#).unwrap();
    writeln!(writer, r#"{{"event":"skwd.wall.applied","data":{{"name":"a.png"}}}}"#).unwrap();
    writeln!(writer, "this is not json").unwrap();
    writeln!(writer, r#"{{"id":7,"error":{{"code":-1,"message":"nope"}}}}"#).unwrap();

    match next_msg(&mut rx, "list response") {
        IpcMsg::Response { id, result, error } => {
            assert_eq!(id, wire_list_id);
            assert!(error.is_none());
            assert_eq!(result.unwrap()["wallpapers"], serde_json::json!([]));
        }
        other => panic!("expected Response, got {other:?}"),
    }
    match next_msg(&mut rx, "event") {
        IpcMsg::Event { name, data } => {
            assert_eq!(name, "skwd.wall.applied");
            assert_eq!(data["name"], "a.png");
        }
        other => panic!("expected Event, got {other:?}"),
    }
    match next_msg(&mut rx, "error response") {
        IpcMsg::Response { id, result, error } => {
            assert_eq!(id, 7);
            assert!(result.is_none());
            let error = error.unwrap();
            assert_eq!(error.message, "nope");
            assert_eq!(error.code, -1);
        }
        other => panic!("expected error Response, got {other:?}"),
    }
    std::fs::remove_file(&sock).unwrap();
    conn.shutdown(std::net::Shutdown::Both).unwrap();
    assert!(matches!(next_msg(&mut rx, "disconnected"), IpcMsg::Disconnected));
    assert_eq!(handle.call("wall.list", serde_json::json!({})), 0, "0 = dropped");
    drop(listener);
}

#[test]
fn tests_never_spawn_walld() {
    use crate::infrastructure::handoff::{self, Handoff};
    let dir = ShortDir::new();
    let mut last = None;
    handoff::take();
    assert!(!try_spawn_walld(&dir.path().join("wall.sock"), false, &mut last));
    assert_eq!(handoff::take(), [Handoff::DaemonSpawn]);
}

const SEND_BOUND: Duration = Duration::from_millis(100);
const READ_WAIT: Duration = Duration::from_secs(5);
const PEEK_WAIT: Duration = Duration::from_millis(50);

fn held_saves(dir: &Path) -> (Writer, PathBuf) {
    let blocked = dir.join("blocked.json");
    crate::infrastructure::config::test_fifo(&blocked);
    let saves = Writer::spawned();
    saves.queue_value(&blocked, &serde_json::json!({}));
    (saves, blocked)
}

fn release(blocked: &Path, saves: Writer) {
    drop(std::fs::OpenOptions::new().write(true).open(blocked).unwrap());
    saves.settle();
}

struct Daemon {
    handle: IpcHandle,
    reader: BufReader<UnixStream>,
    theirs: UnixStream,
}

fn daemon(saves: Writer) -> Daemon {
    let (ours, theirs) = UnixStream::pair().unwrap();
    theirs.set_read_timeout(Some(READ_WAIT)).unwrap();
    let (tx, _rx) = futures_channel::mpsc::unbounded();
    let reader = BufReader::new(theirs.try_clone().unwrap());
    Daemon { handle: IpcHandle::over(ours, saves, tx), reader, theirs }
}

impl Daemon {
    fn next(&mut self) -> String {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        line
    }

    fn silent(&mut self) -> bool {
        self.theirs.set_read_timeout(Some(PEEK_WAIT)).unwrap();
        let mut line = String::new();
        let silent = self.reader.read_line(&mut line).is_err();
        self.theirs.set_read_timeout(Some(READ_WAIT)).unwrap();
        silent
    }
}

#[test]
fn apply_waits() {
    let dir = tempfile::tempdir().unwrap();
    let (saves, blocked) = held_saves(dir.path());
    let mut daemon = daemon(saves);
    assert!(daemon.handle.call(rpc::WALL_APPLY, serde_json::json!({})) > 0);
    assert!(daemon.silent(), "apply waited");
    release(&blocked, saves);
    assert!(daemon.next().contains(rpc::WALL_APPLY));
}

#[test]
fn preheat_skips_saves() {
    let dir = tempfile::tempdir().unwrap();
    let (saves, blocked) = held_saves(dir.path());
    let mut daemon = daemon(saves);
    let started = std::time::Instant::now();
    assert!(daemon.handle.call(rpc::WALL_PREHEAT, serde_json::json!({})) > 0);
    assert!(daemon.next().contains(rpc::WALL_PREHEAT));
    assert!(started.elapsed() < SEND_BOUND);
    release(&blocked, saves);
}

#[test]
fn calls_keep_order() {
    let dir = tempfile::tempdir().unwrap();
    let (saves, blocked) = held_saves(dir.path());
    let mut daemon = daemon(saves);
    for method in [rpc::WALL_RETHEME, rpc::WALL_APPLY, rpc::WALL_PREHEAT] {
        assert!(daemon.handle.call(method, serde_json::json!({})) > 0);
    }
    assert!(daemon.silent(), "calls waited");
    release(&blocked, saves);
    for method in [rpc::WALL_RETHEME, rpc::WALL_APPLY, rpc::WALL_PREHEAT] {
        assert!(daemon.next().contains(method));
    }
}

#[test]
fn unsent_call_fails() {
    let dir = tempfile::tempdir().unwrap();
    let (saves, blocked) = held_saves(dir.path());
    let (ours, theirs) = UnixStream::pair().unwrap();
    drop(theirs);
    let (tx, mut rx) = futures_channel::mpsc::unbounded();
    let handle = IpcHandle::over(ours, saves, tx);
    let id = handle.call(rpc::WALL_RETHEME, serde_json::json!({}));
    assert!(id > 0);
    release(&blocked, saves);
    let Wake::Ipc(IpcMsg::Response { id: failed, error, .. }) = next_wake(&mut rx) else {
        panic!("no failure");
    };
    assert_eq!(failed, id);
    assert!(error.is_some());
}

fn next_wake(rx: &mut futures_channel::mpsc::UnboundedReceiver<Wake>) -> Wake {
    let deadline = std::time::Instant::now() + READ_WAIT;
    while std::time::Instant::now() < deadline {
        if let Ok(wake) = rx.try_recv() {
            return wake;
        }
        std::thread::sleep(PEEK_WAIT);
    }
    panic!("no wake");
}
