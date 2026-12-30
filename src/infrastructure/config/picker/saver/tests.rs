use std::fs::File;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::document::config_written;
use super::super::state::Legacy;
use super::super::{Config, test_dir, test_fifo};
use super::{Calls, Job, PANIC_LIMIT, Saver, Writer, lock};

const MODE: u32 = 0o600;
const SAVE_RETURNS: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(1);

fn job(path: &Path, value: &Value) -> Job {
    Job::new(path, value.clone(), MODE, config_written)
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn scratch() -> PathBuf {
    let dir = test_dir();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Gate {
    path: PathBuf,
    held: File,
}

fn release(gate: Gate) {
    drop(gate.held);
}

fn block(saver: &Saver, dir: &Path) -> Gate {
    let path = dir.join("blocked.json");
    test_fifo(&path);
    saver.queue(job(&path, &json!({})));
    let started = Instant::now();
    loop {
        let opened =
            std::fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&path);
        if let Ok(held) = opened {
            return Gate { path, held };
        }
        assert!(started.elapsed() < SAVE_RETURNS, "writer never read");
        std::thread::sleep(POLL);
    }
}

fn blocked_saver() -> (&'static Saver, Gate, PathBuf) {
    let dir = scratch();
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn_bounded(SAVE_RETURNS).unwrap()));
    let gate = block(saver, &dir);
    (saver, gate, dir)
}

#[test]
fn queue_returns_early() {
    let (saver, blocked, dir) = blocked_saver();
    let later = dir.join("later.json");
    saver.queue(job(&later, &json!({"second": true})));
    assert!(!later.exists());
    release(blocked);
    saver.drain();
    assert_eq!(read(&later), json!({"second": true}));
}

#[test]
fn newest_save_wins() {
    let (saver, blocked, dir) = blocked_saver();
    let path = dir.join("state.json");
    for count in 0..=3 {
        saver.queue(job(&path, &json!({ "count": count })));
    }
    release(blocked);
    saver.drain();
    assert_eq!(read(&path), json!({"count": 3}));
}

#[test]
fn wait_returns_result() {
    let dir = scratch();
    let path = dir.join("state.json");
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let saver = Saver::spawn().unwrap();
    assert_eq!(saver.wait(job(&path, &json!({"a": 1}))), Ok(true));
    assert_eq!(saver.wait(job(&path, &json!({"a": 1}))), Ok(false));
    assert!(saver.wait(job(&blocker.join("state.json"), &json!({}))).is_err());
}

#[test]
fn task_waits_for_save() {
    let (saver, blocked, _dir) = blocked_saver();
    let (seen, observed) = mpsc::channel();
    let path = blocked.path.clone();
    assert!(saver.after(move || seen.send(read(&path)).unwrap()).is_none());
    assert!(observed.try_recv().is_err());
    release(blocked);
    saver.drain();
    assert_eq!(observed.try_recv(), Ok(json!({})));
}

#[test]
fn idle_runs_inline() {
    let saver = Saver::spawn().unwrap();
    let caller = std::thread::current().id();
    assert_eq!(saver.after(|| std::thread::current().id()), Some(caller));
}

#[test]
fn persist_skips_wait() {
    let (saver, blocked, dir) = blocked_saver();
    let mut config = Config::from_data(json!({}));
    config.path = dir.join("config.json");
    std::fs::write(&config.path, json!({"wallpaperVolume": 10}).to_string()).unwrap();
    config.writer = Writer::Queued(saver);
    let (sender, returned) = mpsc::channel();
    std::thread::spawn(move || {
        config.save_key(skwd_config::keys::wallpaper::VOLUME, json!(70));
        config.save_state(skwd_config::keys::selector::LAST_APPLIED_KEY, json!("static:a"));
        let _ = sender.send(config);
    });
    let config = returned.recv_timeout(SAVE_RETURNS).expect("save returned");
    assert_eq!(read(&config.path)["wallpaperVolume"], 10);
    release(blocked);
    saver.drain();
    assert_eq!(read(&config.path)["wallpaperVolume"], 70);
    assert_eq!(
        read(&config.state.path)["components"]["wallpaperSelector"]["lastAppliedKey"],
        "static:a"
    );
}

