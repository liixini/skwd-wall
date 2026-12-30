const DEFAULT_STEP: f64 = 1.0;
const DEFAULT_PRECISION: u32 = 1;
const SLIDER_DIGITS: u32 = 5;
const DECIMAL_BASE: u8 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScenePropertyKind {
    Flag,
    Colour,
    Range,
    Choice,
    Group,
    GroupEnd,
    Text,
    Title,
    Divider,
    Image,
    TextInput,
    SceneTexture,
    Shortcut,
    #[default]
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneAlert {
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutKind {
    File,
    Directory,
    Web,
    Command,
}

impl ShortcutKind {
    #[must_use]
    pub fn picks(self) -> bool {
        matches!(self, Self::File | Self::Directory)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneShortcut {
    pub kind: ShortcutKind,
    pub path: String,
    pub arguments: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneLink {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum ScenePropertyValue {
    #[default]
    Absent,
    Flag(bool),
    Number(f64),
    Vector(Vec<f32>),
    Text(String),
    Shortcut(SceneShortcut),
}

impl ScenePropertyValue {
    #[must_use]
    pub fn flag(&self) -> bool {
        match self {
            Self::Flag(flag) => *flag,
            Self::Number(number) => *number != 0.0,
            Self::Vector(parts) => parts.first().is_some_and(|part| *part != 0.0),
            Self::Text(text) => {
                let trimmed = text.trim();
                !(trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("false"))
            }
            Self::Shortcut(_) => true,
            Self::Absent => false,
        }
    }

    #[must_use]
    pub fn number(&self) -> f64 {
        match self {
            Self::Number(number) => *number,
            Self::Flag(flag) => f64::from(u8::from(*flag)),
            Self::Vector(parts) => parts.first().map_or(0.0, |part| f64::from(*part)),
            Self::Text(text) => text.trim().parse().unwrap_or_default(),
            Self::Shortcut(_) | Self::Absent => 0.0,
        }
    }

    #[must_use]
    pub fn same_choice(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(lhs), Self::Text(rhs)) => lhs == rhs,
            (Self::Absent, _) | (_, Self::Absent) => self == other,
            _ => {
                let (lhs, rhs) = (self.choice_number(), other.choice_number());
                lhs.is_some() && lhs == rhs
            }
        }
    }

    fn choice_number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            Self::Flag(flag) => Some(f64::from(u8::from(*flag))),
            Self::Text(text) => parse_number(text),
            Self::Vector(_) | Self::Shortcut(_) | Self::Absent => None,
        }
    }

    #[must_use]
    pub fn colour(&self) -> Option<[f32; 3]> {
        match self {
            Self::Vector(parts) => match parts[..] {
                [red, green, blue] => Some([red, green, blue]),
                _ => None,
            },
            Self::Text(text) => parse_vector(text).and_then(|parts| match parts[..] {
                [red, green, blue] => Some([red, green, blue]),
                _ => None,
            }),
            _ => None,
        }
    }

    #[must_use]
    pub fn display(&self) -> String {
        match self {
            Self::Absent => String::new(),
            Self::Flag(flag) => flag.to_string(),
            Self::Number(number) => format_number(*number),
            Self::Vector(parts) => {
                parts.iter().map(|part| format!("{part:.3}")).collect::<Vec<_>>().join(" ")
            }
            Self::Text(text) => text.trim().to_string(),
            Self::Shortcut(shortcut) => shortcut.path.clone(),
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            _ => "",
        }
    }

    #[must_use]
    pub fn shortcut(&self) -> Option<&SceneShortcut> {
        match self {
            Self::Shortcut(shortcut) => Some(shortcut),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneChoice {
    pub label: String,
    pub value: ScenePropertyValue,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneProperty {
    pub name: String,
    pub label: String,
    pub kind: ScenePropertyKind,
    pub value: ScenePropertyValue,
    pub default: ScenePropertyValue,
    pub overridden: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub choices: Vec<SceneChoice>,
    pub order: i64,
    pub condition: Option<String>,
    pub precision: Option<u32>,
    pub label_key: Option<String>,
    pub alert: Option<SceneAlert>,
    pub image: Option<String>,
    pub image_fit: bool,
    pub open: bool,
    pub links: Vec<SceneLink>,
    pub origin: SceneOrigin,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneOrigin {
    #[default]
    Authored,
    Builtin,
}

impl SceneProperty {
    #[must_use]
    pub fn changed(&self) -> bool {
        match self.kind {
            ScenePropertyKind::Flag => self.value.flag() != self.default.flag(),
            ScenePropertyKind::Range => self.value.number() != self.default.number(),
            ScenePropertyKind::Choice => !self.value.same_choice(&self.default),
            ScenePropertyKind::Colour => self.value.colour() != self.default.colour(),
            _ => self.value != self.default,
        }
    }

    #[must_use]
    pub fn shown(&self, rows: &[SceneProperty]) -> bool {
        let Some(condition) = self.condition.as_deref().filter(|text| !text.trim().is_empty())
        else {
            return true;
        };
        super::condition::evaluate(condition, |name| {
            rows.iter().find(|row| row.name == name).map(|row| row.value.clone())
        })
        .unwrap_or(true)
    }

    #[must_use]
    pub fn editable(&self) -> bool {
        matches!(
            self.kind,
            ScenePropertyKind::Flag
                | ScenePropertyKind::Colour
                | ScenePropertyKind::Range
                | ScenePropertyKind::Choice
                | ScenePropertyKind::TextInput
                | ScenePropertyKind::SceneTexture
                | ScenePropertyKind::Shortcut
        )
    }

    #[must_use]
    pub fn file_set(&self) -> bool {
        let set = match self.kind {
            ScenePropertyKind::SceneTexture => !self.value.text().is_empty(),
            ScenePropertyKind::Shortcut => self.value.shortcut().is_some(),
            _ => false,
        };
        set && self.value != self.default
    }

    #[must_use]
    pub fn is_group(&self) -> bool {
        self.kind == ScenePropertyKind::Group
    }

    #[must_use]
    pub fn range(&self) -> (f64, f64, f64) {
        let min = self.min.unwrap_or(0.0);
        let max = self.max.unwrap_or(if min < 1.0 { 1.0 } else { min * 2.0 });
        let max = if max > min { max } else { min + 1.0 };
        let step = self.step.filter(|step| *step > 0.0).unwrap_or(DEFAULT_STEP);
        (min, max, step)
    }

    #[must_use]
    pub fn snap(&self, value: f64) -> f64 {
        let (min, _, step) = self.range();
        let snapped = min + ((value - min) / step).round() * step;
        round_to(snapped, self.precision.filter(|digits| *digits > 0).unwrap_or(DEFAULT_PRECISION))
    }

    #[must_use]
    pub fn clamp(&self, value: f64) -> f64 {
        let value = self.min.map_or(value, |min| value.max(min));
        self.max.map_or(value, |max| value.min(max))
    }

    #[must_use]
    pub fn alerted(&self) -> Option<SceneAlert> {
        (self.kind == ScenePropertyKind::Text).then_some(self.alert).flatten()
    }
}

#[must_use]
pub fn parse_vector(text: &str) -> Option<Vec<f32>> {
    let parts = text
        .split_whitespace()
        .map(|part| part.parse::<f32>().ok().filter(|value| value.is_finite()))
        .collect::<Option<Vec<_>>>()?;
    (!parts.is_empty()).then_some(parts)
}

#[must_use]
pub fn visible(rows: &[SceneProperty]) -> Vec<bool> {
    let mut group_shown = true;
    rows.iter()
        .map(|row| {
            let own = row.shown(rows);
            match row.kind {
                ScenePropertyKind::Group => {
                    group_shown = own;
                    own
                }
                ScenePropertyKind::GroupEnd => {
                    group_shown = true;
                    false
                }
                _ => group_shown && own,
            }
        })
        .collect()
}

fn round_to(value: f64, digits: u32) -> f64 {
    let scale = f64::from(DECIMAL_BASE).powi(digits as i32);
    (value * scale).round() / scale
}

#[must_use]
pub fn slider_text(value: f64) -> String {
    let rounded = round_to(value, SLIDER_DIGITS);
    if rounded == rounded.trunc() {
        return format!("{rounded:.0}");
    }
    let text = format!("{rounded:.digits$}", digits = SLIDER_DIGITS as usize);
    text.trim_end_matches('0').to_string()
}

#[must_use]
pub fn parse_number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|value| value.is_finite())
}

#[must_use]
fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < f64::EPSILON {
        format!("{value:.0}")
    } else {
        format!("{value:.3}")
    }
}
