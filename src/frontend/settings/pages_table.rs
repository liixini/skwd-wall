use crate::contracts::settings::drawing::CacheSide;
use crate::contracts::settings::{LockScreenTarget, keys};

use super::automation::{COMMANDS, LOCATION, ROTATION, SCHEDULE, STARTUP, WEATHER_STATUS};
use super::colours::{
    DESTINATIONS, DMS, GENERATOR, LOCKS, LOOK, NOCTALIA, ORIGIN, OUTPUTS, SHELLS,
};
use super::keybinds::sheet_row;
use super::library::{EXCLUDED, FOLDERS, PROFILES, STORAGE, THUMBNAILS, TRANSITION_CACHE};
use super::page_key as key;
use super::pages::{
    Category, Find, Heading, Page, Pick, Pointer, app_theme, colours_display, everything,
    own_output, selected_reason, stills_off, watch_row,
};
use super::system::{BUG_REPORT, CONTROLS, EFFICIENCY, GPU, LANGUAGE, POWER, TRANSFER, WALLPAPER};
use super::tables::{SHADER_FAMILY_KEY, WEATHER_MODE_KEY};
use super::tabs::{DRAWING_SELECTED_ID as DRAWING_SELECTED, MODEL_STATUS};
use super::wallpapers::{
    AWWW, DISPLAY_LIST, MOTION, NIRI, PAUSE, PLASMA, PLAY, PREPARATION, PREPARING, SOUND,
};
use super::{ActionId, KEYS_SHEET, SectionId, category, place};

const SCENE_RENDERER: &str = "settings-performance-we-renderer-label";
const OVERVIEW_COLOURS: &str = "settings-tab-theme";
use super::Opens;
use super::pages_folds as folds;
use super::pages_folds::PLAYLIST_KEYS as PLAYLISTS;

const KEYS_SHEET_TITLE: &str = "settings-group-keybinds-sheet";
const PLAYLISTS_FOLD: &str = "settings-row-weather-playlists";
const TUNING_FOLD: &str = "settings-row-weather-tuning";
const REVIEW_FOLD: &str = "settings-row-weather-review";
const APPS_FOLD: &str = "settings-row-app-themes-apps";
const OUTPUTS_FOLD: &str = "settings-row-app-themes-outputs";
const COMMANDS_FOLD: &str = "settings-row-after-each-change-commands";
pub(crate) const OUTPUTS_LIST: SectionId = SectionId::new(key::COLOURS_APP_THEMES, OUTPUTS_FOLD);
pub(crate) const COMMANDS_LIST: SectionId =
    SectionId::new(key::AUTOMATION_AFTER_EACH_CHANGE, COMMANDS_FOLD);
const FOLDERS_FOLD: &str = "settings-paths-source-card";
const EXCLUDED_FOLD: &str = "settings-paths-excluded-card";
const PROFILES_FOLD: &str = "settings-profiles-editor";
const TUNING: &str = "weather.semantic.";

pub(super) const LEGACY: [(&str, &str); 16] = [
    (place::LAYOUT, key::PICKER_BEHAVIOUR),
    (place::BAR, key::PICKER_BEHAVIOUR),
    (category::DISPLAYS, key::WALLPAPERS_DISPLAYS),
    (category::PLAYBACK, key::WALLPAPERS_PLAYBACK),
    (category::TRANSITIONS, key::WALLPAPERS_PLAYBACK),
    (category::THEME, key::COLOURS_PALETTE_SOURCE),
    (category::INTEGRATIONS, key::COLOURS_SHELLS),
    (category::APP, key::SYSTEM_GENERAL),
    ("search", key::PICKER_FIND_BY_DESCRIPTION),
    ("filter", key::PICKER_BEHAVIOUR),
    ("position", key::PICKER_BEHAVIOUR),
    ("motion", key::PICKER_BEHAVIOUR),
    ("performance", key::SYSTEM_PERFORMANCE),
    ("language", key::SYSTEM_GENERAL),
    ("tagging", key::PICKER_FIND_BY_DESCRIPTION),
    ("power", key::SYSTEM_BATTERY),
];

pub(super) const SECTIONS: [(&str, &str); 47] = [
    (super::layout_place::STYLE, key::PICKER_BEHAVIOUR),
    (super::layout_place::OPENING, key::PICKER_BEHAVIOUR),
    (super::bar::FILTER, key::PICKER_BEHAVIOUR),
    (super::bar::START, key::LIBRARY_FOLDERS_AND_PROFILES),
    (super::bar::SEARCH, key::PICKER_FIND_BY_DESCRIPTION),
    (DISPLAY_LIST, key::WALLPAPERS_DISPLAYS),
    (PLAY, key::WALLPAPERS_PLAYBACK),
    (MOTION, key::WALLPAPERS_PLAYBACK),
    (PREPARATION, key::WALLPAPERS_PREPARATION),
    (PREPARING, key::WALLPAPERS_PREPARATION),
    (AWWW, key::WALLPAPERS_AWWW),
    (SOUND, key::WALLPAPERS_SOUND),
    (PAUSE, key::WALLPAPERS_AUTOMATIC_PAUSE),
    (PLASMA, key::DESKTOP_LOCK_SCREENS),
    (NIRI, key::DESKTOP_NIRI_OVERVIEW),
    (ORIGIN, key::COLOURS_PALETTE_SOURCE),
    (GENERATOR, key::COLOURS_GENERATOR),
    (LOOK, key::COLOURS_LOOK),
    (DESTINATIONS, key::COLOURS_APP_THEMES),
    (OUTPUTS, key::COLOURS_APP_THEMES),
    (SHELLS, key::COLOURS_SHELLS),
    (LOCKS, key::DESKTOP_LOCK_SCREENS),
    (FOLDERS, key::LIBRARY_FOLDERS_AND_PROFILES),
    (FOLDERS, key::LIBRARY_WATCHING),
    (EXCLUDED, key::LIBRARY_FOLDERS_AND_PROFILES),
    (PROFILES, key::LIBRARY_FOLDERS_AND_PROFILES),
    (STORAGE, key::LIBRARY_STORAGE_AND_TRASH),
    (THUMBNAILS, key::LIBRARY_THUMBNAILS_AND_REPAIR),
    (super::sources::WALLHAVEN, key::SOURCES_WALLHAVEN),
    (super::sources::WORKSHOP, key::SOURCES_STEAM_WORKSHOP),
    (super::sources::OTHERS, key::SOURCES_OTHER_SOURCES),
    (ROTATION, key::AUTOMATION_ROTATION_AND_SCHEDULE),
    (SCHEDULE, key::AUTOMATION_ROTATION_AND_SCHEDULE),
    (LOCATION, key::AUTOMATION_LOCATION_AND_WEATHER),
    (STARTUP, key::AUTOMATION_STARTUP),
    (COMMANDS, key::AUTOMATION_AFTER_EACH_CHANGE),
    (CONTROLS, key::KEYBINDS_ALL_KEYS),
    (POWER, key::SYSTEM_BATTERY),
    (GPU, key::SYSTEM_GRAPHICS_CARD),
    (LANGUAGE, key::SYSTEM_GENERAL),
    (WALLPAPER, key::SYSTEM_GENERAL),
    (BUG_REPORT, key::SYSTEM_GENERAL),
    (TRANSFER, key::SYSTEM_GENERAL),
    (EFFICIENCY, key::SYSTEM_PERFORMANCE),
    (super::home::CHANGED, place::HOME),
    (super::home::LEAD.key, place::HOME),
    (OVERVIEW_COLOURS, key::COLOURS_PALETTE_SOURCE),
];

