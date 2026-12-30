use std::sync::Arc;

use paper_control::transitions::TransitionColours;
use skwd_config::keys::selector;

use crate::contracts::capabilities::{GraphicsCard, GraphicsDevice};
use crate::contracts::picker::Mode;
use crate::contracts::settings::{
    ExclusionScope, Overview, ProfileStates, SavedLayouts, Scan, SettingsSource, ThemeColours,
};
use crate::domain::input::InputMap;

pub(super) struct InMode<'a> {
    pub(super) cfg: &'a dyn SettingsSource,
    pub(super) mode: Mode,
}

impl SettingsSource for InMode<'_> {
    fn flag(&self, path: &str) -> bool {
        self.cfg.flag(path)
    }

    fn flag_default_true(&self, path: &str) -> bool {
        self.cfg.flag_default_true(path)
    }

    fn text(&self, path: &str) -> String {
        if path == selector::DISPLAY_MODE {
            return self.mode.as_key().to_owned();
        }
        self.cfg.text(path)
    }

    fn number(&self, path: &str) -> f64 {
        self.cfg.number(path)
    }

    fn array_len(&self, path: &str) -> usize {
        self.cfg.array_len(path)
    }

    fn library_folders(&self) -> Vec<String> {
        self.cfg.library_folders()
    }

    fn smb_folders(&self) -> Vec<String> {
        self.cfg.smb_folders()
    }

    fn exclusion_scopes(&self) -> Vec<ExclusionScope> {
        self.cfg.exclusion_scopes()
    }

    fn resolved_folder(&self, folder: &str) -> String {
        self.cfg.resolved_folder(folder)
    }

    fn profile_states(&self, index: usize, folders: &[String]) -> ProfileStates {
        self.cfg.profile_states(index, folders)
    }

    fn default_semantic_model_available(&self) -> bool {
        self.cfg.default_semantic_model_available()
    }

    fn display_mode(&self) -> String {
        self.mode.as_key().to_owned()
    }

    fn saved_layouts(&self) -> SavedLayouts {
        self.cfg.saved_layouts()
    }

    fn sandy_grain(&self) -> f32 {
        self.cfg.sandy_grain()
    }

    fn sandy_swap_style(&self) -> String {
        self.cfg.sandy_swap_style()
    }

    fn launch_animation(&self) -> String {
        self.cfg.launch_animation()
    }

    fn theme_backend(&self) -> String {
        self.cfg.theme_backend()
    }

    fn motion_fast_ms(&self) -> f32 {
        self.cfg.motion_fast_ms()
    }

    fn motion_standard_ms(&self) -> f32 {
        self.cfg.motion_standard_ms()
    }

    fn motion_slow_ms(&self) -> f32 {
        self.cfg.motion_slow_ms()
    }

    fn saved_theme_names(&self) -> Vec<String> {
        self.cfg.saved_theme_names()
    }

    fn palette_colors(&self) -> Vec<(String, Vec<String>)> {
        self.cfg.palette_colors()
    }

    fn palette_presets(&self) -> Vec<(String, String)> {
        self.cfg.palette_presets()
    }

    fn bindings(&self) -> InputMap {
        self.cfg.bindings()
    }

    fn graphics_card(&self) -> GraphicsCard {
        self.cfg.graphics_card()
    }

    fn graphics_devices(&self) -> Vec<GraphicsDevice> {
        self.cfg.graphics_devices()
    }

    fn is_niri(&self) -> bool {
        self.cfg.is_niri()
    }

    fn on_battery_power(&self) -> bool {
        self.cfg.on_battery_power()
    }

    fn effective_picker_fps(&self) -> u32 {
        self.cfg.effective_picker_fps()
    }

    fn effective_video_idle_seconds(&self) -> u32 {
        self.cfg.effective_video_idle_seconds()
    }

    fn overview(&self, stamp: u64, scan: Scan<'_>) -> Arc<Overview> {
        self.cfg.overview(stamp, scan)
    }

    fn transition_colours(&self, palette: Option<&ThemeColours>) -> TransitionColours {
        self.cfg.transition_colours(palette)
    }
}
