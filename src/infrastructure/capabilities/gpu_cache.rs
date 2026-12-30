use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use paper_control::gpu::Gpu;
use serde::{Deserialize, Serialize};

use crate::contracts::capabilities::{GraphicsCard, GraphicsDevice, GraphicsProbe};

#[cfg(test)]
thread_local! {
    pub static NAME_LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static CARD_LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(target_os = "linux")]
const CARD_FILE: &str = "gpu-tier";

static NAMED: Mutex<Option<(Vec<Gpu>, Vec<GraphicsDevice>)>> = Mutex::new(None);

pub fn graphics_devices() -> Vec<GraphicsDevice> {
    let gpus = paper_control::gpu::gpus();
    let mut known = NAMED.lock().unwrap_or_else(PoisonError::into_inner);
    remembered(&mut known, gpus, |gpus| named(gpus))
}

pub(super) fn remembered<K: PartialEq>(
    known: &mut Option<(K, Vec<GraphicsDevice>)>,
    seen: K,
    name: impl FnOnce(&K) -> Vec<GraphicsDevice>,
) -> Vec<GraphicsDevice> {
    if let Some((last, devices)) = known.as_ref()
        && *last == seen
    {
        return devices.clone();
    }
    let devices = name(&seen);
    *known = Some((seen, devices.clone()));
    devices
}

fn named(gpus: &[Gpu]) -> Vec<GraphicsDevice> {
    #[cfg(test)]
    NAME_LOOKUPS.with(|count| count.set(count.get() + 1));
    let names = paper_control::gpu::names(gpus);
    gpus.iter().zip(names).map(|(gpu, name)| GraphicsDevice { id: gpu.id(), name }).collect()
}

static GRAPHICS_CARD: OnceLock<GraphicsCard> = OnceLock::new();
static STORED_READ: AtomicBool = AtomicBool::new(false);

pub fn graphics_card(probe: &impl GraphicsProbe) -> &'static GraphicsCard {
    #[cfg(test)]
    CARD_LOOKUPS.with(|count| count.set(count.get() + 1));
    GRAPHICS_CARD.get_or_init(|| cached_card(probe))
}

pub fn remembered_card() -> Option<&'static GraphicsCard> {
    if let Some(card) = GRAPHICS_CARD.get() {
        return Some(card);
    }
    if STORED_READ.swap(true, Ordering::AcqRel) {
        return None;
    }
    let card = stored_card()?;
    Some(GRAPHICS_CARD.get_or_init(|| card))
}

pub(super) fn stored(path: &Path, key: &str) -> Option<GraphicsCard> {
    decode(&std::fs::read_to_string(path).ok()?, key)
}

pub(super) fn load_or_probe(path: &Path, key: &str, probe: &impl GraphicsProbe) -> GraphicsCard {
    if let Some(cached) = stored(path, key) {
        return cached;
    }

    let probed = probe.probe();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, encode(&probed, key));
    probed
}

#[derive(Serialize, Deserialize)]
struct CachedCard<'a> {
    #[serde(borrow)]
    key: Cow<'a, str>,
    #[serde(borrow)]
    name: Cow<'a, str>,
    #[serde(borrow)]
    tier: Cow<'a, str>,
}

pub(super) fn decode(text: &str, key: &str) -> Option<GraphicsCard> {
    let cached: CachedCard<'_> = serde_json::from_str(text).ok()?;
    if cached.key != key {
        return None;
    }
    Some(GraphicsCard { name: cached.name.into_owned(), tier: cached.tier.parse().ok()? })
}

pub(super) fn encode(info: &GraphicsCard, key: &str) -> String {
    serde_json::to_string(&CachedCard {
        key: Cow::Borrowed(key),
        name: Cow::Borrowed(&info.name),
        tier: Cow::Borrowed(info.tier.label()),
    })
    .unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn card_key() -> String {
    let preference = std::env::var("WGPU_POWER_PREF").unwrap_or_else(|_| String::from("none"));
    let pinned = std::env::var(paper_control::gpu::DEVICE_ENV).unwrap_or_default();
    format!("{}|power={preference}|gpu={pinned}", driver_signature())
}

#[cfg(target_os = "linux")]
fn cached_card(probe: &impl GraphicsProbe) -> GraphicsCard {
    load_or_probe(&probe_cache_dir().join(CARD_FILE), &card_key(), probe)
}

#[cfg(target_os = "linux")]
fn stored_card() -> Option<GraphicsCard> {
    stored(&probe_cache_dir().join(CARD_FILE), &card_key())
}

#[cfg(not(target_os = "linux"))]
fn cached_card(probe: &impl GraphicsProbe) -> GraphicsCard {
    probe.probe()
}

#[cfg(not(target_os = "linux"))]
fn stored_card() -> Option<GraphicsCard> {
    None
}

#[cfg(target_os = "linux")]
pub(crate) fn probe_cache_dir() -> PathBuf {
    std::env::var("XDG_CACHE_HOME")
        .ok()
        .map(PathBuf::from)
        .or_else(|| std::env::var("HOME").ok().map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("skwd-wall")
}

#[cfg(target_os = "linux")]
pub(crate) fn driver_signature() -> String {
    let icd = std::fs::metadata("/usr/share/vulkan/icd.d")
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|mtime| mtime.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_secs());
    let driver = std::fs::read_to_string("/proc/driver/nvidia/version").unwrap_or_default();
    format!("{icd}|{}", driver.split_whitespace().collect::<Vec<_>>().join(" "))
}
