#[cfg(test)]
use std::cell::Cell;
#[cfg(not(test))]
use std::sync::OnceLock;

pub const PROFILE_FLAG: &str = "--profile";
pub const MIXER_FLAG: &str = "--mixer";
pub const OPEN_FLAG: &str = "--open";
pub const RELAUNCH_FLAG: &str = "--relaunched";
pub const START_ENV: &str = "SKWD_WALL_START";
pub const MIXER_PANEL: &str = "mixer";
pub const AUDITION_PANEL: &str = "theme-audition";
pub const OPEN_VERB: &str = "open";
pub const SHOW_VERB: &str = "show";
pub const HIDE_VERB: &str = "hide";
pub const TOGGLE_VERB: &str = "toggle";
pub const WIDGETS_VERB: &str = "widgets";
pub const PROFILE_COMMAND: &str = "profile";

#[cfg(not(test))]
pub fn is_niri() -> bool {
    static IS_NIRI: OnceLock<bool> = OnceLock::new();
    *IS_NIRI.get_or_init(|| {
        std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| desktop_is_niri(&desktop))
    })
}

#[cfg(test)]
thread_local! {
    static NIRI: Cell<bool> = const { Cell::new(false) };
}

#[cfg(test)]
pub fn is_niri() -> bool {
    NIRI.get()
}

#[cfg(test)]
pub fn set_niri(niri: bool) {
    NIRI.set(niri);
}

pub fn startup_panel() -> Option<String> {
    if std::env::args().skip(1).any(|argument| argument == MIXER_FLAG) {
        Some(MIXER_PANEL.to_string())
    } else {
        std::env::var(START_ENV).ok()
    }
}

pub fn startup_profile() -> Option<String> {
    profile_argument(std::env::args().skip(1))
}

pub fn startup_command() -> Option<String> {
    command_argument(std::env::args().skip(1))
}

pub fn startup_relaunched() -> bool {
    std::env::args().skip(1).any(|argument| argument == RELAUNCH_FLAG)
}

fn command_argument(arguments: impl Iterator<Item = String>) -> Option<String> {
    arguments.skip_while(|argument| argument != OPEN_FLAG).nth(1)
}

fn profile_argument(mut arguments: impl Iterator<Item = String>) -> Option<String> {
    while let Some(argument) = arguments.next() {
        if argument == PROFILE_FLAG {
            return arguments.next();
        }
        if let Some(id) =
            argument.strip_prefix(PROFILE_FLAG).and_then(|rest| rest.strip_prefix('='))
        {
            return Some(id.to_owned());
        }
    }
    None
}

fn desktop_is_niri(desktop: &str) -> bool {
    desktop.to_lowercase().contains("niri")
}

#[cfg(test)]
mod tests;
