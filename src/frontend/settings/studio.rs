#[cfg(test)]
#[path = "studio_tests.rs"]
mod tests;

use std::collections::HashMap;

use crate::contracts::picker::Mode;
use crate::contracts::settings::corners::{self as corner_keys, CornerKeys, CornerStyle};
use crate::contracts::settings::{SettingsSource, keys};
use crate::i18n::{tr, tr_args};

use super::category::{APP, PICKER, TRANSITIONS};
use super::layout_place::{MILLIS, gathered, premade};
use super::places::PlaceSource;
use super::{ActionId, Control, Note, Row};

use keys::general;
use keys::launch;
use keys::motion;
use keys::selector as sel;
use keys::system;
use keys::video_preview as video;

#[derive(Clone, Copy)]
pub(super) enum Gate {
    Open,
    Round(&'static CornerKeys),
    Shaped(&'static CornerKeys),
    Corner(&'static CornerKeys),
    On(&'static str, &'static str),
    Off(&'static str, &'static str),
    Picked(&'static str, &'static [&'static str], &'static str),
    Exact(&'static str),
    Dirty(&'static str),
    Named(&'static str),
}

#[derive(Clone, Copy)]
pub(super) enum Told {
    Quiet,
    Desc,
    Said(&'static str),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Shape {
    #[default]
    Ruled,
    Stepper,
    Menu,
}

#[derive(Clone, Copy)]
pub(super) struct Line {
    name: &'static str,
    pub(super) path: &'static str,
    gate: Gate,
    head: Option<&'static str>,
    told: Told,
    shape: Shape,
}

pub(super) const fn row(name: &'static str, path: &'static str) -> Line {
    Line { name, path, gate: Gate::Open, head: None, told: Told::Quiet, shape: Shape::Ruled }
}

pub(super) const fn shaped(shape: Shape, line: Line) -> Line {
    Line { shape, ..line }
}

pub(super) const fn gated(name: &'static str, path: &'static str, gate: Gate) -> Line {
    Line { gate, ..row(name, path) }
}

const fn headed(head: &'static str, line: Line) -> Line {
    Line { head: Some(head), ..line }
}

pub(super) const fn described(line: Line) -> Line {
    Line { told: Told::Desc, ..line }
}

const fn hinted(hint: &'static str, line: Line) -> Line {
    Line { told: Told::Said(hint), ..line }
}

#[derive(Clone, Copy)]
pub(super) struct Plan {
    pub(super) title: &'static str,
    pub(super) hint: &'static str,
    pub(super) lines: &'static [Line],
}

type Lines = &'static [&'static [Line]];

struct Style {
    size: Option<Plan>,
    placement: Lines,
    cards: Plan,
    previews: Lines,
    corners: Option<&'static CornerKeys>,
    background: Lines,
    opening: Lines,
    movement: Lines,
    flip: Lines,
    own: &'static [Plan],
}

#[derive(Clone, Debug)]
pub(crate) struct Setting {
    pub(crate) row: Row,
    pub(crate) reason: Option<String>,
    pub(crate) fold: Option<String>,
    pub(crate) head: Option<String>,
    pub(crate) hint: Option<String>,
    pub(crate) place: Option<usize>,
    pub(crate) was: Option<String>,
    pub(crate) shape: Shape,
}

impl Setting {
    pub(super) fn plain(row: Row) -> Self {
        Self {
            row,
            reason: None,
            fold: None,
            head: None,
            hint: None,
            place: None,
            was: None,
            shape: Shape::Ruled,
        }
    }

    pub(super) fn note(text: String) -> Self {
        Self::plain(Row::of(text, String::new(), Control::Static))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Face {
    Rows,
    Chips,
}

#[derive(Clone, Debug)]
pub(crate) struct Card {
    pub(crate) key: &'static str,
    pub(crate) title: String,
    pub(crate) hint: String,
    pub(crate) face: Face,
    pub(crate) settings: Vec<Setting>,
}

impl Card {
    pub(super) fn new(key: &'static str, hint: &'static str, settings: Vec<Setting>) -> Self {
        Self {
            key,
            title: tr(key).to_string(),
            hint: tr(hint).to_string(),
            face: Face::Rows,
            settings,
        }
    }

    pub(super) fn setting_at(&self, path: &str) -> Option<usize> {
        self.settings.iter().position(|setting| setting.row.control.path() == Some(path))
    }

    pub(super) fn setting(&mut self, path: &str) -> Option<&mut Setting> {
        self.settings.iter_mut().find(|setting| setting.row.control.path() == Some(path))
    }
}

const UI_SCALE_NAME: &str = "studio-row-interface-size";
const UI_SCALE_HINT: &str = "studio-row-interface-size-hint";
const PREMADE_OWN: &str = "studio-premade-own";
const ON_WORD: &str = "settings-layout-state-on";
const OFF_WORD: &str = "settings-layout-state-off";

const REASON_ROUND: &str = "studio-reason-round";
const STATE_FOLD: &str = "studio-folded-state";
const REASON_UNSAVED: &str = "studio-reason-layout-unsaved";
const REASON_SAVED: &str = "studio-reason-layout-saved";
const LAYOUT_CHANGES: &str = "layout.changes";
const LAYOUT_MANAGE: &str = "layout.manage";
const SAVE: &str = "settings-layout-save";
const REVERT: &str = "settings-layout-revert";
const SAVE_NEW: &str = "settings-layout-save-new";
const DELETE: &str = "settings-layout-delete";
const REASON_SHAPED: &str = "studio-reason-shaped";
const REASON_SEPARATE: &str = "studio-reason-separate";
const REASON_SAME: &str = "studio-reason-same";
const REASON_WOBBLE: &str = "studio-reason-wobble";
const REASON_BACKDROP: &str = "studio-reason-backdrop";
const REASON_CYLINDER: &str = "studio-reason-cylinder";
const CYLINDER: &str = "cylinder";
const GRID_ROUND: Gate = Gate::Picked(sel::GRID_LAYOUT, &[CYLINDER], REASON_CYLINDER);
const UNFRAMED: Gate = Gate::Off(sel::FRAME_ENABLED, "studio-reason-frame-held");
const FRAMED: Gate = Gate::On(sel::DEPTH_SELECTION_FRAME, "studio-reason-frame");

const STYLE_CARD: Plan = Plan {
    title: "studio-card-style",
    hint: "studio-card-style-hint",
    lines: &[
        row("studio-row-style", sel::DISPLAY_MODE),
        row("studio-row-premade", super::PREMADE_KEY),
        row("settings-layout-saved", super::SAVED_KEY),
        gated("studio-row-layout-name", super::LAYOUT_NAME_KEY, Gate::Named(REASON_UNSAVED)),
        gated("studio-row-layout-changes", LAYOUT_CHANGES, Gate::Dirty(REASON_SAVED)),
        row("studio-row-layout-manage", LAYOUT_MANAGE),
    ],
};

const PLACEMENT_LEAD: [Line; 2] =
    [row("studio-row-shows-on", system::MONITOR), described(row(UI_SCALE_NAME, general::UI_SCALE))];

const FREE_FRAME: Gate = Gate::On(sel::FRAME_ENABLED, "studio-reason-frame-free");
const FRAME: [Line; 5] = [
    described(row("studio-row-frame-free", sel::FRAME_ENABLED)),
    described(gated("studio-row-frame-left", sel::FRAME_X, FREE_FRAME)),
    described(gated("studio-row-frame-top", sel::FRAME_Y, FREE_FRAME)),
    described(gated("studio-row-frame-width", sel::FRAME_WIDTH, FREE_FRAME)),
    described(gated("studio-row-frame-height", sel::FRAME_HEIGHT, FREE_FRAME)),
];

const PREVIEWS: Plan =
    Plan { title: "studio-card-previews", hint: "studio-card-previews-hint", lines: &[] };
const VIDEOS: [Line; 1] = [row("studio-row-video-previews", video::ENABLED)];
const VIDEO_WAIT: [Line; 1] = [row("studio-row-preview-delay", video::DELAY_MS)];
const COLOURS: [Line; 1] = [row("studio-row-preview-colours", sel::LIVE_PREVIEW)];
const BIG_PREVIEW: &str = "studio-row-big-preview";

const APPEARS: [Line; 1] = [row("studio-row-opening-animation", launch::ANIMATION)];
const PACE: [Line; 2] = [
    hinted("studio-hint-pace", row("studio-row-opening-pace", motion::LAUNCH_SPEED)),
    row("studio-row-opening-speed", motion::STANDARD_MS),
];
const FADES: [Line; 1] = [row("studio-row-fade-from", general::OPEN_FADE_FROM)];
const CLOSING: &str = "studio-row-closing";
const MOVE_HINT: &str = "studio-hint-move";
const TIERS: [&str; 3] = [motion::FAST_MS, motion::STANDARD_MS, motion::SLOW_MS];

const HAND_OPENING: [Line; 6] = [
    row("studio-row-deal", sel::HAND_MOVE),
    headed(
        "studio-group-deal-moves",
        hinted(MOVE_HINT, row("settings-selector-hand-move-corkscrew", sel::HAND_MOVE_CORKSCREW)),
    ),
    hinted(MOVE_HINT, row("settings-selector-hand-move-cascade", sel::HAND_MOVE_CASCADE)),
    hinted(MOVE_HINT, row("settings-selector-hand-move-shuffle", sel::HAND_MOVE_SHUFFLE)),
    hinted(MOVE_HINT, row("settings-selector-hand-move-ribbon", sel::HAND_MOVE_RIBBON)),
    hinted(MOVE_HINT, row("settings-selector-hand-move-spiral", sel::HAND_MOVE_SPIRAL)),
];

const FILTER_SPEED: [Line; 1] = [row("studio-row-filter-speed", motion::FILTER_SWAP_SPEED)];
const FILTER_CHANGE: &str = "studio-row-filter-swap";
const TEMPO: [Line; 2] =
    [row("studio-row-quick-moves", motion::FAST_MS), row("studio-row-slow-moves", motion::SLOW_MS)];
const CARD_SPEED: &str = "studio-row-hand-speed";

const FLIP: Plan = Plan { title: "studio-card-flip", hint: "studio-card-flip-hint", lines: &[] };
const FLIP_LOOK: [Line; 1] = [row("studio-row-flip-effect", sel::FLIP_EFFECT)];
const FLIP_TIME: [Line; 1] = [row("studio-row-flip-time", sel::FLIP_DURATION_MS)];
const FLIP_SMALL: [Line; 1] = [row("studio-row-flip-small", sel::FLIP_SHADER)];
const FLIP_BACK: [Line; 1] = [row("studio-row-flip-back", sel::FLIP_BACK_REVEAL)];

const BADGES: Line = row("studio-row-badges", sel::SHOW_TYPE_BADGES);
const CARD_OUTLINE: &str = "studio-row-card-outline";
const CHOSEN_OUTLINE: &str = "studio-row-chosen-outline";
pub(super) const MOVED_ACROSS: &str = "studio-row-moved-across";
pub(super) const MOVED_DOWN: &str = "studio-row-moved-down";

const CARDS: Plan = Plan { title: "studio-card-cards", hint: "studio-card-cards-hint", lines: &[] };
const SHADOWED: Plan = Plan { hint: "studio-card-cards-shadows-hint", ..CARDS };
const SIZE: Plan = Plan { title: "studio-card-size", hint: "studio-card-size-hint", lines: &[] };
const MOVEMENT: Plan =
    Plan { title: "studio-card-movement", hint: "studio-card-movement-hint", lines: &[] };
pub(crate) const PLACEMENT_CARD: &str = "studio-card-placement";
const PLACEMENT: Plan =
    Plan { title: PLACEMENT_CARD, hint: "studio-card-placement-hint", lines: &[] };
const CORNERS: Plan =
    Plan { title: "studio-card-corners", hint: "studio-card-corners-hint", lines: &[] };
const CORNER_SHAPE: &str = "studio-row-corner-shape";
const CORNER_SIZE: &str = "studio-row-corner-size";
const CORNER_SAME: &str = "studio-row-corner-same";
const BACKGROUND: Plan =
    Plan { title: "studio-card-background", hint: "studio-card-background-hint", lines: &[] };
const BACKDROP: [Line; 2] = [
    row("studio-row-backdrop", sel::HAND_BACKDROP),
    gated(
        "studio-row-backdrop-blur",
        sel::HAND_BACKDROP_BLUR,
        Gate::On(sel::HAND_BACKDROP, REASON_BACKDROP),
    ),
];
const OPENING: Plan =
    Plan { title: "studio-card-opening", hint: "studio-card-opening-hint", lines: &[] };
pub(super) const ADVANCED: Plan =
    Plan { title: "studio-card-advanced", hint: "studio-card-advanced-hint", lines: &[] };

const fn edges(card: &'static str, chosen: &'static str) -> [Line; 2] {
    [row(CARD_OUTLINE, card), row(CHOSEN_OUTLINE, chosen)]
}

const fn outlines(card: &'static str, chosen: &'static str) -> [Line; 3] {
    let [card, chosen] = edges(card, chosen);
    [card, chosen, BADGES]
}

const fn stage(across: &'static str, down: &'static str) -> [Line; 2] {
    [row(MOVED_ACROSS, across), row(MOVED_DOWN, down)]
}

const fn plain(lines: &'static [Line]) -> Plan {
    Plan { lines, ..CARDS }
}

const fn shadowed(lines: &'static [Line]) -> Plan {
    Plan { lines, ..SHADOWED }
}

const fn size(lines: &'static [Line]) -> Plan {
    Plan { lines, ..SIZE }
}

const BARE: Style = Style {
    size: None,
    placement: &[&PLACEMENT_LEAD],
    cards: plain(&[]),
    previews: &[&VIDEOS, &VIDEO_WAIT, &COLOURS],
    corners: None,
    background: &[],
    opening: &[&APPEARS, &PACE, &FADES],
    movement: &[&FILTER_SPEED, &TEMPO],
    flip: &[&FLIP_LOOK, &FLIP_TIME, &FLIP_SMALL, &FLIP_BACK],
    own: &[],
};

const SLICES: Style = Style {
    size: Some(size(&[
        row("studio-row-slices-count", sel::VISIBLE_COUNT),
        row("studio-row-chosen-width", sel::EXPANDED_WIDTH),
        row("studio-row-other-width", sel::SLICE_WIDTH),
        row("studio-row-height", sel::SLICE_HEIGHT),
        row("studio-row-space-between", sel::SLICE_SPACING),
        row("studio-row-slant", sel::SKEW_OFFSET),
        row("studio-row-edge-tilt", sel::SLICE_EDGE_TILT),
    ])),
    placement: &[
        &PLACEMENT_LEAD,
        &[
            gated(MOVED_ACROSS, sel::SLICE_STAGE_X, UNFRAMED),
            gated(MOVED_DOWN, sel::SLICE_STAGE_Y, UNFRAMED),
        ],
        &FRAME,
    ],
    cards: shadowed(&[
        row(CARD_OUTLINE, sel::SLICE_CARD_BORDER_WIDTH),
        row(CHOSEN_OUTLINE, sel::SLICE_SELECTION_FRAME_WIDTH),
        row("studio-row-shadows", sel::SLICE_SHADOWS),
        BADGES,
    ]),
    corners: Some(&corner_keys::SLICES),
    movement: &[
        &FILTER_SPEED,
        &TEMPO,
        &[
            row("studio-row-wobble", sel::SLICE_WOBBLE),
            gated(
                "studio-row-wobble-strength",
                sel::SLICE_WOBBLE_STRENGTH,
                Gate::On(sel::SLICE_WOBBLE, REASON_WOBBLE),
            ),
            row("studio-row-parallax", sel::SLICE_PARALLAX),
        ],
    ],
    ..BARE
};

const GEOMETRIC: Style = Style {
    size: Some(size(&[
        row("studio-row-rows", sel::HEX_ROWS),
        row("studio-row-columns", sel::HEX_COLS),
        row("studio-row-tile-shape", sel::HEX_SHAPE),
        row("studio-row-tile-size", sel::HEX_RADIUS),
        row("studio-row-space-across", sel::HEX_GAP_X),
        row("studio-row-space-rows", sel::HEX_GAP_Y),
        row("studio-row-arrangement", sel::HEX_CURVE),
        gated(
            "studio-row-bend-strength",
            sel::HEX_ARC_INTENSITY_X10,
            Gate::Picked(sel::HEX_CURVE, &["arc", "wave", "s", CYLINDER], "studio-reason-bent"),
        ),
        gated(
            "studio-row-waves",
            sel::HEX_CURVE_FREQUENCY,
            Gate::Picked(sel::HEX_CURVE, &["wave"], "studio-reason-ribbon"),
        ),
        gated(
            "studio-row-curve-radius",
            sel::HEX_ORBIT_RADIUS,
            Gate::Picked(sel::HEX_CURVE, &[CYLINDER], REASON_CYLINDER),
        ),
    ])),
    placement: &[&PLACEMENT_LEAD, &stage(sel::HEX_STAGE_X, sel::HEX_STAGE_Y), &FRAME],
    cards: plain(&outlines(sel::HEX_CARD_BORDER_WIDTH, sel::HEX_SELECTION_FRAME_WIDTH)),
    movement: &[&FILTER_SPEED, &TEMPO, &[row("studio-row-parallax", sel::HEX_PARALLAX)]],
    flip: &[&FLIP_LOOK, &FLIP_SMALL],
    ..BARE
};

const WALL: Style = Style {
    size: Some(size(&[
        row("studio-row-rows", sel::GRID_ROWS),
        row("studio-row-columns", sel::GRID_COLUMNS),
        row("studio-row-card-width", sel::GRID_THUMB_WIDTH),
        row("studio-row-card-height", sel::GRID_THUMB_HEIGHT),
        row("studio-row-space-across", sel::GRID_GAP_X),
        row("studio-row-space-rows", sel::GRID_GAP_Y),
        row("studio-row-arrangement", sel::GRID_LAYOUT),
        gated(
            "studio-row-balance",
            sel::GRID_STAGGER,
            Gate::Picked(sel::GRID_LAYOUT, &["brick", "editorial"], "studio-reason-balance"),
        ),
        gated("studio-row-bend", sel::GRID_CYLINDER_BEND, GRID_ROUND),
        gated("studio-row-curve-radius", sel::GRID_CYLINDER_RADIUS, GRID_ROUND),
    ])),
    placement: &[&PLACEMENT_LEAD, &stage(sel::GRID_STAGE_X, sel::GRID_STAGE_Y), &FRAME],
    cards: plain(&outlines(sel::GRID_CARD_BORDER_WIDTH, sel::GRID_BORDER_WIDTH)),
    corners: Some(&corner_keys::GRID),
    flip: &[&FLIP_LOOK, &FLIP_SMALL],
    ..BARE
};

const SANDY: Style = Style {
    size: Some(size(&[
        row("studio-row-slices-width", sel::SANDY_SLICE_WIDTH),
        row("studio-row-height", sel::SANDY_SLICE_HEIGHT),
        hinted("studio-hint-centre", row("studio-row-chosen-height", sel::SANDY_CENTER)),
        row("studio-row-space-between", sel::SANDY_SPACING),
        row("studio-row-slant", sel::SANDY_SKEW),
    ])),
    placement: &[&PLACEMENT_LEAD, &stage(sel::SANDY_STAGE_X, sel::SANDY_STAGE_Y)],
    cards: plain(&edges(sel::SANDY_CARD_BORDER_WIDTH, sel::SANDY_SELECTION_FRAME_WIDTH)),
    movement: &[&FILTER_SPEED, &TEMPO, &[row("studio-row-edge-scroll", sel::SANDY_EDGE_SPEED)]],
    own: &[
        Plan {
            title: "studio-card-swap",
            hint: "studio-card-swap-hint",
            lines: &[
                row("studio-row-swap-time", sel::SANDY_DURATION),
                row("studio-row-swap-style", sel::SANDY_SWAP_STYLE),
                row("studio-row-swap-blend", sel::SANDY_BLEND),
                row("studio-row-swap-arc", sel::SANDY_ARC),
                row("studio-row-swap-loop", sel::SANDY_SWAP_LOOP),
                row("studio-row-swap-live", sel::SANDY_OUTGOING_LIVE),
            ],
        },
        Plan {
            title: "studio-card-sand",
            hint: "studio-card-sand-hint",
            lines: &[
                row("studio-row-sand-strands", sel::SANDY_STRANDS),
                row("studio-row-sand-twist", sel::SANDY_TWIST),
                row("studio-row-sand-orbit", sel::SANDY_ORBIT),
                row("studio-row-sand-turbulence", sel::SANDY_TURBULENCE),
                row("studio-row-sand-waist", sel::SANDY_WAIST),
                row("studio-row-sand-front", sel::SANDY_FRONT),
                row("studio-row-sand-fan", sel::SANDY_FAN),
            ],
        },
        Plan {
            title: "studio-card-ring",
            hint: "studio-card-ring-hint",
            lines: &[
                row("studio-row-ring-size", sel::SANDY_RING_SIZE),
                row("studio-row-ring-spin", sel::SANDY_RING_SPIN),
                row("studio-row-ring-wave", sel::SANDY_RING_WAVE),
                row("studio-row-ring-soft", sel::SANDY_RING_SOFT),
                row("studio-row-ring-blend", sel::SANDY_RING_BLEND),
                row("studio-row-ring-settle", sel::SANDY_RING_HOLD),
            ],
        },
        Plan {
            title: "studio-card-quality",
            hint: "studio-card-quality-hint",
            lines: &[
                shaped(Shape::Stepper, row("studio-row-grain", sel::SANDY_GRAIN)),
                shaped(Shape::Stepper, row("studio-row-render-scale", sel::SANDY_RES_SCALE)),
                row("studio-row-motion-detail", sel::SANDY_LOD_AUTO),
                shaped(Shape::Stepper, row("studio-row-motion-drop", sel::SANDY_LOD)),
            ],
        },
    ],
    ..BARE
};

const HAND: Style = Style {
    size: Some(size(&[
        row("studio-row-cards-count", sel::HAND_COUNT),
        row("studio-row-card-width", sel::HAND_CARD_WIDTH),
        row("studio-row-card-height", sel::HAND_CARD_HEIGHT),
        row("studio-row-hand-spread", sel::HAND_SPREAD),
        row("studio-row-hand-angle", sel::HAND_FAN_ANGLE),
        row("studio-row-arch", sel::HAND_ARCH),
        row("studio-row-card-roll", sel::HAND_FAN_ROLL),
        row("studio-row-perspective", sel::HAND_PERSPECTIVE),
    ])),
    placement: &[&PLACEMENT_LEAD, &stage(sel::HAND_STAGE_X, sel::HAND_STAGE_Y)],
    cards: plain(&outlines(sel::HAND_CARD_BORDER_WIDTH, sel::HAND_SELECTION_FRAME_WIDTH)),
    previews: &[&VIDEOS, &VIDEO_WAIT, &[row("studio-row-fill", sel::HAND_REVEAL_FILL)], &COLOURS],
    corners: Some(&corner_keys::HAND),
    background: &[&BACKDROP],
    opening: &[&APPEARS, &PACE, &FADES, &HAND_OPENING],
    movement: &[
        &TEMPO,
        &[
            row(CARD_SPEED, sel::HAND_SPEED),
            row("studio-row-pointer-tilt", sel::HAND_TILT),
            row("studio-row-ghosts", sel::HAND_GHOSTS),
            row("studio-row-bob", sel::HAND_BOB),
        ],
    ],
    flip: &[&FLIP_TIME, &FLIP_SMALL, &FLIP_BACK],
    own: &[Plan {
        title: "studio-card-cuts",
        hint: "studio-card-cuts-hint",
        lines: &[
            row("studio-row-cut-axis", sel::HAND_RIBBON_AXIS),
            row("studio-row-cut-count", sel::HAND_RIBBONS),
            row("studio-row-cut-angle", sel::HAND_CUT),
            row("studio-row-cut-variance", sel::HAND_CUT_VARIANCE),
            row("studio-row-cut-slant", sel::HAND_SKEW),
        ],
    }],
};

const DEPTH: Style = Style {
    size: Some(size(&[
        row("studio-row-cards-count", sel::DEPTH_COUNT),
        row("studio-row-card-width", sel::DEPTH_WIDTH_PX),
        row("studio-row-card-height", sel::DEPTH_HEIGHT),
        row("studio-row-card-spacing", sel::DEPTH_SPACING_PX),
        row("studio-row-slant", sel::DEPTH_SKEW),
        row("studio-row-falloff", sel::DEPTH_FALLOFF_FACTOR),
    ])),
    placement: &[&PLACEMENT_LEAD, &FRAME],
    cards: shadowed(&[
        row("studio-row-frame", sel::DEPTH_SELECTION_FRAME),
        gated(CARD_OUTLINE, sel::DEPTH_CARD_BORDER_WIDTH, FRAMED),
        gated(CHOSEN_OUTLINE, sel::DEPTH_SELECTION_FRAME_WIDTH, FRAMED),
        row("studio-row-shadows", sel::DEPTH_SHADOWS),
        BADGES,
    ]),
    corners: Some(&corner_keys::DEPTH),
    movement: &[&FILTER_SPEED, &TEMPO, &[row("studio-row-navigation", sel::DEPTH_NAVIGATION_MS)]],
    ..BARE
};

const COLLECTION: Style = Style {
    size: Some(size(&[
        row("studio-row-cards-count", sel::COLLECTION_COUNT),
        row("studio-row-card-size", sel::COLLECTION_SIZE),
        row("studio-row-stack-spacing", sel::COLLECTION_SPACING),
        row("studio-row-stack-tilt", sel::COLLECTION_TILT),
    ])),
    placement: &[&PLACEMENT_LEAD, &FRAME],
    cards: plain(&outlines(
        sel::COLLECTION_CARD_BORDER_WIDTH,
        sel::COLLECTION_SELECTION_FRAME_WIDTH,
    )),
    corners: Some(&corner_keys::COLLECTION),
    movement: &[&TEMPO, &[row(CARD_SPEED, sel::COLLECTION_SPEED)]],
    flip: &[&FLIP_LOOK, &FLIP_SMALL],
    ..BARE
};

const LIGHTHOUSE: Style = Style {
    size: Some(size(&[
        row("studio-row-slice-widths", sel::LIGHTHOUSE_SLICES),
        row("studio-row-screen-edge", sel::LIGHTHOUSE_EDGE),
    ])),
    cards: plain(&[
        row("studio-row-seams", sel::LIGHTHOUSE_CARD_BORDER_WIDTH),
        row(CHOSEN_OUTLINE, sel::LIGHTHOUSE_SELECTION_FRAME_WIDTH),
    ]),
    previews: &[&VIDEOS, &VIDEO_WAIT, &[row(BIG_PREVIEW, sel::LIGHTHOUSE_PREVIEW)], &COLOURS],
    opening: &[&APPEARS, &PACE, &FADES, &[row(CLOSING, sel::LIGHTHOUSE_EXIT)]],
    movement: &[
        &[row(FILTER_CHANGE, sel::LIGHTHOUSE_SWAP)],
        &TEMPO,
        &[
            row("studio-row-scroll-feel", sel::LIGHTHOUSE_SCROLL),
            row("studio-row-scroll-look", sel::LIGHTHOUSE_LOOK),
        ],
    ],
    flip: &[&FLIP_TIME],
    ..BARE
};

const CRESCENTS: Style = Style {
    previews: &[&VIDEOS, &VIDEO_WAIT, &[row(BIG_PREVIEW, sel::CRESCENTS_PREVIEW)], &COLOURS],
    opening: &[&APPEARS, &PACE, &FADES, &[row(CLOSING, sel::CRESCENTS_EXIT)]],
    movement: &[&TEMPO],
    flip: &[&FLIP_TIME],
    ..BARE
};

const BIAS: Style = Style {
    opening: &[
        &APPEARS,
        &PACE,
        &FADES,
        &[row("studio-row-origin", sel::BIAS_ORIGIN), row(CLOSING, sel::BIAS_EXIT)],
    ],
    movement: &[&[row(FILTER_CHANGE, sel::BIAS_SWAP)], &TEMPO],
    flip: &[&FLIP_TIME],
    ..BARE
};

fn style(mode: Mode) -> &'static Style {
    match mode {
        Mode::Slices => &SLICES,
        Mode::Hex => &GEOMETRIC,
        Mode::Grid => &WALL,
        Mode::Sandy => &SANDY,
        Mode::Hand => &HAND,
        Mode::Depth => &DEPTH,
        Mode::Collection => &COLLECTION,
        Mode::Lighthouse => &LIGHTHOUSE,
        Mode::Crescents => &CRESCENTS,
        Mode::Bias => &BIAS,
    }
}

const CORNER_NAMES: [&str; 4] = [
    "studio-row-corner-top-left",
    "studio-row-corner-top-right",
    "studio-row-corner-bottom-right",
    "studio-row-corner-bottom-left",
];

fn corner_lines(keys: &'static CornerKeys) -> Vec<Line> {
    let mut lines = vec![
        row(CORNER_SHAPE, keys.style),
        gated(CORNER_SIZE, keys.all, Gate::Shaped(keys)),
        gated(CORNER_SAME, keys.same, Gate::Round(keys)),
    ];
    lines.extend(
        CORNER_NAMES
            .iter()
            .zip(keys.values)
            .map(|(name, path)| gated(name, path, Gate::Corner(keys))),
    );
    lines
}

fn reason(gate: Gate, cfg: &dyn SettingsSource) -> Option<&'static str> {
    let shape = |keys| super::corners::style(cfg, keys);
    match gate {
        Gate::Open => None,
        Gate::Round(keys) => (shape(keys) != CornerStyle::Round).then_some(REASON_ROUND),
        Gate::Shaped(keys) => match shape(keys) {
            CornerStyle::Straight => Some(REASON_SHAPED),
            CornerStyle::Round if !cfg.flag(keys.same) => Some(REASON_SAME),
            _ => None,
        },
        Gate::Corner(keys) if shape(keys) != CornerStyle::Round => Some(REASON_ROUND),
        Gate::Corner(keys) => cfg.flag(keys.same).then_some(REASON_SEPARATE),
        Gate::On(path, why) => (!cfg.flag(path)).then_some(why),
        Gate::Off(path, why) => cfg.flag(path).then_some(why),
        Gate::Picked(path, wanted, why) => {
            (!wanted.contains(&cfg.text(path).as_str())).then_some(why)
        }
        Gate::Dirty(why) => (!cfg.saved_layouts().dirty()).then_some(why),
        Gate::Named(why) => cfg.saved_layouts().current().is_none().then_some(why),
        Gate::Exact(why) => {
            let shader = cfg.text(keys::transition::SHADER);
            (shader.is_empty() || shader == crate::contracts::settings::transitions::RANDOM)
                .then_some(why)
        }
    }
}

const PIXELS: &str = "px";
const PERCENT: &str = "%";
const UNITS: [(&str, &str); 37] = [
    (sel::SKEW_OFFSET, PIXELS),
    (sel::SANDY_SKEW, PIXELS),
    (sel::DEPTH_SKEW, PIXELS),
    (sel::HAND_SKEW, PIXELS),
    (sel::SLICE_EDGE_TILT, PIXELS),
    (sel::LIGHTHOUSE_CARD_BORDER_WIDTH, PIXELS),
    (sel::LIGHTHOUSE_SELECTION_FRAME_WIDTH, PIXELS),
    (sel::HAND_ARCH, PIXELS),
    (sel::HAND_PERSPECTIVE, PIXELS),
    (sel::COLLECTION_SPACING, PIXELS),
    (sel::DEPTH_SPACING_PX, PIXELS),
    (sel::SANDY_TWIST, PERCENT),
    (sel::SANDY_ORBIT, PERCENT),
    (sel::SANDY_TURBULENCE, PERCENT),
    (sel::SANDY_WAIST, PERCENT),
    (sel::SANDY_FRONT, PERCENT),
    (sel::SANDY_FAN, PERCENT),
    (sel::SANDY_RING_SIZE, PERCENT),
    (sel::SANDY_RING_SPIN, PERCENT),
    (sel::SANDY_RING_WAVE, PERCENT),
    (sel::SANDY_RING_SOFT, PERCENT),
    (sel::SANDY_RING_BLEND, PERCENT),
    (sel::SANDY_RES_SCALE, PERCENT),
    (sel::SANDY_EDGE_SPEED, PERCENT),
    (sel::HAND_TILT, PERCENT),
    (sel::HAND_SPEED, PERCENT),
    (sel::HAND_BACKDROP_BLUR, PERCENT),
    (sel::COLLECTION_SPEED, PERCENT),
    (sel::COLLECTION_SIZE, PERCENT),
    (sel::SLICE_WOBBLE_STRENGTH, PERCENT),
    (sel::GRID_CYLINDER_BEND, PERCENT),
    (sel::SANDY_DURATION, MILLIS),
    (sel::SANDY_BLEND, MILLIS),
    (sel::SANDY_RING_HOLD, MILLIS),
    (sel::DEPTH_NAVIGATION_MS, MILLIS),
    (sel::FLIP_DURATION_MS, MILLIS),
    (video::DELAY_MS, MILLIS),
];

fn united(control: Control) -> Control {
    match control {
        Control::Number { key, path, unit } if unit.is_empty() => {
            let unit =
                UNITS.iter().find(|(owner, _)| *owner == path).map_or(unit, |(_, unit)| unit);
            Control::Number { key, path, unit }
        }
        other => other,
    }
}

fn saved(cfg: &dyn SettingsSource) -> Control {
    let view = cfg.saved_layouts();
    Control::Dropdown {
        path: super::SAVED_KEY.to_string(),
        options: view
            .names
            .iter()
            .cloned()
            .enumerate()
            .map(|(at, name)| (at.to_string(), name))
            .collect(),
        current: view.active.map(|at| at.to_string()).unwrap_or_default(),
        palettes: Vec::new(),
    }
}

fn acts(items: [(ActionId, &'static str); 2]) -> Control {
    Control::ActionChips { items: items.map(|(id, key)| (id, tr(key).to_string())).to_vec() }
}

pub(super) fn found(pool: &[Row], line: &Line, cfg: &dyn SettingsSource) -> Option<Row> {
    let made =
        |unit| Control::Number { key: line.path.to_string(), path: line.path.to_string(), unit };
    let named = || Control::TextField {
        key: super::LAYOUT_NAME_KEY.to_string(),
        path: super::LAYOUT_NAME_KEY.to_string(),
        placeholder: "",
        secret: false,
    };
    let unsaved = || cfg.saved_layouts().active.is_none().then(|| tr(REASON_UNSAVED).to_string());
    let (control, blank, desc) = match line.path {
        motion::FAST_MS | motion::STANDARD_MS | motion::SLOW_MS => (made(MILLIS), None, None),
        super::PREMADE_KEY => (premade().control, Some(tr(PREMADE_OWN).to_string()), None),
        super::SAVED_KEY => (saved(cfg), unsaved(), unsaved()),
        super::LAYOUT_NAME_KEY => (named(), None, unsaved()),
        LAYOUT_CHANGES => {
            (acts([(ActionId::SaveLayout, SAVE), (ActionId::RevertLayout, REVERT)]), None, None)
        }
        LAYOUT_MANAGE => (
            acts([(ActionId::SaveLayoutAs, SAVE_NEW), (ActionId::DeleteLayout, DELETE)]),
            None,
            None,
        ),
        path => {
            let pooled = pool.iter().find(|row| row.control.path() == Some(path))?;
            (pooled.control.clone(), pooled.look.blank.clone(), Some(pooled.desc.clone()))
        }
    };
    let mut row = Row::of(tr(line.name).to_string(), desc.unwrap_or_default(), united(control));
    row.look.blank = blank;
    if line.path == general::UI_SCALE {
        row.title = tr(UI_SCALE_NAME).to_string();
        row.desc = tr(UI_SCALE_HINT).to_string();
        row.look.note = Note::Desc;
    }
    Some(row)
}

pub(super) fn card(
    plan: Plan,
    lines: &[Line],
    pool: &[Row],
    cfg: &dyn SettingsSource,
) -> Option<Card> {
    let settings: Vec<Setting> = lines
        .iter()
        .filter_map(|line| {
            let row = found(pool, line, cfg)?;
            let reason = reason(line.gate, cfg).map(|key| tr(key).to_string());
            let head = line.head.map(|key| tr(key).to_string());
            let hint = match line.told {
                Told::Quiet => None,
                Told::Desc => Some(row.desc.clone()),
                Told::Said(key) => Some(tr(key).to_string()),
            };
            let fold =
                reason.as_ref().filter(|_| matches!(line.gate, Gate::Dirty(_) | Gate::Named(_)));
            let fold = fold.map(
                |why| tr_args!(STATE_FOLD, rows => row.title.as_str(), reason => why.as_str()),
            );
            Some(Setting { reason, fold, head, hint, shape: line.shape, ..Setting::plain(row) })
        })
        .collect();
    (!settings.is_empty()).then(|| Card::new(plan.title, plan.hint, settings))
}

fn paced(cfg: &dyn SettingsSource) -> &'static str {
    let pace = cfg.text(motion::LAUNCH_SPEED);
    let mut tiers = super::tables::MOTION_SPEEDS.iter().zip(TIERS);
    tiers.find(|(speed, _)| **speed == pace).map_or(motion::STANDARD_MS, |(_, tier)| tier)
}

pub(crate) fn on_word(on: bool) -> &'static str {
    tr(if on { ON_WORD } else { OFF_WORD })
}

pub(crate) fn shown(row: &Row, values: &HashMap<String, String>) -> Option<String> {
    let raw = |key: &str| values.get(key).cloned().unwrap_or_default();
    Some(match &row.control {
        Control::Number { key, unit, .. } => super::number_caption(key, &raw(key), unit),
        Control::TextField { key, .. } | Control::Resolution { key, .. } => raw(key),
        Control::Toggle { value, .. } => on_word(*value).to_owned(),
        Control::Dropdown { current, .. } | Control::Chips { current, .. } => {
            row.control.current_label().unwrap_or(current).to_owned()
        }
        Control::Colour { hex, .. } => hex.clone(),
        _ => return None,
    })
}

pub(super) fn pooled(source: &PlaceSource<'_>) -> Vec<Row> {
    let mut pool = gathered(source.all_cards(PICKER), source.all_cards(APP));
    pool.extend(super::tabs::layout_asleep_rows(source.cfg));
    pool
}

pub(crate) fn cards(source: &PlaceSource<'_>) -> Vec<Card> {
    let cfg = source.cfg;
    let mode = Mode::from_key(&cfg.display_mode());
    let plan = style(mode);
    let pool = pooled(source);
    let mut out = Vec::new();
    let mut push = |plan: Plan, lines: &[Line]| out.extend(card(plan, lines, &pool, cfg));
    push(STYLE_CARD, STYLE_CARD.lines);
    if let Some(size) = plan.size {
        push(size, size.lines);
    }
    push(PLACEMENT, &plan.placement.concat());
    push(plan.cards, plan.cards.lines);
    push(PREVIEWS, &plan.previews.concat());
    if let Some(keys) = plan.corners {
        push(CORNERS, &corner_lines(keys));
    }
    push(BACKGROUND, &plan.background.concat());
    let tier = paced(cfg);
    let mut opening = plan.opening.concat();
    for line in opening.iter_mut().filter(|line| line.path == motion::STANDARD_MS) {
        line.path = tier;
    }
    push(OPENING, &opening);
    push(MOVEMENT, &plan.movement.concat());
    push(FLIP, &plan.flip.concat());
    for own in plan.own {
        push(*own, own.lines);
    }
    out
}

fn lines(plan: &'static Style) -> impl Iterator<Item = &'static Line> {
    let topics =
        [plan.placement, plan.previews, plan.background, plan.opening, plan.movement, plan.flip];
    plan.size
        .iter()
        .flat_map(|size| size.lines)
        .chain(plan.cards.lines)
        .chain(topics.into_iter().flatten().copied().flatten())
        .chain(plan.own.iter().flat_map(|own| own.lines))
}

fn corner_paths(keys: &'static CornerKeys) -> impl Iterator<Item = &'static str> {
    [keys.style, keys.all, keys.same].into_iter().chain(keys.values)
}

pub(crate) const PAGES: [fn(&PlaceSource<'_>) -> Vec<Card>; 4] = [
    cards,
    super::studio_bar::bar_cards,
    super::studio_bar::search_cards,
    super::studio_motion::motion_cards,
];

pub(crate) fn resettable(cfg: &dyn SettingsSource) -> Vec<&'static str> {
    let plan = style(Mode::from_key(&cfg.display_mode()));
    let mut paths: Vec<&'static str> =
        lines(plan).map(|line| line.path).filter(|path| !shared(path)).collect();
    paths.extend(plan.corners.into_iter().flat_map(corner_paths));
    paths
}

const SHARED: [&[Line]; 16] = [
    STYLE_CARD.lines,
    &PLACEMENT_LEAD,
    &FRAME,
    &VIDEOS,
    &VIDEO_WAIT,
    &COLOURS,
    &APPEARS,
    &PACE,
    &FADES,
    &FILTER_SPEED,
    &TEMPO,
    &FLIP_LOOK,
    &FLIP_TIME,
    &FLIP_SMALL,
    &FLIP_BACK,
    &[BADGES],
];

fn shared(path: &str) -> bool {
    SHARED.iter().copied().flatten().any(|line| line.path == path)
}

pub(super) fn owns(path: &str) -> bool {
    let styles = Mode::ALL.iter().map(|mode| style(*mode));
    shared(path)
        || styles.clone().flat_map(lines).any(|line| line.path == path)
        || styles.filter_map(|plan| plan.corners).flat_map(corner_paths).any(|key| key == path)
        || super::studio_bar::owns(path)
        || super::studio_motion::owns(path)
}

pub(super) fn moved_rows(source: &PlaceSource<'_>) -> Vec<Row> {
    let mut rows = gathered(source.all_cards(PICKER), source.all_cards(APP));
    rows.extend(super::tabs::layout_asleep_rows(source.cfg));
    rows.extend(gathered(source.all_cards(TRANSITIONS), Vec::new()));
    rows.extend(super::tabs::asleep_rows(source.cfg, source.themes));
    rows.into_iter().filter(|row| outside(row.clone(), source.cfg).is_none()).collect()
}

fn moved(id: &ActionId) -> bool {
    matches!(
        id,
        ActionId::AddResolutionPreset
            | ActionId::CreateResolutionPresetBand(_)
            | ActionId::RemoveResolutionPreset(_)
    )
}

fn remaining(rows: Vec<Row>, cfg: &dyn SettingsSource) -> Option<Vec<Row>> {
    if rows.is_empty() {
        return Some(rows);
    }
    let kept: Vec<Row> = rows.into_iter().filter_map(|row| outside(row, cfg)).collect();
    (!kept.is_empty()).then_some(kept)
}

pub(crate) fn owned(cfg: &dyn SettingsSource, path: &str) -> bool {
    owns(path) || super::studio_motion::plays(cfg, path)
}

pub(super) fn outside(row: Row, cfg: &dyn SettingsSource) -> Option<Row> {
    let control = match row.control {
        Control::Details { id, summary, rows } => {
            Control::Details { id, summary, rows: remaining(rows, cfg)? }
        }
        Control::StackBar { id, summary, preview, rows } => {
            Control::StackBar { id, summary, preview, rows: remaining(rows, cfg)? }
        }
        Control::ActionChips { mut items } => {
            items.retain(|(id, _)| !moved(id));
            if items.is_empty() {
                return None;
            }
            Control::ActionChips { items }
        }
        Control::ActionBtn { id, .. } if moved(&id) => return None,
        control if control.path().is_some_and(|path| owned(cfg, path)) => return None,
        control => control,
    };
    Some(Row { control, ..row })
}
