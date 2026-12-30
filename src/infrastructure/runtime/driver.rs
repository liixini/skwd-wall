use std::io;
use std::sync::{Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

pub const DRIVER_LIMIT: Duration = Duration::from_secs(10);
const SETTLE_POLL: Duration = Duration::from_millis(5);

static DRIVER: Workers = Workers::new();

pub struct Workers(Mutex<Vec<JoinHandle<()>>>);

impl Workers {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn spawn(&self, name: &str, work: impl FnOnce() + Send + 'static) -> io::Result<()> {
        let worker = Builder::new().name(name.into()).spawn(work)?;
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.extract_if(.., |worker| worker.is_finished()).for_each(join);
        held.push(worker);
        Ok(())
    }

    fn settle_within(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        while !held.iter().all(JoinHandle::is_finished) {
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(SETTLE_POLL);
        }
        held.drain(..).for_each(join);
        true
    }
}

fn join(worker: JoinHandle<()>) {
    if worker.join().is_err() {
        log::warn!("driver: a worker panicked");
    }
}

pub fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> io::Result<()> {
    DRIVER.spawn(name, work)
}

pub fn settle_within(limit: Duration) -> bool {
    DRIVER.settle_within(limit)
}

#[cfg(test)]
mod tests;
