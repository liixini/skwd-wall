#![cfg(target_os = "linux")]

use std::fs::OpenOptions;
use std::io::{BufRead, BufReader};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

const PICKER: &str = env!("CARGO_BIN_EXE_skwd-wall");
const DISPLAY: &str = "stalled-compositor";
const DEFAULTS: &str = "--default-signal=HUP,INT,TERM";
const NOHUP: &str = "--ignore-signal=HUP";
const WAIT: Duration = Duration::from_secs(20);
const STALL: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(10);

struct Rig {
    dir: tempfile::TempDir,
    log: PathBuf,
}

impl Rig {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("cache/skwd-wall-v2");
        std::fs::create_dir_all(&cache).unwrap();
        let log = cache.join("skwd-wall.log");
        assert!(Command::new("mkfifo").arg(&log).status().unwrap().success());
        Self { dir, log }
    }

    fn picker(&self, instance: &str, signals: &str) -> Reaper {
        let under = |name: &str| self.dir.path().join(name);
        let child = Command::new("env")
            .arg(signals)
            .arg(PICKER)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.dir.path())
            .env("XDG_CACHE_HOME", under("cache"))
            .env("XDG_CONFIG_HOME", under("config"))
            .env("XDG_DATA_HOME", under("data"))
            .env("XDG_STATE_HOME", under("state"))
            .env("XDG_RUNTIME_DIR", self.dir.path())
            .env("WAYLAND_DISPLAY", DISPLAY)
            .env("SKWD_WALL_V2_INSTANCE", instance)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Reaper(child)
    }

    fn lines(self) -> (Receiver<String>, tempfile::TempDir) {
        let log = OpenOptions::new().read(true).write(true).open(&self.log).unwrap();
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(log).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    return;
                }
            }
        });
        (lines, self.dir)
    }
}

struct Reaper(Child);

impl Reaper {
    fn running_after(&mut self, stall: Duration) -> bool {
        std::thread::sleep(stall);
        self.0.try_wait().unwrap().is_none()
    }

    fn send(&self, signal: &str) {
        let pid = self.0.id().to_string();
        assert!(Command::new("kill").args(["-s", signal, &pid]).status().unwrap().success());
    }

    fn exit(&mut self) -> ExitStatus {
        let end = Instant::now() + WAIT;
        while Instant::now() < end {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status;
            }
            std::thread::sleep(POLL);
        }
        panic!("picker still running");
    }
}

impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn accept(listener: UnixListener) {
    let (send, accepted) = channel();
    std::thread::spawn(move || {
        let stream = listener.accept().unwrap();
        let _ = send.send(stream);
    });
    let stream = accepted.recv_timeout(WAIT).expect("picker connects");
    std::mem::forget(stream);
}

fn logged(lines: &Receiver<String>, needle: &str) -> bool {
    while let Ok(line) = lines.recv_timeout(WAIT) {
        if line.contains(needle) {
            return true;
        }
    }
    false
}

#[test]
fn toggle_exit_flushes() {
    let rig = Rig::new();
    let instance = format!("flush-toggle-{}", std::process::id());
    let uid = rig.dir.path().metadata().unwrap().uid();
    let name = format!("skwd-wall-v2.{uid}.{instance}");
    let address = SocketAddr::from_abstract_name(name.as_bytes()).unwrap();
    let running = UnixListener::bind_addr(&address).unwrap();
    let mut picker = rig.picker(&instance, DEFAULTS);
    accept(running);
    assert!(picker.running_after(STALL), "exited unflushed");
    let (lines, _dir) = rig.lines();
    assert!(logged(&lines, "toggle: signaled running instance"));
    assert_eq!(picker.exit().code(), Some(0));
}

fn stalled(rig: &Rig, signals: &str) -> Reaper {
    let compositor = UnixListener::bind(rig.dir.path().join(DISPLAY)).unwrap();
    let instance = format!("flush-{}", rig.dir.path().display());
    let picker = rig.picker(&instance, signals);
    accept(compositor);
    picker
}

fn dies_flushed(name: &str, signal: i32) {
    let rig = Rig::new();
    let mut picker = stalled(&rig, DEFAULTS);
    picker.send(name);
    assert!(picker.running_after(STALL), "died unflushed");
    let (lines, _dir) = rig.lines();
    assert!(logged(&lines, &format!("signals: {signal} received")));
    assert_eq!(picker.exit().signal(), Some(signal));
}

#[test]
fn sigterm_flushes() {
    dies_flushed("TERM", libc::SIGTERM);
}

#[test]
fn sigint_flushes() {
    dies_flushed("INT", libc::SIGINT);
}

#[test]
fn sighup_flushes() {
    dies_flushed("HUP", libc::SIGHUP);
}

#[test]
fn ignored_hangup_stays() {
    let rig = Rig::new();
    let mut picker = stalled(&rig, NOHUP);
    picker.send("HUP");
    assert!(picker.running_after(STALL), "died on SIGHUP");
    picker.send("KILL");
    assert_eq!(picker.exit().signal(), Some(libc::SIGKILL));
}
