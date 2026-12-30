use super::driver;
use crate::contracts::rendering::Work;

const THREAD: &str = "background-work";

pub fn run_in_background(work: Work) {
    if let Err(error) = driver::spawn(THREAD, work) {
        log::warn!("background: no thread: {error}");
    }
}
