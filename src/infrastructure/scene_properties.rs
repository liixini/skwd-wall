use serde_json::Value;
use wall_proto::{WeProperty, WePropertyOption, WeShortcut, we_property_alert, we_property_kind};

use crate::domain::scene_properties::{
    Pasted, SceneAlert, SceneChoice, SceneLink, SceneOrigin, ScenePresets, SceneProperty,
    ScenePropertyKind, ScenePropertyValue, SceneShortcut, ShareText, ShortcutKind, WorkshopPreset,
    parse_vector,
};

const SHORTCUT_KINDS: [(wall_proto::ShortcutKind, ShortcutKind); 4] = [
    (wall_proto::ShortcutKind::File, ShortcutKind::File),
    (wall_proto::ShortcutKind::Directory, ShortcutKind::Directory),
    (wall_proto::ShortcutKind::Web, ShortcutKind::Web),
    (wall_proto::ShortcutKind::Command, ShortcutKind::Command),
];

const KINDS: [(&str, ScenePropertyKind); 13] = [
    (we_property_kind::BOOL, ScenePropertyKind::Flag),
    (we_property_kind::COLOR, ScenePropertyKind::Colour),
    (we_property_kind::SLIDER, ScenePropertyKind::Range),
    (we_property_kind::COMBO, ScenePropertyKind::Choice),
    (we_property_kind::GROUP, ScenePropertyKind::Group),
    (we_property_kind::GROUP_END, ScenePropertyKind::GroupEnd),
    (we_property_kind::TEXT, ScenePropertyKind::Text),
    (we_property_kind::TITLE, ScenePropertyKind::Title),
    (we_property_kind::DIVIDER, ScenePropertyKind::Divider),
    (we_property_kind::IMAGE, ScenePropertyKind::Image),
    (we_property_kind::TEXT_INPUT, ScenePropertyKind::TextInput),
    (we_property_kind::SCENE_TEXTURE, ScenePropertyKind::SceneTexture),
    (we_property_kind::USER_SHORTCUT, ScenePropertyKind::Shortcut),
];

const ALERTS: [(&str, SceneAlert); 4] = [
    (we_property_alert::INFO, SceneAlert::Info),
    (we_property_alert::SUCCESS, SceneAlert::Success),
    (we_property_alert::WARNING, SceneAlert::Warning),
    (we_property_alert::DANGER, SceneAlert::Danger),
];

pub fn decode_rows(rows: Vec<WeProperty>) -> Vec<SceneProperty> {
    rows.into_iter().map(row).collect()
}

fn row(property: WeProperty) -> SceneProperty {
    let kind = kind_of(&property.kind);
    SceneProperty {
        value: value_of(&property.value, kind),
        default: value_of(&property.default, kind),
        name: property.name,
        label: property.label,
        kind,
        overridden: property.overridden,
        min: property.min,
        max: property.max,
        step: property.step,
        choices: property.options.into_iter().map(choice).collect(),
        order: property.order,
        condition: property.condition,
        precision: property.precision,
        label_key: property.label_key,
        alert: property.alert.and_then(|alert| {
            ALERTS.iter().find(|(name, _)| *name == alert).map(|(_, tone)| *tone)
        }),
        image: property.image,
        image_fit: property.image_fit,
        open: property.open,
        links: property
            .links
            .into_iter()
            .map(|link| SceneLink { label: link.label, url: link.url })
            .collect(),
        origin: match property.origin {
            wall_proto::WeRowOrigin::Authored => SceneOrigin::Authored,
            wall_proto::WeRowOrigin::Builtin => SceneOrigin::Builtin,
        },
    }
}

fn choice(option: WePropertyOption) -> SceneChoice {
    let value = match option.authored {
        Value::Null => ScenePropertyValue::Number(option.value),
        authored => value_of(&authored, ScenePropertyKind::Choice),
    };
    SceneChoice { label: option.label, value }
}

fn kind_of(kind: &str) -> ScenePropertyKind {
    KINDS
        .iter()
        .find(|(name, _)| *name == kind)
        .map_or(ScenePropertyKind::Unsupported, |(_, kind)| *kind)
}

