use std::collections::BTreeMap;

use paper_control::transitions::{
    CEL_LAYERS, CLOUDBURST, COLOURING_BOOK, COVER, CROP_RELAY, DRAW_ON_DEPTH, ORBIT, OUTLINE_TYPE,
    PAPER_HEART, PAPERCUT, PHOTO_CUTOUT, POP_OUT, PRODUCTION, PUNCH_IN, RAIN_WINDOW, SCULPT,
    SCULPT_ULTRA, SLAT_TURN, SPELLED_OUT, SPELLED_OUT_ULTRA, STUDIO_TRANSITIONS, SUNLIT_ARCADE,
    TAPE, TOPO_LINES, VECTOR_PATH, WAVE,
};

use crate::contracts::settings::{FolderKind, SettingsSource, keys, transitions, wallpaper_kind};
use crate::i18n::tr;

use super::SectionId;
pub(crate) use super::category;

pub const TABS: [&str; 10] = [
    category::LIBRARY,
    category::SOURCES,
    category::PICKER,
    category::DISPLAYS,
    category::PLAYBACK,
    category::TRANSITIONS,
    category::THEME,
    category::AUTOMATION,
    category::INTEGRATIONS,
    category::APP,
];

pub(super) const MOTION_SPEEDS: [&str; 3] = ["fast", "standard", "slow"];

pub(super) const LEGACY_ROUTES: [(&str, &str, &str); 6] = [
    ("search", category::PICKER, super::bar::SEARCH),
    ("filter", category::PICKER, super::bar::FILTER),
    ("position", category::PICKER, super::layout_place::STYLE),
    ("motion", category::PICKER, super::layout_place::OPENING),
    ("performance", category::APP, super::system::POWER),
    ("language", category::APP, super::system::LANGUAGE),
];

#[cfg(test)]
pub fn canonical_category(tab: String) -> String {
    let route = LEGACY_ROUTES.iter().find(|(old, _, _)| *old == tab);
    route.map_or(tab, |(_, category, _)| category.to_string())
}

pub(super) fn category_label(tab: &str) -> &'static str {
    tr(tab_label_key(tab))
}

const PICKER_LABEL_KEY: &str = "settings-tab-picker";
const CATEGORY_LABEL_KEYS: [(&str, &str); TABS.len()] = [
    (category::LIBRARY, "settings-tab-library"),
    (category::SOURCES, "settings-tab-sources"),
    (category::PICKER, PICKER_LABEL_KEY),
    (category::DISPLAYS, "settings-tab-displays"),
    (category::PLAYBACK, "settings-tab-playback"),
    (category::TRANSITIONS, "settings-tab-transitions"),
    (category::THEME, "settings-tab-theme"),
    (category::AUTOMATION, "settings-tab-automation"),
    (category::INTEGRATIONS, "settings-tab-integrations"),
    (category::APP, "settings-tab-app"),
];

fn tab_label_key(tab: &str) -> &'static str {
    CATEGORY_LABEL_KEYS
        .iter()
        .find(|(category, _)| *category == tab)
        .map_or(PICKER_LABEL_KEY, |(_, key)| *key)
}

