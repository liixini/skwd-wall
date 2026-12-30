use std::io::{self, ErrorKind, Read};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::Command;

use super::{EXIT_SIGNALS, caught, received, save_before_signals};
use crate::shell::tests::{RERUN, rerun};

fn mask(status: &str, name: &str) -> u64 {
    let line = status.lines().find_map(|line| line.strip_prefix(name)).expect("signal line");
    u64::from_str_radix(line.trim_start_matches(':').trim(), 16).expect("hex mask")
}

fn blocked(status: &str) -> u64 {
    mask(status, "SigBlk")
}

fn exit_bits() -> u64 {
    EXIT_SIGNALS.iter().fold(0, |bits, signal| bits | 1 << (signal - 1))
}

#[test]
fn children_unblocked() {
    save_before_signals();
    let spawned = std::process::Command::new("cat").arg("/proc/self/status").output().expect("cat");
    let execed = std::process::Command::new("sh")
        .args(["-c", "exec cat /proc/self/status"])
        .output()
        .expect("sh");
    for output in [spawned, execed] {
        let status = String::from_utf8(output.stdout).expect("utf8");
        assert_eq!(blocked(&status) & exit_bits(), 0, "child mask");
    }
    let own = std::fs::read_to_string("/proc/thread-self/status").expect("own status");
    assert_eq!(blocked(&own) & exit_bits(), 0, "own mask");
}

#[test]
fn ignored_stays() {
    if std::env::var_os(RERUN).is_some() {
        save_before_signals();
        let status = std::fs::read_to_string("/proc/self/status").expect("own status");
        let hangup = 1 << (libc::SIGHUP - 1);
        assert_eq!(mask(&status, "SigIgn") & exit_bits(), hangup, "ignored");
        assert_eq!(mask(&status, "SigCgt") & exit_bits(), exit_bits() & !hangup, "caught");
        return;
    }
    let mut child = rerun("shell::signals::tests::ignored_stays");
    unsafe {
        child.pre_exec(|| {
            for signal in EXIT_SIGNALS {
                libc::signal(signal, libc::SIG_DFL);
            }
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
            Ok(())
        })
    };
    let output = child.output().expect("child");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && stdout.contains("1 passed;"), "{stdout}{stderr}");
}

const MARKER: &str = "SKWD_TEST_MARKER";

#[test]
fn signal_stops_exec() {
    if let Some(marker) = std::env::var_os(MARKER) {
        caught(libc::SIGTERM);
        let error = crate::shell::exit::replace(Command::new("touch").arg(marker));
        panic!("exec returned: {error}");
    }
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("execed");
    let mut child = rerun("shell::signals::tests::signal_stops_exec");
    child.env(MARKER, &marker);
    unsafe {
        child.pre_exec(|| {
            libc::signal(libc::SIGTERM, libc::SIG_DFL);
            Ok(())
        })
    };
    let status = child.output().unwrap().status;
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status}");
    assert!(!marker.exists(), "no exec");
}

struct Interrupted(bool);

impl Read for Interrupted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if !std::mem::replace(&mut self.0, true) {
            return Err(ErrorKind::Interrupted.into());
        }
        buffer[0] = libc::SIGTERM as u8;
        Ok(1)
    }
}

#[test]
fn interrupted_read_retried() {
    assert_eq!(received(&mut Interrupted(false)).unwrap(), libc::SIGTERM);
}
