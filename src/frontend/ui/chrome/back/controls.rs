use super::layout::{BackLayout, TOGGLE_GAP, TOGGLE_INSET};

type Rect = (f32, f32, f32, f32);

const FAVOURITE: &str = "favourite";
const HIDE: &str = "hide";
const TAG: &str = "tag";
const TAG_OVERFLOW: &str = "tag-overflow";
const ADD_TAG: &str = "add-tag";
const PLAYLIST: &str = "playlist";
const EFFECTS: &str = "effects";
const TRANSITION: &str = "transition";
const TRANSITION_TEXT: &str = "transition-text";
const PREPARE: &str = "prepare";
const RESET_THUMBNAIL: &str = "reset-thumbnail";
const REVEAL: &str = "reveal";
const COPY_IMAGE: &str = "copy-image";
const COPY_PATH: &str = "copy-path";
const SCENE_PROPERTIES: &str = "scene-properties";
const OVERVIEW: &str = "overview";
const DELETE: &str = "delete";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackControl {
    Favourite,
    Hide,
    Tag(usize),
    TagOverflow,
    AddTag,
    Playlist,
    Effects,
    Transition,
    TransitionText,
    Prepare,
    ResetThumbnail,
    Reveal,
    CopyImage,
    CopyPath,
    SceneProperties,
    Overview,
    Delete,
}

impl BackControl {
    pub const ALL: [Self; 17] = [
        Self::Favourite,
        Self::Hide,
        Self::Tag(0),
        Self::TagOverflow,
        Self::AddTag,
        Self::Playlist,
        Self::Effects,
        Self::Transition,
        Self::TransitionText,
        Self::Prepare,
        Self::ResetThumbnail,
        Self::Reveal,
        Self::CopyImage,
        Self::CopyPath,
        Self::SceneProperties,
        Self::Overview,
        Self::Delete,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Favourite => FAVOURITE,
            Self::Hide => HIDE,
            Self::Tag(_) => TAG,
            Self::TagOverflow => TAG_OVERFLOW,
            Self::AddTag => ADD_TAG,
            Self::Playlist => PLAYLIST,
            Self::Effects => EFFECTS,
            Self::Transition => TRANSITION,
            Self::TransitionText => TRANSITION_TEXT,
            Self::Prepare => PREPARE,
            Self::ResetThumbnail => RESET_THUMBNAIL,
            Self::Reveal => REVEAL,
            Self::CopyImage => COPY_IMAGE,
            Self::CopyPath => COPY_PATH,
            Self::SceneProperties => SCENE_PROPERTIES,
            Self::Overview => OVERVIEW,
            Self::Delete => DELETE,
        }
    }
}

impl BackLayout {
    fn toggle(&self, (cx, cy, _): (f32, f32, f32)) -> Rect {
        let half = (self.masthead.3 - self.px(TOGGLE_INSET)) * 0.5 + self.px(TOGGLE_GAP) * 0.5;
        (cx - half, cy - half, half * 2.0, half * 2.0)
    }

    pub fn controls(&self) -> Vec<(BackControl, Rect)> {
        let actions = &self.actions;
        let mut controls = vec![
            (BackControl::Favourite, self.toggle(self.fav)),
            (BackControl::Hide, self.toggle(self.hide)),
        ];
        controls
            .extend(self.tags.iter().enumerate().map(|(idx, rect)| (BackControl::Tag(idx), *rect)));
        controls.extend(
            self.tag_overflow
                .map(|rect| (BackControl::TagOverflow, (rect.0, rect.1, rect.2, rect.3))),
        );
        controls.push((BackControl::AddTag, self.add));
        controls.push((BackControl::Playlist, actions.playlist));
        let optional = [
            (BackControl::Effects, actions.effects),
            (BackControl::Transition, actions.transition),
            (BackControl::TransitionText, actions.text),
            (BackControl::Prepare, actions.prepare),
            (BackControl::ResetThumbnail, actions.reset_thumbnail),
            (BackControl::Reveal, actions.reveal),
            (BackControl::CopyImage, actions.copy_image),
            (BackControl::CopyPath, actions.copy_path),
            (BackControl::SceneProperties, actions.scene_properties),
            (BackControl::Overview, actions.overview),
        ];
        controls.extend(optional.into_iter().filter_map(|(control, rect)| Some((control, rect?))));
        controls.push((BackControl::Delete, actions.delete));
        controls
    }
}