const STEP: std::time::Duration = std::time::Duration::from_millis(20);
const LANGUAGE: &str = skwd_config::keys::general::LANGUAGE;
const ANIMATION: &str = skwd_config::keys::launch::ANIMATION;

fn opened(saver: &'static Saver, dir: &Path, language: &str) -> Config {
    let path = dir.join("config.json");
    std::fs::write(&path, json!({"general": {"language": language}}).to_string()).unwrap();
    let mut config = Config::open(path, dir.join("picker.json"));
    config.writer = Writer::Queued(saver);
    config
}

fn external(config: &Config, language: &str) {
    std::thread::sleep(STEP);
    let mut document = read(&config.path);
    document["general"]["language"] = json!(language);
    std::fs::write(&config.path, document.to_string()).unwrap();
    std::thread::sleep(STEP);
}

#[test]
fn external_edit_survives() {
    let (saver, blocked, dir) = blocked_saver();
    let mut config = opened(saver, &dir, "en-US");
    config.save_key(ANIMATION, json!("slide"));
    external(&config, "pt-BR");
    assert!(config.reload());
    assert_eq!(config.str_path(LANGUAGE), "pt-BR");
    assert_eq!(config.str_path(ANIMATION), "slide");
    release(blocked);
    saver.drain();
    assert_eq!(read(&config.path)["general"]["language"], "pt-BR");
    assert_eq!(read(&config.path)["launch"]["animation"], "slide");
}

#[test]
fn later_edit_wins() {
    let (saver, blocked, dir) = blocked_saver();
    let mut config = opened(saver, &dir, "en-US");
    config.save_key(LANGUAGE, json!("sv-SE"));
    external(&config, "pt-BR");
    assert!(config.reload());
    assert_eq!(config.str_path(LANGUAGE), "pt-BR");
    release(blocked);
    saver.drain();
    assert_eq!(read(&config.path)["general"]["language"], "pt-BR");
}

#[test]
fn user_after_external_wins() {
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    let dir = scratch();
    let mut config = opened(saver, &dir, "en-US");
    external(&config, "pt-BR");
    config.save_key(LANGUAGE, json!("sv-SE"));
    saver.drain();
    assert_eq!(read(&config.path)["general"]["language"], "sv-SE");
    assert!(!config.reload());
    assert_eq!(config.str_path(LANGUAGE), "sv-SE");
}

#[test]
fn last_save_wins() {
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    let mut config = Config::from_data(json!({}));
    config.path = scratch().join("config.json");
    config.writer = Writer::Queued(saver);
    for volume in [20, 30, 40] {
        config.save_key(skwd_config::keys::wallpaper::VOLUME, json!(volume));
    }
    saver.drain();
    assert_eq!(read(&config.path)["wallpaperVolume"], 40);
}

#[test]
fn failed_save_warns() {
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    let dir = scratch();
    std::fs::write(dir.join("blocker"), "").unwrap();
    let mut config = Config::from_data(json!({}));
    config.path = dir.join("blocker").join("config.json");
    config.writer = Writer::Queued(saver);
    config.save_key(skwd_config::keys::wallpaper::VOLUME, json!(50));
    saver.drain();
    let failed = super::super::document::FAILED.lock().unwrap().clone();
    assert!(failed.contains(&config.path));
}

#[test]
fn retry_keeps_edit() {
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    let dir = scratch();
    let home = dir.join("home");
    let away = dir.join("away");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("config.json"), "{}").unwrap();
    let mut config = Config::open(home.join("config.json"), dir.join("picker.json"));
    config.writer = Writer::Queued(saver);
    std::fs::rename(&home, &away).unwrap();
    std::fs::write(&home, "").unwrap();
    config.save_key(skwd_config::keys::wallpaper::VOLUME, json!(10));
    saver.drain();
    std::fs::remove_file(&home).unwrap();
    std::fs::rename(&away, &home).unwrap();
    config.save_key(ANIMATION, json!("slide"));
    saver.drain();
    assert_eq!(read(&config.path)["wallpaperVolume"], 10);
    assert_eq!(read(&config.path)["launch"]["animation"], "slide");
}

