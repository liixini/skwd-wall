use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use super::layout::Hit;
use crate::contracts::rendering::RendererSnapshot;
use crate::contracts::settings::{drawing, transitions};

#[derive(Debug, Clone, Copy)]
pub struct Chrome {
    pub view: u8,
    pub cx: f32,
    pub cy: f32,
    pub hw: f32,
    pub hh: f32,
    pub skew: f32,
    pub edge_tilt: f32,
    pub kind: u8,
    pub has_video: bool,
    pub favourite: bool,
    pub hidden: bool,
    pub radius: f32,
    pub opacity: f32,
}

#[derive(Debug, Default, Clone)]
pub struct RenderSnapshot {
    pub(crate) renderer: Arc<RendererSnapshot>,
    pub hits: Vec<Hit>,
    pub chrome: Vec<Chrome>,
    pub placeholders: bool,
    pub back: Option<BackPanel>,
    pub overlay: bool,
}

impl Deref for RenderSnapshot {
    type Target = RendererSnapshot;

    fn deref(&self) -> &Self::Target {
        &self.renderer
    }
}

impl DerefMut for RenderSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.renderer)
    }
}

#[derive(Debug, Default, Clone)]
pub struct BackPanel {
    pub cx: f32,
    pub cy: f32,
    pub hw: f32,
    pub hh: f32,
    pub skew: f32,
    pub edge_tilt: f32,
    pub corners: super::layout::CardCorners,
    pub progress: f32,
    pub unfurled: Option<[f32; 4]>,
    pub layout: Option<Arc<crate::frontend::ui::BackLayout>>,
    pub coordinated_flip: bool,
    pub embedded: bool,
    pub animate_flip_shader: bool,
    pub animate_flip_back: bool,
    pub title: Arc<str>,
    pub kind_label: &'static str,
    pub fields: Arc<[(String, String)]>,
    pub tags: Arc<[String]>,
    pub favourite: bool,
    pub fav_fill: f32,
    pub hidden: bool,
    pub add_open: f32,
    pub chip_pop: f32,
    pub pop_idx: i32,
    pub static_img: bool,
    pub transition: Option<CardTransition>,
    pub text: Option<Arc<CardText>>,
    pub prepare: Option<CardPrepare>,
    pub overview_available: bool,
    pub scene_properties: bool,
    pub reset_thumbnail: bool,
    pub revealable: bool,
    pub picture_behind: bool,
    pub removal: RemovalAction,
    pub locale: &'static str,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct CardText {
    pub saved: Option<String>,
    pub default: String,
    pub editing: bool,
}

impl CardText {
    pub fn shown(&self) -> &str {
        self.saved.as_deref().unwrap_or(&self.default)
    }

    pub fn label() -> &'static str {
        crate::i18n::tr(TRANSITION_TEXT_LABEL)
    }
}

