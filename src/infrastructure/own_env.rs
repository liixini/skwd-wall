use std::ffi::OsString;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

static PRIOR: Mutex<Vec<(&'static str, Option<OsString>)>> = Mutex::new(Vec::new());

pub fn set(name: &'static str, value: &str) {
    let prior = std::env::var_os(name);
    PRIOR.lock().unwrap_or_else(PoisonError::into_inner).push((name, prior));
    unsafe { std::env::set_var(name, value) };
}

pub fn restore(command: &mut Command) -> &mut Command {
    for (name, prior) in PRIOR.lock().unwrap_or_else(PoisonError::into_inner).iter() {
        match prior {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command
}

#[cfg(test)]
#[path = "own_env_tests.rs"]
mod tests;