#[test]
fn edit_after_outside_wins() {
    let (saver, blocked, dir) = blocked_saver();
    let mut config = opened(saver, &dir, "en-US");
    config.save_key(ANIMATION, json!("slide"));
    external(&config, "pt-BR");
    assert!(saver.after(|| ()).is_none());
    config.save_key(LANGUAGE, json!("sv-SE"));
    release(blocked);
    saver.drain();
    assert_eq!(read(&config.path)["general"]["language"], "sv-SE");
    assert_eq!(read(&config.path)["launch"]["animation"], "slide");
}

const SHORT: Duration = Duration::from_millis(300);

fn recorded(saver: &Saver, count: usize) -> mpsc::Receiver<usize> {
    let (seen, observed) = mpsc::channel();
    for number in 0..count {
        let seen = seen.clone();
        assert!(saver.after(move || seen.send(number).unwrap()).is_none());
    }
    observed
}

#[test]
fn release_sends_calls() {
    let (saver, blocked, _dir) = blocked_saver();
    let observed = recorded(saver, 1);
    saver.release(SHORT);
    assert_eq!(observed.try_recv(), Ok(0));
    release(blocked);
    saver.drain();
    assert!(observed.try_recv().is_err());
}

#[test]
fn release_keeps_order() {
    let (saver, blocked, _dir) = blocked_saver();
    let observed = recorded(saver, 3);
    saver.release(SHORT);
    release(blocked);
    saver.drain();
    assert_eq!(observed.try_iter().collect::<Vec<_>>(), [0, 1, 2]);
}

#[test]
fn release_bounded() {
    let (saver, blocked, _dir) = blocked_saver();
    let observed = recorded(saver, 1);
    let started = Instant::now();
    saver.release(SHORT);
    assert!(started.elapsed() >= SHORT, "waited for the write");
    assert!(started.elapsed() < SAVE_RETURNS, "gave up waiting");
    assert_eq!(observed.try_recv(), Ok(0));
    release(blocked);
    saver.drain();
}

#[test]
fn release_waits_for_write() {
    let (saver, blocked, _dir) = blocked_saver();
    let observed = recorded(saver, 1);
    std::thread::spawn(move || release(blocked));
    let started = Instant::now();
    saver.release(SAVE_RETURNS);
    assert!(started.elapsed() < SAVE_RETURNS, "write finished first");
    assert_eq!(observed.try_recv(), Ok(0));
}

#[test]
fn hung_write_sends() {
    let dir = scratch();
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn_bounded(SHORT).unwrap()));
    let blocked = block(saver, &dir);
    let observed = recorded(saver, 2);
    assert_eq!(observed.recv_timeout(SAVE_RETURNS), Ok(0));
    assert_eq!(observed.recv_timeout(SAVE_RETURNS), Ok(1));
    release(blocked);
    saver.drain();
}

const LEGACY_SORT: &str = "date";

fn legacy_config(dir: &Path) -> PathBuf {
    let path = dir.join("config.json");
    let legacy = json!({"filterBar": {"sticky": true, "last": {"sort": LEGACY_SORT}}});
    std::fs::write(&path, legacy.to_string()).unwrap();
    path
}

#[test]
fn migration_off_thread() {
    let (saver, blocked, dir) = blocked_saver();
    let config_path = legacy_config(&dir);
    let state_path = dir.join("picker.json");
    let (sender, opened) = mpsc::channel();
    let (config, state) = (config_path.clone(), state_path.clone());
    std::thread::spawn(move || {
        let _ = sender.send(Config::open_with(config, state, Writer::Queued(saver)));
    });
    let config = opened.recv_timeout(SAVE_RETURNS).expect("open returned");
    assert!(!state_path.exists());
    assert_eq!(read(&config_path)["filterBar"]["last"]["sort"], LEGACY_SORT);
    release(blocked);
    saver.drain();
    assert_eq!(read(&state_path)["filterBar"]["last"]["sort"], LEGACY_SORT);
    assert_eq!(read(&config_path)["filterBar"], json!({"sticky": true}));
    drop(config);
}

