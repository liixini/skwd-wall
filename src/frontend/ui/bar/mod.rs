mod action;
mod canvas;
mod catalog;
mod dial;
pub mod edit_id;
mod facets;
mod interaction;
mod menu;
mod model;
mod plate;
mod reorder;
mod sentence;
mod toast;
mod view;

pub use action::{BACKEND_MENU, BarAction, BarIntent, FOLDER_MENU};
pub use canvas::FilterBar;
#[cfg(test)]
pub use catalog::MENU_MAX_ROWS;
pub(crate) use catalog::{HIDDEN_BADGE_ALPHA, ICON_FAV, ICON_HIDDEN};
pub use catalog::{MENU_CHROME_H, MENU_ROW_H, SORTS, TYPES, cycle_key, sort_label_key};
pub use dial::DialFace;
pub(crate) use dial::plate_colors;
pub use menu::MenuKind;
pub(in crate::frontend::ui) use menu::item_contains;
pub(crate) use menu::{folder_leaf, folder_short_label};
pub use model::{
    BarAudio, BarFacets, BarInput, BarItem, BarShow, BarVisualStyle, CellFlash, Clause, DIAL,
    MOTION as DIAL_MOTION, RingLayout, RingPlace, build_bar, facet_axes, folder_caption,
    ringify_bar, verticalize_bar,
};
pub(crate) use reorder::{EditBar, ReorderPreview};
pub use toast::{TOAST, ToastPlate, toast_canvas, toast_plate};
pub(crate) use view::{
    control_background, control_border, control_text, draw_button, draw_edit_bar,
};

#[cfg(test)]
use super::theme_bar::{THEME_BACKENDS, ThemeBar};
#[cfg(test)]
use canvas::BarState;
#[cfg(test)]
use catalog::{
    DROP_ARROW, DROP_ARROW_UP, next_orient, next_resolution, orient_label, resolution_label,
};
#[cfg(test)]
use menu::folder_depth;
pub use model::BarModel;
#[cfg(test)]
use model::mirror_model;
#[cfg(test)]
use view::split_icon_label;

mod tests;