#[derive(Clone, Copy)]
pub enum Planned<'a> {
    Waiting,
    Failed,
    Ready(&'a transitions::Plan),
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardTransition {
    #[default]
    Checking,
    Default,
    Pinned(String),
    Preparing,
    Paused,
}

impl CardTransition {
    pub const STATES: [Self; 4] = [Self::Checking, Self::Default, Self::Preparing, Self::Paused];

    pub fn label(&self) -> String {
        let key = match self {
            Self::Pinned(transition) => {
                return crate::frontend::settings::transition_name(transition);
            }
            Self::Checking => TRANSITION_CHECKING_LABEL,
            Self::Default => TRANSITION_LABEL,
            Self::Preparing => TRANSITION_PREPARING_LABEL,
            Self::Paused => TRANSITION_PAUSED_LABEL,
        };
        crate::i18n::tr(key).to_string()
    }

    pub fn enabled(&self) -> bool {
        matches!(self, Self::Default | Self::Pinned(_))
    }

    pub fn read(plan: Planned<'_>, status: Option<&drawing::Status>) -> Self {
        if let Some(status) = status {
            if status.phase == drawing::Phase::Checking {
                return Self::Checking;
            }
            if status.active_key == status.key {
                match status.phase {
                    drawing::Phase::Preparing => return Self::Preparing,
                    drawing::Phase::Paused => return Self::Paused,
                    _ => {}
                }
            }
        }
        match plan {
            Planned::Waiting => Self::Checking,
            Planned::Failed => Self::Default,
            Planned::Ready(plan) => plan.pin.clone().map_or(Self::Default, Self::Pinned),
        }
    }

    pub fn pin(&self) -> Option<&str> {
        match self {
            Self::Pinned(transition) => Some(transition),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardPrepare {
    #[default]
    Checking,
    Unprepared,
    Preparing,
    Paused,
    Drawing,
    SubjectFirst,
    DrawingOnly,
    SubjectFirstOnly,
    Prepared,
}

impl CardPrepare {
    pub const STATES: [Self; 9] = [
        Self::Checking,
        Self::Unprepared,
        Self::Preparing,
        Self::Paused,
        Self::Drawing,
        Self::SubjectFirst,
        Self::DrawingOnly,
        Self::SubjectFirstOnly,
        Self::Prepared,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            Self::Checking => TRANSITION_CHECKING_LABEL,
            Self::Unprepared => PREPARE_LABEL,
            Self::Preparing => PREPARING_LABEL,
            Self::Paused => TRANSITION_PAUSED_LABEL,
            Self::Drawing | Self::DrawingOnly => DRAWING_READY_LABEL,
            Self::SubjectFirst | Self::SubjectFirstOnly => SUBJECT_FIRST_READY_LABEL,
            Self::Prepared => PREPARED_LABEL,
        })
    }

    pub fn enabled(self) -> bool {
        matches!(self, Self::Unprepared | Self::Drawing | Self::SubjectFirst)
    }

    pub fn read(status: Option<&drawing::Status>) -> Self {
        let Some(status) = status else {
            return Self::Checking;
        };
        match status.phase {
            drawing::Phase::Checking => return Self::Checking,
            drawing::Phase::Preparing if status.active_key == status.key => return Self::Preparing,
            drawing::Phase::Paused if status.active_key == status.key => return Self::Paused,
            _ => {}
        }
        let wanted = drawing::Outputs::ALL.without(status.exclude);
        match (status.prepared, status.analysed) {
            (true, true) => Self::Prepared,
            (false, false) => Self::Unprepared,
            (true, false) if wanted.analysis => Self::Drawing,
            (true, false) => Self::DrawingOnly,
            (false, true) if wanted.drawing => Self::SubjectFirst,
            (false, true) => Self::SubjectFirstOnly,
        }
    }
}

const PREPARE_LABEL: &str = "card-back-prepare";
const PREPARING_LABEL: &str = "card-back-preparing";
const PREPARED_LABEL: &str = "card-back-prepared";
const DRAWING_READY_LABEL: &str = "card-back-drawing-ready";
const SUBJECT_FIRST_READY_LABEL: &str = "card-back-subject-first-ready";
const TRANSITION_CHECKING_LABEL: &str = "card-back-drawing-checking";
const TRANSITION_LABEL: &str = "card-back-transition";
const TRANSITION_TEXT_LABEL: &str = "card-back-transition-text";
const TRANSITION_PREPARING_LABEL: &str = "card-back-drawing";
const TRANSITION_PAUSED_LABEL: &str = "card-back-drawing-paused";

const STEAM_STATUS_UNKNOWN_LABEL: &str = "card-back-steam-status-unknown";
const UNSUBSCRIBE_NO_CLIENT_LABEL: &str = "card-back-unsubscribe-no-client";
const UNSUBSCRIBE_NO_CLIENT_TOAST: &str = "status-unsubscribe-no-client";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsubscribeBlock {
    Client,
    Unknown,
}

impl UnsubscribeBlock {
    fn label_key(self) -> &'static str {
        match self {
            Self::Client => UNSUBSCRIBE_NO_CLIENT_LABEL,
            Self::Unknown => STEAM_STATUS_UNKNOWN_LABEL,
        }
    }

    pub fn toast_key(self) -> &'static str {
        match self {
            Self::Client => UNSUBSCRIBE_NO_CLIENT_TOAST,
            Self::Unknown => STEAM_STATUS_UNKNOWN_LABEL,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RemovalAction {
    #[default]
    Delete,
    Unsubscribe,
    UnsubscribeBlocked(UnsubscribeBlock),
    SteamStatusUnknown,
    Deleting,
    Unsubscribing,
}

impl RemovalAction {
    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            Self::Delete => "card-back-delete",
            Self::Unsubscribe => "card-back-unsubscribe",
            Self::SteamStatusUnknown => STEAM_STATUS_UNKNOWN_LABEL,
            Self::Deleting => "card-back-deleting",
            Self::Unsubscribing => "card-back-unsubscribing",
            Self::UnsubscribeBlocked(block) => block.label_key(),
        })
    }

    pub fn enabled(self) -> bool {
        !matches!(
            self,
            Self::UnsubscribeBlocked(_)
                | Self::SteamStatusUnknown
                | Self::Deleting
                | Self::Unsubscribing
        )
    }
}

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;
