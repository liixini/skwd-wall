use super::studio::StudioMsg;
use crate::domain::strand::Rect;
use crate::frontend::ui::edit_id;

pub(crate) const PERCENT: f32 = 100.0;
pub(crate) const MIN_FRAME: f32 = 96.0;
pub(crate) const MIN_WIDTH: f32 = 160.0;
pub(crate) const MAX_CELLS: usize = 20;
pub(crate) const LAYOUTS: [&str; 8] =
    ["slices", "depth", "collection", "wall", "hex", "sandy", "hand", "lighthouse"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Target {
    Picker,
    Bar,
    Search,
    Arrange,
    Swatch,
}

impl Target {
    pub(crate) const ALL: [Self; 5] =
        [Self::Picker, Self::Bar, Self::Search, Self::Arrange, Self::Swatch];

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn edit_id(self) -> Option<&'static str> {
        match self {
            Self::Picker | Self::Bar | Self::Search => None,
            Self::Arrange => Some(edit_id::ARRANGE),
            Self::Swatch => Some(edit_id::SWATCH),
        }
    }

    pub(crate) fn floating(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|target| target.edit_id() == Some(id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Press([f32; 2]),
    Move([f32; 2]),
    Release([f32; 2]),
    Leave,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArrangeMsg {
    Begin,
    Pointer(Pointer),
    ResolveConflict(bool),
    Undo,
    Redo,
    Cancel,
    Done,
    Escape,
    Studio(StudioMsg),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Button {
    pub(crate) id: String,
    pub(crate) rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grid {
    pub(crate) cell: [f32; 2],
    pub(crate) gap: [f32; 2],
    pub(crate) cells: [usize; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Board {
    pub(crate) rects: [Rect; Target::ALL.len()],
    pub(crate) attached: [bool; Target::ALL.len()],
    pub(crate) present: [bool; Target::ALL.len()],
    pub(crate) buttons: Vec<Button>,
    pub(crate) grid: Option<Grid>,
    pub(crate) movable: bool,
    pub(crate) resizable: bool,
    pub(crate) steps: usize,
    pub(crate) conflict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    Screen([usize; 2]),
    Picker([usize; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Move,
    Size,
    Grid,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Effect {
    Place(Target, Rect),
    Grid(Rect, [usize; 2]),
    Commit(Target, Anchor, Step),
    Nudge(Target, Rect, Anchor, bool),
    Abandon,
    Reorder { id: String, grab: [f32; 2], at: [f32; 2] },
    Drop,
    Hide(String),
    Layout(bool),
    Reset(Target),
    Message(ArrangeMsg),
}
