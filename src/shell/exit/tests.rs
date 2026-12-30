use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{FLUSH_LIMIT, finish_run, finish_saves, hard_exit, leave, wind_down_within};
use crate::contracts::rendering::Compiler;
use crate::infrastructure::config::{Writer, queue_shared, test_fifo};
use crate::infrastructure::observability::capture::{FLUSHED, logged};
use crate::infrastructure::runtime::Wake;
use crate::shell::launch::CTRL_LINE_MAX;
use crate::shell::tests::{RERUN, rerun};

const SLOW_DISK: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(200);

fn read(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).expect("flushed")).unwrap()
}

fn blocked_save(dir: &Path, file: &str) -> PathBuf {
    let path = dir.join(file);
    test_fifo(&path);
    queue_shared(&path, &json!({}));
    path
}

#[test]
fn saves_flush() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("queued.json");
    queue_shared(&path, &json!({"queued": true}));
    finish_saves(SLOW_DISK);
    assert_eq!(read(&path), json!({"queued": true}));
}

#[test]
fn wind_down_flushes_log() {
    let lines = logged(|| wind_down_within(SHORT, SHORT));
    assert_eq!(lines.last().map(|(_, line)| line.as_str()), Some(FLUSHED));
}

#[test]
fn hard_exit_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = blocked_save(dir.path(), "blocked.json");
    let started = Instant::now();
    assert!(std::panic::catch_unwind(|| hard_exit(0)).is_err());
    assert!(started.elapsed() >= FLUSH_LIMIT, "waited for saves");
    assert!(std::fs::metadata(&blocked).unwrap().file_type().is_fifo(), "gave up");
    drop(std::fs::OpenOptions::new().write(true).open(&blocked).unwrap());
    finish_saves(SLOW_DISK);
    assert_eq!(read(&blocked), json!({}));
}

#[test]
fn slow_save_keeps_apply() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = blocked_save(dir.path(), "slow.json");
    let (seen, sent) = std::sync::mpsc::channel();
    assert!(Writer::shared().after(move || seen.send("wall.apply").unwrap()).is_none());
    wind_down_within(SHORT, SHORT);
    assert_eq!(sent.try_recv(), Ok("wall.apply"));
    drop(std::fs::OpenOptions::new().write(true).open(&blocked).unwrap());
    finish_saves(SLOW_DISK);
    assert!(sent.try_recv().is_err());
}

const DISPLAY: &str = "WAYLAND_DISPLAY";
const CLOSING: &[u8] = b"closing";
const WAITED: &[u8] = b"waited";

fn close_picker(display: &Path) {
    let mut app = crate::app::tests::test_app();
    let dir = tempfile::tempdir().unwrap();
    blocked_save(dir.path(), "pending.json");
    let mut window = UnixStream::connect(display).unwrap();
    window.write_all(CLOSING).unwrap();
    assert!(
        catch_unwind(AssertUnwindSafe(|| crate::app::warm::exit_picker(&mut app))).is_err(),
        "exit reached"
    );
    let _ = window.write_all(WAITED);
}

