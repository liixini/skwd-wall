use crate::contracts::picker::Mode;
use crate::contracts::settings::drawing::PackState;
use crate::contracts::settings::{SettingsSource, keys};
use crate::i18n::tr;

use super::page_key as key;
use super::pages::Page;
use super::places::{Bind, LIST_KEY, PlaceSource, bind, listed};
use super::tables::{SHADER_FAMILY_KEY, WEATHER_MODE_KEY, WEATHER_OFF, family_label};
use super::tabs::watching;
use super::{ActionId, Control, Say, Section};

const ON: &str = "on";
const OFF: &str = "off";
const HOVER: &str = "hover";
const CLOSE: &str = "close";
const COUNT: &str = "count";
const AMOUNT: &str = "amount";
const AMOUNTS: [&str; 4] = ["none", "one", "two", "three"];
const MANY: &str = "many";
const STATE: &str = "state";
const WATCH: &str = "watch";
const NAMES: &str = "names";
const NAME: &str = "name";
const RANDOM: &str = "random";
const DETECTING: &str = "detecting";
const NOCTALIA: (&str, &str) = ("noctalia", super::colours::NOCTALIA);
const DMS: (&str, &str) = ("dms", super::colours::DMS);
const POLICIES: [(&str, &str); 3] = [
    ("follow", "settings-page-say-policy-follow"),
    ("static", "settings-page-say-policy-static"),
    ("keep", "settings-page-say-policy-keep"),
];
const PLASMA: [(&str, &str); 3] = [
    ("off", "settings-wallpapers-plasma-left"),
    ("static", "settings-wallpapers-plasma-static"),
    ("follow", "settings-wallpapers-plasma-follow"),
];
const PAUSE_RULES: [&str; 4] = [
    keys::playback::FULLSCREEN,
    keys::playback::MAXIMIZED,
    keys::playback::FOCUSED,
    keys::playback::PROCESS_ENABLED,
];
const LOCKS: [&str; 5] = [
    keys::lock_screens::HYPRLOCK,
    keys::lock_screens::SWAYLOCK,
    keys::lock_screens::DMS,
    keys::lock_screens::NOCTALIA,
    keys::lock_screens::SDDM_IMAGE,
];
const SOURCES: [(&str, &str); 4] = [
    (keys::sources::UNSPLASH_ENABLED, "settings-page-say-unsplash"),
    (keys::sources::PEXELS_ENABLED, "settings-page-say-pexels"),
    (keys::sources::YOUTUBE_ENABLED, "settings-page-say-youtube"),
    (keys::sources::BING_ENABLED, "settings-page-say-bing"),
];

struct Slot {
    arg: &'static str,
    path: &'static str,
    or: Option<&'static str>,
    phrases: &'static [(&'static str, &'static str)],
    gated: bool,
}

const fn slot(arg: &'static str, path: &'static str) -> Slot {
    Slot { arg, path, or: None, phrases: &[], gated: false }
}

const fn gated(arg: &'static str, path: &'static str) -> Slot {
    Slot { gated: true, ..slot(arg, path) }
}

const fn phrased(
    arg: &'static str,
    path: &'static str,
    phrases: &'static [(&'static str, &'static str)],
) -> Slot {
    Slot { phrases, ..slot(arg, path) }
}

