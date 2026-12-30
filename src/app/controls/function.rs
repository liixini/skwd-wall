use std::borrow::Cow;

use serde::Serialize;

use crate::app::overlay::Overlay;
use crate::domain::input::InputAction;
use crate::infrastructure::handoff::Handoff;

const SURFACE_KEY: &str = "key";
const SURFACE_BAR: &str = "bar";
const SURFACE_CARD: &str = "card";
const SURFACE_SETTINGS: &str = "settings";
const SURFACE_ARRANGE: &str = "arrange";
const SURFACE_COLOUR_STUDIO: &str = "colour-studio";
const SURFACE_STRAND: &str = "strand";
const SURFACE_SCHEDULE: &str = "schedule";
const SURFACE_PLAYLISTS: &str = "playlists";
const SURFACE_CARD_PICKER: &str = "card-picker";
const SURFACE_TRANSITION_CHOOSER: &str = "transition-chooser";
const SURFACE_TAG_EDITOR: &str = "tag-editor";
const SURFACE_TAG_CLOUD: &str = "tag-cloud";
const SURFACE_THEME_DESIGNER: &str = "theme-designer";
const SURFACE_THEME_AUDITION: &str = "theme-audition";
const SURFACE_MIXER: &str = "mixer";
const SURFACE_WORKSHOP: &str = "workshop";
const SURFACE_EFFECTS: &str = "effects";
const SURFACE_DISPLAYS: &str = "displays";
const SURFACE_SCENE_PROPERTIES: &str = "scene-properties";
const SURFACE_HELP: &str = "help";

const EFFECT_OPENS: &str = "opens";
const EFFECT_WIDGETS: &str = "widgets";
const EFFECT_ARRANGE: &str = "arrange";
const EFFECT_DAEMON: &str = "daemon";
const EFFECT_FILTER: &str = "filter";
const EFFECT_SELECTION: &str = "selection";
const EFFECT_CONFIG: &str = "config";
const EFFECT_SETTING: &str = "setting";
const EFFECT_FILTER_BAR: &str = "filter_bar";
const EFFECT_PEEK: &str = "peek";
const EFFECT_STASH: &str = "stash";
const EFFECT_HANDOFF: &str = "handoff";
const EFFECT_FIELD: &str = "field";
const EFFECT_ARMS: &str = "arms";
const EFFECT_CHOICE: &str = "choice";
const EFFECT_SOURCE: &str = "source";
const EFFECT_SEARCH: &str = "search";
const EFFECT_PANEL: &str = "panel";
const EFFECT_DOWNLOAD: &str = "download";
const EFFECT_OBTAIN: &str = "obtain";
const EFFECT_UNKNOWN: &str = "unknown";

const FILTER_COLOUR: &str = "colour";
const FILTER_KIND: &str = "type";
const FILTER_FOLDER: &str = "folder";
const FILTER_HIDDEN: &str = "hidden";
const FILTER_FAVOURITES: &str = "favourites";
const FILTER_SORT: &str = "sort";
const FILTER_ORIENTATION: &str = "orientation";
const FILTER_RESOLUTION: &str = "resolution";

const FIELD_EXPANDED: &str = "expanded";
const FIELD_SECTION: &str = "section";
const FIELD_TAB: &str = "tab";
const FIELD_KEYS_LIT: &str = "keys-lit";
const FIELD_KEY_MOVE: &str = "key-move";
const FIELD_PROFILE: &str = "profile";
const FIELD_SEMANTIC_IMPORT: &str = "semantic-import";
const FIELD_WEATHER_REVIEW: &str = "weather-review";
const FIELD_SDDM: &str = "sddm";
const FIELD_FOLDER_UNDO: &str = "folder-undo";
const FIELD_MODAL: &str = "modal";
const FIELD_LAYOUT: &str = "layout";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Surface {
    Key,
    Bar,
    Card,
    Settings,
    Arrange,
    ColourStudio,
    Strand,
    Schedule,
    Playlists,
    CardPicker,
    TransitionChooser,
    TagEditor,
    TagCloud,
    ThemeDesigner,
    ThemeAudition,
    Mixer,
    Workshop,
    Effects,
    Displays,
    SceneProperties,
    Help,
}

