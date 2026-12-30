use std::sync::Arc;

use paper_control::transitions::TransitionColours;

pub type ThemeColours = serde_json::Value;

use crate::domain::input::InputMap;

pub use crate::contracts::capabilities::{GraphicsCard, GraphicsTier};

pub trait SettingsSource {
    fn flag(&self, path: &str) -> bool;
    fn flag_default_true(&self, path: &str) -> bool;
    fn text(&self, path: &str) -> String;
    fn number(&self, path: &str) -> f64;
    fn array_len(&self, path: &str) -> usize;
    fn library_folders(&self) -> Vec<String>;
    fn smb_folders(&self) -> Vec<String>;
    fn exclusion_scopes(&self) -> Vec<super::ExclusionScope>;
    fn resolved_folder(&self, folder: &str) -> String;
    fn profile_states(&self, index: usize, folders: &[String]) -> super::ProfileStates;
    fn default_semantic_model_available(&self) -> bool;

    fn display_mode(&self) -> String;
    fn saved_layouts(&self) -> super::SavedLayouts;
    fn sandy_grain(&self) -> f32;
    fn sandy_swap_style(&self) -> String;
    fn launch_animation(&self) -> String;
    fn theme_backend(&self) -> String;

    fn motion_fast_ms(&self) -> f32;
    fn motion_standard_ms(&self) -> f32;
    fn motion_slow_ms(&self) -> f32;

    fn saved_theme_names(&self) -> Vec<String>;
    fn palette_colors(&self) -> Vec<(String, Vec<String>)>;
    fn palette_presets(&self) -> Vec<(String, String)>;
    fn bindings(&self) -> InputMap;
    fn graphics_card(&self) -> GraphicsCard;
    fn graphics_devices(&self) -> Vec<crate::contracts::capabilities::GraphicsDevice>;
    fn is_niri(&self) -> bool;
    fn on_battery_power(&self) -> bool;
    fn effective_picker_fps(&self) -> u32;
    fn effective_video_idle_seconds(&self) -> u32;
    fn overview(&self, stamp: u64, scan: super::Scan<'_>) -> Arc<super::Overview>;
    fn transition_colours(&self, palette: Option<&ThemeColours>) -> TransitionColours;
}

#[cfg(test)]
mod tests;
