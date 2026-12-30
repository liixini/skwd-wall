use paper_control::we_builtin::{self as key, Alignment};

use crate::domain::scene_properties::{
    SceneChoice, SceneOrigin, SceneProperty, ScenePropertyValue,
};
use crate::i18n::tr;

const ROWS: [(&str, &str); 18] = [
    (key::VOLUME, "scene-builtin-volume"),
    (key::RATE, "scene-builtin-rate"),
    (key::MOUSE_PARALLAX, "scene-builtin-parallax"),
    (key::ALIGNMENT, "scene-builtin-alignment"),
    (key::POSITION, "scene-builtin-position"),
    (key::HORIZONTAL, "scene-builtin-horizontal"),
    (key::VERTICAL, "scene-builtin-vertical"),
    (key::ZOOM, "scene-builtin-zoom"),
    (key::FLIP, "scene-builtin-flip"),
    (key::LUT_FILTER, "scene-builtin-filter"),
    (key::LUT_STRENGTH, "scene-builtin-filter-strength"),
    (key::COLOUR, "scene-builtin-colour"),
    (key::BRIGHTNESS, "scene-builtin-brightness"),
    (key::CONTRAST, "scene-builtin-contrast"),
    (key::SATURATION, "scene-builtin-saturation"),
    (key::HUE, "scene-builtin-hue"),
    (key::AUDIO_RECORDING, "scene-builtin-audio-recording"),
    (key::SCHEME_COLOUR, "scene-props-scheme-colour"),
];

const ALIGNMENTS: [(i64, &str); 5] = [
    (Alignment::COVER, "scene-builtin-alignment-cover"),
    (Alignment::FILL, "scene-builtin-alignment-fill"),
    (Alignment::CENTER, "scene-builtin-alignment-centre"),
    (Alignment::STRETCH, "scene-builtin-alignment-stretch"),
    (Alignment::FREE, "scene-builtin-alignment-free"),
];

const NO_FILTER: &str = "scene-builtin-filter-none";

const FILTERS: [(&str, &str); 25] = [
    ("k23_b", "scene-builtin-filter-vibrant-contrast"),
    ("lutx32_adventure", "scene-builtin-filter-vibrant-darkness"),
    ("lutx32_coloration", "scene-builtin-filter-colour-boost"),
    ("simple_film", "scene-builtin-filter-shadow-boost"),
    ("lutx32_bluenavy", "scene-builtin-filter-moon-light"),
    ("80s_post-apocalyptic_action", "scene-builtin-filter-late-night"),
    ("desert_4", "scene-builtin-filter-desert"),
    ("desperado", "scene-builtin-filter-midday-sun"),
    ("lutx32_dusk", "scene-builtin-filter-sunrise"),
    ("lutx32_honeyb", "scene-builtin-filter-honey"),
    ("lutx32_sandyskyd", "scene-builtin-filter-autumn"),
    ("lutx32_slate", "scene-builtin-filter-sepia-modern"),
    ("lutx32_westernf", "scene-builtin-filter-western"),
    ("setting_sun", "scene-builtin-filter-sunset"),
    ("tower", "scene-builtin-filter-colour-crush"),
    ("lutx32_amber", "scene-builtin-filter-amber"),
    ("aliens_2", "scene-builtin-filter-toxic-green"),
    ("lutx32_daisy", "scene-builtin-filter-daisy"),
    ("lutx32_emeraldd", "scene-builtin-filter-emerald"),
    ("lutx32_ferne", "scene-builtin-filter-overcast"),
    ("lutx32_backsea", "scene-builtin-filter-blueshift"),
    ("lutx32_beach", "scene-builtin-filter-beach"),
    ("lutx32_studio", "scene-builtin-filter-studio-lighting"),
    ("sharp_wasteland", "scene-builtin-filter-wasteland"),
    ("gamebob_2", "scene-builtin-filter-retro-handheld"),
];

#[must_use]
pub fn caption(property: &SceneProperty) -> &str {
    ROWS.iter()
        .find(|(name, _)| property.origin == SceneOrigin::Builtin && *name == property.name)
        .map_or(property.label.as_str(), |(_, label)| tr(label))
}

#[must_use]
pub fn choice_caption(property: &SceneProperty, choice: &SceneChoice) -> String {
    let shown = if choice.label.is_empty() { choice.value.display() } else { choice.label.clone() };
    if property.origin != SceneOrigin::Builtin {
        return shown;
    }
    match (property.name.as_str(), &choice.value) {
        (key::ALIGNMENT, value) => ALIGNMENTS
            .iter()
            .find(|(code, _)| value.same_choice(&ScenePropertyValue::Number(*code as f64)))
            .map_or(shown, |(_, label)| tr(label).to_owned()),
        (key::LUT_FILTER, ScenePropertyValue::Text(file)) if file.is_empty() => {
            tr(NO_FILTER).to_owned()
        }
        (key::LUT_FILTER, ScenePropertyValue::Text(file)) => FILTERS
            .iter()
            .position(|(known, _)| known == file)
            .map_or(shown, |index| format!("{} {}", index + 1, tr(FILTERS[index].1))),
        _ => shown,
    }
}

#[must_use]
pub fn named(key: &str) -> &'static str {
    ROWS.iter().find(|(name, _)| *name == key).map_or("", |(_, label)| tr(label))
}

#[must_use]
pub fn shown_value(key: &str, value: &ScenePropertyValue) -> String {
    match (key, value) {
        (key::ALIGNMENT, value) => ALIGNMENTS
            .iter()
            .find(|(code, _)| value.same_choice(&ScenePropertyValue::Number(*code as f64)))
            .map_or_else(|| value.display(), |(_, label)| tr(label).to_owned()),
        (_, ScenePropertyValue::Flag(on)) => {
            tr(if *on { super::view::FLAG_ON } else { super::view::FLAG_OFF }).to_owned()
        }
        _ => value.display(),
    }
}

#[cfg(test)]
#[path = "builtin_tests.rs"]
mod tests;