#[test]
fn failed_migration_keeps() {
    let dir = scratch();
    let config_path = legacy_config(&dir);
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    drop(Config::open_with(
        config_path.clone(),
        blocker.join("picker.json"),
        Writer::Queued(saver),
    ));
    saver.drain();
    assert_eq!(read(&config_path)["filterBar"]["last"]["sort"], LEGACY_SORT);
    let state_path = dir.join("picker.json");
    drop(Config::open_with(config_path.clone(), state_path.clone(), Writer::Queued(saver)));
    saver.drain();
    assert_eq!(read(&state_path)["filterBar"]["last"]["sort"], LEGACY_SORT);
    assert_eq!(read(&config_path)["filterBar"], json!({"sticky": true}));
}

#[test]
fn merge_keeps_chain() {
    let (saver, blocked, dir) = blocked_saver();
    let state = dir.join("state.json");
    let config = dir.join("config.json");
    saver.queue(job(&state, &json!({"count": 1})).then(job(&config, &json!({"stripped": true}))));
    saver.queue(job(&state, &json!({"count": 2})));
    release(blocked);
    saver.drain();
    assert_eq!(read(&state), json!({"count": 2}));
    assert_eq!(read(&config), json!({"stripped": true}));
}

#[test]
fn stale_marker_ignored() {
    let (saver, blocked, dir) = blocked_saver();
    let path = dir.join("state.json");
    let first = recorded(saver, 1);
    saver.release(SHORT);
    assert_eq!(first.try_recv(), Ok(0));
    saver.queue(job(&path, &json!({"count": 1})));
    let (seen, second) = mpsc::channel();
    let target = path.clone();
    assert!(saver.after(move || seen.send(std::fs::read(&target).ok()).unwrap()).is_none());
    release(blocked);
    saver.drain();
    let sent = second.try_recv().unwrap().expect("save written first");
    assert_eq!(serde_json::from_slice::<Value>(&sent).unwrap(), json!({"count": 1}));
}

#[test]
fn keys_follow_state() {
    let (saver, blocked, dir) = blocked_saver();
    let config_path = legacy_config(&dir);
    let mut config =
        Config::open_with(config_path.clone(), dir.join("picker.json"), Writer::Queued(saver));
    config.save_key(ANIMATION, json!("slide"));
    release(blocked);
    saver.drain();
    assert_eq!(read(&config_path)["filterBar"], json!({"sticky": true}));

    let dir = scratch();
    let config_path = legacy_config(&dir);
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let mut config =
        Config::open_with(config_path.clone(), blocker.join("picker.json"), Writer::Queued(saver));
    config.save_key(ANIMATION, json!("slide"));
    saver.drain();
    assert_eq!(read(&config_path)["filterBar"]["last"]["sort"], LEGACY_SORT);
    std::fs::remove_file(&blocker).unwrap();
    config.save_state(skwd_config::keys::selector::LAST_APPLIED_KEY, json!("static:a"));
    config.save_key(ANIMATION, json!("fade"));
    saver.drain();
    assert_eq!(read(&config_path)["filterBar"], json!({"sticky": true}));
    assert_eq!(read(&blocker.join("picker.json"))["filterBar"]["last"]["sort"], LEGACY_SORT);
}

fn four_jobs(saver: &Saver, state: &Path, config: &Path) {
    let moved = json!({"filterBar": {"last": {"sort": LEGACY_SORT}}});
    let legacy: Legacy = Arc::new(Mutex::new(Some(moved.clone())));
    let save = |edit: &str| job(config, &json!({ "edit": edit })).restoring(&legacy);
    let migrate = |count: u32, edit: &str| {
        job(state, &json!({ "count": count })).releasing(&legacy, moved.clone()).then(save(edit))
    };
    saver.queue(save("A"));
    saver.queue(migrate(1, "A"));
    saver.queue(save("B"));
    saver.queue(migrate(2, "B"));
}