fn value_of(value: &Value, kind: ScenePropertyKind) -> ScenePropertyValue {
    match value {
        Value::Null | Value::Object(_) => ScenePropertyValue::Absent,
        Value::Bool(flag) => ScenePropertyValue::Flag(*flag),
        Value::Number(number) => ScenePropertyValue::Number(number.as_f64().unwrap_or_default()),
        Value::Array(parts) => ScenePropertyValue::Vector(
            parts.iter().filter_map(Value::as_f64).map(|part| part as f32).collect(),
        ),
        Value::String(text) => match kind {
            ScenePropertyKind::Colour => parse_vector(text)
                .map_or_else(|| ScenePropertyValue::Text(text.clone()), ScenePropertyValue::Vector),
            ScenePropertyKind::Shortcut => WeShortcut::parse(text).map_or_else(
                || ScenePropertyValue::Text(String::new()),
                |(shortcut, _)| {
                    ScenePropertyValue::Shortcut(SceneShortcut {
                        kind: domain_kind(shortcut.kind),
                        path: shortcut.path,
                        arguments: shortcut.arguments,
                    })
                },
            ),
            ScenePropertyKind::Choice
            | ScenePropertyKind::TextInput
            | ScenePropertyKind::SceneTexture => ScenePropertyValue::Text(text.clone()),
            _ => ScenePropertyValue::Text(text.trim().to_string()),
        },
    }
}

#[must_use]
pub fn encode(value: &ScenePropertyValue) -> Value {
    match value {
        ScenePropertyValue::Absent => Value::Null,
        ScenePropertyValue::Flag(flag) => Value::Bool(*flag),
        ScenePropertyValue::Number(number) => {
            serde_json::Number::from_f64(*number).map_or(Value::Null, Value::Number)
        }
        ScenePropertyValue::Vector(parts) => Value::String(
            parts.iter().map(|part| format!("{part:.3}")).collect::<Vec<_>>().join(" "),
        ),
        ScenePropertyValue::Text(text) => Value::String(text.clone()),
        ScenePropertyValue::Shortcut(shortcut) => {
            serde_json::to_value(wire_shortcut(shortcut)).expect("shortcut serialises")
        }
    }
}

#[must_use]
pub fn wire_shortcut(shortcut: &SceneShortcut) -> WeShortcut {
    let kind = SHORTCUT_KINDS
        .iter()
        .find(|(_, domain)| *domain == shortcut.kind)
        .map(|(wire, _)| *wire)
        .expect("every shortcut kind maps");
    WeShortcut { kind, path: shortcut.path.clone(), arguments: shortcut.arguments.clone() }
}

fn domain_kind(kind: wall_proto::ShortcutKind) -> ShortcutKind {
    SHORTCUT_KINDS
        .iter()
        .find(|(wire, _)| *wire == kind)
        .map(|(_, domain)| *domain)
        .expect("every shortcut kind maps")
}

pub fn decode_presets(presets: wall_proto::WePresets) -> ScenePresets {
    ScenePresets {
        local: presets.local.into_iter().map(|preset| preset.name).collect(),
        workshop: presets
            .workshop
            .into_iter()
            .map(|preset| WorkshopPreset { id: preset.id, title: preset.title })
            .collect(),
        shared: presets
            .shared
            .iter()
            .map(|(key, value)| (key.clone(), value_of(value, ScenePropertyKind::Unsupported)))
            .collect(),
    }
}

fn current(rows: &[SceneProperty]) -> serde_json::Map<String, Value> {
    rows.iter()
        .filter(|row| row.editable() && row.kind != ScenePropertyKind::Shortcut)
        .map(|row| (row.name.clone(), encode(&row.value)))
        .collect()
}

#[must_use]
pub fn share(rows: &[SceneProperty]) -> ShareText {
    let json = wall_proto::share_text(&current(rows));
    ShareText { base64: wall_proto::share_base64(&json), json }
}

#[must_use]
pub fn pasted(text: Option<String>) -> Pasted {
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
        return Pasted::Empty;
    };
    match wall_proto::parse_share(&text) {
        Ok(values) => Pasted::Ready { count: values.len(), text },
        Err(wall_proto::ShareError::TooLong) => Pasted::TooLong,
        Err(_) => Pasted::Unreadable,
    }
}

#[must_use]
pub fn pasted_values(text: &str) -> Option<Value> {
    wall_proto::parse_share(text).ok().map(Value::Object)
}

#[must_use]
pub fn encode_values(values: &[(&str, ScenePropertyValue)]) -> Value {
    Value::Object(values.iter().map(|(key, value)| ((*key).to_owned(), encode(value))).collect())
}

#[cfg(test)]
#[path = "scene_properties_tests.rs"]
mod tests;
