use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::json;
use skwd_config::GpuProbe;

use super::{Migration, Probe, migrate, read_ids, settle};
use crate::infrastructure::config::{Config, test_dir};

const STORED: &str = "uuid:11d5340aca29cd2ff52256bcd66ab356";
const OTHER: &str = "uuid:6d65736132362e322e362d6172636800";
const NVIDIA: &str = "pci:0000:01:00.0";
const RADEON: &str = "pci:0000:c5:00.0";
const BOOT: &str = "5b1f6a1e-9d43-4c8e-a0c4-2f6b8c1d7e90";
const REBOOT: &str = "0d7c2c4e-1111-4c8e-a0c4-2f6b8c1d7e90";

struct Stored {
    dir: PathBuf,
}

impl Stored {
    fn new(device: &str) -> Self {
        let dir = test_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let stored = Self { dir };
        std::fs::write(
            stored.path(),
            json!({ "performance": { "gpuDevice": device } }).to_string(),
        )
        .unwrap();
        stored
    }

    fn path(&self) -> PathBuf {
        self.dir.join("config.json")
    }

    fn load(&self) -> Config {
        Config::open(self.path(), self.dir.join("picker.json"))
    }

    fn record(&self, cards: &[&str]) -> GpuProbe {
        let cards = cards.iter().map(|&card| card.to_owned()).collect();
        GpuProbe::at(self.dir.join("gpu-probe"), STORED, BOOT, cards)
    }

    fn settle(&self, probes: impl IntoIterator<Item = Probe>) -> Option<Migration> {
        settle(STORED, &self.record(&[NVIDIA, RADEON]), probes, || self.load())
    }

    fn root(&self) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(self.path()).unwrap()).unwrap()
    }

    fn saved(&self) -> String {
        skwd_config::configured_gpu_device(&self.root())
    }
}

fn probe(id: &str, ids: &[(&str, &str)]) -> Probe {
    let ids = ids.iter().map(|(uuid, pci)| ((*uuid).to_owned(), (*pci).to_owned())).collect();
    (id.to_owned(), ids)
}

#[test]
fn uuid_becomes_pci() {
    let stored = Stored::new(STORED);
    let probes = [probe(RADEON, &[(OTHER, RADEON)]), probe(NVIDIA, &[(STORED, NVIDIA)])];
    assert!(matches!(stored.settle(probes), Some(Migration::Moved(id)) if id == NVIDIA));
    assert_eq!(stored.saved(), NVIDIA);
}

#[test]
fn stops_at_match() {
    let stored = Stored::new(STORED);
    let probed = Cell::new(0);
    let cards = [(NVIDIA, (STORED, NVIDIA)), (RADEON, (OTHER, RADEON))];
    let probes = cards.iter().map(|(id, ids)| {
        probed.set(probed.get() + 1);
        probe(id, &[*ids])
    });
    assert!(matches!(stored.settle(probes), Some(Migration::Moved(_))));
    assert_eq!(probed.get(), 1);
}

#[test]
fn empty_probes_keep() {
    for probes in [vec![probe(NVIDIA, &[]), probe(RADEON, &[])], Vec::new()] {
        let stored = Stored::new(STORED);
        assert!(matches!(stored.settle(probes), Some(Migration::Unread)));
        assert_eq!(stored.saved(), STORED);
    }
}

#[test]
fn absent_card_keeps() {
    let stored = Stored::new(STORED);
    assert!(matches!(stored.settle([probe(RADEON, &[(OTHER, RADEON)])]), Some(Migration::Absent)));
    assert_eq!(stored.saved(), STORED);
    assert!(paper_control::gpu::find(&stored.saved()).is_none());
}

#[test]
fn probes_once_per_boot() {
    for first in [vec![], vec![probe(RADEON, &[(OTHER, RADEON)])]] {
        let stored = Stored::new(STORED);
        assert!(stored.settle(first).is_some());
        let probed = Cell::new(false);
        let again = std::iter::once(()).map(|()| {
            probed.set(true);
            probe(NVIDIA, &[(STORED, NVIDIA)])
        });
        assert!(stored.settle(again).is_none());
        assert!(!probed.get());
        assert_eq!(stored.saved(), STORED);
    }
}

#[test]
fn new_cards_probe() {
    let stored = Stored::new(STORED);
    stored.settle([probe(RADEON, &[(OTHER, RADEON)])]);
    let added = stored.record(&[NVIDIA, RADEON, "pci:0000:07:00.0"]);
    let rebooted = GpuProbe::at(
        stored.dir.join("gpu-probe"),
        STORED,
        REBOOT,
        vec![NVIDIA.into(), RADEON.into()],
    );
    for record in [added, rebooted] {
        let probes = [probe(NVIDIA, &[(STORED, NVIDIA)])];
        assert!(matches!(
            settle(STORED, &record, probes, || stored.load()),
            Some(Migration::Moved(_))
        ));
        std::fs::write(
            stored.path(),
            json!({ "performance": { "gpuDevice": STORED } }).to_string(),
        )
        .unwrap();
    }
}

#[test]
fn keeps_concurrent_edit() {
    let stored = Stored::new(STORED);
    let probes = std::iter::once(()).map(|()| {
        let mut root = stored.root();
        root["general"] = json!({ "locale": "sv-SE" });
        std::fs::write(stored.path(), root.to_string()).unwrap();
        probe(NVIDIA, &[(STORED, NVIDIA)])
    });
    assert!(matches!(stored.settle(probes), Some(Migration::Moved(_))));
    assert_eq!(stored.saved(), NVIDIA);
    assert_eq!(stored.root()["general"]["locale"], "sv-SE");
}

#[test]
fn changed_during_probe() {
    let stored = Stored::new(STORED);
    let probes = std::iter::once(()).map(|()| {
        std::fs::write(
            stored.path(),
            json!({ "performance": { "gpuDevice": RADEON } }).to_string(),
        )
        .unwrap();
        probe(NVIDIA, &[(STORED, NVIDIA)])
    });
    assert!(stored.settle(probes).is_none());
    assert_eq!(stored.saved(), RADEON);
}

#[test]
fn hung_probe_killed() {
    let dir = test_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let pid = dir.join("probe.pid");
    let mut command = std::process::Command::new("sh");
    command.args(["-c", &format!("echo $$ > '{}'; exec sleep 30", pid.display())]);
    let started = Instant::now();
    assert!(read_ids(&mut command, Duration::from_millis(200)).is_empty());
    assert!(started.elapsed() < Duration::from_secs(5));
    let pid = std::fs::read_to_string(pid).unwrap();
    assert!(!PathBuf::from(format!("/proc/{}", pid.trim())).exists());
}

#[test]
fn probe_dies_with_parent() {
    let spawner = std::thread::spawn(|| {
        let mut command = std::process::Command::new("sleep");
        command.arg("30");
        skwd_config::die_with_parent(&mut command);
        command.spawn().unwrap()
    });
    let mut child = spawner.join().unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        assert!(started.elapsed() < Duration::from_secs(5), "probe survived");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn pci_left_alone() {
    for device in [NVIDIA, "auto"] {
        assert!(migrate(&json!({ "performance": { "gpuDevice": device } })).is_none(), "{device}");
    }
}
