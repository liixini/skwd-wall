use super::model::Target;
use crate::frontend::settings::{Control, StudioCard, StudioSetting};
use crate::i18n::tr;

pub(crate) struct StageSpec {
    pub(crate) column: f32,
    pub(crate) rail: f32,
    pub(crate) margin: [f32; 2],
}

pub(crate) const STAGE: StageSpec = StageSpec { column: 400.0, rail: 60.0, margin: [14.0, 12.0] };
const OPENING_TOPICS: [&str; 4] =
    ["studio-card-size", "studio-card-buttons", "studio-card-search-panel", "studio-card-change"];

pub(crate) const OBJECT_SWITCH: &str = "studio-object";
pub(crate) const TOPIC_SWITCH: &str = "studio-topic";
const OBJECT_KEYS: [&str; 4] = ["picker", "bar", "search", "transitions"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Object {
    Picker,
    Bar,
    Search,
    Transitions,
}

impl Object {
    pub(crate) const ALL: [Self; 4] = [Self::Picker, Self::Bar, Self::Search, Self::Transitions];

    pub(crate) fn target(self) -> Option<Target> {
        match self {
            Self::Picker => Some(Target::Picker),
            Self::Bar => Some(Target::Bar),
            Self::Search => Some(Target::Search),
            Self::Transitions => None,
        }
    }

    pub(crate) fn of(target: Target) -> Option<Self> {
        Self::ALL.into_iter().find(|object| object.target() == Some(target))
    }

    pub(crate) const fn page(self) -> usize {
        self as usize
    }

    pub(crate) const fn key(self) -> &'static str {
        OBJECT_KEYS[self as usize]
    }

    pub(crate) fn plays(self) -> bool {
        matches!(self, Self::Picker | Self::Transitions)
    }

    pub(crate) const fn opening(self) -> &'static str {
        OPENING_TOPICS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    Fit,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StudioMsg {
    Object(Object),
    Play,
    Reset,
    Zoom(Zoom),
    Panel,
    Search(String),
    Topic(usize),
    ResetTopic,
    Restore(String),
    Cancel,
    Scroll([f32; 2]),
}

#[derive(Clone, Debug)]
pub(crate) struct Studio {
    pub(crate) object: Object,
    pub(crate) zoom: Zoom,
    pub(crate) panel: bool,
    pub(crate) query: String,
    pub(crate) cards: Vec<StudioCard>,
    pub(crate) topics: [Option<&'static str>; 4],
    pub(crate) focus: bool,
    pub(crate) playing: bool,
    pub(crate) scroll: [f32; 2],
}

impl Studio {
    pub(crate) fn topic(&self) -> usize {
        let wanted = self.topics[self.object.page()].unwrap_or(self.object.opening());
        self.cards.iter().position(|card| card.key == wanted).unwrap_or_default()
    }

    pub(crate) fn pick(&mut self, at: usize) {
        if let Some(card) = self.cards.get(at) {
            self.topics[self.object.page()] = Some(card.key);
        }
    }
}

impl Default for Studio {
    fn default() -> Self {
        Self {
            object: Object::Picker,
            zoom: Zoom::Fit,
            panel: true,
            query: String::new(),
            cards: Vec::new(),
            topics: [None; 4],
            focus: false,
            playing: false,
            scroll: [0.0; 2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stage {
    pub(crate) zoom: f32,
    pub(crate) at: [f32; 2],
    pub(crate) content: [f32; 2],
    pub(crate) area: [f32; 2],
    pub(crate) origin: [f32; 2],
}

impl Stage {
    pub(crate) fn desktop(&self, output: [f32; 2]) -> [f32; 2] {
        output.map(|side| side * self.zoom)
    }
}

pub(crate) fn stage(output: [f32; 2], studio: &Studio, scale: f32) -> Stage {
    let side = if studio.panel { STAGE.column } else { STAGE.rail } * scale;
    let area = [(output[0] - side).max(0.0), output[1].max(0.0)];
    let margin = STAGE.margin.map(|pad| pad * scale);
    let zoom = match studio.zoom {
        Zoom::Full => 1.0,
        Zoom::Fit => {
            let fits: [f32; 2] = std::array::from_fn(|axis| {
                (area[axis] - 2.0 * margin[axis]) / output[axis].max(1.0)
            });
            fits[0].min(fits[1]).max(f32::EPSILON)
        }
    };
    let drawn = output.map(|side| side * zoom);
    let at: [f32; 2] = std::array::from_fn(|axis| match (studio.zoom, axis) {
        (Zoom::Full, 1) => margin[1],
        _ => margin[axis].max((area[axis] - drawn[axis]) / 2.0),
    });
    let content = match studio.zoom {
        Zoom::Fit => area,
        Zoom::Full => [at[0] + drawn[0] + margin[0], drawn[1] + 2.0 * margin[1]],
    };
    let left = if crate::frontend::ui::rtl() { side } else { 0.0 };
    let origin = [left + at[0] - studio.scroll[0], at[1] - studio.scroll[1]];
    Stage { zoom, at, content, area, origin }
}

const WORDS: [(&str, &str); 17] = [
    ("studio-word-bigger", "studio-word-bigger-finds"),
    ("studio-word-smaller", "studio-word-smaller-finds"),
    ("studio-word-round", "studio-word-round-finds"),
    ("studio-word-rounded", "studio-word-rounded-finds"),
    ("studio-word-border", "studio-word-border-finds"),
    ("studio-word-outline", "studio-word-outline-finds"),
    ("studio-word-speed", "studio-word-speed-finds"),
    ("studio-word-fast", "studio-word-fast-finds"),
    ("studio-word-slow", "studio-word-slow-finds"),
    ("studio-word-shadow", "studio-word-shadow-finds"),
    ("studio-word-blur", "studio-word-blur-finds"),
    ("studio-word-spacing", "studio-word-spacing-finds"),
    ("studio-word-gap", "studio-word-gap-finds"),
    ("studio-word-tilt", "studio-word-tilt-finds"),
    ("studio-word-angle", "studio-word-angle-finds"),
    ("studio-word-count", "studio-word-count-finds"),
    ("studio-word-animation", "studio-word-animation-finds"),
];
const WORD_SPLIT: char = '|';

fn needles(query: &str) -> Vec<String> {
    let mut found = vec![query.to_owned()];
    for (word, finds) in WORDS {
        if tr(word).to_lowercase() == query {
            found.extend(tr(finds).split(WORD_SPLIT).map(str::to_lowercase));
        }
    }
    found
}

fn finds(text: &str, needles: &[String]) -> bool {
    let text = text.to_lowercase();
    needles.iter().any(|needle| text.contains(needle.as_str()))
}

fn hit(setting: &StudioSetting, needles: &[String]) -> bool {
    finds(&setting.row.title, needles)
        || setting.row.control.path().is_some_and(|path| finds(path, needles))
}

fn setting(setting: &StudioSetting) -> bool {
    setting.reason.is_some() || !matches!(setting.row.control, Control::Static)
}

pub(crate) fn matching(cards: &[StudioCard], query: &str) -> Vec<StudioCard> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return cards.to_vec();
    }
    let needles = needles(&query);
    cards
        .iter()
        .filter_map(|card| {
            let titled = finds(&card.title, &needles);
            let settings: Vec<StudioSetting> = card
                .settings
                .iter()
                .filter(|found| setting(found) && (titled || hit(found, &needles)))
                .cloned()
                .collect();
            (!settings.is_empty()).then(|| StudioCard { settings, ..card.clone() })
        })
        .collect()
}
