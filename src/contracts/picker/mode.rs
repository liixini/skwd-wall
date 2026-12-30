use skwd_config::keys::filter_bar;

const KEYS: [&str; 10] = [
    "slices",
    "depth",
    "wall",
    "hex",
    "sandy",
    "hand",
    "collection",
    "lighthouse",
    "crescents",
    "bias",
];
const ALIASES: [(&str, Mode); 2] = [("grid", Mode::Grid), ("nova", Mode::Sandy)];
pub const BAR_FACETS: &str = "facets";
pub const BAR_SENTENCE: &str = "sentence";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Slices,
    Depth,
    Grid,
    Hex,
    Sandy,
    Hand,
    Collection,
    Lighthouse,
    Crescents,
    Bias,
}

impl Mode {
    pub const ALL: [Self; 10] = [
        Self::Slices,
        Self::Depth,
        Self::Hex,
        Self::Grid,
        Self::Sandy,
        Self::Hand,
        Self::Collection,
        Self::Lighthouse,
        Self::Crescents,
        Self::Bias,
    ];

    pub fn try_from_key(value: &str) -> Option<Self> {
        ALIASES
            .into_iter()
            .find_map(|(alias, mode)| (alias == value).then_some(mode))
            .or_else(|| Self::ALL.into_iter().find(|mode| mode.as_key() == value))
    }

    pub fn from_key(value: &str) -> Self {
        Self::try_from_key(value).unwrap_or(Self::Slices)
    }

    pub const fn as_key(self) -> &'static str {
        KEYS[self as usize]
    }

    pub const fn bar_style_key(self) -> &'static str {
        match self {
            Self::Slices => filter_bar::STYLE_SLICES,
            Self::Depth => filter_bar::STYLE_DEPTH,
            Self::Grid => filter_bar::STYLE_WALL,
            Self::Hex => filter_bar::STYLE_HEX,
            Self::Sandy => filter_bar::STYLE_SANDY,
            Self::Hand => filter_bar::STYLE_HAND,
            Self::Collection => filter_bar::STYLE_COLLECTION,
            Self::Lighthouse => filter_bar::STYLE_LIGHTHOUSE,
            Self::Crescents => filter_bar::STYLE_CRESCENTS,
            Self::Bias => filter_bar::STYLE_BIAS,
        }
    }

    pub const fn fullscreen(self) -> bool {
        matches!(self, Self::Lighthouse | Self::Crescents | Self::Bias)
    }

    pub const fn nests(self) -> bool {
        matches!(self, Self::Crescents | Self::Bias)
    }
}

mod tests;
