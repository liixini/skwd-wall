mod background;
mod compile;
mod debug;
mod desktop;
pub mod driver;
mod frame_clock;
mod wake;

pub use background::run_in_background;
pub use debug::{debug, set_debug};
#[cfg(all(not(test), unix))]
pub use desktop::RELAUNCH_FLAG;
#[cfg(test)]
pub use desktop::set_niri;
pub use desktop::{
    AUDITION_PANEL, HIDE_VERB, MIXER_FLAG, MIXER_PANEL, OPEN_FLAG, OPEN_VERB, PROFILE_COMMAND,
    PROFILE_FLAG, SHOW_VERB, START_ENV, TOGGLE_VERB, WIDGETS_VERB, is_niri, startup_command,
    startup_panel, startup_profile, startup_relaunched,
};
pub use frame_clock::FrameClock;
pub use wake::{CONTROLS_QUERY, FUNCTIONS_QUERY, Reply, Wake};