pub(in crate::frontend::settings) const CATEGORIES: [Category; 9] = [
    Category {
        key: "picker",
        title: "studio-object-picker",
        desc: "settings-cat-picker-desc",
        pages: &[
            Page {
                key: key::PICKER_BEHAVIOUR,
                title: "settings-general-behaviour-card",
                desc: "settings-layout-opening-kept-desc",
                say: "settings-page-picker-behaviour-say",
                from: &[place::LAYOUT, place::BAR],
                pointer: Some(Pointer { title: "arrange-title", desc: "settings-pointer-picker-behaviour-desc", opens: "settings-pointer-picker-behaviour-opens", path: keys::selector::DISPLAY_MODE }),
                groups: &[
                    Heading::of("studio-card-opening", &[
                        Pick::of(Find::Path(keys::selector::START_POSITION)).desc("settings-row-behaviour-start-position-desc"),
                        Pick::of(Find::Path(keys::selector::OPEN_ON_CURRENT)),
                        Pick::of(Find::Path(keys::filter_bar::STICKY)).desc("settings-row-behaviour-sticky-filters-desc"),
                        Pick::of(Find::Path(keys::general::CLOSE_ON_SELECTION)),
                        Pick::of(Find::Path(keys::general::APPLY_ON_PICKER_MONITOR)).desc("settings-row-behaviour-apply-only-on-the-picker-monitor-desc"),
                    ]),
                    Heading::of("settings-group-browsing", &[
                        Pick::of(Find::Path(keys::general::HOVER_SELECTS)),
                        Pick::of(Find::Path(keys::selector::LOOP_AROUND)).desc("settings-row-behaviour-loop-at-the-ends-desc"),
                    ]),
                ],
            },
            Page {
                key: key::PICKER_FIND_BY_DESCRIPTION,
                title: "studio-card-describe",
                desc: "settings-page-picker-find-by-description-desc",
                say: "settings-page-picker-find-by-description-say",
                from: &[place::BAR],
                pointer: Some(Pointer { title: "studio-card-describe", desc: "settings-pointer-picker-find-by-description-desc", opens: "settings-pointer-picker-find-by-description-opens", path: keys::semantic::ENABLED }),
                groups: &[
                    Heading::of("settings-bar-searching", &[
                        Pick::of(Find::Title(MODEL_STATUS)),
                        Pick::of(Find::Path(keys::semantic::MANIFEST)),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ImportSemanticModel))).label("settings-tagging-model-import-label").desc("settings-row-find-by-description-import-model-pack-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::AddSemanticModel))).label("settings-tagging-model-manual-label").desc("settings-row-find-by-description-add-manifest-manually-desc"),
                    ]),
                    Heading::of("settings-tagging-model-active-label", &[
                        Pick::of(Find::Prefix(keys::semantic::MODELS)),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::DeleteActiveSemanticModel))).label("settings-semantic-delete-action").desc("settings-row-find-by-description-delete-model-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::DeleteSemanticModel(_) | ActionId::RemoveSemanticModel(_)))),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "wallpapers",
        title: "settings-place-wallpapers",
        desc: "settings-cat-wallpapers-desc",
        pages: &[
            Page {
                key: key::WALLPAPERS_DISPLAYS,
                title: "effects-apply-index-title",
                desc: "settings-wallpapers-displays-desc",
                say: "settings-page-wallpapers-displays-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-every-display", &[
                        Pick::of(Find::Path(keys::display::FILL_MODE)),
                    ]).noted(DISPLAY_LIST),
                ],
            },
            Page {
                key: key::WALLPAPERS_PLAYBACK,
                title: "playlists-playback-title",
                desc: "settings-page-wallpapers-playback-desc",
                say: "settings-page-wallpapers-playback-say",
                from: &[place::WALLPAPERS],
                pointer: Some(Pointer { title: "studio-object-transitions", desc: "settings-pointer-wallpapers-playback-desc", opens: "settings-pointer-wallpapers-playback-opens", path: SHADER_FAMILY_KEY }),
                groups: &[
                    Heading::of("settings-paper-engine-card", &[
                        Pick::of(Find::Path(keys::paper::ENGINE)).label("settings-paper-engine-label").desc("settings-row-playback-wallpaper-engine-desc"),
                        Pick::of(Find::Path(keys::paper::WALLPAPER_LAYER)),
                        Pick::of(Find::Path(keys::paper::VIDEO_MULTI_PROCESS)).desc("settings-row-playback-shared-video-process-desc"),
                        Pick::of(Find::Path(keys::we_render::SCALING)).label("settings-row-playback-scene-scaling").desc("settings-row-playback-scene-scaling-desc"),
                    ]),
                    Heading::of("studio-object-transitions", &[
                        Pick::of(Find::Told(MOTION, 0)),
                        Pick::of(Find::Path(keys::transition::ENABLED)),
                    ]),
                ],
            },
            Page {
                key: key::WALLPAPERS_AUTOMATIC_PAUSE,
                title: "settings-playback-pause-title",
                desc: "settings-wallpapers-pause-desc",
                say: "settings-page-wallpapers-automatic-pause-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-windows", &[
                        Pick::of(Find::Told(PAUSE, 0)),
                        Pick::of(Find::Path(keys::playback::FULLSCREEN)),
                        Pick::of(Find::Path(keys::playback::MAXIMIZED)).desc("settings-row-automatic-pause-pause-on-maximised-windows-desc"),
                        Pick::of(Find::Path(keys::playback::FOCUSED)).desc("settings-row-automatic-pause-pause-while-a-window-is-focused-desc"),
                        Pick::of(Find::Path(keys::playback::FULLSCREEN_SCOPE)).desc("settings-row-automatic-pause-window-pause-displays-desc"),
                    ]),
                    Heading::of("settings-group-applications", &[
                        Pick::of(Find::Told(PAUSE, 1)),
                        Pick::of(Find::Path(keys::playback::PROCESS_ENABLED)),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ChooseRunningProcess))).label("settings-playback-processes").desc("settings-row-automatic-pause-processes-desc"),
                        Pick::of(Find::Path(keys::playback::RESUME_DELAY)),
                    ]),
                ],
            },
            Page {
                key: key::WALLPAPERS_SOUND,
                title: "audio-state-sound",
                desc: "settings-wallpapers-sound-desc",
                say: "settings-page-wallpapers-sound-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-wallpapers-volume", &[
                        Pick::of(Find::Path(keys::wallpaper::VOLUME)).desc("settings-row-sound-wallpaper-volume-desc"),
                        Pick::of(Find::Path(keys::wallpaper::MUTE)).desc("settings-row-sound-mute-wallpaper-audio-desc"),
                    ]),
                    Heading::of("settings-wallpapers-other-apps", &[
                        Pick::of(Find::Told(SOUND, 0)),
                        Pick::of(Find::Path(keys::playback::MUTE_ON_OTHER_AUDIO)).desc("settings-row-sound-pause-wallpaper-audio-while-other-apps-play-sound-desc"),
                    ]),
                ],
            },
            Page {
                key: key::WALLPAPERS_PREPARATION,
                title: "settings-drawing-progress-label",
                desc: "settings-page-wallpapers-preparation-desc",
                say: "settings-page-wallpapers-preparation-say",
                from: &[place::WALLPAPERS],
                pointer: Some(Pointer { title: "studio-card-ready", desc: "settings-pointer-wallpapers-preparation-desc", opens: "settings-pointer-wallpapers-preparation-opens", path: keys::drawing::AUTO_PREPARE }),
                groups: &[
                    Heading::of("settings-drawing-pack-label", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ChooseDrawingPack))).label("settings-drawing-pack-label").desc("settings-drawing-pack-action-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::DetachDrawingPack))).label("settings-drawing-detach-label").desc("settings-drawing-detach-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ChooseLighterPack | ActionId::UseProcessor | ActionId::ConfirmProcessor))),
                        Pick::of(Find::Bar(DRAWING_SELECTED)).label("settings-system-wallpaper-selected").desc("settings-row-preparation-selected-wallpaper-desc").reason(selected_reason),
                    ]),
                    Heading::of("settings-wallpapers-preparing", &[
                        Pick::of(Find::Summed(PREPARATION)),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::PrepareDrawing | ActionId::PreviewDrawing))).label("settings-wallpapers-prepare-now").desc("settings-row-preparation-prepare-now-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::PauseDrawing | ActionId::ResumeDrawing | ActionId::CancelDrawing))),
                    ]),
                ],
            },
            Page {
                key: key::WALLPAPERS_AWWW,
                title: "settings-page-wallpapers-awww",
                desc: "settings-page-wallpapers-awww-desc",
                say: "settings-page-wallpapers-awww-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("card-back-transition", &[
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_TYPE)).desc("settings-row-awww-type-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_DURATION_MS)).label("settings-transitions-duration-label").desc("settings-row-awww-how-long-it-takes-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_FPS)).label("settings-transitions-rate-label").desc("settings-row-awww-frames-per-second-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_STEP)).desc("settings-row-awww-step-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_ANGLE)).desc("settings-row-awww-angle-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_FILTER)).desc("settings-row-awww-filter-desc"),
                    ]),
                    Heading::of("settings-group-shape", &[
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_WAVE_WIDTH)).desc("settings-row-awww-wave-width-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_WAVE_HEIGHT)).desc("settings-row-awww-wave-height-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_POS)).desc("settings-row-awww-position-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_INVERT_Y)).desc("settings-paper-awww-invert-y-desc"),
                        Pick::of(Find::Path(keys::paper::AWWW_TRANSITION_BEZIER)).desc("settings-row-awww-bezier-desc"),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "colours",
        title: "effects-colours-label",
        desc: "settings-cat-colours-desc",
        pages: &[
            Page {
                key: key::COLOURS_PALETTE_SOURCE,
                title: "settings-page-colours-palette-source",
                desc: "settings-colours-source-desc",
                say: "settings-page-colours-palette-source-say",
                from: &[place::COLOURS, place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-wallpapers-source", &[
                        Pick::of(Find::Path(keys::theme::POLICY)),
                        Pick::of(Find::Path(keys::theme::AUTHORITY)).desc("settings-row-palette-source-colour-control-desc"),
                        Pick::of(Find::Path(keys::theme::STATIC_THEME)).label("settings-colours-palette").desc("settings-row-palette-source-palette-desc"),
                    ]),
                    Heading::of("settings-group-by-hand-and-by-display", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::OpenThemeDesigner))).label("settings-theme-designer-label").desc("settings-row-palette-source-theme-designer-desc"),
                        Pick::of(Find::Kind(colours_display)),
                    ]),
                ],
            },
            Page {
                key: key::COLOURS_GENERATOR,
                title: "settings-colours-generator",
                desc: "settings-colours-generator-desc",
                say: "settings-page-colours-generator-say",
                from: &[place::COLOURS],
                pointer: None,
                groups: &[
                    Heading::of("settings-colours-generator", &[
                        Pick::of(Find::Path(keys::theme::ENGINE)).desc("settings-row-generator-generator-desc"),
                        Pick::of(Find::Path(keys::theme::CUSTOM_COLORS)).desc("settings-row-generator-custom-seed-colours-desc"),
                        Pick::of(Find::Path(keys::matugen::COLOR_INDEX)).desc("settings-row-generator-source-colour-index-desc"),
                        Pick::of(Find::Path(keys::matugen::CONTRAST)).desc("settings-row-generator-contrast-desc"),
                        Pick::of(Find::Path(keys::theme::WALLUST_PALETTE)).desc("settings-row-generator-palette-desc"),
                    ]),
                    Heading::of("settings-group-external-matugen", &[
                        Pick::of(Find::Path(keys::features::MATUGEN)).desc("settings-row-generator-matugen-desc"),
                        Pick::of(Find::Path(keys::matugen::DEFAULT_CONFIG)).desc("settings-row-generator-config-path-desc"),
                        Pick::of(Find::Path(keys::system::EXTERNAL_MATUGEN_COMMAND)).desc("settings-row-generator-command-desc"),
                    ]),
                ],
            },
            Page {
                key: key::COLOURS_LOOK,
                title: "settings-colours-look",
                desc: "settings-colours-look-desc",
                say: "settings-page-colours-look-say",
                from: &[place::COLOURS],
                pointer: None,
                groups: &[
                    Heading::of("settings-colours-look", &[
                        Pick::of(Find::Either(keys::theme::SCHEME, keys::matugen::SCHEME_TYPE)).label("settings-theme-scheme-label").desc("settings-theme-scheme-desc"),
                        Pick::of(Find::Path(keys::theme::STYLE)).desc("settings-row-look-finish-desc"),
                        Pick::of(Find::Path(keys::theme::MODE)).desc("settings-row-look-variant-desc"),
                    ]),
                ],
            },
            Page {
                key: key::COLOURS_APP_THEMES,
                title: "settings-app-themes-title",
                desc: "settings-page-colours-app-themes-desc",
                say: "settings-page-colours-app-themes-say",
                from: &[place::COLOURS],
                pointer: None,
                groups: &[
                    Heading::of("settings-colours-go", &[
                        Pick::of(Find::Fold(APPS_FOLD, Opens::Menu, folds::apps)).label("settings-row-app-themes-apps").desc("settings-row-app-themes-apps-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::RefreshAppThemes))).label("settings-app-themes-refresh").desc("settings-row-app-themes-check-again-desc").caption("settings-row-app-themes-check-action"),
                    ]),
                    Heading::of("settings-app-themes-custom", &[
                        Pick::of(Find::Fold(OUTPUTS_FOLD, Opens::Text, folds::outputs)).label("settings-row-app-themes-outputs").desc("settings-row-app-themes-outputs-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::AddIntegration))).label("settings-matugen-add-label").desc("settings-row-app-themes-add-integration-desc").caption("settings-fold-add"),
                    ]),
                    Heading::of(APPS_FOLD, &[
                        Pick::of(Find::Kind(app_theme)),
                    ]).folded(),
                    Heading::of(OUTPUTS_FOLD, &[
                        Pick::of(Find::Rest(OUTPUTS, own_output)),
                    ]).folded(),
                ],
            },
            Page {
                key: key::COLOURS_SHELLS,
                title: "settings-colours-shells",
                desc: "settings-page-colours-shells-desc",
                say: "settings-page-colours-shells-say",
                from: &[place::COLOURS],
                pointer: None,
                groups: &[
                    Heading::of("settings-integrations-noctalia-card", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetThemeTarget(NOCTALIA, _)))).label("settings-integrations-follow-label").desc("settings-row-shells-follow-skwd-colours-desc"),
                        Pick::of(Find::Path(keys::noctalia::THEME_MODE)).desc("settings-row-shells-noctalia-theme-mode-desc"),
                        Pick::of(Find::Path(keys::noctalia::HOVER_PREVIEW)).desc("settings-row-shells-hover-colour-preview-in-noctalia-desc"),
                        Pick::of(Find::Path(keys::paths::NOCTALIA_BIN)).desc("settings-row-shells-noctalia-binary-desc"),
                    ]),
                    Heading::of("settings-group-dank-material-shell", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetThemeTarget(DMS, _)))).label("settings-integrations-follow-label").desc("settings-row-shells-follow-skwd-colours-desc"),
                        Pick::of(Find::Path(keys::dms::HOVER_PREVIEW)).desc("settings-row-shells-hover-colour-preview-in-dms-desc"),
                    ]),
                    Heading::of("settings-integrations-caelestia-card", &[
                        Pick::of(Find::Path(keys::caelestia::WALLPAPER_SYNC)).desc("settings-row-shells-sync-caelestia-wallpapers-desc"),
                    ]),
                ],
            },
            Page {
                key: key::COLOURS_RECOLOURING,
                title: "settings-page-colours-recolouring",
                desc: "settings-page-colours-recolouring-desc",
                say: "settings-page-colours-recolouring-say",
                from: &[place::LIBRARY],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-recoloured-copies", &[
                        Pick::of(Find::Path(keys::effects::AUTO_RECOLOR)).desc("settings-row-recolouring-auto-recolour-new-wallpapers-desc"),
                        Pick::of(Find::Path(keys::effects::AUTO_THEME)),
                    ]),
                    Heading::of("settings-group-colour-data", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::RecomputeColors))).label("settings-performance-recompute-label").desc("settings-row-recolouring-recompute-colours-desc"),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "desktop",
        title: "settings-cat-desktop",
        desc: "settings-cat-desktop-desc",
        pages: &[
            Page {
                key: key::DESKTOP_LOCK_SCREENS,
                title: "settings-colours-lock",
                desc: "settings-page-desktop-lock-screens-desc",
                say: "settings-page-desktop-lock-screens-say",
                from: &[place::COLOURS, place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-colours-lock", &[
                        Pick::of(Find::Path(keys::plasma::LOCK_SCREEN_MODE)).label("settings-integrations-plasma-card").desc("settings-row-lock-screens-kde-plasma-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Plasma, _)))).label("settings-row-lock-screens-plasma-enable").desc("settings-row-lock-screens-plasma-enable-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Hyprlock, _)))).label("settings-lockscreens-hyprlock-card").desc("settings-row-lock-screens-hyprlock-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Swaylock, _)))).label("settings-lockscreens-swaylock-card").desc("settings-row-lock-screens-swaylock-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Dms, _)))).label("settings-integrations-dms-card").desc("settings-row-lock-screens-dank-material-shell-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Noctalia, _)))).label("settings-integrations-noctalia-card").desc("settings-row-lock-screens-noctalia-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetLockScreen(LockScreenTarget::Sddm, _)))).label("settings-lockscreens-sddm-card").desc("settings-row-lock-screens-sddm-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ChooseSddmTheme(_)))).label("settings-lockscreens-choose-theme").desc("settings-row-lock-screens-choose-an-sddm-theme-desc"),
                    ]),
                    Heading::of("settings-group-picture", &[
                        Pick::of(Find::Path(keys::lock_screens::MODE)).desc("settings-row-lock-screens-image-source-desc"),
                        Pick::of(Find::Path(keys::lock_screens::IMAGE)).desc("settings-row-lock-screens-static-image-desc"),
                        Pick::of(Find::Path(keys::plasma::LOCK_SCREEN_IMAGE)).label("settings-row-lock-screens-plasma-image").desc("settings-row-lock-screens-plasma-image-desc"),
                        Pick::of(Find::Path(keys::plasma::LOCK_SCREEN_DYNAMIC)).label("settings-row-lock-screens-videos-and-scenes-on-plasma").desc("settings-row-lock-screens-videos-and-scenes-on-plasma-desc"),
                    ]),
                ],
            },
            Page {
                key: key::DESKTOP_NIRI_OVERVIEW,
                title: "settings-wallpapers-niri",
                desc: "settings-page-desktop-niri-overview-desc",
                say: "settings-page-desktop-niri-overview-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-wallpapers-source", &[
                        Pick::of(Find::Told(NIRI, 0)),
                        Pick::of(Find::Path(keys::niri::OVERVIEW_BACKDROP)).desc("settings-row-niri-overview-show-wallpaper-in-overview-desc"),
                        Pick::of(Find::Path(keys::niri::OVERVIEW_MODE)),
                        Pick::of(Find::Path(keys::niri::BACKDROP_FOLLOW_WALLPAPER)),
                        Pick::of(Find::Path(keys::niri::BACKDROP)).desc("settings-row-niri-overview-backdrop-source-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::RefreshBackdrop))).label("settings-niri-refresh-label").desc("settings-niri-refresh-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::CopyLayerRule))).label("settings-niri-rule-label").desc("settings-row-niri-overview-required-niri-layer-rule-desc"),
                    ]),
                    Heading::of("settings-group-wallpapers-on-niri", &[
                        Pick::of(Find::Path(keys::niri::OVERVIEW_ONLY_PLAYBACK)).desc("settings-row-niri-overview-animate-only-in-niri-overview-desc"),
                        Pick::of(Find::Path(keys::niri::FULL_WIDTH_PAUSE)).label("settings-row-niri-overview-pause-on-full-width-columns").desc("settings-row-niri-overview-pause-on-full-width-columns-desc"),
                    ]),
                ],
            },
            Page {
                key: key::DESKTOP_NIRI_BACKDROP_LOOK,
                title: "settings-page-desktop-niri-backdrop-look",
                desc: "settings-page-desktop-niri-backdrop-look-desc",
                say: "settings-page-desktop-niri-backdrop-look-say",
                from: &[place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("settings-colours-look", &[
                        Pick::of(Find::Path(keys::niri::BACKDROP_BLUR_STATIC_RADIUS)).label("settings-niri-blur-static-label").desc("settings-row-niri-backdrop-look-blur-images-desc").with(&[keys::niri::BACKDROP_BLUR_STATIC]),
                        Pick::of(Find::Path(keys::niri::BACKDROP_BLUR_VIDEO_RADIUS)).label("settings-niri-blur-video-label").desc("settings-row-niri-backdrop-look-blur-videos-desc").with(&[keys::niri::BACKDROP_BLUR_VIDEO]),
                        Pick::of(Find::Path(keys::niri::BACKDROP_BLUR_WE_RADIUS)).label("settings-niri-blur-we-label").desc("settings-row-niri-backdrop-look-blur-wallpaper-engine-scenes-desc").with(&[keys::niri::BACKDROP_BLUR_WE]),
                        Pick::of(Find::Path(keys::niri::BACKDROP_DIM)),
                        Pick::of(Find::Path(keys::niri::BACKDROP_AUTO_THEME)).desc("settings-row-niri-backdrop-look-auto-theme-the-backdrop-desc"),
                        Pick::of(Find::Path(keys::niri::BACKDROP_THEME)),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "library",
        title: "playlists-masthead-fallback",
        desc: "settings-cat-library-desc",
        pages: &[
            Page {
                key: key::LIBRARY_FOLDERS_AND_PROFILES,
                title: "settings-page-library-folders-and-profiles",
                desc: "settings-page-library-folders-and-profiles-desc",
                say: "settings-page-library-folders-and-profiles-say",
                from: &[place::LIBRARY, place::BAR],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-start-folder", &[
                        Pick::of(Find::Path(keys::filter_bar::DEFAULT_FOLDER)).label("settings-row-folders-and-profiles-start-folder").desc("settings-bar-start-desc"),
                    ]),
                    Heading::of("settings-group-wallpaper-folders", &[
                        Pick::of(Find::Made(folds::folders)),
                        Pick::of(Find::Fold(FOLDERS_FOLD, Opens::Button, folds::add)).label("settings-row-folders-add").desc("settings-row-folders-add-desc"),
                    ]),
                    Heading::of("settings-group-excluded-folders", &[
                        Pick::of(Find::Fold(EXCLUDED_FOLD, Opens::Button, folds::add)).label("settings-paths-excluded-card").desc("settings-row-folders-excluded-desc"),
                    ]),
                    Heading::of("settings-profiles-card", &[
                        Pick::of(Find::Made(folds::profile)),
                        Pick::of(Find::Fold(PROFILES_FOLD, Opens::Button, folds::edit)).label("settings-row-folders-show-hide").desc("settings-row-folders-show-hide-desc"),
                        Pick::of(Find::Made(folds::new_profile)).label("settings-row-folders-new-profile").desc("settings-row-folders-new-profile-desc"),
                    ]),
                    Heading::of(FOLDERS_FOLD, &[
                        Pick::of(Find::Ledger),
                    ]).kept(SectionId::new(category::LIBRARY, FOLDERS)).folded(),
                    Heading::of(EXCLUDED_FOLD, &[
                        Pick::of(Find::Ledger),
                    ]).kept(SectionId::new(category::LIBRARY, EXCLUDED)).folded(),
                    Heading::of(PROFILES_FOLD, &[
                        Pick::of(Find::Path(keys::library::PROFILE)),
                    ]).kept(SectionId::new(category::LIBRARY, PROFILES)).folded(),
                ],
            },
            Page {
                key: key::LIBRARY_STORAGE_AND_TRASH,
                title: "settings-library-storage",
                desc: "settings-page-library-storage-and-trash-desc",
                say: "settings-page-library-storage-and-trash-say",
                from: &[place::LIBRARY],
                pointer: None,
                groups: &[
                    Heading::of("filter-sentence-list-type-static", &[
                        Pick::of(Find::Path(keys::performance::AUTO_OPTIMIZE_IMAGES)).desc("settings-row-storage-and-trash-auto-optimise-new-images-desc"),
                        Pick::of(Find::Path(keys::performance::IMAGE_OPTIMIZE_PRESET)).desc("settings-row-storage-and-trash-quality-desc"),
                        Pick::of(Find::Path(keys::performance::IMAGE_OPTIMIZE_RESOLUTION)).desc("settings-row-storage-and-trash-max-resolution-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::OptimizeImages))).label("settings-performance-optimize-all-label").desc("settings-row-storage-and-trash-optimise-all-images-desc"),
                    ]),
                    Heading::of("settings-performance-trash-card", &[
                        Pick::of(Find::Path(keys::performance::IMAGE_TRASH_DAYS)),
                        Pick::of(Find::Path(keys::performance::AUTO_DELETE_IMAGE_TRASH)).desc("settings-row-storage-and-trash-auto-delete-images-after-retention-desc"),
                    ]),
                ],
            },
            Page {
                key: key::LIBRARY_THUMBNAILS_AND_REPAIR,
                title: "settings-library-thumbnails",
                desc: "settings-page-library-thumbnails-and-repair-desc",
                say: "settings-page-library-thumbnails-and-repair-say",
                from: &[place::LIBRARY],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-thumbnails", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::GenerateLivePreviews))).label("settings-library-live-previews").desc("settings-library-live-previews-hint"),
                        Pick::of(Find::Path(keys::we_render::SCENE_CLIPS)).desc("settings-row-thumbnails-and-repair-keep-live-previews-up-to-date-desc"),
                        Pick::of(Find::Path(keys::we_render::CLIP_THUMBNAILS)),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::CaptureWeThumbnails))).label("settings-row-thumbnails-and-repair-captured-frame-thumbnails").desc("settings-row-thumbnails-and-repair-captured-frame-thumbnails-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ClearCache))).label("settings-performance-clear-cache-label").desc("settings-row-thumbnails-and-repair-clear-all-cached-data-desc"),
                    ]),
                    Heading::of("settings-drawing-library-label", &[
                        Pick::of(Find::Title(TRANSITION_CACHE)),
                        Pick::of(Find::Path(keys::drawing::LIBRARY_EXCLUDE)).label("settings-drawing-library-exclude-label").desc("settings-row-thumbnails-and-repair-leave-out-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ClearCacheSide(CacheSide::Drawing)))).label("settings-drawing-remove-drawing-label").desc("settings-row-thumbnails-and-repair-remove-drawing-cache-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ClearCacheSide(CacheSide::SubjectFirst)))).label("settings-drawing-remove-subject-label").desc("settings-row-thumbnails-and-repair-remove-subject-first-cache-desc"),
                    ]),
                ],
            },
            Page {
                key: key::LIBRARY_WATCHING,
                title: "settings-library-watching",
                desc: "settings-page-library-watching-desc",
                say: "settings-page-library-watching-say",
                from: &[place::LIBRARY],
                pointer: None,
                groups: &[
                    Heading::of("settings-library-watching", &[
                        Pick::of(Find::Made(watch_row)),
                        Pick::of(Find::Path(keys::library::POLLING_FALLBACK)).desc("settings-row-watching-polling-fallback-desc"),
                        Pick::of(Find::Path(keys::library::POLLING_INTERVAL_SECONDS)).desc("settings-row-watching-polling-interval-desc"),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "sources",
        title: "settings-cat-sources",
        desc: "settings-cat-sources-desc",
        pages: &[
            Page {
                key: key::SOURCES_WALLHAVEN,
                title: "settings-sources-wallhaven-card",
                desc: "settings-page-sources-wallhaven-desc",
                say: "settings-page-sources-wallhaven-say",
                from: &[place::SOURCES],
                pointer: None,
                groups: &[
                    Heading::of("colour-studio-view-browser", &[
                        Pick::of(Find::Path(keys::features::WALLHAVEN)).desc("settings-row-wallhaven-wallhaven-browser-desc"),
                        Pick::of(Find::Path(keys::wallhaven::API_KEY)).desc("settings-row-wallhaven-api-key-desc"),
                        Pick::of(Find::Path(keys::wallhaven::USERNAME)).desc("settings-row-wallhaven-username-desc"),
                        Pick::of(Find::Path(keys::selector::WALLHAVEN_COLUMNS)).label("settings-steam-grid-card").desc("settings-row-wallhaven-grid-desc").with(&[keys::selector::WALLHAVEN_ROWS]),
                        Pick::of(Find::Path(keys::selector::WALLHAVEN_THUMB_WIDTH)).label("settings-row-wallhaven-thumbnail-size").desc("settings-row-wallhaven-thumbnail-size-desc").with(&[keys::selector::WALLHAVEN_THUMB_HEIGHT]),
                    ]),
                ],
            },
            Page {
                key: key::SOURCES_WALLHAVEN_FILTERS,
                title: "settings-page-sources-wallhaven-filters",
                desc: "settings-page-sources-wallhaven-filters-desc",
                say: "settings-page-sources-wallhaven-filters-say",
                from: &[place::SOURCES],
                pointer: None,
                groups: &[
                    Heading::of("settings-source-defaults-card", &[
                        Pick::of(Find::Path(keys::wallhaven::DEFAULT_SORT)).desc("settings-row-wallhaven-filters-default-sort-order-desc"),
                        Pick::of(Find::Path(keys::wallhaven::DEFAULT_TOP_RANGE)).desc("settings-row-wallhaven-filters-default-time-range-desc"),
                        Pick::of(Find::Checks(&[keys::wallhaven::DEFAULT_GENERAL, keys::wallhaven::DEFAULT_ANIME, keys::wallhaven::DEFAULT_PEOPLE])).label("settings-row-wallhaven-filters-categories").desc("settings-row-wallhaven-filters-categories-desc"),
                        Pick::of(Find::Path(keys::wallhaven::DEFAULT_RATIOS)).desc("settings-row-wallhaven-filters-default-aspect-ratio-desc"),
                        Pick::of(Find::Path(keys::wallhaven::DEFAULT_ATLEAST)),
                        Pick::of(Find::Path(keys::wallhaven::DEFAULT_ATMOST)),
                        Pick::of(Find::Checks(&[keys::wallhaven::DEFAULT_SFW, keys::wallhaven::DEFAULT_SKETCHY, keys::wallhaven::DEFAULT_NSFW])).label("settings-row-wallhaven-filters-purity").desc("settings-row-wallhaven-filters-purity-desc"),
                        Pick::of(Find::Path(keys::sources::WALLHAVEN_SHOW_APPLY_BUTTON)).desc("settings-row-wallhaven-filters-show-apply-button-desc"),
                    ]),
                ],
            },
            Page {
                key: key::SOURCES_STEAM_WORKSHOP,
                title: "settings-sources-workshop-card",
                desc: "settings-page-sources-steam-workshop-desc",
                say: "settings-page-sources-steam-workshop-say",
                from: &[place::SOURCES],
                pointer: None,
                groups: &[
                    Heading::of("colour-studio-view-browser", &[
                        Pick::of(Find::Path(keys::features::STEAM)).desc("settings-row-steam-workshop-steam-workshop-browser-desc"),
                        Pick::of(Find::Path(keys::steam::BACKEND)).desc("settings-row-steam-workshop-method-desc"),
                        Pick::of(Find::Path(keys::steam::USERNAME)).desc("settings-row-steam-workshop-username-desc"),
                        Pick::of(Find::Path(keys::steam::API_KEY)).desc("settings-row-steam-workshop-api-key-desc"),
                        Pick::of(Find::Path(keys::paths::STEAM_WORKSHOP)).label("settings-row-steam-workshop-workshop-we-assets-and-steam-directories").desc("settings-row-steam-workshop-workshop-we-assets-and-steam-directories-desc").with(&[keys::paths::STEAM_WE_ASSETS, keys::paths::STEAM]),
                        Pick::of(Find::Path(keys::selector::STEAM_COLUMNS)).label("settings-row-steam-workshop-grid-and-thumbnail-size").desc("settings-row-steam-workshop-grid-and-thumbnail-size-desc").with(&[keys::selector::STEAM_ROWS, keys::selector::STEAM_THUMB_WIDTH, keys::selector::STEAM_THUMB_HEIGHT]),
                    ]),
                ],
            },
            Page {
                key: key::SOURCES_WORKSHOP_FILTERS,
                title: "settings-page-sources-workshop-filters",
                desc: "settings-page-sources-workshop-filters-desc",
                say: "settings-page-sources-workshop-filters-say",
                from: &[place::SOURCES],
                pointer: None,
                groups: &[
                    Heading::of("settings-source-defaults-card", &[
                        Pick::of(Find::Path(keys::steam::DEFAULT_SORT)).desc("settings-row-workshop-filters-default-sort-order-desc"),
                        Pick::of(Find::Path(keys::steam::DEFAULT_TREND_DAYS)).desc("settings-row-workshop-filters-default-time-range-desc"),
                        Pick::of(Find::Path(keys::steam::DEFAULT_TYPE)).desc("settings-row-workshop-filters-default-wallpaper-type-desc"),
                        Pick::of(Find::Path(keys::steam::DEFAULT_RESOLUTION)).desc("settings-row-workshop-filters-default-resolution-desc"),
                        Pick::of(Find::Path(keys::steam::DEFAULT_CATEGORY)).desc("settings-row-workshop-filters-default-category-desc"),
                        Pick::of(Find::Path(keys::steam::DEFAULT_NSFW)).desc("settings-row-workshop-filters-nsfw-desc"),
                        Pick::of(Find::Path(keys::sources::STEAM_SHOW_APPLY_BUTTON)).desc("settings-row-workshop-filters-show-apply-button-desc"),
                    ]),
                ],
            },
            Page {
                key: key::SOURCES_OTHER_SOURCES,
                title: "settings-sources-other",
                desc: "settings-page-sources-other-sources-desc",
                say: "settings-page-sources-other-sources-say",
                from: &[place::SOURCES],
                pointer: None,
                groups: &[
                    Heading::of("settings-sources-photos", &[
                        Pick::of(Find::Path(keys::sources::UNSPLASH_ENABLED)),
                        Pick::of(Find::Path(keys::sources::UNSPLASH_ACCESS_KEY)).label("settings-row-other-sources-unsplash-access-key").desc("settings-row-other-sources-unsplash-access-key-desc"),
                        Pick::of(Find::Path(keys::sources::PEXELS_ENABLED)),
                        Pick::of(Find::Path(keys::sources::PEXELS_API_KEY)).label("settings-row-other-sources-pexels-api-key").desc("settings-row-other-sources-pexels-api-key-desc"),
                        Pick::of(Find::Path(keys::sources::BING_ENABLED)),
                        Pick::of(Find::Path(keys::sources::BING_MARKET)).label("settings-row-other-sources-bing-market").desc("settings-row-other-sources-bing-market-desc"),
                    ]),
                    Heading::of("audio-source-video", &[
                        Pick::of(Find::Path(keys::sources::YOUTUBE_ENABLED)),
                        Pick::of(Find::Path(keys::sources::YOUTUBE_MAX_HEIGHT)).desc("settings-row-other-sources-max-height-desc"),
                        Pick::of(Find::Path(keys::sources::YOUTUBE_MAX_MINUTES)).desc("settings-row-other-sources-clip-length-desc"),
                        Pick::of(Find::Checks(&[keys::sources::UNSPLASH_SHOW_APPLY_BUTTON, keys::sources::PEXELS_SHOW_APPLY_BUTTON, keys::sources::YOUTUBE_SHOW_APPLY_BUTTON])).label("settings-row-other-sources-show-apply-buttons").desc("settings-row-other-sources-show-apply-buttons-desc"),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "automation",
        title: "settings-tab-automation",
        desc: "settings-cat-automation-desc",
        pages: &[
            Page {
                key: key::AUTOMATION_ROTATION_AND_SCHEDULE,
                title: "settings-page-automation-rotation-and-schedule",
                desc: "settings-page-automation-rotation-and-schedule-desc",
                say: "settings-page-automation-rotation-and-schedule-say",
                from: &[place::AUTOMATION],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-pool", &[
                        Pick::of(Find::Path(keys::general::RANDOM_ROTATE)).desc("settings-automation-rotation-desc"),
                        Pick::of(Find::Path(keys::general::RANDOM_INCLUDE_STATIC)).desc("settings-row-rotation-and-schedule-include-images-desc"),
                        Pick::of(Find::Path(keys::general::RANDOM_INCLUDE_VIDEO)).desc("settings-row-rotation-and-schedule-include-video-desc"),
                        Pick::of(Find::Path(keys::general::RANDOM_INCLUDE_WE)).desc("settings-row-rotation-and-schedule-include-wallpaper-engine-desc"),
                        Pick::of(Find::Path(keys::general::RANDOM_INCLUDE_FAVOURITES)).desc("settings-row-rotation-and-schedule-favourites-only-desc"),
                    ]),
                    Heading::of("settings-automation-timing", &[
                        Pick::of(Find::Path(keys::general::RANDOM_INTERVAL)).desc("settings-row-rotation-and-schedule-interval-desc"),
                        Pick::of(Find::Path(keys::general::RANDOM_NO_REPEAT)).desc("settings-row-rotation-and-schedule-no-repeats-desc"),
                    ]),
                    Heading::of("schedule-index-title", &[
                        Pick::of(Find::Path(keys::schedule::ENABLED)).desc("settings-row-rotation-and-schedule-enable-schedule-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::OpenScheduleEditor))).label("settings-schedule-editor-label").desc("settings-row-rotation-and-schedule-schedule-editor-desc"),
                    ]),
                ],
            },
            Page {
                key: key::AUTOMATION_LOCATION_AND_WEATHER,
                title: "settings-automation-location",
                desc: "settings-page-automation-location-and-weather-desc",
                say: "settings-page-automation-location-and-weather-say",
                from: &[place::AUTOMATION],
                pointer: None,
                groups: &[
                    Heading::of("settings-filter-location-label", &[
                        Pick::of(Find::Path(keys::general::LOCALE)).desc("settings-row-location-and-weather-location-desc"),
                        Pick::of(Find::Path(keys::schedule::LATITUDE)).label("settings-row-location-and-weather-latitude-and-longitude").desc("settings-row-location-and-weather-latitude-and-longitude-desc").with(&[keys::schedule::LONGITUDE]),
                        Pick::of(Find::Path(WEATHER_MODE_KEY)).label("settings-weather-card").desc("settings-row-location-and-weather-weather-changes-desc"),
                    ]),
                    Heading::of("schedule-kind-weather", &[
                        Pick::of(Find::Title(WEATHER_STATUS)),
                        Pick::of(Find::Fold(PLAYLISTS_FOLD, Opens::Menu, folds::playlists)).label("settings-row-weather-playlists").desc("settings-row-weather-playlists-desc"),
                        Pick::of(Find::Path(keys::weather::OUTDOORS_TRANSITION_SHADER)).desc("settings-row-location-and-weather-transition-type-desc"),
                        Pick::of(Find::Path(keys::weather::OUTDOORS_RETHEME)).desc("settings-row-location-and-weather-colour-retheming-desc"),
                        Pick::of(Find::Fold(TUNING_FOLD, Opens::Count, folds::tuning)).label("settings-row-weather-tuning").desc("settings-row-weather-tuning-desc"),
                        Pick::of(Find::Fold(REVIEW_FOLD, Opens::Button, folds::review)).label("settings-row-weather-review").desc("settings-row-weather-review-desc"),
                    ]),
                    Heading::of(PLAYLISTS_FOLD, &[
                        Pick::of(Find::Prefix(PLAYLISTS)),
                    ]).folded().noted(LOCATION),
                    Heading::of(TUNING_FOLD, &[
                        Pick::of(Find::Prefix(TUNING)),
                    ]).folded(),
                    Heading::of(REVIEW_FOLD, &[
                        Pick::of(Find::Rest(LOCATION, everything)),
                    ]).folded(),
                ],
            },
            Page {
                key: key::AUTOMATION_STARTUP,
                title: "settings-page-automation-startup",
                desc: "settings-page-automation-startup-desc",
                say: "settings-page-automation-startup-say",
                from: &[place::AUTOMATION],
                pointer: None,
                groups: &[
                    Heading::of("settings-group-startup", &[
                        Pick::of(Find::Path(keys::system::RESTORE_ON_STARTUP)),
                        Pick::of(Find::Path(keys::schedule::APPLY_ON_START)).label("settings-row-startup-apply-schedule-on-startup").desc("settings-row-startup-apply-schedule-on-startup-desc"),
                    ]),
                    Heading::of("settings-group-notifications", &[
                        Pick::of(Find::Path(keys::general::NOTIFY_ON_WALLPAPER_CHANGE)),
                    ]),
                ],
            },
            Page {
                key: key::AUTOMATION_AFTER_EACH_CHANGE,
                title: "settings-page-automation-after-each-change",
                desc: "settings-page-automation-after-each-change-desc",
                say: "settings-page-automation-after-each-change-say",
                from: &[place::AUTOMATION],
                pointer: None,
                groups: &[
                    Heading::of("settings-automation-commands-heading", &[
                        Pick::of(Find::Path(keys::system::PICK_ONLY_MODE)).desc("settings-row-after-each-change-disable-internal-wallpaper-application-desc"),
                        Pick::of(Find::Path(keys::system::POST_PROCESS_ON_RESTORE)).desc("settings-row-after-each-change-run-on-startup-restore-desc"),
                        Pick::of(Find::Fold(COMMANDS_FOLD, Opens::Text, folds::commands)).label(COMMANDS_FOLD).desc("settings-row-after-each-change-commands-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::AddPostCommand))).label("settings-postprocessing-add-label").desc("settings-automation-placeholders"),
                    ]),
                    Heading::of(COMMANDS_FOLD, &[
                        Pick::of(Find::Rest(COMMANDS, everything)),
                    ]).folded(),
                ],
            },
        ],
    },
    Category {
        key: "keybinds",
        title: "settings-place-keybinds",
        desc: "settings-cat-keybinds-desc",
        pages: &[
            Page {
                key: key::KEYBINDS_ALL_KEYS,
                title: "settings-page-keybinds-all-keys",
                desc: "settings-page-keybinds-all-keys-desc",
                say: "settings-page-keybinds-all-keys-say",
                from: &[place::KEYBINDS],
                pointer: None,
                groups: &[
                    Heading::of(KEYS_SHEET_TITLE, &[
                        Pick::of(Find::Rest(CONTROLS, sheet_row)),
                    ]).kept(KEYS_SHEET),
                ],
            },
            Page {
                key: key::KEYBINDS_SECOND_KEYS_AND_RESET,
                title: "settings-page-keybinds-second-keys-and-reset",
                desc: "settings-page-keybinds-second-keys-and-reset-desc",
                say: "settings-page-keybinds-second-keys-and-reset-say",
                from: &[place::KEYBINDS],
                pointer: None,
                groups: &[
                    Heading::of("settings-keybinds-navigation-card", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::SetNavKeys(_)))).label("settings-row-keybinds-second-nav").desc("settings-row-keybinds-second-nav-desc").menu(folds::second_nav),
                    ]),
                    Heading::of("settings-group-fixed-and-reset", &[
                        Pick::of(Find::Made(folds::conflicts)).label("settings-row-keybinds-conflicts").desc("settings-row-keybinds-conflicts-desc"),
                        Pick::of(Find::Made(folds::fixed)).label("settings-row-keybinds-fixed").desc("settings-row-keybinds-fixed-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ResetKeybinds))).label("settings-keybinds-reset-label").desc("settings-row-keybinds-reset-desc").caption("settings-row-keybinds-reset-action"),
                    ]),
                ],
            },
        ],
    },
    Category {
        key: "system",
        title: "settings-place-system",
        desc: "settings-cat-system-desc",
        pages: &[
            Page {
                key: key::SYSTEM_GENERAL,
                title: "browser-general",
                desc: "settings-page-system-general-desc",
                say: "settings-page-system-general-say",
                from: &[place::SYSTEM],
                pointer: None,
                groups: &[
                    Heading::of("settings-language-choice-label", &[
                        Pick::of(Find::Path(keys::general::LANGUAGE)),
                    ]),
                    Heading::of("colour-studio-role-base", &[
                        Pick::of(Find::Path(keys::general::SETTINGS_WALLPAPER)).desc("settings-row-general-wallpaper-in-settings-desc"),
                    ]),
                    Heading::of("settings-group-transfer", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ExportConfiguration))).label("settings-configuration-export-label").desc("settings-row-general-export-settings-desc"),
                        Pick::of(Find::Act(|id| matches!(id, ActionId::ImportConfiguration))).label("settings-configuration-import-label").desc("settings-row-general-import-settings-desc"),
                    ]),
                    Heading::of("settings-group-report", &[
                        Pick::of(Find::Act(|id| matches!(id, ActionId::GenerateBugReport))).label("settings-performance-bug-report-label").desc("settings-row-general-generate-bug-report-desc"),
                    ]),
                ],
            },
            Page {
                key: key::SYSTEM_PERFORMANCE,
                title: "settings-paper-performance-card",
                desc: "settings-page-system-performance-desc",
                say: "settings-page-system-performance-say",
                from: &[place::SYSTEM, place::WALLPAPERS, place::LIBRARY],
                pointer: Some(Pointer { title: "studio-card-previews", desc: "studio-card-previews-hint", opens: "settings-pointer-system-performance-opens", path: keys::selector::LIVE_PREVIEW }),
                groups: &[
                    Heading::of("studio-object-picker", &[
                        Pick::of(Find::Path(keys::general::MAX_FPS)).desc("settings-row-performance-max-fps-desc"),
                        Pick::of(Find::Path(keys::transition::PREVIEW)).label("settings-row-performance-show-transition-preview").desc("settings-row-performance-show-transition-preview-desc"),
                        Pick::of(Find::Path(keys::transition::PREVIEW_FPS)).desc("settings-row-performance-preview-frame-rate-desc"),
                        Pick::of(Find::Path(keys::performance::STILL_BLOCKS)),
                        Pick::of(Find::Path(keys::performance::STILL_SIZE)).reason(stills_off),
                    ]),
                    Heading::of("settings-group-troubleshooting", &[
                        Pick::of(Find::Path(keys::paper::SOFTWARE_VIDEO_DECODE)).desc("settings-row-performance-software-video-decoding-desc"),
                        Pick::of(Find::Path(keys::paper::LOAD_TIMEOUT_SECONDS)).desc("settings-row-performance-wallpaper-load-timeout-desc"),
                    ]),
                    Heading::of("settings-group-library-work", &[
                        Pick::of(Find::Path(keys::performance::MAX_THUMB_JOBS)).desc("settings-row-performance-max-concurrent-thumbnail-jobs-desc"),
                    ]),
                    Heading::of("settings-place-wallpapers", &[
                        Pick::of(Find::Path(keys::paper::IDLE_PAUSE_SECONDS)).desc("settings-row-performance-idle-pause-desc"),
                        Pick::of(Find::Path(keys::paper::PERFORMANCE_MODE)).desc("settings-row-performance-performance-mode-desc"),
                        Pick::of(Find::Path(keys::we_render::FPS)).label("settings-row-performance-scenes-fps-cap").desc("settings-row-performance-scenes-fps-cap-desc"),
                        Pick::of(Find::Path(keys::we_render::DISABLE_PARTICLES)).desc("settings-row-performance-disable-particles-desc"),
                        Pick::of(Find::Info(SCENE_RENDERER)).label("settings-performance-we-renderer-label").desc("settings-row-performance-wallpaper-engine-scene-renderer-desc"),
                    ]),
                ],
            },
            Page {
                key: key::SYSTEM_BATTERY,
                title: "settings-page-system-battery",
                desc: "settings-page-system-battery-desc",
                say: "settings-page-system-battery-say",
                from: &[place::SYSTEM],
                pointer: None,
                groups: &[
                    Heading::of("settings-performance-effective-reason-battery", &[
                        Pick::of(Find::Told(POWER, 0)),
                        Pick::of(Find::Path(keys::performance::BATTERY_SAVER)).desc("settings-row-battery-automatic-battery-saver-desc"),
                        Pick::of(Find::Path(keys::performance::BATTERY_FPS)).desc("settings-row-battery-on-battery-picker-fps-desc"),
                        Pick::of(Find::Path(keys::performance::BATTERY_VIDEO_IDLE_SECONDS)).desc("settings-row-battery-on-battery-video-idle-pause-desc"),
                        Pick::of(Find::Path(keys::performance::BATTERY_WALLPAPER_PERFORMANCE)).desc("settings-row-battery-wallpaper-performance-mode-on-battery-desc"),
                    ]).noted(POWER),
                ],
            },
            Page {
                key: key::SYSTEM_GRAPHICS_CARD,
                title: "settings-page-system-graphics-card",
                desc: "settings-page-system-graphics-card-desc",
                say: "settings-page-system-graphics-card-say",
                from: &[place::SYSTEM, place::WALLPAPERS],
                pointer: None,
                groups: &[
                    Heading::of("studio-object-picker", &[
                        Pick::of(Find::Path(keys::performance::GPU_PREFERENCE)).desc("settings-row-graphics-card-picker-gpu-desc"),
                    ]),
                    Heading::of("settings-group-wallpapers-and-preparation", &[
                        Pick::of(Find::Path(keys::performance::GPU_DEVICE)).desc("settings-row-graphics-card-wallpaper-gpu-desc"),
                        Pick::of(Find::Path(keys::drawing::DEVICE)).desc("settings-row-graphics-card-preparation-device-desc"),
                    ]),
                ],
            },
        ],
    },
];
