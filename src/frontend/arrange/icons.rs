use crate::frontend::ui::icon::{Glyph, Mark, Step};

use Mark::{Circle, Dashed, Path, Rect};
use Step::{Close, Cubic, Line, Move};

const STROKE: f32 = 1.4;
const BOLD: f32 = 1.6;

const fn glyph(marks: &'static [Mark]) -> Glyph {
    Glyph { marks, weight: STROKE }
}

const fn bold(marks: &'static [Mark]) -> Glyph {
    Glyph { marks, weight: BOLD }
}

const FRAMED: Mark = Rect([2.5, 3.5, 11.0, 9.0]);
const ARROW: [Mark; 4] = [
    Rect([2.5, 4.5, 11.0, 7.0]),
    Path(&[Move([5.0, 8.0]), Line([11.0, 8.0])]),
    Path(&[Move([6.5, 6.5]), Line([5.0, 8.0]), Line([6.5, 9.5])]),
    Path(&[Move([9.5, 6.5]), Line([11.0, 8.0]), Line([9.5, 9.5])]),
];

pub(super) const STYLE: Glyph = glyph(&[
    Rect([2.5, 2.5, 4.5, 4.5]),
    Rect([9.0, 2.5, 4.5, 4.5]),
    Rect([2.5, 9.0, 4.5, 4.5]),
    Rect([9.0, 9.0, 4.5, 4.5]),
]);
pub(super) const SIZE: Glyph = glyph(&ARROW);
pub(super) const PLACEMENT: Glyph = glyph(&[
    FRAMED,
    Path(&[Move([8.0, 5.5]), Line([8.0, 10.5])]),
    Path(&[Move([5.5, 8.0]), Line([10.5, 8.0])]),
]);
const CARDS: Glyph = glyph(&[FRAMED, Rect([5.0, 6.0, 6.0, 4.0])]);
const PREVIEWS: Glyph =
    glyph(&[FRAMED, Path(&[Move([7.0, 6.0]), Line([10.0, 8.0]), Line([7.0, 10.0]), Close])]);
const CORNERS: Glyph = glyph(&[
    Path(&[
        Move([3.0, 13.0]),
        Line([3.0, 7.0]),
        Cubic([3.0, 4.791, 4.791, 3.0, 7.0, 3.0]),
        Line([13.0, 3.0]),
    ]),
    Dashed { from: [13.0, 13.0], to: [3.0, 13.0], dash: [1.5, 2.0] },
]);
const OPENING: Glyph = glyph(&[
    Path(&[Move([8.0, 12.5]), Line([8.0, 4.0])]),
    Path(&[Move([5.0, 7.0]), Line([8.0, 4.0]), Line([11.0, 7.0])]),
    Path(&[Move([3.0, 13.0]), Line([13.0, 13.0])]),
]);
const MOVEMENT: Glyph = glyph(&[Path(&[
    Move([2.0, 8.0]),
    Cubic([4.0, 4.0, 6.0, 4.0, 8.0, 8.0]),
    Cubic([10.0, 12.0, 12.0, 12.0, 14.0, 8.0]),
])]);
const FLIP: Glyph = glyph(&[
    Rect([4.0, 3.5, 5.5, 9.0]),
    Dashed { from: [11.5, 5.5], to: [11.5, 10.5], dash: [1.5, 1.5] },
    Path(&[Move([13.5, 6.5]), Line([13.5, 9.5])]),
]);
const LOOK: Glyph = glyph(&[
    Path(&[
        Move([2.0, 8.0]),
        Cubic([4.0, 5.0, 6.0, 3.5, 8.0, 3.5]),
        Cubic([10.0, 3.5, 12.0, 5.0, 14.0, 8.0]),
        Cubic([12.0, 11.0, 10.0, 12.5, 8.0, 12.5]),
        Cubic([6.0, 12.5, 4.0, 11.0, 2.0, 8.0]),
        Close,
    ]),
    Circle([8.0, 8.0, 1.8]),
]);
const BUTTONS: Glyph =
    glyph(&[Rect([2.0, 6.0, 3.2, 4.0]), Rect([6.4, 6.0, 3.2, 4.0]), Rect([10.8, 6.0, 3.2, 4.0])]);
