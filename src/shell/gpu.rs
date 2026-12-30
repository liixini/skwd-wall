use std::fmt::Write;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use paper_control::gpu::Gpu;

use super::handover::Launch;
use super::launch::{
    HIGH_PERFORMANCE, POWER_PREF_ENV, config_root, configure_picker_power_preference,
};
use crate::contracts::capabilities::PickerGpu;
use crate::infrastructure::config::Config;
#[cfg(all(not(test), unix))]
use crate::infrastructure::runtime::RELAUNCH_FLAG;

pub const GPU_IDS_ARG: &str = "--gpu-ids";
const ID_SEPARATOR: char = ' ';
const GPU_IDS_TIMEOUT: Duration = Duration::from_secs(10);

type Probe = (String, Vec<(String, String)>);

static PINNED: OnceLock<String> = OnceLock::new();
#[cfg(all(not(test), target_env = "gnu"))]
const KEPT_DESCRIPTORS: libc::c_uint = 3;

#[cfg(test)]
thread_local! {
    pub static RESTARTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

enum Migration {
    Moved(String),
    Unread,
    Absent,
}

pub fn prepare_gpu() {
    let mut root = config_root();
    if matches!(migrate(&root), Some(Migration::Moved(_))) {
        root = config_root();
    }
    aim_gpu(&root);
}

pub(super) fn aim_gpu(root: &serde_json::Value) {
    configure_picker_power_preference(root);
    #[cfg(target_os = "linux")]
    pin(root);
}

pub fn migrate_gpu() {
    migrate(&config_root());
}

fn migrate(root: &serde_json::Value) -> Option<Migration> {
    let device = skwd_config::configured_gpu_device(root);
    skwd_config::gpu_uuid(&device)?;
    let mut gpus = paper_control::gpu::gpus();
    gpus.sort_by_key(|gpu| !gpu.boot);
    let record = skwd_config::GpuProbe::current(&skwd_config::state_dir(), &device);
    let probes = gpus.iter().map(|gpu| (gpu.id(), vulkan_ids(gpu)));
    settle(&device, &record, probes, Config::load)
}

fn settle(
    device: &str,
    record: &skwd_config::GpuProbe,
    probes: impl IntoIterator<Item = Probe>,
    load: impl FnOnce() -> Config,
) -> Option<Migration> {
    if record.done() {
        return None;
    }
    let outcome = resolve(device, probes);
    match &outcome {
        Migration::Moved(id) => {
            let mut config = load();
            if skwd_config::configured_gpu_device(config.root()) != device {
                return None;
            }
            config.set_key(skwd_config::keys::performance::GPU_DEVICE, serde_json::json!(id));
            config.persist();
            log::info!("picker GPU: stored {device} is now {id}");
        }
        Migration::Unread => {
            record.record();
            log::warn!(
                "picker GPU: could not read GPU ids, keeping {device} until a reboot or GPU change"
            );
        }
        Migration::Absent => {
            record.record();
            log::warn!("picker GPU: {device} not present, using automatic until it is back");
        }
    }
    Some(outcome)
}

fn resolve(device: &str, probes: impl IntoIterator<Item = Probe>) -> Migration {
    let mut read = false;
    for (id, ids) in probes {
        read |= !ids.is_empty();
        if ids.iter().any(|(uuid, pci)| uuid == device && *pci == id) {
            return Migration::Moved(id);
        }
    }
    if read { Migration::Absent } else { Migration::Unread }
}

fn vulkan_ids(gpu: &Gpu) -> Vec<(String, String)> {
    let Ok(executable) = std::env::current_exe() else {
        return Vec::new();
    };
    let mut command = Command::new(executable);
    command.arg(GPU_IDS_ARG).envs(gpu.env(&|name| std::env::var(name).ok()));
    #[cfg(target_os = "linux")]
    skwd_config::die_with_parent(&mut command);
    read_ids(&mut command, GPU_IDS_TIMEOUT)
}

fn read_ids(command: &mut Command, timeout: Duration) -> Vec<(String, String)> {
    match skwd_config::capture(command, timeout) {
        Ok(Some(text)) => parse_ids(&text),
        Ok(None) => Vec::new(),
        Err(error) => {
            log::warn!("picker GPU: GPU id probe failed: {error}");
            Vec::new()
        }
    }
}

pub(super) fn parse_ids(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.split_once(ID_SEPARATOR))
        .map(|(uuid, pci)| (uuid.to_owned(), pci.to_owned()))
        .collect()
}

