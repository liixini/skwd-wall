use std::sync::mpsc;
use std::time::Duration;

use super::Workers;

const SHORT: Duration = Duration::from_millis(50);
const AMPLE: Duration = Duration::from_secs(60);

#[test]
fn held_work_reported() {
    let workers = Workers::new();
    let (release, held) = mpsc::channel::<()>();
    let wait = move || {
        let _ = held.recv();
    };
    workers.spawn("held", wait).unwrap();
    assert!(!workers.settle_within(SHORT));
    drop(release);
    assert!(workers.settle_within(AMPLE));
}

#[test]
fn finished_work_dropped() {
    let workers = Workers::new();
    workers.spawn("first", || {}).unwrap();
    assert!(workers.settle_within(AMPLE));
    workers.spawn("second", || {}).unwrap();
    assert_eq!(workers.0.lock().unwrap().len(), 1);
}
