mod accessors;
mod document;
mod profiles;
mod saved_layouts;
mod saver;
mod state;
mod transaction;

pub(crate) use document::default_writer;
pub use document::{Config, WriteHold};
#[cfg(test)]
pub(crate) use document::{persisted, test_dir, test_fifo};
pub(crate) use saved_layouts::FailedLayout;
#[cfg(test)]
pub(crate) use saver::queue_shared;
pub(crate) use saver::{CALL_LIMIT, Writer, drain_saves_within, release_calls};
#[cfg(test)]
pub(crate) use state::PickerState;
pub(crate) use transaction::LayoutSaveError;

mod getter_tests;
mod profiles_tests;
mod saved_layouts_tests;
mod upgrade_tests;