impl Surface {
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Key => SURFACE_KEY,
            Self::Bar => SURFACE_BAR,
            Self::Card => SURFACE_CARD,
            Self::Settings => SURFACE_SETTINGS,
            Self::Arrange => SURFACE_ARRANGE,
            Self::ColourStudio => SURFACE_COLOUR_STUDIO,
            Self::Strand => SURFACE_STRAND,
            Self::Schedule => SURFACE_SCHEDULE,
            Self::Playlists => SURFACE_PLAYLISTS,
            Self::CardPicker => SURFACE_CARD_PICKER,
            Self::TransitionChooser => SURFACE_TRANSITION_CHOOSER,
            Self::TagEditor => SURFACE_TAG_EDITOR,
            Self::TagCloud => SURFACE_TAG_CLOUD,
            Self::ThemeDesigner => SURFACE_THEME_DESIGNER,
            Self::ThemeAudition => SURFACE_THEME_AUDITION,
            Self::Mixer => SURFACE_MIXER,
            Self::Workshop => SURFACE_WORKSHOP,
            Self::Effects => SURFACE_EFFECTS,
            Self::Displays => SURFACE_DISPLAYS,
            Self::SceneProperties => SURFACE_SCENE_PROPERTIES,
            Self::Help => SURFACE_HELP,
        }
    }

    pub(crate) fn id(self, name: &str) -> String {
        format!("{}.{name}", self.key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trigger {
    Key(InputAction),
    Press,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filter {
    Colour,
    Kind,
    Folder,
    Hidden,
    Favourites,
    Sort,
    Orientation,
    Resolution,
}

impl Filter {
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Colour => FILTER_COLOUR,
            Self::Kind => FILTER_KIND,
            Self::Folder => FILTER_FOLDER,
            Self::Hidden => FILTER_HIDDEN,
            Self::Favourites => FILTER_FAVOURITES,
            Self::Sort => FILTER_SORT,
            Self::Orientation => FILTER_ORIENTATION,
            Self::Resolution => FILTER_RESOLUTION,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Expanded,
    Section,
    Tab,
    KeysLit,
    KeyMove,
    Profile,
    SemanticImport,
    WeatherReview,
    Sddm,
    FolderUndo,
    Modal,
    Layout,
}

impl Field {
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Expanded => FIELD_EXPANDED,
            Self::Section => FIELD_SECTION,
            Self::Tab => FIELD_TAB,
            Self::KeysLit => FIELD_KEYS_LIT,
            Self::KeyMove => FIELD_KEY_MOVE,
            Self::Profile => FIELD_PROFILE,
            Self::SemanticImport => FIELD_SEMANTIC_IMPORT,
            Self::WeatherReview => FIELD_WEATHER_REVIEW,
            Self::Sddm => FIELD_SDDM,
            Self::FolderUndo => FIELD_FOLDER_UNDO,
            Self::Modal => FIELD_MODAL,
            Self::Layout => FIELD_LAYOUT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    Opens(Overlay),
    Widgets,
    Arrange,
    Daemon(&'static str),
    Filter(Filter),
    Selection,
    Config(Cow<'static, str>),
    Setting(String),
    FilterBar,
    Peek,
    Stash,
    Handoff(Handoff),
    Field(Field),
    Arms(String),
    Choice(String),
    Source,
    Search,
    Panel,
    Download,
    Obtain,
    Unknown,
}

impl Effect {
    pub(crate) const fn kind(&self) -> &'static str {
        match self {
            Self::Opens(_) => EFFECT_OPENS,
            Self::Widgets => EFFECT_WIDGETS,
            Self::Arrange => EFFECT_ARRANGE,
            Self::Daemon(_) => EFFECT_DAEMON,
            Self::Filter(_) => EFFECT_FILTER,
            Self::Selection => EFFECT_SELECTION,
            Self::Config(_) => EFFECT_CONFIG,
            Self::Setting(_) => EFFECT_SETTING,
            Self::FilterBar => EFFECT_FILTER_BAR,
            Self::Peek => EFFECT_PEEK,
            Self::Stash => EFFECT_STASH,
            Self::Handoff(_) => EFFECT_HANDOFF,
            Self::Field(_) => EFFECT_FIELD,
            Self::Arms(_) => EFFECT_ARMS,
            Self::Choice(_) => EFFECT_CHOICE,
            Self::Source => EFFECT_SOURCE,
            Self::Search => EFFECT_SEARCH,
            Self::Panel => EFFECT_PANEL,
            Self::Download => EFFECT_DOWNLOAD,
            Self::Obtain => EFFECT_OBTAIN,
            Self::Unknown => EFFECT_UNKNOWN,
        }
    }

    pub(crate) fn target(&self) -> Option<String> {
        match self {
            Self::Opens(overlay) => Some(format!("{overlay:?}")),
            Self::Daemon(method) => Some((*method).to_owned()),
            Self::Config(path) => Some(path.to_string()),
            Self::Setting(path) | Self::Choice(path) | Self::Arms(path) => Some(path.clone()),
            Self::Handoff(handoff) => Some(handoff.key().to_owned()),
            Self::Field(field) => Some(field.key().to_owned()),
            Self::Filter(filter) => Some(filter.key().to_owned()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Gap {
    Unbound,
    SingleChoice,
    NestedScroll,
    Conditional,
    PageRenderer,
    Repeated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Proof {
    Swept,
    SweptGpu,
    Unpressed(Gap),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) id: String,
    pub(crate) surface: Surface,
    pub(crate) trigger: Trigger,
    pub(crate) live: Option<String>,
    pub(crate) effect: Effect,
    pub(crate) proof: Proof,
}

#[derive(Serialize)]
struct TriggerView<'a> {
    kind: &'static str,
    binding: Option<&'static str>,
    live: Option<&'a str>,
}

#[derive(Serialize)]
struct EffectView {
    kind: &'static str,
    target: Option<String>,
}

#[derive(Serialize)]
struct ProofView {
    status: &'static str,
    reason: Option<Gap>,
}

#[derive(Serialize)]
struct FunctionView<'a> {
    id: &'a str,
    surface: &'static str,
    trigger: TriggerView<'a>,
    effect: EffectView,
    proof: ProofView,
}

const TRIGGER_KEY: &str = "key";
const TRIGGER_PRESS: &str = "press";
const PROOF_SWEPT: &str = "swept";
const PROOF_SWEPT_GPU: &str = "swept-gpu";
const PROOF_UNPRESSED: &str = "unpressed";

impl Serialize for Function {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let trigger = match self.trigger {
            Trigger::Key(action) => TriggerView {
                kind: TRIGGER_KEY,
                binding: Some(action.default_binding()),
                live: self.live.as_deref(),
            },
            Trigger::Press => TriggerView { kind: TRIGGER_PRESS, binding: None, live: None },
        };
        let proof = match self.proof {
            Proof::Swept => ProofView { status: PROOF_SWEPT, reason: None },
            Proof::SweptGpu => ProofView { status: PROOF_SWEPT_GPU, reason: None },
            Proof::Unpressed(gap) => ProofView { status: PROOF_UNPRESSED, reason: Some(gap) },
        };
        FunctionView {
            id: &self.id,
            surface: self.surface.key(),
            trigger,
            effect: EffectView { kind: self.effect.kind(), target: self.effect.target() },
            proof,
        }
        .serialize(serializer)
    }
}
