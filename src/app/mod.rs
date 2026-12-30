mod constants;
mod controls;
mod helpers;
pub(crate) mod input;
mod lifecycle;
mod message;
mod model;
mod overlay;
mod policy;
mod runtime;
pub(crate) mod scene;
mod settings_source;
mod startup;
mod state;
pub(crate) mod tests;
mod theme_bar;
mod ui_ids;
mod update;
mod view;
pub(crate) mod warm;

pub use crate::contracts::settings::EFFECT_NAMES;
pub use constants::PLAYLIST_DOCK_W;
pub use input::{style, subscription};
pub use message::Message;
pub use model::App;
pub(crate) use state::SearchMode;
pub use update::update;
pub use view::{view, view_single};

pub(crate) use constants::PALETTE_CACHE_CAP;
pub(crate) use constants::WE_THUMBNAILS_TASK;
pub(crate) use helpers::{
    apply_browser_defaults, apply_task, begin_card_tag_edit, begin_card_text, browser_key_nav,
    browser_select, browser_wall_params, commit_mass_tags, commit_pending_tag, ghost_completion,
    mass_tag_suggestions, open_effects, pick_task, remove_tag_at, save_card_text,
    sync_card_tag_input, toggle_card_tag_drawer, toggle_favourite, toggle_hidden,
};
pub(crate) use policy::{empty_library_hint, needs_list_refresh, version_mismatch};
pub(crate) use runtime::TOAST_MS;
#[cfg(test)]
pub(crate) use startup::startup_filters;
use startup::take_wake_receiver;
pub(crate) use startup::{layout_params, wake_sender};
pub(crate) use state::PaneScroll;
pub(crate) use state::ThemeAuditionPreview;
pub(crate) use state::edit_history::EditHistory;
use state::{
    AppRuntimeState, ChromeState, DaemonState, Deferred, DemoSession, InputState, LibrarySession,
    PanelsState, PreviewResources, SourceBrowserState, TagState, ThemeState,
};
pub(crate) use state::{LibraryLoad, Pending};
#[cfg(test)]
pub(crate) use theme_bar::{SWATCH_CELL, SWATCH_STACK_GAP, swatch_height};
pub(crate) use theme_bar::{swatch_bounds, swatch_on, swatch_overlay, swatch_width};
pub(crate) use ui_ids::{
    card_text_input_id, mass_tag_input_id, sync_library_search, tag_input_id, tag_query_id,
    tag_search_partial,
};
pub(crate) use update::effects_do_preview;
#[cfg(test)]
pub(crate) use view::{ENTRY_HEIGHT, ENTRY_PAD, rest_bottom};