#[test]
fn window_leaves_first() {
    if std::env::var_os(RERUN).is_some() {
        close_picker(Path::new(&std::env::var_os(DISPLAY).unwrap()));
        leave_child();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wayland");
    let listener = UnixListener::bind(&path).unwrap();
    let mut child = rerun("shell::exit::tests::window_leaves_first")
        .env(DISPLAY, &path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let (mut window, _) = listener.accept().unwrap();
    window.read_exact(&mut [0; CLOSING.len()]).unwrap();
    let started = Instant::now();
    let mut later = Vec::new();
    window.read_to_end(&mut later).unwrap();
    let shown = started.elapsed();
    assert!(child.wait().unwrap().success());
    assert_eq!(String::from_utf8_lossy(&later), "", "after the wait");
    assert!(shown < FLUSH_LIMIT, "shown for {shown:?}");
}

const INSTANCE: &str = "SKWD_WALL_V2_INSTANCE";

fn send_while_closing(lines: &[&'static str]) -> usize {
    let path = PathBuf::from(std::env::var_os(DISPLAY).unwrap());
    let dir = tempfile::tempdir().unwrap();
    crate::shell::activate_single_instance(crate::shell::acquire_single_instance());
    let display = UnixListener::bind(&path).unwrap();
    let _window = UnixStream::connect(&path).unwrap();
    let (mut server, _) = display.accept().unwrap();
    let mut app = crate::app::tests::test_app();
    let held = blocked_save(dir.path(), "held.json");
    let lines = lines.to_vec();
    let sender = std::thread::spawn(move || {
        server.read_to_end(&mut Vec::new()).unwrap();
        for line in lines {
            wall_proto::picker_control::send_command(line).unwrap();
        }
        let _ = wall_proto::picker_control::send_query(wall_proto::picker_control::STATE_QUERY);
        drop(std::fs::OpenOptions::new().write(true).open(&held).unwrap());
    });
    assert!(
        catch_unwind(AssertUnwindSafe(|| crate::app::warm::exit_picker(&mut app))).is_err(),
        "exit reached"
    );
    sender.join().unwrap();
    crate::shell::RESTARTS.get()
}

fn in_child(test: &str) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let instance = dir.path().file_name().unwrap();
    rerun(&format!("shell::exit::tests::{test}"))
        .env(DISPLAY, dir.path().join("wayland"))
        .env(INSTANCE, instance)
        .output()
        .unwrap()
}

fn leave_child() -> ! {
    unsafe { libc::_exit(0) }
}

fn passes_in_child(test: &str, body: impl FnOnce()) {
    if std::env::var_os(RERUN).is_some() {
        body();
        leave_child();
    }
    let output = in_child(test);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
}

fn restarts_after(test: &str, lines: &[&'static str], expected: usize) {
    passes_in_child(test, || assert_eq!(send_while_closing(lines), expected, "restarts"));
}

fn serve() {
    crate::shell::activate_single_instance(crate::shell::acquire_single_instance());
}

fn send_served(lines: &[&str]) {
    for line in lines {
        wall_proto::picker_control::send_command(line).unwrap();
    }
    let refused = "x".repeat(CTRL_LINE_MAX + 1);
    wall_proto::picker_control::send_query(&refused).unwrap();
}

fn control_address() -> SocketAddr {
    SocketAddr::from_abstract_name(wall_proto::picker_control::socket_name().as_bytes()).unwrap()
}

#[test]
fn late_launches_restart() {
    restarts_after("late_launches_restart", &["", ""], 1);
}

#[test]
fn late_close_stays() {
    restarts_after("late_close_stays", &["hide"], 0);
}

#[test]
fn close_cancels_launch() {
    restarts_after("close_cancels_launch", &["", "hide"], 0);
}

#[test]
fn run_end_restarts() {
    passes_in_child("run_end_restarts", || {
        serve();
        let _app = crate::app::tests::test_app();
        let dir = tempfile::tempdir().unwrap();
        let held = blocked_save(dir.path(), "held.json");
        let sender = std::thread::spawn(move || {
            std::thread::sleep(SHORT);
            send_served(&[""]);
            drop(std::fs::OpenOptions::new().write(true).open(&held).unwrap());
        });
        finish_run(&Ok(()));
        sender.join().unwrap();
        assert_eq!(crate::shell::RESTARTS.get(), 1, "restarts");
    });
}

#[test]
fn run_error_stays() {
    passes_in_child("run_error_stays", || {
        serve();
        let _app = crate::app::tests::test_app();
        send_served(&[""]);
        finish_run(&Err("lost".into()));
        assert_eq!(crate::shell::RESTARTS.get(), 0, "restarts");
    });
}

#[test]
fn queued_launch_restarts() {
    passes_in_child("queued_launch_restarts", || {
        serve();
        let mut app = crate::app::tests::test_app();
        send_served(&["", ""]);
        assert!(
            catch_unwind(AssertUnwindSafe(|| crate::app::warm::exit_picker(&mut app))).is_err(),
            "exit reached"
        );
        assert_eq!(crate::shell::RESTARTS.get(), 1, "restarts");
    });
}

#[test]
fn late_launcher_binds() {
    passes_in_child("late_launcher_binds", || {
        serve();
        let mut app = crate::app::tests::test_app();
        assert!(
            catch_unwind(AssertUnwindSafe(|| crate::app::warm::exit_picker(&mut app))).is_err(),
            "exit reached"
        );
        assert!(UnixListener::bind_addr(&control_address()).is_ok(), "name free");
    });
}

#[test]
fn refused_launcher_waits() {
    passes_in_child("refused_launcher_waits", || {
        let closing = UnixListener::bind_addr(&control_address()).unwrap();
        let closing = UnixStream::from(OwnedFd::from(closing));
        closing.shutdown(Shutdown::Read).unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(SHORT);
            drop(closing);
        });
        let bound = catch_unwind(crate::shell::acquire_single_instance);
        release.join().unwrap();
        assert!(bound.is_ok_and(|listener| listener.is_some()), "first instance");
    });
}

const MARKER: &str = "SKWD_TEST_MARKER";

fn compile_slowly(marker: PathBuf) {
    let (wake, _heard) = futures_channel::mpsc::unbounded::<Wake>();
    wake.compile(Box::new(move || {
        std::thread::sleep(SHORT);
        std::fs::write(marker, []).map_err(|err| err.to_string())
    }));
}

fn finishes_compile(test: &str, leaving: fn()) {
    if let Some(marker) = std::env::var_os(MARKER) {
        compile_slowly(marker.clone().into());
        leaving();
        assert!(Path::new(&marker).exists(), "compile finished");
        leave_child();
    }
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("compiled");
    let status = rerun(&format!("shell::exit::tests::{test}")).env(MARKER, &marker).status();
    assert!(status.unwrap().success());
    assert!(marker.exists(), "compile finished");
}

#[test]
fn leave_waits_compile() {
    finishes_compile("leave_waits_compile", || leave(0));
}

#[test]
fn run_end_waits_compile() {
    finishes_compile("run_end_waits_compile", || finish_run(&Ok(())));
}
