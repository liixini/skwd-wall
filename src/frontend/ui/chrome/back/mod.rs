mod actions;
mod background;
mod content;
mod controls;
mod geometry;
mod layout;
mod tests;
mod view;

pub use controls::BackControl;
pub use geometry::{back_bounds, back_contains, back_covers};
#[cfg(test)]
pub use layout::TOGGLE_INSET as BACK_TOGGLE_INSET;
#[cfg(test)]
pub use layout::back_layout_for;
#[cfg(test)]
pub(super) use layout::back_rise;
pub use layout::{BackLayout, back_layout, fit_back};
pub use view::back_seen;
pub(super) use view::draw_back;
