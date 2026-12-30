mod back;
mod badges;
mod canvas;
mod panel;
mod selection;
mod signature;

#[cfg(test)]
use back::BACK_TOGGLE_INSET;
#[cfg(test)]
pub(crate) use back::back_layout_for;
#[cfg(test)]
use back::back_rise;
pub use back::{
    BackControl, BackLayout, back_bounds, back_contains, back_covers, back_layout, back_seen,
    fit_back,
};
pub use canvas::{ChromeCanvas, chrome_bounds};
pub use panel::{ChamferPanel, PANEL_SKEW};
pub use selection::SelectionMarks;
pub use signature::chrome_signature;

mod tests;
