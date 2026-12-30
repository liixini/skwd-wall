use std::sync::mpsc;

use futures_channel::mpsc::unbounded;

use super::THREAD;
use crate::contracts::rendering::Compiler;
use crate::infrastructure::runtime::Wake;

#[test]
fn compiles_off_thread() {
    let (wake, mut woken) = unbounded::<Wake>();
    let (sender, ran_on) = mpsc::channel();
    wake.compile(Box::new(move || {
        let _ = sender.send(std::thread::current().name().map(String::from));
        Err(String::from("no adapter"))
    }));
    assert_eq!(ran_on.recv().expect("job ran").as_deref(), Some(THREAD));
    let delivered = next_within(&mut woken);
    assert!(matches!(delivered, Some(Wake::Compiled(Err(error))) if error == "no adapter"));
}

#[test]
fn panicking_job_reports() {
    let (wake, mut woken) = unbounded::<Wake>();
    wake.compile(Box::new(|| panic!("driver fault")));
    assert!(matches!(next_within(&mut woken), Some(Wake::Compiled(Err(_)))));
}

#[test]
fn hung_job_reports() {
    let (wake, mut woken) = unbounded::<Wake>();
    let (release, hold) = mpsc::channel::<()>();
    super::compile_within(
        &wake,
        Box::new(move || {
            let _ = hold.recv();
            Ok(())
        }),
        std::time::Duration::from_millis(50),
    );
    assert!(matches!(next_within(&mut woken), Some(Wake::Compiled(Err(_)))));
    drop(release);
    assert!(matches!(next_within(&mut woken), Some(Wake::Compiled(Ok(())))));
}

const WAKE_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

fn next_within(woken: &mut futures_channel::mpsc::UnboundedReceiver<Wake>) -> Option<Wake> {
    let deadline = std::time::Instant::now() + WAKE_WAIT;
    while std::time::Instant::now() < deadline {
        if let Ok(wake) = woken.try_recv() {
            return Some(wake);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    None
}
