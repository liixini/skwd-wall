use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub type Work = Box<dyn FnOnce() + Send>;

#[derive(Debug, Clone)]
pub struct FlipGate {
    held: Arc<AtomicBool>,
    background: fn(Work),
}

impl FlipGate {
    pub fn new(background: fn(Work)) -> Self {
        Self { held: Arc::default(), background }
    }

    pub fn run(&self, work: Work) {
        (self.background)(work);
    }

    pub fn hold(&self, held: bool) {
        self.held.store(held, Ordering::Relaxed);
    }

    pub fn held(&self) -> bool {
        self.held.load(Ordering::Relaxed)
    }
}
