use crate::domain::library::catalog::Wallpaper;

pub const WORKSHOP_KEY: &str = "workshop";
const WORKSHOP_ALIAS: &str = "id";
const NAME_KEY: &str = "f";
const OR_BAR: char = '|';
const OR_TERM: &str = "|";
const OR_WORD: &str = "or";
const AND_WORD: &str = "and";
const QUOTE: char = '"';
pub const EXCLUDE: &str = "-";
const CHIP_OR: &str = " OR ";
const TEXT_OR: &str = " | ";
const NAME_GAP: char = ' ';
const NAME_GAPS: [char; 2] = ['_', '-'];
const CAPITAL_SIGMA: char = 'Σ';
const SIGMA: char = 'σ';
const FINAL_SIGMA: char = 'ς';
const DOT_ABOVE: char = '\u{307}';
const DOTLESS_I: char = 'ı';
const DOTTED_I: char = 'i';

const FIELD_NAMES: [(&str, Field); 20] = [
    (WORKSHOP_KEY, Field::WorkshopId),
    (WORKSHOP_ALIAS, Field::WorkshopId),
    ("width", Field::Width),
    ("w", Field::Width),
    ("height", Field::Height),
    ("h", Field::Height),
    ("resolution", Field::Resolution),
    ("res", Field::Resolution),
    ("dimensions", Field::Resolution),
    ("dims", Field::Resolution),
    ("duration", Field::Duration),
    ("dur", Field::Duration),
    ("length", Field::Duration),
    ("size", Field::FileSize),
    ("filesize", Field::FileSize),
    ("file-size", Field::FileSize),
    ("bytes", Field::FileSize),
    (NAME_KEY, Field::Name),
    ("file", Field::Name),
    ("name", Field::Name),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    WorkshopId,
    Width,
    Height,
    Resolution,
    Duration,
    FileSize,
    Name,
}

