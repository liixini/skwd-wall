#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrowserGrid {
    pub cols: usize,
    pub rows: usize,
    pub thumb_w: f32,
    pub thumb_h: f32,
    pub gap_x: f32,
    pub gap_y: f32,
    pub corner_radius: f32,
    pub border_width: f32,
}

impl BrowserGrid {
    #[cfg(test)]
    pub fn cell_h(&self) -> f32 {
        self.thumb_h + self.gap_y
    }
}

pub const SANDY_SWAP_STYLES: [(&str, &str); 11] = [
    ("vortex", "Vortex"),
    ("hourglass", "Hourglass"),
    ("castle", "Sandcastle"),
    ("saltation", "Saltation"),
    ("pour", "Glass pour"),
    ("orbit", "Maelstrom"),
    ("burst", "Burst"),
    ("weave", "Weave"),
    ("bloom", "Bloom"),
    ("flock", "Murmuration"),
    ("ring", "Ring"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandyStyle {
    Vortex,
    Hourglass,
    Castle,
    Saltation,
    Pour,
    Orbit,
    Burst,
    Weave,
    Bloom,
    Flock,
    Ring,
}

impl SandyStyle {
    pub fn from_key(key: &str) -> Self {
        match key {
            "hourglass" => Self::Hourglass,
            "castle" => Self::Castle,
            "saltation" => Self::Saltation,
            "pour" => Self::Pour,
            "orbit" => Self::Orbit,
            "burst" => Self::Burst,
            "weave" => Self::Weave,
            "bloom" => Self::Bloom,
            "flock" => Self::Flock,
            "ring" => Self::Ring,
            _ => Self::Vortex,
        }
    }

    pub fn shader_index(self) -> f32 {
        match self {
            Self::Vortex => 1.0,
            Self::Hourglass => 2.0,
            Self::Castle => 3.0,
            Self::Saltation => 6.0,
            Self::Pour => 7.0,
            Self::Orbit => 8.0,
            Self::Burst => 10.0,
            Self::Weave => 11.0,
            Self::Bloom => 13.0,
            Self::Flock => 16.0,
            Self::Ring => 17.0,
        }
    }
}

pub fn sandy_style_index(style: &str) -> f32 {
    SandyStyle::from_key(style).shader_index()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandMove {
    Corkscrew,
    Cascade,
    Shuffle,
    Ribbon,
    Spiral,
}

impl HandMove {
    pub const ALL: [HandMove; 5] = [
        HandMove::Corkscrew,
        HandMove::Cascade,
        HandMove::Shuffle,
        HandMove::Ribbon,
        HandMove::Spiral,
    ];

    pub fn from_key(value: &str) -> Option<Self> {
        match value {
            "corkscrew" => Some(Self::Corkscrew),
            "cascade" => Some(Self::Cascade),
            "shuffle" => Some(Self::Shuffle),
            "ribbon" => Some(Self::Ribbon),
            "spiral" => Some(Self::Spiral),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|mv| *mv == self).unwrap_or(0)
    }
}

macro_rules! keyed {
    ($name:ident or $fallback:ident) => {
        impl $name {
            pub fn from_key(value: &str) -> Self {
                Self::KEYS
                    .iter()
                    .find(|(key, _)| *key == value)
                    .map_or(Self::$fallback, |(_, item)| *item)
            }

            pub const fn as_key(self) -> &'static str {
                Self::KEYS[self as usize].0
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseEdge {
    Bottom,
    Top,
    Left,
    Right,
}

impl LighthouseEdge {
    const KEYS: [(&str, Self); 4] = [
        ("bottom", Self::Bottom),
        ("top", Self::Top),
        ("left", Self::Left),
        ("right", Self::Right),
    ];
}

keyed!(LighthouseEdge or Bottom);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseSlices {
    Wide,
    Few,
    Even,
}

impl LighthouseSlices {
    const KEYS: [(&str, Self); 3] =
        [("wide", Self::Wide), ("few", Self::Few), ("even", Self::Even)];
}

keyed!(LighthouseSlices or Wide);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseScroll {
    Steps,
    Silk,
    Coast,
    Cog,
}

impl LighthouseScroll {
    const KEYS: [(&str, Self); 4] =
        [("steps", Self::Steps), ("silk", Self::Silk), ("coast", Self::Coast), ("cog", Self::Cog)];
}

keyed!(LighthouseScroll or Silk);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handover {
    Cover,
    Home,
    Picker,
}

const HOME: &str = "home";
const PICKER: &str = "picker";

macro_rules! hands_over {
    ($name:ident or $fallback:ident) => {
        keyed!($name or Home);

        impl $name {
            pub const fn handover(self) -> Handover {
                match self {
                    Self::Home => Handover::Home,
                    Self::Picker => Handover::Picker,
                    _ => Handover::Cover,
                }
            }

            pub const fn playing(self, offer: Handover) -> Self {
                match (self, offer) {
                    (Self::Home | Self::Picker, Handover::Cover) => Self::$fallback,
                    (Self::Picker, Handover::Home) => Self::Home,
                    _ => self,
                }
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseExit {
    Home,
    Picker,
    Lamp,
    Louvre,
    Tumblers,
}

impl LighthouseExit {
    const KEYS: [(&str, Self); 5] = [
        (HOME, Self::Home),
        (PICKER, Self::Picker),
        ("lamp", Self::Lamp),
        ("louvre", Self::Louvre),
        ("tumblers", Self::Tumblers),
    ];
}

hands_over!(LighthouseExit or Lamp);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrescentsExit {
    Home,
    Picker,
    Inward,
}

impl CrescentsExit {
    const KEYS: [(&str, Self); 3] =
        [(HOME, Self::Home), (PICKER, Self::Picker), ("inward", Self::Inward)];
}

hands_over!(CrescentsExit or Inward);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseLook {
    Plain,
    Whip,
    Cascade,
    WhipCascade,
}

impl LighthouseLook {
    const KEYS: [(&str, Self); 4] = [
        ("plain", Self::Plain),
        ("whip", Self::Whip),
        ("cascade", Self::Cascade),
        ("whip-cascade", Self::WhipCascade),
    ];

    pub const fn whips(self) -> bool {
        matches!(self, Self::Whip | Self::WhipCascade)
    }

    pub const fn cascades(self) -> bool {
        matches!(self, Self::Cascade | Self::WhipCascade)
    }
}

keyed!(LighthouseLook or Plain);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthouseSwap {
    Classic,
    Page,
    Grow,
}

impl LighthouseSwap {
    const KEYS: [(&str, Self); 3] =
        [("classic", Self::Classic), ("page", Self::Page), ("grow", Self::Grow)];
}

keyed!(LighthouseSwap or Classic);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LighthousePreview {
    Selection,
    Everything,
}

impl LighthousePreview {
    const KEYS: [(&str, Self); 2] =
        [("selection", Self::Selection), ("everything", Self::Everything)];
}

keyed!(LighthousePreview or Selection);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiasSwap {
    Close,
    Sweep,
    Relay,
    Ripple,
}

impl BiasSwap {
    const KEYS: [(&str, Self); 4] = [
        ("close", Self::Close),
        ("sweep", Self::Sweep),
        ("relay", Self::Relay),
        ("ripple", Self::Ripple),
    ];
}

keyed!(BiasSwap or Sweep);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiasExit {
    Home,
    Picker,
    Retreat,
    Cascade,
    Pass,
}

impl BiasExit {
    const KEYS: [(&str, Self); 5] = [
        (HOME, Self::Home),
        (PICKER, Self::Picker),
        ("retreat", Self::Retreat),
        ("cascade", Self::Cascade),
        ("pass", Self::Pass),
    ];
}

hands_over!(BiasExit or Pass);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiasOrigin {
    BottomRight,
    BottomLeft,
    TopLeft,
    TopRight,
    Right,
    Left,
    Top,
    Bottom,
}

impl BiasOrigin {
    const KEYS: [(&str, Self); 8] = [
        ("bottom-right", Self::BottomRight),
        ("bottom-left", Self::BottomLeft),
        ("top-left", Self::TopLeft),
        ("top-right", Self::TopRight),
        ("right", Self::Right),
        ("left", Self::Left),
        ("top", Self::Top),
        ("bottom", Self::Bottom),
    ];

    pub const fn signs(self) -> [f32; 2] {
        match self {
            Self::BottomRight => [1.0, 1.0],
            Self::BottomLeft => [-1.0, 1.0],
            Self::TopLeft => [-1.0, -1.0],
            Self::TopRight => [1.0, -1.0],
            Self::Right => [1.0, 0.0],
            Self::Left => [-1.0, 0.0],
            Self::Top => [0.0, -1.0],
            Self::Bottom => [0.0, 1.0],
        }
    }
}

keyed!(BiasOrigin or BottomRight);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandCut {
    Straight,
    Slant,
    Steep,
}

impl HandCut {
    pub fn from_key(value: &str) -> Self {
        match value {
            "slant" => Self::Slant,
            "steep" => Self::Steep,
            _ => Self::Straight,
        }
    }

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::Slant => "slant",
            Self::Steep => "steep",
        }
    }

    pub const fn factor(self) -> f32 {
        match self {
            Self::Straight => 0.0,
            Self::Slant => 1.2,
            Self::Steep => 2.4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandVariance {
    None,
    Soft,
    Wild,
}

impl HandVariance {
    pub fn from_key(value: &str) -> Self {
        match value {
            "soft" => Self::Soft,
            "wild" => Self::Wild,
            _ => Self::None,
        }
    }

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Soft => "soft",
            Self::Wild => "wild",
        }
    }

    pub const fn factor(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Soft => 0.5,
            Self::Wild => 1.05,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandAxis {
    Rows,
    Columns,
}

impl HandAxis {
    pub fn from_key(value: &str) -> Self {
        if value == "columns" { Self::Columns } else { Self::Rows }
    }

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Rows => "rows",
            Self::Columns => "columns",
        }
    }
}

pub fn format_config_number(value: f64) -> String {
    if value.fract() == 0.0 { format!("{}", value as i64) } else { format!("{value}") }
}

mod tests;
