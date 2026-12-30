mod arrange;
mod chrome;
mod composition;
pub(in crate::app) mod layout;
mod panels;
mod settings;
mod tags;
mod transient;

#[cfg(test)]
pub(crate) use arrange::ENTRY_HEIGHT;
#[cfg(test)]
pub(crate) use arrange::ENTRY_PAD;
pub(crate) use arrange::{
    FLOAT_CLEAR, arrange_bounds, clear_bottom, float_left, pinned, rest_bottom,
};
#[cfg(test)]
pub(super) use chrome::overview_set;
pub(crate) use chrome::{
    BarExtent, bar_bounds, bar_intent_message, bar_ring, bar_show, current_dial, dial_layout,
    filter_bar_footprint, filter_bar_geometry, filter_bar_program, filter_bar_rail,
    filter_bar_target,
};
#[cfg(test)]
pub(crate) use composition::{entry_shown, floats_shown, scene_fade, tag_cloud_visible};
pub(crate) use composition::{filter_bar_mounted, view_count};
pub use composition::{view, view_single};
pub(crate) use panels::browser_intent_message;
pub(crate) use tags::tag_intent_message;
#[cfg(test)]
pub(crate) use tags::{cloud_fit_height, cloud_fit_width};
pub(crate) use tags::{tag_cloud_bounds, tag_cloud_geometry, tag_cloud_target};
pub(crate) use transient::help_intent_message;
