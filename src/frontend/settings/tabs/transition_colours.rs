use paper_control::transitions::{
    COLOURABLE_TRANSITIONS, ColourSource, ColourableTransition, TransitionColours, colourable,
};

use crate::contracts::settings::{SettingsSource, colour_key, keys};
use crate::i18n::{tr, tr_args};

use super::super::colour::hex;
use super::super::tables::transition_name;
use super::Builder;

const LISTED_SLOT: &str = "settings-wallpapers-colour-slot";

const SOURCES: [(ColourSource, &str, &str); 3] = [
    (ColourSource::Original, "original", "settings-transitions-colours-original"),
    (ColourSource::Palette, "palette", "settings-transitions-colours-palette"),
    (ColourSource::Custom, "custom", "settings-transitions-colours-custom"),
];
const SLOT_LABELS: [(&str, &str); 8] = [
    ("backdrop", "settings-transitions-colour-backdrop"),
    ("panel", "settings-transitions-colour-panel"),
    ("second-panel", "settings-transitions-colour-second-panel"),
    ("floor", "settings-transitions-colour-floor"),
    ("columns", "settings-transitions-colour-columns"),
    ("heart", "settings-transitions-colour-heart"),
    ("colour", "settings-transitions-colour-colour"),
    ("ink", "settings-transitions-colour-ink"),
];

pub(in crate::frontend::settings) fn slot_label(key: &str) -> &str {
    SLOT_LABELS.iter().find(|(slot, _)| *slot == key).map_or(key, |(_, label)| tr(label))
}

fn slot_original(path: &str) -> Option<String> {
    COLOURABLE_TRANSITIONS
        .iter()
        .flat_map(|transition| transition.slots.iter().map(move |slot| (transition.id, slot)))
        .find(|(id, slot)| colour_key(id, slot.key) == path)
        .map(|(_, slot)| hex(slot.original))
}

pub(in crate::frontend::settings) fn catalogue_default(path: &str) -> Option<String> {
    slot_original(path).or_else(|| {
        let transition = COLOURABLE_TRANSITIONS
            .iter()
            .find(|transition| colour_key(transition.id, keys::transition::COLOR_SOURCE) == path)?;
        SOURCES
            .iter()
            .find(|(source, ..)| *source == transition.source)
            .map(|(_, value, _)| (*value).to_string())
    })
}

fn source_of(
    cfg: &dyn SettingsSource,
    transition: &ColourableTransition,
) -> (ColourSource, &'static str) {
    let stored = cfg.text(&colour_key(transition.id, keys::transition::COLOR_SOURCE));
    SOURCES
        .into_iter()
        .find(|(_, value, _)| *value == stored)
        .or_else(|| SOURCES.into_iter().find(|(source, ..)| *source == transition.source))
        .map(|(source, value, _)| (source, value))
        .expect("listed source")
}

pub(in crate::frontend::settings) fn unfollowed(
    cfg: &dyn SettingsSource,
    resolved: &TransitionColours,
    path: &str,
) -> bool {
    COLOURABLE_TRANSITIONS
        .iter()
        .find(|transition| colour_key(transition.id, keys::transition::COLOR_SOURCE) == path)
        .is_some_and(|transition| {
            source_of(cfg, transition).0 == ColourSource::Palette
                && !resolved.0.contains_key(transition.id)
        })
}

pub(super) fn colours(builder: &mut Builder<'_>, id: &str, listed: bool) {
    let Some(transition) = colourable(id) else {
        return;
    };
    let name = transition_name(transition.id);
    let (source, current) = source_of(builder.cfg, transition);
    builder.dropdown_cur(
        if listed { &name } else { tr("settings-transitions-colours-label") },
        tr("settings-transitions-colours-desc"),
        &colour_key(transition.id, keys::transition::COLOR_SOURCE),
        &SOURCES.map(|(_, value, label)| (value, tr(label))),
        current.to_string(),
    );
    if source != ColourSource::Custom {
        return;
    }
    for slot in transition.slots {
        let label = slot_label(slot.key);
        let title = if listed {
            tr_args!(LISTED_SLOT, slot => label, transition => name.as_str())
        } else {
            label.to_string()
        };
        let path = colour_key(transition.id, slot.key);
        builder.colour(&title, "", &path, Some(hex(slot.original)));
    }
}

pub(super) fn listed(builder: &mut Builder<'_>, played: &str) {
    for transition in COLOURABLE_TRANSITIONS.iter().filter(|transition| transition.id != played) {
        colours(builder, transition.id, true);
    }
}

mod tests;
