mod controls;
mod decode;
mod draw;
mod layout;
mod motion;
mod program;
mod state;
mod text;
mod tokens;
mod update;
mod view;

#[cfg(test)]
pub use controls::Hit;
pub use controls::{Edit, Knob, Phase, Row, StudioMsg};
pub use decode::decode;
#[cfg(test)]
pub use program::Input;
pub use state::{ColourStudio, Decoded, Load, Schemes, Wallpaper};
pub use update::Effect;

#[cfg(test)]
mod render_tests;