pub(super) fn motion_speed_options() -> [(&'static str, &'static str); 3] {
    MOTION_SPEEDS.map(|key| {
        let label = match key {
            "fast" => "settings-motion-fast",
            "slow" => "settings-motion-slow",
            _ => "settings-motion-standard",
        };
        (key, tr(label))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSection {
    Folders(FolderKind),
    Profiles,
}

pub fn page_section(section: SectionId) -> Option<PageSection> {
    const FOLDERS: &str = "settings-section-folders";
    const EXCLUDED: &str = "settings-paths-excluded-card";
    const PROFILES: &str = "settings-profiles-card";
    if section.category != category::LIBRARY {
        return None;
    }
    match section.key {
        FOLDERS => Some(PageSection::Folders(FolderKind::Source)),
        EXCLUDED => Some(PageSection::Folders(FolderKind::Excluded)),
        PROFILES => Some(PageSection::Profiles),
        _ => None,
    }
}

pub fn is_transition_preview_section(section: Option<SectionId>) -> bool {
    const WALLPAPER_TRANSITIONS: SectionId =
        SectionId::new(category::TRANSITIONS, "settings-section-wallpaper-transitions");
    section == Some(WALLPAPER_TRANSITIONS)
}

pub(super) const POST_TYPES: [&str; 4] =
    ["all", wallpaper_kind::STATIC, wallpaper_kind::VIDEO, wallpaper_kind::WE];
pub(super) const FILL_MODES: [&str; 6] = ["fill", "fit", "stretch", "center", "tile", "span"];
pub(super) const ENGINES: [(&str, &str); 2] = [("skwd-paper", "Skwd-paper"), ("awww", "awww")];
pub(super) const AWWW_TYPES: [&str; 14] = [
    "none", "simple", "fade", "wipe", "wave", "grow", "center", "outer", "left", "right", "top",
    "bottom", "any", "random",
];
pub(super) const AWWW_FILTERS: [(&str, &str); 5] = [
    ("Nearest", "Nearest"),
    ("Bilinear", "Bilinear"),
    ("CatmullRom", "CatmullRom"),
    ("Mitchell", "Mitchell"),
    ("Lanczos3", "Lanczos3"),
];
pub const SHADERS: [&str; transitions::TRANSITIONS.len()] = {
    let mut out = [""; transitions::TRANSITIONS.len()];
    let mut i = 0;
    while i < transitions::TRANSITIONS.len() {
        out[i] = transitions::TRANSITIONS[i].key;
        i += 1;
    }
    out
};
pub const SHADER_FAMILIES: [(&str, &str, &str); transitions::FAMILIES.len()] = {
    use transitions::FAMILIES;
    let mut out = [("", "", ""); FAMILIES.len()];
    let mut i = 0;
    while i < FAMILIES.len() {
        out[i] = (FAMILIES[i].key(), FAMILIES[i].label(), FAMILIES[i].desc());
        i += 1;
    }
    out
};

const FAMILY_TEXT: [(transitions::Family, &str, &str); transitions::FAMILIES.len()] = [
    (
        transitions::Family::Random,
        "settings-transitions-family-random",
        "settings-transitions-family-random-desc",
    ),
    (
        transitions::Family::Fade,
        "settings-transitions-family-fade",
        "settings-transitions-family-fade-desc",
    ),
    (
        transitions::Family::Wipe,
        "settings-transitions-family-wipe",
        "settings-transitions-family-wipe-desc",
    ),
    (
        transitions::Family::Warp,
        "settings-transitions-family-warp",
        "settings-transitions-family-warp-desc",
    ),
    (
        transitions::Family::Break,
        "settings-transitions-family-break",
        "settings-transitions-family-break-desc",
    ),
    (
        transitions::Family::Sand,
        "settings-transitions-family-sand",
        "settings-transitions-family-sand-desc",
    ),
    (
        transitions::Family::Studio,
        "settings-transitions-family-studio",
        "settings-transitions-family-studio-desc",
    ),
    (
        transitions::Family::Tailored,
        "settings-transitions-family-tailored",
        "settings-transitions-family-tailored-desc",
    ),
    (
        transitions::Family::SubjectFirst,
        "settings-transitions-family-subject-first",
        "settings-transitions-family-subject-first-desc",
    ),
];
pub(crate) const PRESET_LABELS: [(&str, &str); STUDIO_TRANSITIONS.len()] = [
    (PHOTO_CUTOUT, "settings-transitions-effect-photo-cutout"),
    (SLAT_TURN, "settings-transitions-effect-slat-turn"),
    (CROP_RELAY, "settings-transitions-effect-crop-relay"),
    (SUNLIT_ARCADE, "settings-transitions-effect-sunlit-arcade"),
    (PAPER_HEART, "settings-transitions-effect-paper-heart"),
    (CLOUDBURST, "settings-transitions-effect-cloudburst"),
    (RAIN_WINDOW, "settings-transitions-effect-rain-window"),
];
const NAMED: [(&str, &str); 20] = [
    (transitions::DRAWING, "settings-transitions-effect-drawing"),
    (transitions::NONE, "settings-transitions-none"),
    (TOPO_LINES, "settings-transitions-effect-topo-lines"),
    (PAPERCUT, "settings-transitions-effect-papercut"),
    (ORBIT, "settings-transitions-effect-orbit"),
    (DRAW_ON_DEPTH, "settings-transitions-effect-draw-on-depth"),
    (PRODUCTION, "settings-transitions-effect-production"),
    (VECTOR_PATH, "settings-transitions-effect-vector-path"),
    (COVER, "settings-transitions-effect-cover"),
    (OUTLINE_TYPE, "settings-transitions-effect-outline-type"),
    (SCULPT, "settings-transitions-effect-sculpt"),
    (SPELLED_OUT, "settings-transitions-effect-spelled-out"),
    (WAVE, "settings-transitions-effect-wave"),
    (SCULPT_ULTRA, "settings-transitions-effect-sculpt-ultra"),
    (SPELLED_OUT_ULTRA, "settings-transitions-effect-spelled-out-ultra"),
    (PUNCH_IN, "settings-transitions-effect-punch-in"),
    (POP_OUT, "settings-transitions-effect-pop-out"),
    (COLOURING_BOOK, "settings-transitions-effect-colouring-book"),
    (TAPE, "settings-transitions-effect-tape"),
    (CEL_LAYERS, "settings-transitions-effect-cel-layers"),
];
const NEEDS_PREPARATION: &str = "settings-transitions-needs-preparation";
const INCOMING_NOTICE: [&str; 4] = [
    "status-transition-incoming-unprepared",
    "status-transition-incoming-unprepared-cut",
    "status-transition-incoming-stale",
    "status-transition-incoming-stale-cut",
];
const CURRENT_NOTICE: [&str; 4] = [
    "status-transition-current-unprepared",
    "status-transition-current-unprepared-cut",
    "status-transition-current-stale",
    "status-transition-current-stale-cut",
];

const FAILED_NOTICE: &str = "status-apply-failed-notice";

fn family_text(family: &str) -> (&'static str, &'static str) {
    FAMILY_TEXT
        .iter()
        .find(|(entry, _, _)| entry.key() == family)
        .map_or((FAMILY_TEXT[0].1, FAMILY_TEXT[0].2), |(_, label, desc)| (*label, *desc))
}

pub fn family_label(family: &str) -> &'static str {
    tr(family_text(family).0)
}

pub fn side_label(side: crate::contracts::settings::drawing::CacheSide) -> String {
    use crate::contracts::settings::drawing::CacheSide;
    match side {
        CacheSide::Drawing => transition_name(transitions::DRAWING),
        CacheSide::SubjectFirst => {
            family_label(transitions::Family::SubjectFirst.key()).to_string()
        }
    }
}

pub fn family_desc(family: &str) -> &'static str {
    tr(family_text(family).1)
}

pub fn preview_transition(cfg: &dyn SettingsSource) -> String {
    let shader = cfg.text(keys::transition::SHADER);
    if transitions::needs_of(&shader) == transitions::Needs::Analysis {
        return shader;
    }
    played_transition(cfg)
}

pub fn played_transition(cfg: &dyn SettingsSource) -> String {
    let shader = cfg.text(keys::transition::SHADER);
    let shader = if shader.is_empty() { String::from(transitions::RANDOM) } else { shader };
    if transitions::needs_of(&shader) == transitions::Needs::Nothing {
        shader
    } else {
        cfg.text(keys::transition::OTHERWISE)
    }
}

pub fn transition_name(shader: &str) -> String {
    if let Some((_, key)) = PRESET_LABELS.iter().chain(&NAMED).find(|(id, _)| *id == shader) {
        return tr(key).to_string();
    }
    let mut out = String::with_capacity(shader.len());
    for (idx, word) in shader.split('-').enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn notice_lines(keys: [&str; 4]) -> transitions::NoticeLines {
    let [unprepared, unprepared_cut, stale, stale_cut] =
        keys.map(|key| crate::i18n::tr_args!(key, effect => transitions::EFFECT_SLOT));
    transitions::NoticeLines { unprepared, unprepared_cut, stale, stale_cut }
}

fn notice(effects: BTreeMap<String, String>) -> transitions::Notice {
    transitions::Notice {
        incoming: notice_lines(INCOMING_NOTICE),
        outgoing: notice_lines(CURRENT_NOTICE),
        effects,
        failed: crate::i18n::tr_args!(FAILED_NOTICE, reason => transitions::REASON_SLOT),
        assets_missing: String::new(),
    }
}

pub fn fallback_notice() -> transitions::Notice {
    let effects = transitions::FAMILIES
        .iter()
        .flat_map(|family| transitions::keys_in_family(*family))
        .map(|key| (key.to_string(), transition_name(key)))
        .collect();
    notice(effects)
}

pub fn unprepared_notice(played: &transitions::Played) -> Option<String> {
    notice(BTreeMap::new()).text(played, &transition_name(&played.played))
}

pub fn needs_preparation(shader: &str) -> Option<&'static str> {
    (transitions::needs_of(shader) != transitions::Needs::Nothing).then(|| tr(NEEDS_PREPARATION))
}

pub fn otherwise_options() -> Vec<(String, String)> {
    SHADERS
        .iter()
        .copied()
        .chain([transitions::NONE])
        .filter(|shader| transitions::valid_otherwise(shader))
        .map(|shader| (shader.to_string(), transition_name(shader)))
        .collect()
}

pub fn shader_family(shader: &str) -> &'static str {
    transitions::family_of(shader).key()
}

