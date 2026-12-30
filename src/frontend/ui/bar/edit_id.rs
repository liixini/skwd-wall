use crate::contracts::settings::keys::filter_bar;
use crate::contracts::settings::{SHOW_SORT_PREFIX, SHOW_TYPE_PREFIX};

pub const TYPE_ALL: &str = "type:all";
pub const TYPE_STATIC: &str = "type:static";
pub const TYPE_VIDEO: &str = "type:video";
pub const TYPE_WE: &str = "type:we";
pub const ORIENT: &str = "orient";
pub const RESOLUTION: &str = "resolution";
pub const FAVOURITES: &str = "favourites";
pub const FOLDER: &str = "folder";
pub const HIDDEN: &str = "hidden";
pub const SETTINGS: &str = "settings";
pub const STASH: &str = "stash";
pub const DOWNLOAD: &str = "download";
pub const PLAYLISTS: &str = "playlists";
pub const COLOUR_STUDIO: &str = "colour-studio";
pub const WIDGETS: &str = "widgets";
pub const RANDOM: &str = "random";
pub const TAGCLOUD: &str = "tagcloud";
pub const THEME: &str = "theme";
pub const AUDIO: &str = "audio";
pub const AUDIO_PANEL: &str = "audio-panel";
pub const ARRANGE: &str = "arrange";
pub const SWATCH: &str = "swatch";
pub const COLOR_CLEAR: &str = "color:clear";
pub const COLOR_CLEAR_INDEX: usize = 12;

const TYPE_PREFIX: &str = "type:";
const SORT_PREFIX: &str = "sort:";
const COLOR_PREFIX: &str = "color:";

const SHOWN: [(&str, &str); 13] = [
    (FOLDER, filter_bar::SHOW_FOLDER),
    (FAVOURITES, filter_bar::SHOW_FAVOURITES),
    (RANDOM, filter_bar::SHOW_RANDOM),
    (ORIENT, filter_bar::SHOW_ORIENT),
    (RESOLUTION, filter_bar::SHOW_RESOLUTION),
    (THEME, filter_bar::SHOW_THEME),
    (TAGCLOUD, filter_bar::SHOW_TAG_CLOUD),
    (DOWNLOAD, filter_bar::SHOW_DOWNLOAD),
    (PLAYLISTS, filter_bar::SHOW_PLAYLISTS),
    (COLOUR_STUDIO, filter_bar::SHOW_COLOUR_STUDIO),
    (WIDGETS, filter_bar::SHOW_WIDGETS),
    (ARRANGE, filter_bar::SHOW_ARRANGE),
    (SWATCH, filter_bar::SHOW_SWATCH),
];

pub fn visibility_key(id: &str) -> Option<String> {
    if let Some(kind) = id.strip_prefix(TYPE_PREFIX) {
        return Some(format!("{SHOW_TYPE_PREFIX}{kind}"));
    }
    if let Some(sort) = id.strip_prefix(SORT_PREFIX) {
        return Some(format!("{SHOW_SORT_PREFIX}{sort}"));
    }
    if id.starts_with(COLOR_PREFIX) {
        return Some(filter_bar::SHOW_COLORS.to_owned());
    }
    SHOWN.iter().find(|(button, _)| *button == id).map(|(_, path)| (*path).to_owned())
}