#[test]
fn batch_keeps_newest() {
    let (saver, blocked, dir) = blocked_saver();
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let (written, failed) = (dir.join("written.json"), dir.join("failed.json"));
    four_jobs(saver, &dir.join("state.json"), &written);
    four_jobs(saver, &blocker.join("state.json"), &failed);
    release(blocked);
    saver.drain();
    assert_eq!(read(&written), json!({"edit": "B"}));
    assert_eq!(read(&failed), json!({"edit": "B", "filterBar": {"last": {"sort": LEGACY_SORT}}}));
}

#[test]
fn chains_run_oldest_first() {
    let (saver, blocked, dir) = blocked_saver();
    let (state, first, second) = (dir.join("state.json"), dir.join("a.json"), dir.join("b.json"));
    let chain = job(&first, &json!({"step": 1})).then(job(&second, &json!({"step": 1})));
    saver.queue(job(&state, &json!({"count": 1})).then(chain));
    saver.queue(job(&state, &json!({"count": 2})).then(job(&first, &json!({"step": 2}))));
    saver.queue(job(&state, &json!({"count": 3})));
    release(blocked);
    saver.drain();
    assert_eq!(read(&state), json!({"count": 3}));
    assert_eq!(read(&first), json!({"step": 2}));
    assert_eq!(read(&second), json!({"step": 1}));
}

#[test]
fn state_save_strips_once() {
    let (saver, blocked, dir) = blocked_saver();
    let config_path = legacy_config(&dir);
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let mut config = Config::open(config_path.clone(), blocker.join("picker.json"));
    std::fs::remove_file(&blocker).unwrap();
    config.writer = Writer::Queued(saver);
    config.save_key(ANIMATION, json!("slide"));
    config.save_state(skwd_config::keys::selector::LAST_APPLIED_KEY, json!("static:a"));
    release(blocked);
    saver.drain();
    assert_eq!(read(&config_path)["filterBar"], json!({"sticky": true}));
    assert_eq!(read(&config_path)["launch"]["animation"], "slide");
}

struct Stuck {
    saver: &'static Saver,
    go: mpsc::Sender<()>,
    events: mpsc::Sender<&'static str>,
    seen: mpsc::Receiver<&'static str>,
    queued: Instant,
}

fn stuck_call() -> Stuck {
    let (saver, blocked, _dir) = blocked_saver();
    let (go, wait) = mpsc::channel::<()>();
    let (events, seen) = mpsc::channel();
    let sent = events.clone();
    let queued = Instant::now();
    let call = saver.after(move || {
        sent.send("started").unwrap();
        let _ = wait.recv();
        let _ = sent.send("sent");
    });
    assert!(call.is_none());
    release(blocked);
    assert_eq!(seen.recv_timeout(SAVE_RETURNS), Ok("started"));
    Stuck { saver, go, events, seen, queued }
}

#[test]
fn release_waits_in_flight() {
    let stuck = stuck_call();
    let (saver, events) = (stuck.saver, stuck.events.clone());
    std::thread::spawn(move || {
        saver.release(SAVE_RETURNS);
        events.send("released").unwrap();
    });
    std::thread::sleep(SHORT);
    stuck.go.send(()).unwrap();
    assert_eq!(stuck.seen.recv_timeout(SAVE_RETURNS), Ok("sent"));
    assert_eq!(stuck.seen.recv_timeout(SAVE_RETURNS), Ok("released"));
}

#[test]
fn release_gives_up() {
    let stuck = stuck_call();
    stuck.saver.release(SHORT);
    assert!(stuck.queued.elapsed() >= SHORT, "waited for the call");
    assert!(stuck.seen.try_recv().is_err());
    stuck.go.send(()).unwrap();
}

fn age(saver: &Saver, call: usize) {
    lock(&saver.calls.queue)[call].queued -= SAVE_RETURNS;
}

