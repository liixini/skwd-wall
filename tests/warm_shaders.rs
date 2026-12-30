#![cfg(target_os = "linux")]

use std::io::ErrorKind;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::path::Path;
use std::process::{Command, Output};

const PICKER: &str = env!("CARGO_BIN_EXE_skwd-wall");
const NO_DRIVER: &str = "/dev/null";
const DRIVERS: [&str; 2] = ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"];
const CARRIED: [&str; 3] = ["PATH", "VK_DRIVER_FILES", "VK_ICD_FILENAMES"];
const SHADER_CACHES: [&str; 2] = ["__GL_SHADER_DISK_CACHE_PATH", "MESA_SHADER_CACHE_DIR"];

fn warm(home: &Path, instance: &str, arguments: &[&str]) -> Command {
    let mut command = Command::new(PICKER);
    command
        .args(arguments)
        .env_clear()
        .envs(CARRIED.iter().filter_map(|name| Some((name, std::env::var_os(name)?))))
        .envs(SHADER_CACHES.map(|name| (name, home)))
        .env("HOME", home)
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_RUNTIME_DIR", home)
        .env("WAYLAND_DISPLAY", "no-such-compositor")
        .env("SKWD_WALL_V2_INSTANCE", instance);
    command
}

fn without_gpu(home: &Path, instance: &str, arguments: &[&str]) -> Output {
    warm(home, instance, arguments)
        .envs(DRIVERS.map(|name| (name, NO_DRIVER)))
        .output()
        .expect("picker runs")
}

fn log(home: &Path) -> String {
    std::fs::read_to_string(home.join("cache/skwd-wall-v2/skwd-wall.log")).expect("picker log")
}

#[test]
fn silent_without_gpu() {
    let home = tempfile::tempdir().expect("home");
    for arguments in [&["--warm-shaders", "--version"][..], &["--warm-shaders"]] {
        let ran = without_gpu(home.path(), "warm-silent", arguments);
        assert!(ran.status.success(), "{arguments:?} {ran:?}");
        assert!(ran.stdout.is_empty(), "{arguments:?} {ran:?}");
    }
    assert!(log(home.path()).contains("warm shaders: nothing to do, no GPU"));
}

#[test]
fn version_still_prints() {
    let home = tempfile::tempdir().expect("home");
    let ran = without_gpu(home.path(), "warm-version", &["--version"]);
    assert!(String::from_utf8_lossy(&ran.stdout).starts_with("skwd-wall-v2 "));
}

#[test]
fn leaves_open_picker_alone() {
    let instance = format!("warm-open-{}", std::process::id());
    let home = tempfile::tempdir().expect("home");
    let uid = home.path().metadata().expect("owner").uid();
    let name = SocketAddr::from_abstract_name(format!("skwd-wall-v2.{uid}.{instance}"));
    let open = UnixListener::bind_addr(&name.expect("name")).expect("picker socket");
    open.set_nonblocking(true).expect("nonblocking");
    let ran = without_gpu(home.path(), &instance, &["--warm-shaders", "--version"]);
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(open.accept().expect_err("contacted").kind(), ErrorKind::WouldBlock);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn warm_run_binds_nothing() {
    let home = tempfile::tempdir().expect("home");
    let instance = format!("warm-gpu-{}", std::process::id());
    let mut child = warm(home.path(), &instance, &["--warm-shaders", "--version"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("picker runs");
    while child.try_wait().expect("wait").is_none() {
        let sockets = std::fs::read_to_string("/proc/net/unix").expect("sockets");
        assert!(!sockets.contains(&instance), "socket bound");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let ran = child.wait_with_output().expect("output");
    assert!(ran.status.success(), "{ran:?}");
    assert!(ran.stdout.is_empty(), "{ran:?}");
    assert!(log(home.path()).contains("pipelines ready on"));
}
