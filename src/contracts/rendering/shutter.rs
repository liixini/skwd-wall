use std::sync::{Arc, Mutex, PoisonError};

use super::flips::Work;

const DEBUG_NAME: &str = "Shutter";

pub struct Frame<'a> {
    pub size: [u32; 2],
    pub stride: usize,
    pub bgra: bool,
    pub texels: &'a [u8],
}

pub type Develop = Box<dyn FnOnce(Option<Frame<'_>>) + Send>;

#[derive(Clone)]
pub struct Shutter {
    pressed: Arc<Mutex<Option<Develop>>>,
    background: fn(Work),
}

impl std::fmt::Debug for Shutter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(DEBUG_NAME)
    }
}

impl Shutter {
    pub fn new(background: fn(Work)) -> Self {
        Self { pressed: Arc::default(), background }
    }

    pub fn run(&self, work: Work) {
        (self.background)(work);
    }

    pub fn press(&self, develop: Develop) {
        *self.pressed.lock().unwrap_or_else(PoisonError::into_inner) = Some(develop);
    }

    pub fn release(&self) -> Option<Develop> {
        self.pressed.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}
