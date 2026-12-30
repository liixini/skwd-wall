mod action;
mod automation;
pub mod background;
mod bar;
mod builder;
pub(crate) mod category;
mod choreography;
pub mod colour;
mod colours;
pub(crate) mod control_id;
mod corners;
mod displays_page;
mod folio;
mod home;
mod input_ids;
mod keybinds;
pub(crate) mod layout_place;
mod library;
mod model;
pub mod page_key;
mod pages;
mod pages_folds;
mod pages_say;
mod pages_table;
pub mod place;
mod places;
mod search;
mod sources;
mod studio;
mod studio_bar;
mod studio_motion;
mod system;
mod tables;
mod tabs;
#[cfg(test)]
pub(crate) mod test_source;
mod wallpapers;

pub use action::{
    ActionId, LayoutPending, SettingsFocus, SettingsKey, SettingsMsg, Shift,
    WEATHER_REVIEW_TAB_COUNT, WeatherReviewTab,
};
pub(crate) use choreography::SETTINGS_MOTION;
#[cfg(test)]
pub(crate) use folio::number_editor::scrubs_text;
pub(crate) use folio::number_editor::{
    number_caption, number_step_text, scrub_bounds, step_number,
};
#[cfg(test)]
pub(crate) use folio::unbreakable;
pub use folio::{
    CalmCtx, ChromeCtx, FocusCtx, FoldersCtx, ProcessPickerView, ProfilesCtx, SourceCtx, TokenSide,
    WorkbenchInput, app_key, busy, live_key, panel_actions, picture_size, reveal_line,
    reveal_page_row, reveal_result, reveal_row, reveal_section, review, settings_workbench,
    token_key, token_side,
};
pub(crate) use folio::{Ink, studio_hits, studio_rows};
pub use folio::{WeatherReviewItem, WeatherReviewView};
#[cfg(test)]
pub use home::setting_changes;
pub use home::{LEAD as HOME_LEAD, fresh_changes};
pub use input_ids::{
    settings_reading_id, settings_search_input_id, weather_review_input_id, workbench_input_id,
};
pub use keybinds::{
    KEYS_SHEET, KeysCtx, conflict_links, keys_find_id, links_control, second_keys_row,
    second_keys_token, undo_row,
};
pub use layout_place::{LAYOUT_NAME_KEY, PREMADE_KEY, SAVED_KEY};
pub use library::{
    FILTER_KEY, FOLDER_LIST, PageCtx, QUERY_FOLD, TREE_LIST, draft_key, folder_draft, page_rows,
    state_position,
};
pub(crate) use library::{PROFILES_EDITOR, profile_page};
pub use model::PageSnapshot;
pub use model::{
    Card, Cell, Control, DIMENSIONS, FolderLedger, FolderRow, Form, Group, GroupKind, Look, More,
    Note, Notice, Opens, Parked, Place, ProfileEntry, ProfilesPage, Row, Say, Screen, Section,
    SectionId, Slot, Span, TagTone, TreeNode, Trim, mark_folds, masked,
};
pub use page_key as page;
pub use pages::{category_of, empty_pages, page_keys, section_page, shown_page};
pub(crate) use pages_table::{COMMANDS_LIST, OUTPUTS_LIST};
#[cfg(test)]
pub(crate) use places::OLD_PLACES;
pub use places::{CRUMB, PlaceSource, canonical_place, legacy_section, place_crumb, tokenable};
#[cfg(test)]
pub use places::{place_keys, place_title};
#[cfg(test)]
pub use search::search_settings;
pub use search::{SearchIndex, SettingsSearchResult, reread_settings, search_hits, search_index};
pub(crate) use studio::PLACEMENT_CARD as STUDIO_PLACEMENT;
#[cfg(test)]
pub(crate) use studio::owned as studio_owns;
pub(crate) use studio::{
    Card as StudioCard, PAGES as STUDIO_PAGES, Setting as StudioSetting, resettable,
    shown as studio_shown,
};
#[cfg(test)]
pub(crate) use studio::{Face as StudioFace, Shape as StudioShape};
pub(crate) use studio_bar::{represented as studio_card_for, topic_keys as studio_topic_keys};
pub(crate) use tables::SHADERS;
pub(crate) use tables::is_transition_preview_section;
#[cfg(test)]
pub(crate) use tables::played_transition;
pub use tables::{
    PageSection, SHADER_FAMILY_KEY, WEATHER_CONDITIONS, WEATHER_MODE_KEY, WEATHER_OFF,
    WEATHER_REVIEW_KEY, family_default, page_section,
};
pub(crate) use tables::{
    fallback_notice, family_label, needs_preparation, preview_transition, transition_name,
    unprepared_notice,
};
#[cfg(test)]
pub use tabs::build_tab;
pub(crate) use tabs::build_tab_with_runtime_status;
pub(crate) use tabs::following_outdoors;
pub(crate) use tabs::mode_label_key;
pub(crate) use tabs::{Art, Counted, DrawingJob, Pictures, RuntimeStatus};
pub(crate) use tabs::{
    DRAWING_PACK_INSTALL, DRAWING_VIEW_EMPTY, DRAWING_VIEW_LIMIT, drawing_skip_detail,
};
pub use tabs::{
    FOLDER_SEGMENT, SEGMENT_PREFIX, STATES, WORKSHOP_TAG, flash_key, folder_ledger,
    profile_commands, profiles_page, segment_key,
};
#[cfg(test)]
pub(crate) use wallpapers::MOTION as TRANSITIONS_SECTION;
pub(crate) use wallpapers::PREPARING as PREPARING_SECTION;
pub(crate) use wallpapers::{PACK as PROCESSING_SECTION, PROCESSOR, processor_cost};

use builder::Builder;

pub(crate) use tables::NIRI_SNIPPET;
