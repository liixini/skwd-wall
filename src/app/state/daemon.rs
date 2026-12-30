use std::collections::HashMap;

use serde_json::Value;

use crate::contracts::browser::Source;
use crate::infrastructure::ipc::DaemonClient;

use super::TaskUiState;

#[derive(Debug, Default)]
pub(crate) struct Refetch {
    pub(crate) coverage: bool,
    pub(crate) plan: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct KeyedPlan {
    pub(crate) key: String,
    pub(crate) plan: Option<wall_proto::transitions::Plan>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Pending {
    Write,
    PlaybackProcesses,
    WidgetScene,
    CurrentTheme {
        load: bool,
    },
    List,
    ThemeBackends,
    AppThemes,
    AppThemeSet,
    LockScreenSet {
        target: wall_proto::LockScreenTarget,
        enabled: bool,
        sddm_theme: Option<String>,
    },
    TransitionPin {
        key: String,
        transition: Option<String>,
    },
    TransitionText,
    EffectThemes,
    Diag,
    BugReport,
    RandomDealt,
    PlList,
    PlMembers,
    PlWrite,
    PlRestoreList,
    PlRestoreMembers {
        id: i64,
        name: String,
    },
    PlOutputs,
    CardPickerList,
    CardPickerMembers,
    CardPickerCreate,
    BrowserSearch {
        source: Source,
        append: bool,
        generation: u64,
    },
    BrowserCollections {
        source: Source,
    },
    BrowserDownload {
        source: Source,
        id: String,
    },
    BrowserPreview {
        source: Source,
        id: String,
        url: String,
    },
    BrowserDetails {
        source: Source,
        id: String,
    },
    EffectsPreview {
        source: String,
        cache_key: String,
    },
    EffectsCommit {
        apply: bool,
    },
    CropCopy {
        editor: iced::advanced::image::Id,
    },
    Outputs,
    ArrangeOutputs,
    Activities,
    ActivityOutputs {
        activity: String,
        generation: u64,
    },
    ActivityApply {
        token: String,
    },
    Apply {
        token: String,
    },
    LighthouseApply {
        token: String,
    },
    LighthouseMirror,
    DemoOutputs,
    AudioOutputs,
    AudioPause,
    ForgetMonitor,
    ThemePreview {
        card: usize,
        backend: String,
    },
    ThemePreviews {
        backend: String,
    },
    TaskList,
    Status,
    Weather,
    WeatherCandidates {
        category: String,
        query: String,
        generation: u64,
    },
    WeatherAction,
    DrawingStatus,
    DrawingAction,
    DrawingCoverage,
    TransitionPlan {
        key: String,
    },
    TransitionPair {
        generation: u64,
    },
    WeatherPlaylists,
    SceneProperties {
        we_id: String,
        revision: u64,
        writes: Vec<String>,
    },
    ScenePresets {
        we_id: String,
    },
    ResetThumbnail {
        key: String,
    },
    RemoveWallpaper {
        key: String,
        unsubscribe: bool,
    },
    Studio {
        key: String,
        area: Option<skwd_palette::studio::Area>,
        schemes: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LibraryLoad {
    Loading,
    Ready,
    Failed(String),
}

pub(crate) struct DaemonState {
    pub(crate) app_themes: Option<crate::contracts::daemon::AppThemesResult>,
    pub(crate) app_theme_write: Option<crate::contracts::daemon::AppThemeTarget>,
    pub(crate) app_theme_queue: Vec<crate::contracts::daemon::AppThemeTarget>,
    pub(crate) weather: Option<crate::contracts::daemon::WeatherStatus>,
    pub(crate) drawing: Option<wall_proto::drawing::Status>,
    pub(crate) coverage: Option<crate::frontend::settings::Counted>,
    pub(crate) plan: Option<KeyedPlan>,
    pub(crate) again: Refetch,
    pub(crate) weather_playlists: Vec<crate::contracts::playlists::Playlist>,
    pub(crate) playback: crate::contracts::daemon::PlaybackStatus,
    pub(crate) client: DaemonClient,
    pub(crate) pending: HashMap<u64, Pending>,
    pub(crate) unsent: Vec<Pending>,
    pub(crate) connected: bool,
    pub(crate) ever_connected: bool,
    pub(crate) library_load: LibraryLoad,
    pub(crate) diagnostic: String,
    pub(crate) effect_definitions: Vec<crate::domain::effects::EffectDefinition>,
    pub(crate) last_wallpaper: Option<Value>,
    pub(crate) current_wallpaper_art: Option<String>,
    pub(crate) output_wallpaper_art: HashMap<String, crate::frontend::settings::Art>,
    pub(crate) effect_themes: Vec<String>,
    pub(crate) output_names: Vec<String>,
    pub(crate) output_statuses: Vec<crate::contracts::daemon::OutputStatus>,
    pub(crate) steam_helper_available: Option<bool>,
    pub(crate) steam_client_available: Option<bool>,
    pub(crate) steam_refresh_needed: bool,
    pub(crate) library_watch: Option<crate::contracts::daemon::LibraryWatchStatus>,
    pub(crate) tasks: TaskUiState,
    pub(crate) activity_applies: HashMap<u64, ActivityApplyBatch>,
    pub(crate) activity_requests: HashMap<String, ActivityApplyRequest>,
    pub(crate) next_activity_apply: u64,
}

pub(crate) struct ActivityApplyBatch {
    pub(crate) activity: String,
    pub(crate) name: String,
    pub(crate) pending: usize,
    pub(crate) failed: bool,
    pub(crate) visible: bool,
    pub(crate) lacks_assets: bool,
}

pub(crate) struct ActivityApplyRequest {
    pub(crate) batch: u64,
    pub(crate) id: u64,
    pub(crate) output: String,
}

impl Pending {
    pub(crate) fn apply_token(&self) -> Option<&str> {
        match self {
            Self::Apply { token } | Self::LighthouseApply { token } => Some(token),
            _ => None,
        }
    }

    pub(crate) fn unsent(self) -> Option<Self> {
        match self {
            Self::List
            | Self::Status
            | Self::Outputs
            | Self::AudioOutputs
            | Self::PlOutputs
            | Self::DemoOutputs
            | Self::ArrangeOutputs
            | Self::DrawingStatus
            | Self::EffectThemes
            | Self::ThemeBackends
            | Self::AppThemes
            | Self::Diag
            | Self::TaskList
            | Self::Weather
            | Self::WeatherPlaylists
            | Self::WeatherCandidates { .. }
            | Self::ThemePreview { .. }
            | Self::ThemePreviews { .. }
            | Self::TransitionPair { .. }
            | Self::PlList
            | Self::PlMembers
            | Self::PlRestoreList
            | Self::PlRestoreMembers { .. }
            | Self::CardPickerList
            | Self::CardPickerMembers
            | Self::BrowserCollections { .. }
            | Self::LighthouseMirror
            | Self::ActivityApply { .. } => None,
            Self::Write | Self::PlaybackProcesses | Self::RandomDealt | Self::BugReport => {
                Some(Self::Write)
            }
            Self::WidgetScene
            | Self::CurrentTheme { .. }
            | Self::AppThemeSet
            | Self::LockScreenSet { .. }
            | Self::TransitionPin { .. }
            | Self::TransitionText
            | Self::TransitionPlan { .. }
            | Self::PlWrite
            | Self::CardPickerCreate
            | Self::BrowserSearch { .. }
            | Self::BrowserDownload { .. }
            | Self::BrowserPreview { .. }
            | Self::BrowserDetails { .. }
            | Self::EffectsPreview { .. }
            | Self::EffectsCommit { .. }
            | Self::CropCopy { .. }
            | Self::Activities
            | Self::ActivityOutputs { .. }
            | Self::Apply { .. }
            | Self::LighthouseApply { .. }
            | Self::AudioPause
            | Self::ForgetMonitor
            | Self::WeatherAction
            | Self::DrawingAction
            | Self::DrawingCoverage
            | Self::SceneProperties { .. }
            | Self::ScenePresets { .. }
            | Self::ResetThumbnail { .. }
            | Self::RemoveWallpaper { .. }
            | Self::Studio { .. } => Some(self),
        }
    }
}

impl DaemonState {
    pub(crate) fn new(client: DaemonClient) -> Self {
        Self {
            app_themes: None,
            app_theme_write: None,
            app_theme_queue: Vec::new(),
            weather: None,
            drawing: None,
            coverage: None,
            plan: None,
            again: Refetch::default(),
            weather_playlists: Vec::new(),
            playback: crate::contracts::daemon::PlaybackStatus::default(),
            client,
            pending: HashMap::new(),
            unsent: Vec::new(),
            connected: false,
            ever_connected: false,
            library_load: LibraryLoad::Loading,
            diagnostic: String::from("walld: connecting..."),
            effect_definitions: Vec::new(),
            last_wallpaper: None,
            current_wallpaper_art: None,
            output_wallpaper_art: HashMap::new(),
            effect_themes: Vec::new(),
            output_names: Vec::new(),
            output_statuses: Vec::new(),
            steam_helper_available: None,
            steam_client_available: None,
            steam_refresh_needed: false,
            library_watch: None,
            tasks: TaskUiState::default(),
            activity_applies: HashMap::new(),
            activity_requests: HashMap::new(),
            next_activity_apply: 0,
        }
    }
}
