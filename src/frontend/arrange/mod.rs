mod draw;
mod edit;
mod gesture;
mod icons;
mod labels;
mod layout;
mod model;
mod program;
mod state;
mod studio;
mod view;

pub use model::ArrangeMsg;
pub(crate) use model::Pointer;
pub(crate) use model::{Anchor, Board, Button, Effect, Grid, LAYOUTS, PERCENT, Step, Target};
pub use state::Arrange;
pub(crate) use studio::{OBJECT_SWITCH, Object, StudioMsg, TOPIC_SWITCH, Zoom, stage};
#[cfg(test)]
pub(crate) use studio::{STAGE, matching};
#[cfg(test)]
pub(crate) use view::pane_inset;
pub(crate) use view::{Column, Rail, desk, edit_bar, pane_width, rule, studio_column, studio_rail};

#[cfg(test)]
pub(crate) mod tests;