pub fn shaders_in_family(family: &str) -> Vec<&'static str> {
    SHADERS.iter().copied().filter(|name| shader_family(name) == family).collect()
}

pub const SHADER_FAMILY_KEY: &str = "transition.family";
pub const WEATHER_MODE_KEY: &str = "weather.mode";
pub const WEATHER_REVIEW_KEY: &str = "weather.review";
pub const WEATHER_OFF: &str = "off";
pub const WEATHER_MODES: [&str; 4] = [
    WEATHER_OFF,
    crate::contracts::settings::keys::weather::SOURCE_OUTDOORS,
    crate::contracts::settings::keys::weather::SOURCE_PLAYLISTS,
    crate::contracts::settings::keys::weather::SOURCE_SEMANTIC,
];
pub const WEATHER_CONDITIONS: [(&str, &str); 7] = [
    ("clear", "settings-automation-condition-clear"),
    ("cloudy", "settings-automation-condition-cloudy"),
    ("rainy", "settings-automation-condition-rainy"),
    ("snowy", "settings-automation-condition-snowy"),
    ("stormy", "settings-automation-condition-stormy"),
    ("foggy", "settings-automation-condition-foggy"),
    ("windy", "settings-automation-condition-windy"),
];

pub(super) const STEAM_METHODS: [&str; 2] = ["steam", "steamcmd"];

pub fn family_default(current: &str, family: &str) -> String {
    if shader_family(current) == family {
        return current.to_string();
    }
    shaders_in_family(family)
        .first()
        .map_or_else(|| String::from("random"), |name| (*name).to_string())
}

pub(crate) const NIRI_SNIPPET: &str = "layer-rule {\n    match namespace=\"^skwd-paper-backdrop$\"\n    place-within-backdrop true\n}\n\nlayer-rule {\n    match namespace=\"^skwd-paper-stationary$\"\n    place-within-backdrop true\n}\n\nlayout {\n    background-color \"transparent\"\n}\n\noverview {\n    workspace-shadow { off; }\n}";

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