pub fn format_ids(ids: &[(String, String)]) -> String {
    ids.iter().fold(String::new(), |mut text, (uuid, pci)| {
        let _ = writeln!(text, "{uuid}{ID_SEPARATOR}{pci}");
        text
    })
}

#[cfg(target_os = "linux")]
fn pin(root: &serde_json::Value) {
    if std::env::var(POWER_PREF_ENV).as_deref() == Ok(HIGH_PERFORMANCE) {
        return;
    }
    let Some(gpu) = paper_control::gpu::find(&skwd_config::configured_gpu_device(root)) else {
        return;
    };
    for (name, value) in gpu.env(&|name| std::env::var(name).ok()) {
        crate::infrastructure::own_env::set(name, &value);
    }
    log::info!("picker GPU: pinned to {}", gpu.id());
    let _ = PINNED.set(gpu.id());
}

pub fn picker_gpu() -> PickerGpu {
    PickerGpu {
        device: PINNED.get().cloned(),
        pinned: std::env::var(POWER_PREF_ENV).as_deref() == Ok(HIGH_PERFORMANCE),
    }
}

pub fn picker_adapter() -> String {
    crate::infrastructure::capabilities::remembered_card().map_or_else(
        || crate::contracts::capabilities::GraphicsCard::unknown().name,
        |card| card.name.clone(),
    )
}

#[cfg(target_os = "linux")]
pub fn gpu_drift(picker: &PickerGpu, wanted: Option<&str>) -> bool {
    !picker.pinned && picker.device.as_deref() != wanted
}

#[cfg(not(target_os = "linux"))]
pub fn gpu_drift(_picker: &PickerGpu, _wanted: Option<&str>) -> bool {
    false
}

#[cfg(test)]
pub fn restart_picker() {
    relaunch(None);
}

#[cfg(test)]
pub fn relaunch(_launch: Option<Launch>) {
    RESTARTS.with(|count| count.set(count.get() + 1));
}

#[cfg(not(test))]
pub fn restart_picker() {
    log::info!("picker: restarting for the wallpaper GPU");
    crate::shell::wind_down();
    relaunch(super::handover::take());
}

#[cfg(not(test))]
pub fn relaunch(launch: Option<Launch>) {
    let error = exec_picker(launch);
    log::error!("picker: restart failed: {error}");
    crate::hard_exit(0);
}

#[cfg(all(not(test), unix))]
fn exec_picker(launch: Option<Launch>) -> std::io::Error {
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => return error,
    };
    let mut command = Command::new(executable);
    crate::infrastructure::own_env::restore(&mut command);
    match launch {
        Some(launch) => launch.aim(&mut command),
        None => {
            command.args(std::env::args_os().skip(1).filter(|argument| argument != RELAUNCH_FLAG));
        }
    }
    command.arg(RELAUNCH_FLAG);
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::close_range(
            KEPT_DESCRIPTORS,
            libc::c_uint::MAX,
            libc::CLOSE_RANGE_CLOEXEC as libc::c_int,
        )
    };
    crate::shell::replace(&mut command)
}

#[cfg(all(not(test), not(unix)))]
fn exec_picker(_launch: Option<Launch>) -> std::io::Error {
    std::io::Error::from(std::io::ErrorKind::Unsupported)
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
