use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use futures_channel::mpsc::UnboundedSender;

use super::Wake;
use crate::contracts::rendering::{CompileJob, Compiler};

const THREAD: &str = "skwd-compile";
const WATCH_THREAD: &str = "skwd-compile-watch";
const COMPILE_LIMIT: Duration = Duration::from_secs(10);
const DIED: &str = "compile thread died";

impl Compiler for UnboundedSender<Wake> {
    fn compile(&self, job: CompileJob) {
        compile_within(self, job, COMPILE_LIMIT);
    }
}

struct Report {
    wake: UnboundedSender<Wake>,
    outcome: Option<Result<(), String>>,
    _running: mpsc::Sender<()>,
}

impl Drop for Report {
    fn drop(&mut self) {
        let outcome = self.outcome.take().unwrap_or_else(|| Err(String::from(DIED)));
        let _ = self.wake.unbounded_send(Wake::Compiled(outcome));
    }
}

fn compile_within(wake: &UnboundedSender<Wake>, job: CompileJob, limit: Duration) {
    let (running, watched) = mpsc::channel::<()>();
    let watch = wake.clone();
    let watcher = std::thread::Builder::new().name(String::from(WATCH_THREAD)).spawn(move || {
        if watched.recv_timeout(limit) == Err(RecvTimeoutError::Timeout) {
            let error = format!("compile still running after {} s", limit.as_secs());
            let _ = watch.unbounded_send(Wake::Compiled(Err(error)));
        }
    });
    if let Err(error) = watcher {
        log::warn!("compile: watch thread failed: {error}");
    }
    let report = Report { wake: wake.clone(), outcome: None, _running: running };
    let spawned = super::driver::spawn(THREAD, move || {
        let mut report = report;
        report.outcome = Some(job());
    });
    if let Err(error) = spawned {
        log::warn!("compile: thread failed: {error}");
    }
}

#[cfg(test)]
mod tests;