#[derive(Clone, Copy)]
enum Gate {
    Open,
    On(&'static str),
    Off(&'static str),
    Weather,
    Start,
}

#[derive(Clone, Copy)]
enum Count {
    Nothing,
    Picks,
    Displays,
    Effect,
    Rules(&'static [&'static str]),
    Apps,
    Shells,
    Folders,
    Sources,
    Commands,
    Conflicts,
    SecondKeys,
    Prepared,
    Watch,
}

struct Speech {
    page: &'static str,
    gate: Gate,
    slots: &'static [Slot],
    flags: &'static [(&'static str, &'static str)],
    count: Count,
}

const fn speech(page: &'static str, slots: &'static [Slot]) -> Speech {
    Speech { page, gate: Gate::Open, slots, flags: &[], count: Count::Nothing }
}

const SPEECHES: [Speech; 36] = [
    Speech {
        gate: Gate::Start,
        flags: &[("sticky", keys::filter_bar::STICKY)],
        count: Count::Picks,
        ..speech(key::PICKER_BEHAVIOUR, &[gated("start", keys::selector::START_POSITION)])
    },
    speech(key::PICKER_FIND_BY_DESCRIPTION, &[slot("model", keys::semantic::MANIFEST)]),
    Speech {
        count: Count::Displays,
        ..speech(key::WALLPAPERS_DISPLAYS, &[slot("fill", keys::display::FILL_MODE)])
    },
    Speech {
        count: Count::Effect,
        ..speech(
            key::WALLPAPERS_PLAYBACK,
            &[slot("engine", keys::paper::ENGINE), slot("layer", keys::paper::WALLPAPER_LAYER)],
        )
    },
    Speech { count: Count::Rules(&PAUSE_RULES), ..speech(key::WALLPAPERS_AUTOMATIC_PAUSE, &[]) },
    Speech {
        gate: Gate::Off(keys::wallpaper::MUTE),
        ..speech(key::WALLPAPERS_SOUND, &[gated("volume", keys::wallpaper::VOLUME)])
    },
    Speech {
        flags: &[("auto", keys::drawing::AUTO_PREPARE)],
        count: Count::Prepared,
        ..speech(key::WALLPAPERS_PREPARATION, &[])
    },
    speech(
        key::WALLPAPERS_AWWW,
        &[
            slot("type", keys::paper::AWWW_TRANSITION_TYPE),
            slot("duration", keys::paper::AWWW_TRANSITION_DURATION_MS),
        ],
    ),
    speech(
        key::COLOURS_PALETTE_SOURCE,
        &[
            phrased("policy", keys::theme::POLICY, &POLICIES),
            slot("authority", keys::theme::AUTHORITY),
        ],
    ),
    speech(key::COLOURS_GENERATOR, &[slot("engine", keys::theme::ENGINE)]),
    speech(
        key::COLOURS_LOOK,
        &[
            Slot { or: Some(keys::matugen::SCHEME_TYPE), ..slot("scheme", keys::theme::SCHEME) },
            slot("style", keys::theme::STYLE),
            slot("mode", keys::theme::MODE),
        ],
    ),
    Speech { count: Count::Apps, ..speech(key::COLOURS_APP_THEMES, &[]) },
    Speech { count: Count::Shells, ..speech(key::COLOURS_SHELLS, &[]) },
    Speech {
        flags: &[(STATE, keys::effects::AUTO_RECOLOR)],
        ..speech(key::COLOURS_RECOLOURING, &[])
    },
    Speech {
        count: Count::Rules(&LOCKS),
        ..speech(
            key::DESKTOP_LOCK_SCREENS,
            &[phrased("plasma", keys::plasma::LOCK_SCREEN_MODE, &PLASMA)],
        )
    },
    Speech {
        flags: &[(STATE, keys::niri::OVERVIEW_BACKDROP)],
        ..speech(key::DESKTOP_NIRI_OVERVIEW, &[])
    },
    Speech {
        gate: Gate::On(keys::niri::BACKDROP_BLUR_STATIC),
        ..speech(
            key::DESKTOP_NIRI_BACKDROP_LOOK,
            &[
                gated("radius", keys::niri::BACKDROP_BLUR_STATIC_RADIUS),
                slot("dim", keys::niri::BACKDROP_DIM),
            ],
        )
    },
    Speech {
        count: Count::Folders,
        ..speech(
            key::LIBRARY_FOLDERS_AND_PROFILES,
            &[slot("folder", keys::filter_bar::DEFAULT_FOLDER)],
        )
    },
    Speech {
        flags: &[(STATE, keys::performance::AUTO_OPTIMIZE_IMAGES)],
        ..speech(
            key::LIBRARY_STORAGE_AND_TRASH,
            &[slot("days", keys::performance::IMAGE_TRASH_DAYS)],
        )
    },
    Speech {
        flags: &[(STATE, keys::we_render::SCENE_CLIPS)],
        ..speech(key::LIBRARY_THUMBNAILS_AND_REPAIR, &[])
    },
    Speech { count: Count::Watch, ..speech(key::LIBRARY_WATCHING, &[]) },
    Speech {
        flags: &[(STATE, keys::features::WALLHAVEN)],
        ..speech(key::SOURCES_WALLHAVEN, &[slot("sort", keys::wallhaven::DEFAULT_SORT)])
    },
    speech(key::SOURCES_WALLHAVEN_FILTERS, &[slot("sort", keys::wallhaven::DEFAULT_SORT)]),
    Speech {
        flags: &[(STATE, keys::features::STEAM)],
        ..speech(key::SOURCES_STEAM_WORKSHOP, &[slot("method", keys::steam::BACKEND)])
    },
    speech(key::SOURCES_WORKSHOP_FILTERS, &[slot("sort", keys::steam::DEFAULT_SORT)]),
    Speech { count: Count::Sources, ..speech(key::SOURCES_OTHER_SOURCES, &[]) },
    Speech {
        gate: Gate::On(keys::general::RANDOM_ROTATE),
        flags: &[("schedule", keys::schedule::ENABLED)],
        ..speech(
            key::AUTOMATION_ROTATION_AND_SCHEDULE,
            &[gated("interval", keys::general::RANDOM_INTERVAL)],
        )
    },
    Speech {
        gate: Gate::Weather,
        ..speech(key::AUTOMATION_LOCATION_AND_WEATHER, &[gated("mode", WEATHER_MODE_KEY)])
    },
    Speech {
        flags: &[
            ("restore", keys::system::RESTORE_ON_STARTUP),
            ("schedule", keys::schedule::APPLY_ON_START),
        ],
        ..speech(key::AUTOMATION_STARTUP, &[])
    },
    Speech { count: Count::Commands, ..speech(key::AUTOMATION_AFTER_EACH_CHANGE, &[]) },
    Speech { count: Count::Conflicts, ..speech(key::KEYBINDS_ALL_KEYS, &[]) },
    Speech { count: Count::SecondKeys, ..speech(key::KEYBINDS_SECOND_KEYS_AND_RESET, &[]) },
    speech(
        key::SYSTEM_GENERAL,
        &[
            slot("language", keys::general::LANGUAGE),
            slot("wallpaper", keys::general::SETTINGS_WALLPAPER),
        ],
    ),
    speech(
        key::SYSTEM_PERFORMANCE,
        &[slot("fps", keys::general::MAX_FPS), slot("scenes", keys::we_render::FPS)],
    ),
    Speech {
        gate: Gate::On(keys::performance::BATTERY_SAVER),
        ..speech(
            key::SYSTEM_BATTERY,
            &[
                gated("fps", keys::performance::BATTERY_FPS),
                gated("idle", keys::performance::BATTERY_VIDEO_IDLE_SECONDS),
            ],
        )
    },
    speech(
        key::SYSTEM_GRAPHICS_CARD,
        &[
            slot("picker", keys::performance::GPU_PREFERENCE),
            slot("wallpaper", keys::performance::GPU_DEVICE),
        ],
    ),
];

fn word(on: bool) -> &'static str {
    if on { ON } else { OFF }
}