impl Field {
    fn parse(value: &str) -> Option<Self> {
        FIELD_NAMES
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(value))
            .map(|&(_, field)| field)
    }

    const fn key(self) -> &'static str {
        match self {
            Self::WorkshopId => WORKSHOP_KEY,
            Self::Width => "width",
            Self::Height => "height",
            Self::Resolution => "res",
            Self::Duration => "duration",
            Self::FileSize => "size",
            Self::Name => NAME_KEY,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumericBound {
    pub value: u64,
    pub inclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumericRange {
    pub lower: Option<NumericBound>,
    pub upper: Option<NumericBound>,
}

impl NumericRange {
    pub const fn exact(value: u64) -> Self {
        let bound = NumericBound { value, inclusive: true };
        Self { lower: Some(bound), upper: Some(bound) }
    }

    fn matches(self, value: i64) -> bool {
        let Ok(value) = u64::try_from(value) else { return false };
        if value == 0 {
            return false;
        }
        let above = self.lower.is_none_or(|bound| {
            if bound.inclusive { value >= bound.value } else { value > bound.value }
        });
        let below = self.upper.is_none_or(|bound| {
            if bound.inclusive { value <= bound.value } else { value < bound.value }
        });
        above && below
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constraint {
    WorkshopId(u64),
    Scalar(NumericRange),
    Resolution { width: NumericRange, height: NumericRange },
    Name(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldPredicate {
    pub field: Field,
    pub constraint: Constraint,
    pub excluded: bool,
    label: String,
}

impl FieldPredicate {
    fn matches(&self, item: &Wallpaper) -> bool {
        let matched = match (&self.constraint, self.field) {
            (Constraint::WorkshopId(id), Field::WorkshopId) => {
                item.engine_id().parse::<u64>() == Ok(*id)
            }
            (Constraint::Scalar(range), Field::Width) => range.matches(item.width),
            (Constraint::Scalar(range), Field::Height) => range.matches(item.height),
            (Constraint::Scalar(range), Field::Duration) => range.matches(item.duration_ms),
            (Constraint::Scalar(range), Field::FileSize) => range.matches(item.filesize),
            (Constraint::Resolution { width, height }, Field::Resolution) => {
                width.matches(item.width) && height.matches(item.height)
            }
            (Constraint::Name(needle), Field::Name) => name_contains(item.file_name(), needle),
            _ => false,
        };
        matched != self.excluded
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryChip {
    pub label: String,
    pub invalid: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FieldQuery {
    groups: Vec<Vec<FieldPredicate>>,
    invalid: Vec<String>,
}

impl FieldQuery {
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.invalid.is_empty()
    }

    pub fn hold_values(&self, applied: &Self) -> Self {
        if self.same_values(applied) {
            return self.clone();
        }
        let mut groups: Vec<_> = applied
            .groups
            .iter()
            .filter(|group| {
                holds_value(group)
                    || self.groups.iter().any(|typed| {
                        typed == *group
                            || holds_value(typed) && group.iter().all(|term| typed.contains(term))
                    })
            })
            .cloned()
            .collect();
        for group in self.groups.iter().filter(|group| !holds_value(group)) {
            if !groups.contains(group) {
                groups.push(group.clone());
            }
        }
        Self { groups, invalid: applied.invalid.clone() }
    }

    pub fn settled(&self, applied: &Self) -> Self {
        let invalid =
            self.invalid.iter().filter(|term| applied.invalid.contains(term)).cloned().collect();
        Self { groups: self.groups.clone(), invalid }
    }

    pub fn same_values(&self, other: &Self) -> bool {
        let values = |query: &Self| query.groups.iter().filter(|group| holds_value(group)).count();
        values(self) == values(other)
            && self.groups.iter().all(|group| !holds_value(group) || other.groups.contains(group))
            && self.invalid == other.invalid
    }

    pub fn unapplied(&self, applied: &Self) -> String {
        self.invalid
            .iter()
            .filter(|term| !applied.invalid.contains(term))
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn is_valid(&self) -> bool {
        self.invalid.is_empty()
    }

    #[cfg(test)]
    pub fn groups(&self) -> &[Vec<FieldPredicate>] {
        &self.groups
    }

    #[cfg(test)]
    pub fn invalid(&self) -> &[String] {
        &self.invalid
    }

    pub fn matches(&self, item: &Wallpaper) -> bool {
        self.invalid.is_empty()
            && self.groups.iter().all(|group| group.iter().any(|term| term.matches(item)))
    }

    pub fn chips(&self) -> Vec<QueryChip> {
        let mut chips: Vec<QueryChip> = self
            .groups
            .iter()
            .map(|group| QueryChip {
                label: group.iter().map(FieldPredicate::label).collect::<Vec<_>>().join(CHIP_OR),
                invalid: false,
            })
            .collect();
        chips.extend(
            self.invalid.iter().map(|label| QueryChip { label: label.clone(), invalid: true }),
        );
        chips
    }

    pub fn query_text(&self) -> String {
        self.groups
            .iter()
            .map(|group| group.iter().map(FieldPredicate::label).collect::<Vec<_>>().join(TEXT_OR))
            .chain(self.invalid.iter().cloned())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub struct Terms<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Terms<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_start();
        let first = text.chars().next()?;
        let end = if first == OR_BAR { OR_BAR.len_utf8() } else { term_end(text) };
        let (term, rest) = text.split_at(end);
        self.rest = rest;
        Some(term)
    }
}

pub fn terms(text: &str) -> Terms<'_> {
    Terms { rest: text }
}

pub fn is_query_term(term: &str) -> bool {
    term == OR_TERM || term.contains(':')
}

fn holds_value(group: &[FieldPredicate]) -> bool {
    group.iter().any(|term| term.field != Field::Name)
}

pub fn is_workshop_query(text: &str) -> bool {
    let digits = |value: &str| value.bytes().all(|byte| byte.is_ascii_digit());
    let joins = |term: &str| term == OR_TERM || term.eq_ignore_ascii_case(OR_WORD);
    let is_id = |term: &str| {
        let bare = term.strip_prefix(EXCLUDE).unwrap_or(term);
        bare.split_once(':').is_some_and(|(field, value)| {
            Field::parse(field) == Some(Field::WorkshopId) && digits(value)
        })
    };
    let text = text.trim();
    let mut ids = terms(text).filter(|&term| !joins(term)).peekable();
    !text.is_empty() && (digits(text) || (ids.peek().is_some() && ids.all(is_id)))
}

fn term_end(text: &str) -> usize {
    let word_end = text.find(|character: char| character.is_whitespace() || character == OR_BAR);
    let word_end = word_end.unwrap_or(text.len());
    let Some(quoted) = name_value(&text[..word_end]).and_then(|value| value.strip_prefix(QUOTE))
    else {
        return word_end;
    };
    let open = word_end - quoted.len();
    text[open..].find(QUOTE).map_or(text.len(), |close| open + close + QUOTE.len_utf8())
}

fn name_value(term: &str) -> Option<&str> {
    let bare = term.strip_prefix(EXCLUDE).unwrap_or(term);
    let (field, value) = bare.split_once(':')?;
    (Field::parse(field)? == Field::Name).then_some(value)
}

fn fold(character: char) -> char {
    match character {
        FINAL_SIGMA => SIGMA,
        DOTLESS_I => DOTTED_I,
        _ if character.is_whitespace() || NAME_GAPS.contains(&character) => NAME_GAP,
        _ => character,
    }
}

fn lowered(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().flat_map(char::to_lowercase)
}

fn folded(text: &str) -> impl Iterator<Item = char> + '_ {
    lowered(text).filter(|&character| character != DOT_ABOVE).map(fold)
}

fn leads(mut chars: impl Iterator<Item = char>, needle: &str) -> bool {
    needle.chars().all(|character| chars.next() == Some(character))
}

pub fn lowercase_starts_with(text: &str, prefix: &str) -> bool {
    if text.contains(CAPITAL_SIGMA) {
        return text.to_lowercase().starts_with(prefix);
    }
    leads(lowered(text), prefix)
}

fn name_contains(name: &str, needle: &str) -> bool {
    if name.is_ascii() && needle.is_ascii() {
        return name.as_bytes().windows(needle.len()).any(|window| {
            window.iter().zip(needle.bytes()).all(|(&byte, want)| {
                fold(char::from(byte.to_ascii_lowercase())) == char::from(want)
            })
        });
    }
    name.char_indices().any(|(start, _)| leads(folded(&name[start..]), needle))
}

pub fn parse_field_query(text: &str) -> FieldQuery {
    let text = text.to_lowercase();
    let tokens: Vec<&str> = terms(&text).collect();
    let mut query = FieldQuery::default();
    let mut previous = None;
    for (index, token) in tokens.iter().enumerate() {
        let Some(parsed) = parse_predicate(token) else { continue };
        let alternative = previous.is_some_and(|previous| {
            let connectors = &tokens[previous + 1..index];
            !connectors.is_empty()
                && connectors.iter().all(|connector| *connector == OR_TERM || *connector == OR_WORD)
        });
        match parsed {
            Ok(predicate) => {
                if alternative && let Some(group) = query.groups.last_mut() {
                    group.push(predicate);
                } else {
                    query.groups.push(vec![predicate]);
                }
            }
            Err(()) => query.invalid.push((*token).to_string()),
        }
        previous = Some(index);
    }
    query
}

pub fn strip_field_query(text: &str, tags: &[&str]) -> String {
    let is_field = |term: &str| !tags.contains(&term) && is_field_term(term);
    if !terms(text).any(is_field) {
        return text.to_string();
    }
    terms(text)
        .filter(|term| {
            !is_field(term)
                && *term != OR_TERM
                && !term.eq_ignore_ascii_case(AND_WORD)
                && !term.eq_ignore_ascii_case(OR_WORD)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn workshop_id(token: &str) -> Option<u64> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    parse_pixels(token).ok()
}

fn is_field_term(token: &str) -> bool {
    let bare = token.trim_start_matches(EXCLUDE);
    workshop_id(bare).is_some()
        || bare.split_once(':').and_then(|(field, _)| Field::parse(field)).is_some()
}

fn parse_predicate(token: &str) -> Option<Result<FieldPredicate, ()>> {
    let (excluded, bare) =
        token.strip_prefix(EXCLUDE).map_or((false, token), |value| (true, value));
    let (field, expression) = if workshop_id(bare).is_some() {
        (Field::WorkshopId, bare)
    } else {
        let (field, expression) = bare.split_once(':')?;
        (Field::parse(field)?, expression)
    };
    if field == Field::Name {
        return name_predicate(expression, excluded).map(Ok);
    }
    let parsed = parse_constraint(field, expression).map(|constraint| FieldPredicate {
        field,
        excluded,
        label: format!(
            "{}{key}:{}",
            exclusion(excluded),
            if let Constraint::WorkshopId(id) = constraint {
                id.to_string()
            } else {
                expression.to_string()
            },
            key = field.key()
        ),
        constraint,
    });
    Some(parsed)
}

fn name_predicate(expression: &str, excluded: bool) -> Option<FieldPredicate> {
    let value = expression
        .strip_prefix(QUOTE)
        .map_or(expression, |open| open.strip_suffix(QUOTE).unwrap_or(open));
    let needle: String = folded(value).collect();
    if value.trim().is_empty() || needle.is_empty() {
        return None;
    }
    let quoted = value.contains(|character: char| character.is_whitespace() || character == OR_BAR);
    let shown = if quoted { format!("{QUOTE}{value}{QUOTE}") } else { value.to_string() };
    Some(FieldPredicate {
        field: Field::Name,
        constraint: Constraint::Name(needle),
        excluded,
        label: format!("{}{NAME_KEY}:{shown}", exclusion(excluded)),
    })
}

const fn exclusion(excluded: bool) -> &'static str {
    if excluded { EXCLUDE } else { "" }
}

fn parse_constraint(field: Field, expression: &str) -> Result<Constraint, ()> {
    if field == Field::WorkshopId {
        return workshop_id(expression).map(Constraint::WorkshopId).ok_or(());
    }
    if expression.is_empty() {
        return Err(());
    }
    if field == Field::Resolution {
        parse_resolution_constraint(expression)
    } else {
        parse_scalar_constraint(field, expression).map(Constraint::Scalar)
    }
}

fn parse_scalar_constraint(field: Field, expression: &str) -> Result<NumericRange, ()> {
    if let Some(value) = expression.strip_prefix(">=") {
        return Ok(lower_range(parse_measure(field, value)?, true));
    }
    if let Some(value) = expression.strip_prefix('>') {
        return Ok(lower_range(parse_measure(field, value)?, false));
    }
    if let Some(value) = expression.strip_prefix("<=") {
        return Ok(upper_range(parse_measure(field, value)?, true));
    }
    if let Some(value) = expression.strip_prefix('<') {
        return Ok(upper_range(parse_measure(field, value)?, false));
    }
    let expression = expression.strip_prefix('=').unwrap_or(expression);
    if let Some((lower, upper)) = expression.split_once("..") {
        let lower = (!lower.is_empty())
            .then(|| {
                parse_measure(field, lower).map(|value| NumericBound { value, inclusive: true })
            })
            .transpose()?;
        let upper = (!upper.is_empty())
            .then(|| {
                parse_measure(field, upper).map(|value| NumericBound { value, inclusive: true })
            })
            .transpose()?;
        if lower.is_none() && upper.is_none() {
            return Err(());
        }
        if lower.zip(upper).is_some_and(|(lower, upper)| lower.value > upper.value) {
            return Err(());
        }
        return Ok(NumericRange { lower, upper });
    }
    Ok(NumericRange::exact(parse_measure(field, expression)?))
}

fn parse_resolution_constraint(expression: &str) -> Result<Constraint, ()> {
    let (operator, expression) = if let Some(value) = expression.strip_prefix(">=") {
        (Some((true, true)), value)
    } else if let Some(value) = expression.strip_prefix('>') {
        (Some((true, false)), value)
    } else if let Some(value) = expression.strip_prefix("<=") {
        (Some((false, true)), value)
    } else if let Some(value) = expression.strip_prefix('<') {
        (Some((false, false)), value)
    } else {
        (None, expression.strip_prefix('=').unwrap_or(expression))
    };
    if let Some((lower, inclusive)) = operator {
        let (width, height) = parse_resolution_value(expression)?;
        let width =
            if lower { lower_range(width, inclusive) } else { upper_range(width, inclusive) };
        let height =
            if lower { lower_range(height, inclusive) } else { upper_range(height, inclusive) };
        return Ok(Constraint::Resolution { width, height });
    }
    if let Some((lower, upper)) = expression.split_once("..") {
        if lower.is_empty() && upper.is_empty() {
            return Err(());
        }
        let from = (!lower.is_empty()).then(|| parse_resolution_value(lower)).transpose()?;
        let to = (!upper.is_empty()).then(|| parse_resolution_value(upper)).transpose()?;
        if from.zip(to).is_some_and(|(from, to)| from.0 > to.0 || from.1 > to.1) {
            return Err(());
        }
        let width = NumericRange {
            lower: from.map(|value| NumericBound { value: value.0, inclusive: true }),
            upper: to.map(|value| NumericBound { value: value.0, inclusive: true }),
        };
        let height = NumericRange {
            lower: from.map(|value| NumericBound { value: value.1, inclusive: true }),
            upper: to.map(|value| NumericBound { value: value.1, inclusive: true }),
        };
        return Ok(Constraint::Resolution { width, height });
    }
    let (width, height) = parse_resolution_value(expression)?;
    Ok(Constraint::Resolution {
        width: NumericRange::exact(width),
        height: NumericRange::exact(height),
    })
}

fn lower_range(value: u64, inclusive: bool) -> NumericRange {
    NumericRange { lower: Some(NumericBound { value, inclusive }), upper: None }
}

fn upper_range(value: u64, inclusive: bool) -> NumericRange {
    NumericRange { lower: None, upper: Some(NumericBound { value, inclusive }) }
}

fn parse_resolution_value(value: &str) -> Result<(u64, u64), ()> {
    let (width, height) = value.split_once(['x', '×']).ok_or(())?;
    Ok((parse_pixels(width)?, parse_pixels(height)?))
}

fn parse_measure(field: Field, value: &str) -> Result<u64, ()> {
    match field {
        Field::Width | Field::Height => parse_pixels(value),
        Field::Duration => parse_scaled(value, duration_unit),
        Field::FileSize => parse_scaled(value, size_unit),
        Field::Resolution | Field::WorkshopId | Field::Name => Err(()),
    }
}

fn parse_pixels(value: &str) -> Result<u64, ()> {
    let number = value.strip_suffix("px").unwrap_or(value);
    let parsed = number.parse::<u64>().map_err(|_| ())?;
    (parsed > 0).then_some(parsed).ok_or(())
}

fn parse_scaled(value: &str, unit: fn(&str) -> (&str, f64)) -> Result<u64, ()> {
    let (number, scale) = unit(value);
    let number = number.parse::<f64>().map_err(|_| ())?;
    let scaled = number * scale;
    if !scaled.is_finite() || scaled <= 0.0 || scaled > u64::MAX as f64 {
        return Err(());
    }
    Ok(scaled.round() as u64)
}

fn duration_unit(value: &str) -> (&str, f64) {
    for (suffix, scale) in
        [("ms", 1.0), ("s", 1_000.0), ("min", 60_000.0), ("m", 60_000.0), ("h", 3_600_000.0)]
    {
        if let Some(number) = value.strip_suffix(suffix) {
            return (number, scale);
        }
    }
    (value, 1_000.0)
}

fn size_unit(value: &str) -> (&str, f64) {
    for (suffix, scale) in [
        ("tib", 1024_f64.powi(4)),
        ("gib", 1024_f64.powi(3)),
        ("mib", 1024_f64.powi(2)),
        ("kib", 1024.0),
        ("tb", 1000_f64.powi(4)),
        ("gb", 1000_f64.powi(3)),
        ("mb", 1000_f64.powi(2)),
        ("kb", 1000.0),
        ("b", 1.0),
    ] {
        if let Some(number) = value.strip_suffix(suffix) {
            return (number, scale);
        }
    }
    (value, 1.0)
}
