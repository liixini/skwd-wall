mod builtin;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use state::{
    DefaultOption, NUMBER_FIELD, PresetPanel, PresetView, ScenePropMsg, SceneProperties, ShareForm,
    ShortcutDraft, ShortcutStep, default_options, seed_value,
};
pub use view::{PRESET_NAME_FIELD, shortcut_caption, view};
