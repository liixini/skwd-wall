use serde_json::Value;
use skwd_config::schema::Setting;

use crate::domain::library::filter::ResolutionPreset;

use super::super::Config;

const PERCENT: f32 = 100.0;
const BAR_STYLES: [&str; 5] = [
    crate::contracts::picker::Mode::Slices.as_key(),
    crate::contracts::picker::Mode::Hex.as_key(),
    crate::contracts::picker::Mode::Grid.as_key(),
    crate::contracts::picker::BAR_FACETS,
    crate::contracts::picker::BAR_SENTENCE,
];
const BAR_ONLY_STYLES: [&str; 2] =
    [crate::contracts::picker::BAR_FACETS, crate::contracts::picker::BAR_SENTENCE];

impl Config {
    pub fn filter_bar_position(&self) -> Option<(f32, f32)> {
        use skwd_config::schema::setting::filter_bar as bar;

        self.plate_position(&bar::POSITION_ENABLED, &bar::POSITION_X, &bar::POSITION_Y)
    }

    pub fn arrange_position(&self) -> Option<(f32, f32)> {
        use skwd_config::schema::setting::filter_bar as bar;

        self.plate_position(
            &bar::ARRANGE_POSITION_ENABLED,
            &bar::ARRANGE_POSITION_X,
            &bar::ARRANGE_POSITION_Y,
        )
    }

    pub fn swatch_position(&self) -> Option<(f32, f32)> {
        use skwd_config::schema::setting::filter_bar as bar;

        self.plate_position(
            &bar::SWATCH_POSITION_ENABLED,
            &bar::SWATCH_POSITION_X,
            &bar::SWATCH_POSITION_Y,
        )
    }

    pub(super) fn plate_position(
        &self,
        enabled: &Setting<bool>,
        x: &Setting<f64>,
        y: &Setting<f64>,
    ) -> Option<(f32, f32)> {
        enabled
            .read(self.root())
            .then(|| (x.read(self.root()) as f32 / PERCENT, y.read(self.root()) as f32 / PERCENT))
    }

    pub fn filter_bar_hidden_buttons(&self) -> Vec<String> {
        skwd_config::schema::setting::filter_bar::HIDDEN_BUTTONS
            .read(self.root())
            .split(',')
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub fn filter_bar_order(&self) -> Vec<String> {
        skwd_config::schema::setting::filter_bar::BUTTON_ORDER
            .read(self.root())
            .split(',')
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub fn filter_bar_offset(&self) -> (f32, f32) {
        (
            skwd_config::schema::setting::filter_bar::OFFSET_X.read(self.root()) as f32,
            skwd_config::schema::setting::filter_bar::OFFSET_Y.read(self.root()) as f32,
        )
    }

    pub fn filter_bar_orientation(&self) -> &'static str {
        match skwd_config::schema::setting::filter_bar::ORIENTATION.read(self.root()).as_str() {
            "vertical" => "vertical",
            _ => "horizontal",
        }
    }

    pub fn filter_bar_visual_style(&self) -> String {
        use crate::contracts::picker::Mode;
        let shown = Mode::from_key(&self.display_mode());
        let pinned = self.str_path(shown.bar_style_key());
        if BAR_STYLES.contains(&pinned.as_str()) {
            return pinned;
        }
        let configured = skwd_config::schema::setting::filter_bar::VISUAL_STYLE.read(self.root());
        if BAR_ONLY_STYLES.contains(&configured.as_str()) {
            return configured;
        }
        let mode = Mode::try_from_key(&configured).unwrap_or(shown);
        String::from(match mode {
            Mode::Sandy | Mode::Hand | Mode::Depth | Mode::Collection => Mode::Slices.as_key(),
            Mode::Lighthouse => Mode::Grid.as_key(),
            mode => mode.as_key(),
        })
    }

    pub fn filter_show(&self, key: &str) -> bool {
        self.get(&format!("filterBar.show.{key}")).and_then(Value::as_bool) != Some(false)
    }

    pub fn last_filter_folder(&self) -> String {
        let folder = skwd_config::str_at(
            self.state.root(),
            skwd_config::keys::filter_bar::LAST_FOLDER,
            &self.default_folder(),
        );
        if folder.is_empty() {
            String::from(crate::domain::library::filter::ALL_WALLPAPERS)
        } else {
            folder
        }
    }

    pub fn resolution_presets(&self) -> Vec<ResolutionPreset> {
        let Some(entries) =
            self.get(skwd_config::keys::filter_bar::RESOLUTION_PRESETS).and_then(Value::as_array)
        else {
            return Vec::new();
        };
        let mut seen = std::collections::HashSet::new();
        let pixels = |value: &Value| {
            value.as_i64().or_else(|| {
                let value = value.as_f64()?;
                (value > 0.0 && value.fract() == 0.0 && value <= i64::MAX as f64)
                    .then_some(value as i64)
            })
        };
        entries
            .iter()
            .filter_map(|entry| {
                let label = entry.get("label")?.as_str()?.trim();
                let legacy = || {
                    let width = pixels(entry.get("width")?)?;
                    let height = pixels(entry.get("height")?)?;
                    Some(((width, height), Some((width, height))))
                };
                let range = if let Some(from) = entry.get("from").and_then(Value::as_str) {
                    let from = crate::domain::library::filter::parse_resolution(from)?;
                    let to = match entry.get("to").and_then(Value::as_str) {
                        Some(value) if !value.trim().is_empty() => {
                            Some(crate::domain::library::filter::parse_resolution(value)?)
                        }
                        _ => None,
                    };
                    (from, to)
                } else {
                    legacy()?
                };
                let ((from_width, from_height), to) = range;
                let orientation = match entry.get("orientation").and_then(Value::as_str) {
                    Some("tall") => "tall",
                    Some("wide") => "wide",
                    _ if from_height > from_width => "tall",
                    _ => "wide",
                };
                let orient = |width: i64, height: i64| match orientation {
                    "tall" => (width.min(height), width.max(height)),
                    _ => (width.max(height), width.min(height)),
                };
                let from_edges = orient(from_width, from_height);
                if to.is_some_and(|(width, height)| {
                    let to_edges = orient(width, height);
                    from_edges.0 > to_edges.0 || from_edges.1 > to_edges.1
                }) {
                    return None;
                }
                let (to_width, to_height) =
                    to.map_or((None, None), |(width, height)| (Some(width), Some(height)));
                let preset = ResolutionPreset {
                    label: label.to_string(),
                    orientation: orientation.to_string(),
                    from_width,
                    from_height,
                    to_width,
                    to_height,
                };
                (!label.is_empty() && seen.insert(preset.key())).then_some(preset)
            })
            .collect()
    }
}