fn amount(count: usize) -> &'static str {
    AMOUNTS.get(count).copied().unwrap_or(MANY)
}

fn counted(count: usize) -> Vec<(&'static str, String)> {
    vec![(AMOUNT, amount(count).to_string()), (COUNT, count.to_string())]
}

fn holds(lead: &Section, path: &str) -> bool {
    lead.rows().any(|row| row.control.path() == Some(path))
}

fn current<'s>(lead: &'s Section, path: &str) -> Option<&'s str> {
    lead.rows().find_map(|row| match &row.control {
        Control::Dropdown { path: own, current, .. } if own == path => Some(current.as_str()),
        _ => None,
    })
}

fn fills_screen(cfg: &dyn SettingsSource) -> bool {
    Mode::from_key(&cfg.display_mode()).fullscreen()
}

fn open(gate: Gate, lead: &Section, cfg: &dyn SettingsSource) -> bool {
    match gate {
        Gate::Open => true,
        Gate::On(path) => cfg.flag(path),
        Gate::Off(path) => !cfg.flag(path),
        Gate::Weather => current(lead, WEATHER_MODE_KEY).is_some_and(|mode| mode != WEATHER_OFF),
        Gate::Start => !(fills_screen(cfg) && cfg.flag(keys::selector::OPEN_ON_CURRENT)),
    }
}

fn follows(lead: &Section, shell: &str) -> bool {
    lead.rows().any(|row| {
        matches!(
            row.control,
            Control::ToggleAction { id: ActionId::SetThemeTarget(target, _), value: true } if target == shell
        )
    })
}