const ORDER: Glyph = glyph(&[
    Path(&[Move([5.0, 3.5]), Line([5.0, 12.5])]),
    Path(&[Move([3.0, 5.5]), Line([5.0, 3.5]), Line([7.0, 5.5])]),
    Path(&[Move([11.0, 12.5]), Line([11.0, 3.5])]),
    Path(&[Move([9.0, 10.5]), Line([11.0, 12.5]), Line([13.0, 10.5])]),
]);
const SIZES: Glyph = glyph(&[
    Rect([2.5, 5.5, 11.0, 5.0]),
    Path(&[Move([5.0, 5.5]), Line([5.0, 7.5])]),
    Path(&[Move([8.0, 5.5]), Line([8.0, 8.5])]),
    Path(&[Move([11.0, 5.5]), Line([11.0, 7.5])]),
]);
const PANEL: Glyph = glyph(&[FRAMED, Path(&[Move([2.5, 6.5]), Line([13.5, 6.5])])]);
const DESCRIBE: Glyph = glyph(&[Path(&[
    Move([2.5, 3.5]),
    Line([13.5, 3.5]),
    Line([13.5, 10.5]),
    Line([8.0, 10.5]),
    Line([5.0, 13.0]),
    Line([5.0, 10.5]),
    Line([2.5, 10.5]),
    Close,
])]);
const CHANGE: Glyph = glyph(&[
    Rect([2.5, 2.5, 8.0, 8.0]),
    Path(&[Move([13.5, 5.5]), Line([13.5, 13.5]), Line([5.5, 13.5])]),
]);
const READY: Glyph = glyph(&[
    Circle([8.0, 8.0, 5.5]),
    Path(&[Move([8.0, 5.0]), Line([8.0, 8.0]), Line([10.0, 9.5])]),
]);
const DRAWING: Glyph = glyph(&[Path(&[
    Move([3.0, 13.0]),
    Line([4.0, 9.5]),
    Line([10.5, 3.0]),
    Line([13.0, 5.5]),
    Line([6.5, 12.0]),
    Close,
])]);
const COLOURS: Glyph = glyph(&[Circle([6.0, 6.5, 3.5]), Circle([10.0, 9.5, 3.5])]);
const SCREENS: Glyph = glyph(&[
    Rect([2.0, 4.0, 6.5, 5.0]),
    Rect([9.5, 6.0, 4.5, 3.5]),
    Path(&[Move([4.0, 12.0]), Line([7.0, 12.0])]),
    Path(&[Move([10.5, 12.0]), Line([13.0, 12.0])]),
]);
const ADVANCED: Glyph = glyph(&[
    Path(&[Move([2.5, 5.0]), Line([13.5, 5.0])]),
    Path(&[Move([2.5, 11.0]), Line([13.5, 11.0])]),
    Rect([5.0, 3.5, 2.5, 3.0]),
    Rect([9.0, 9.5, 2.5, 3.0]),
]);
const SWAP: Glyph = glyph(&[
    Path(&[Move([3.0, 6.0]), Line([12.0, 6.0])]),
    Path(&[Move([9.5, 3.5]), Line([12.0, 6.0]), Line([9.5, 8.5])]),
    Path(&[Move([13.0, 10.0]), Line([4.0, 10.0])]),
    Path(&[Move([6.5, 7.5]), Line([4.0, 10.0]), Line([6.5, 12.5])]),
]);
const SAND: Glyph = glyph(&[
    Path(&[
        Move([2.0, 5.0]),
        Cubic([4.0, 3.0, 6.0, 7.0, 8.0, 5.0]),
        Cubic([10.0, 3.0, 12.0, 7.0, 14.0, 5.0]),
    ]),
    Path(&[
        Move([2.0, 8.0]),
        Cubic([4.0, 6.0, 6.0, 10.0, 8.0, 8.0]),
        Cubic([10.0, 6.0, 12.0, 10.0, 14.0, 8.0]),
    ]),
    Path(&[
        Move([2.0, 11.0]),
        Cubic([4.0, 9.0, 6.0, 13.0, 8.0, 11.0]),
        Cubic([10.0, 9.0, 12.0, 13.0, 14.0, 11.0]),
    ]),
]);
const RING: Glyph = glyph(&[Circle([8.0, 8.0, 5.5]), Circle([8.0, 8.0, 2.2])]);
const QUALITY: Glyph = glyph(&[
    Path(&[Move([2.5, 12.5]), Line([13.5, 12.5])]),
    Path(&[Move([4.0, 12.5]), Line([4.0, 9.0])]),
    Path(&[Move([7.0, 12.5]), Line([7.0, 6.0])]),
    Path(&[Move([10.0, 12.5]), Line([10.0, 8.0])]),
    Path(&[Move([13.0, 12.5]), Line([13.0, 3.5])]),
]);
const BACKGROUND: Glyph = glyph(&[
    Rect([4.5, 5.5, 9.0, 7.0]),
    Path(&[Move([2.5, 10.5]), Line([2.5, 3.5]), Line([11.5, 3.5])]),
]);
const CUTS: Glyph = glyph(&[
    FRAMED,
    Path(&[Move([6.5, 3.5]), Line([5.0, 12.5])]),
    Path(&[Move([11.0, 3.5]), Line([9.5, 12.5])]),
]);
pub(super) const HIDE: Glyph = glyph(&[
    FRAMED,
    Path(&[Move([10.0, 3.5]), Line([10.0, 12.5])]),
    Path(&[Move([5.5, 6.5]), Line([7.0, 8.0]), Line([5.5, 9.5])]),
]);
pub(super) const SHOW: Glyph = glyph(&[
    FRAMED,
    Path(&[Move([10.0, 3.5]), Line([10.0, 12.5])]),
    Path(&[Move([7.0, 6.5]), Line([5.5, 8.0]), Line([7.0, 9.5])]),
]);
pub(super) const PLAY: Glyph =
    glyph(&[Path(&[Move([5.0, 3.5]), Line([12.0, 8.0]), Line([5.0, 12.5]), Close])]);
