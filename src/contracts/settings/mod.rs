mod catalog;
mod folders;
mod layouts;
mod memory;
mod model_task;
mod overview;
mod source;
pub mod wallpaper_kind;

pub use catalog::{EFFECT_NAMES, FLIP_EFFECTS, SHADER_BLANK};
pub use folders::{ExclusionScope, FolderKind, folder_tag};
pub use layouts::{
    ACTIVE_LAYOUT, DEFAULT_CORNER, PREMADES, Premade, SAVED_LAYOUTS, SavedLayouts, Stored,
    layout_paths,
};
pub use memory::saved_memory_mib;
pub use model_task::{ModelTask, ModelWork};
pub use overview::{Overview, OverviewMemo, Scan, SettingChange, Undo};
pub use skwd_config::schema;
pub use skwd_config::{
    EVERYTHING_PROFILE, FilterBarVisibility, FolderState as ProfileState, SettingsWallpaper,
    parse_rgb,
};
pub use skwd_config::{borders, colour_key, corners, keys};

pub const SHOW_TYPE_PREFIX: &str = "filterBar.show.type.";
pub const SHOW_SORT_PREFIX: &str = "filterBar.show.sort.";

pub type ProfileStates = (Vec<ProfileState>, ProfileState);
pub use source::{GraphicsCard, GraphicsTier, SettingsSource, ThemeColours};
pub use wall_proto::drawing;
pub use wall_proto::scene_clip;
pub use wall_proto::transitions;
pub use wall_proto::{LockScreenTarget, StillSize};