fn extra(count: Count, lead: &Section, source: &PlaceSource<'_>) -> Vec<(&'static str, String)> {
    let cfg = source.cfg;
    let runtime = source.runtime;
    match count {
        Count::Nothing => Vec::new(),
        Count::Picks => {
            let fills = fills_screen(cfg);
            let hover = !fills && cfg.flag(keys::general::HOVER_SELECTS);
            let close = fills || cfg.flag(keys::general::CLOSE_ON_SELECTION);
            vec![(HOVER, word(hover).to_string()), (CLOSE, word(close).to_string())]
        }
        Count::Displays if !runtime.connected && runtime.statuses.is_empty() => {
            let mut args = counted(0);
            args.push((STATE, DETECTING.to_string()));
            args
        }
        Count::Displays => {
            let mut args =
                counted(runtime.statuses.iter().filter(|output| output.is_connected()).count());
            args.push((STATE, ON.to_string()));
            args
        }
        Count::Effect => {
            let family = cfg.text(SHADER_FAMILY_KEY);
            let state = match () {
                () if !cfg.flag(keys::transition::ENABLED) => OFF,
                () if family.is_empty() || family == RANDOM => RANDOM,
                () => ON,
            };
            vec![(STATE, state.to_string()), (NAME, family_label(&family).to_string())]
        }
        Count::Rules(paths) => counted(paths.iter().filter(|path| cfg.flag(path)).count()),
        Count::Apps => counted(
            lead.rows()
                .filter(|row| matches!(&row.control, Control::AppTheme { app, .. } if app.enabled))
                .count(),
        ),
        Count::Shells => [NOCTALIA, DMS]
            .into_iter()
            .map(|(arg, shell)| (arg, word(follows(lead, shell)).to_string()))
            .collect(),
        Count::Folders => {
            let mut args = counted(cfg.library_folders().len());
            args.push((STATE, word(cfg.flag(keys::library::POLLING_FALLBACK)).to_string()));
            args
        }
        Count::Sources => {
            let names: Vec<&str> = SOURCES
                .iter()
                .filter(|(path, _)| cfg.flag(path))
                .map(|(_, name)| tr(name))
                .collect();
            let shown = if names.is_empty() { String::new() } else { listed(LIST_KEY, &names) };
            vec![(AMOUNT, amount(names.len()).to_string()), (NAMES, shown)]
        }
        Count::Commands => counted(cfg.array_len(keys::post_processing::LIST)),
        Count::Conflicts => counted(cfg.bindings().conflicts().len()),
        Count::SecondKeys => vec![(NAME, super::pages_folds::second_nav(source))],
        Count::Prepared => {
            let ready = runtime.drawing.is_some_and(|status| status.pack == PackState::Available);
            vec![(STATE, word(ready).to_string())]
        }
        Count::Watch => vec![
            (STATE, word(cfg.flag(keys::library::POLLING_FALLBACK)).to_string()),
            (WATCH, watching(runtime.library_watch).word().to_string()),
        ],
    }
}

pub(super) fn speak(page: &Page, lead: &Section, source: &PlaceSource<'_>) -> Say {
    let cfg = source.cfg;
    let Some(speech) = SPEECHES.iter().find(|speech| speech.page == page.key) else {
        return Say::default();
    };
    let shown = open(speech.gate, lead, cfg);
    let binds: Vec<Bind<'_>> = speech
        .slots
        .iter()
        .filter(|slot| shown || !slot.gated)
        .map(|slot| {
            let path = slot.or.filter(|_| !holds(lead, slot.path)).unwrap_or(slot.path);
            let value = cfg.text(path);
            let blank = slot.phrases.iter().find(|(key, _)| *key == value).map(|(_, text)| *text);
            Bind { blank, ..Bind::new(slot.arg, path) }
        })
        .collect();
    let mut args: Vec<(&'static str, String)> =
        speech.flags.iter().map(|(arg, path)| (*arg, word(cfg.flag(path)).to_string())).collect();
    if !matches!(speech.gate, Gate::Open) {
        args.push((STATE, word(shown).to_string()));
    }
    args.extend(extra(speech.count, lead, source));
    let pairs: Vec<(&'static str, &str)> =
        args.iter().map(|(arg, value)| (*arg, value.as_str())).collect();
    bind(lead, page.say, &binds, &pairs).unwrap_or_default()
}