pub(super) const CROSS: Glyph = bold(&[
    Path(&[Move([4.0, 4.0]), Line([12.0, 12.0])]),
    Path(&[Move([12.0, 4.0]), Line([4.0, 12.0])]),
]);
pub(super) const TICK: Glyph =
    bold(&[Path(&[Move([3.0, 8.5]), Line([6.5, 12.0]), Line([13.0, 4.5])])]);
pub(crate) const GLASS: Glyph =
    bold(&[Circle([7.0, 7.0, 4.5]), Path(&[Move([10.5, 10.5]), Line([14.0, 14.0])])]);

const TOPICS: [(&str, Glyph); 27] = [
    ("studio-card-style", STYLE),
    ("studio-card-size", SIZE),
    ("studio-card-placement", PLACEMENT),
    ("studio-card-cards", CARDS),
    ("studio-card-previews", PREVIEWS),
    ("studio-card-corners", CORNERS),
    ("studio-card-background", BACKGROUND),
    ("studio-card-opening", OPENING),
    ("studio-card-movement", MOVEMENT),
    ("studio-card-flip", FLIP),
    ("studio-card-swap", SWAP),
    ("studio-card-sand", SAND),
    ("studio-card-ring", RING),
    ("studio-card-quality", QUALITY),
    ("studio-card-cuts", CUTS),
    ("studio-card-advanced", ADVANCED),
    ("studio-card-bar-look", LOOK),
    ("studio-card-buttons", BUTTONS),
    ("studio-group-order", ORDER),
    ("studio-card-sizes", SIZES),
    ("studio-card-search-panel", PANEL),
    ("studio-card-describe", DESCRIBE),
    ("studio-card-change", CHANGE),
    ("studio-card-ready", READY),
    ("studio-card-drawing", DRAWING),
    ("studio-card-every-colours", COLOURS),
    ("studio-card-screens", SCREENS),
];

pub(super) fn topic(key: &str) -> Glyph {
    TOPICS.iter().find(|(owner, _)| *owner == key).map_or(ADVANCED, |(_, glyph)| *glyph)
}