#[test]
fn fresh_call_waits() {
    let (saver, blocked, _dir) = blocked_saver();
    let observed = recorded(saver, 2);
    age(saver, 0);
    std::thread::spawn(move || saver.release(SAVE_RETURNS));
    assert_eq!(observed.recv_timeout(SAVE_RETURNS), Ok(0));
    assert!(observed.recv_timeout(SHORT).is_err(), "fresh call sent");
    release(blocked);
    saver.drain();
    assert_eq!(observed.try_recv(), Ok(1));
}

#[test]
fn late_flight_waited() {
    let stuck = stuck_call();
    age(stuck.saver, 0);
    let started = Instant::now();
    stuck.saver.release(SHORT);
    assert!(started.elapsed() >= SHORT, "left while in flight");
    stuck.go.send(()).unwrap();
}

#[test]
fn newer_call_left() {
    let calls = Calls::default();
    let (seen, observed) = mpsc::channel();
    calls.push(Box::new(move || seen.send(()).unwrap()));
    lock(&calls.queue)[0].queued += SAVE_RETURNS;
    let started = Instant::now();
    calls.release(SAVE_RETURNS);
    assert!(started.elapsed() < SAVE_RETURNS, "returned early");
    assert!(observed.try_recv().is_err());
}

const CASE_ENV: &str = "SKWD_SAVER_CASE";
const DIR_ENV: &str = "SKWD_SAVER_DIR";
const CHILD_TEST: &str = "infrastructure::config::picker::saver::tests::panic_child";
const DIED: i32 = 3;
const SLOW: Duration = Duration::from_millis(300);
const KEPT: &str = "config.json";

fn broken(_path: &Path, _written: Result<bool, String>) {
    std::thread::sleep(SLOW);
    panic!("broken save");
}

#[test]
fn panic_child() {
    let Ok(case) = std::env::var(CASE_ENV) else { return };
    let dir = PathBuf::from(std::env::var(DIR_ENV).unwrap());
    std::panic::set_hook(Box::new(|_| std::process::exit(DIED)));
    let saver: &'static Saver = Box::leak(Box::new(Saver::spawn().unwrap()));
    Writer::Queued(saver).save_on_panic();
    let kept = job(&dir.join(KEPT), &json!(1));
    match case.as_str() {
        "caller" => {
            saver.run(Box::new(|| std::thread::sleep(SLOW)));
            saver.queue(kept);
            panic!("caller broke");
        }
        "writer" => {
            let failing = || Job::new(&dir.join("broken.json"), json!(1), MODE, broken);
            saver.queue(failing());
            std::thread::sleep(SLOW / 2);
            saver.queue(failing());
            saver.queue(kept);
        }
        case => panic!("told to {case}"),
    }
    std::thread::sleep(PANIC_LIMIT * 2);
}

fn panics_saved(case: &str) {
    let dir = scratch();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD_TEST, "--nocapture"])
        .env(CASE_ENV, case)
        .env(DIR_ENV, &dir)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(DIED));
    assert_eq!(read(&dir.join(KEPT)), json!(1));
}

#[test]
fn caller_panic_saves() {
    panics_saved("caller");
}

#[test]
fn writer_panic_saves() {
    panics_saved("writer");
}

#[test]
fn rescue_gives_up() {
    let (saver, blocked, _dir) = blocked_saver();
    saver.rescue(SHORT);
    assert!(saver.pending());
    release(blocked);
}

#[test]
fn run_keeps_order() {
    let (saver, blocked, dir) = blocked_saver();
    let path = dir.join("config.json");
    saver.queue(job(&path, &json!(1)));
    let (seen, observed) = mpsc::channel();
    let written = path.clone();
    saver.run(Box::new(move || seen.send(read(&written)).unwrap()));
    saver.queue(job(&path, &json!(2)));
    release(blocked);
    saver.drain();
    assert_eq!(observed.try_recv(), Ok(json!(1)));
    assert_eq!(read(&path), json!(2));
}
