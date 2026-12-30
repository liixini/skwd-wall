use super::edit_id;
use super::model::Clause;

const TYPE: &str = "type";
const SORT: &str = "sort";
const COLOR: &str = "color";
const TASK: &str = "task";
const THEME_BACKEND: &str = "theme-backend";
const THEME_OPTION: &str = "theme-option";
const THEME_PIN: &str = "theme-pin";
pub(super) const CLAUSE: &str = "clause";
pub const FOLDER_MENU: &str = "folder-menu";
pub const BACKEND_MENU: &str = "backend-menu";

#[derive(Debug, Clone)]
pub enum BarAction {
    SetType { key: &'static str, next: String },
    Sort(String),
    Orient(String),
    Resolution(String),
    Favs,
    Color(i64),
    FolderToggle,
    ShowHidden,
    Settings,
    Stash,
    Download,
    Playlists,
    ColourStudio,
    Widgets,
    Random,
    TagCloud,
    ThemePanel,
    Audio,
    AudioPanel,
    TaskControl { id: String, action: crate::contracts::daemon::TaskControl },
    ThemeBackendToggle,
    ThemeOpt(&'static str, &'static str),
    ThemePinSettings,
    Clause(Clause),
}

impl BarAction {
    pub const fn function(&self) -> &'static str {
        match self {
            Self::SetType { .. } => TYPE,
            Self::Sort(_) => SORT,
            Self::Orient(_) => edit_id::ORIENT,
            Self::Resolution(_) => edit_id::RESOLUTION,
            Self::Favs => edit_id::FAVOURITES,
            Self::Color(_) => COLOR,
            Self::FolderToggle | Self::Clause(Clause::Folder) => edit_id::FOLDER,
            Self::ShowHidden => edit_id::HIDDEN,
            Self::Settings => edit_id::SETTINGS,
            Self::Stash => edit_id::STASH,
            Self::Download => edit_id::DOWNLOAD,
            Self::Playlists => edit_id::PLAYLISTS,
            Self::ColourStudio => edit_id::COLOUR_STUDIO,
            Self::Widgets => edit_id::WIDGETS,
            Self::Random => edit_id::RANDOM,
            Self::TagCloud => edit_id::TAGCLOUD,
            Self::ThemePanel => edit_id::THEME,
            Self::Audio => edit_id::AUDIO,
            Self::AudioPanel => edit_id::AUDIO_PANEL,
            Self::TaskControl { .. } => TASK,
            Self::ThemeBackendToggle => THEME_BACKEND,
            Self::ThemeOpt(..) => THEME_OPTION,
            Self::ThemePinSettings => THEME_PIN,
            Self::Clause(_) => CLAUSE,
        }
    }
}

#[derive(Debug, Clone)]
pub enum BarIntent {
    Hover(Option<usize>, Option<usize>),
    Activate(BarAction),
    Choose(BarAction),
    Press(usize, BarAction),
    SelectFolder(String),
    ToggleFolderMenu,
    Theme(crate::frontend::theme_designer::ThemeMsg),
    ScrollFolderMenu(f32),
    StepVolume(i32),
}
