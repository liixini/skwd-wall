use std::io::Write;
use std::process::Command;
use std::time::Duration;

use crate::infrastructure::config::CALL_LIMIT;
use crate::infrastructure::runtime::driver;

pub const FLUSH_LIMIT: Duration = Duration::from_secs(2);

pub fn finish_saves(limit: Duration) {
    if !crate::infrastructure::config::drain_saves_within(limit) {
        log::warn!("exit: saves still pending after {} ms", limit.as_millis());
    }
}

pub fn finish_calls(limit: Duration) {
    crate::infrastructure::config::release_calls(limit);
}

pub fn wind_down_within(saves: Duration, calls: Duration) {
    finish_saves(saves);
    finish_calls(calls);
    log::logger().flush();
}

pub fn wind_down() {
    wind_down_within(FLUSH_LIMIT, CALL_LIMIT);
}

pub fn leave(code: i32) -> ! {
    wind_down();
    settle_driver(code);
    std::process::exit(code)
}

#[cfg(unix)]
pub fn exec(command: &mut Command) -> std::io::Error {
    wind_down();
    replace(command)
}

#[cfg(unix)]
pub fn replace(command: &mut Command) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    #[cfg(target_os = "linux")]
    super::signals::obey_caught();
    command.exec()
}

#[cfg(target_os = "linux")]
pub fn finish_exit() -> ! {
    wind_down();
    hand_over();
    end(0)
}

pub fn finish_run(outcome: &Result<(), String>) {
    if outcome.is_ok() {
        super::begin_closing();
    }
    wind_down();
    if outcome.is_ok() {
        hand_over();
        settle_driver(0);
    }
}

fn settle_driver(code: i32) {
    if !driver::settle_within(driver::DRIVER_LIMIT) {
        log::warn!("exit: the GPU driver is still busy, leaving without its exit handlers");
        let _ = std::io::stdout().flush();
        end(code);
    }
}

fn hand_over() {
    if let Some(launch) = super::handover::take() {
        super::relaunch(Some(launch));
    }
}

pub fn hard_exit(code: i32) -> ! {
    wind_down();
    end(code)
}

fn end(code: i32) -> ! {
    log::logger().flush();
    #[cfg(test)]
    panic!("hard_exit({code}) reached under test");
    #[cfg(not(test))]
    {
        crate::flush_obs_guards();
        unsafe { libc::_exit(code) }
    }
}

#[cfg(all(test, unix))]
mod tests;
