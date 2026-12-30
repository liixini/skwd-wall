use fluent::FluentArgs;
use iced::{Point, Rectangle, Size};

use crate::domain::library::filter::{ALL_WALLPAPERS, ANY_COLOUR, DEFAULT_SORT};
use crate::i18n::{format, tr, tr_args};

use super::super::super::calm::{Piece as CalmPiece, Token as CalmToken, sentinel, split};
use super::super::super::color::swatch_title;
use super::super::super::misc::{UI_FONT, cached_line_width};
use super::super::action::BarAction;
use super::super::catalog::{MENU_MAX_ROWS, ORIENTS, SORTS, SWATCH_HUES, TYPES, sort_label_key};
use super::super::menu::{MenuKind, folder_short_label};
use super::facets::{
    FACETS, FacetCell, FacetPlace, FacetsLayout, Group, Look, count_of, look_of, option_of,
    task_lines,
};
use super::layout::shift_rows;
use super::types::{BarItem, BarModel};

pub struct SentencePlate {
    pub height: f32,
    pub pad: f32,
    pub tail: f32,
    pub rule_top: f32,
    pub rule_height: f32,
}

pub struct WordSpec {
    pub size: f32,
    pub space: f32,
    pub underline: f32,
    pub accent: f32,
    pub swatch_rise: f32,
}

pub struct CountSpec {
    pub size: f32,
    pub gap: f32,
}

pub struct IconRun {
    pub gap: f32,
    pub rule: f32,
}

pub struct IconSpec {
    pub pitch: f32,
    pub pick: IconRun,
    pub tools: IconRun,
}

pub struct MosaicSpec {
    pub columns: usize,
    pub tiles: usize,
    pub width: f32,
    pub height: f32,
}

pub struct ListSpec {
    pub gap: f32,
    pub pad: f32,
    pub row: f32,
    pub cell: f32,
    pub columns: usize,
    pub gutter: f32,
    pub lift: f32,
    pub swatch: f32,
    pub swatch_x: f32,
    pub swatch_y: f32,
    pub text_at: f32,
    pub bare_at: f32,
    pub text: f32,
    pub count: f32,
    pub count_inset: f32,
    pub spread: f32,
    pub caret: f32,
    pub fill: f32,
    pub empty: f32,
    pub mosaic: MosaicSpec,
}

pub struct SentenceSpec {
    pub plate: SentencePlate,
    pub words: WordSpec,
    pub count: CountSpec,
    pub icons: IconSpec,
    pub list: ListSpec,
    pub task_below: f32,
}

pub const SENTENCE: SentenceSpec = SentenceSpec {
    plate: SentencePlate { height: 46.0, pad: 22.0, tail: 43.0, rule_top: 12.0, rule_height: 22.0 },
    words: WordSpec { size: 16.0, space: 6.0, underline: 11.0, accent: 2.0, swatch_rise: 1.0 },
    count: CountSpec { size: 11.0, gap: 22.0 },
    icons: IconSpec {
        pitch: 26.0,
        pick: IconRun { gap: 13.0, rule: 0.0 },
        tools: IconRun { gap: 10.0, rule: 5.0 },
    },
    list: ListSpec {
        gap: 12.0,
        pad: 12.0,
        row: 30.0,
        cell: 116.0,
        columns: 4,
        gutter: 6.0,
        lift: 4.0,
        swatch: 14.0,
        swatch_x: 8.0,
        swatch_y: 6.0,
        text_at: 30.0,
        bare_at: 8.0,
        text: 11.0,
        count: 10.0,
        count_inset: 8.0,
        spread: 12.0,
        caret: 7.0,
        fill: 0.97,
        empty: 0.35,
        mosaic: MosaicSpec { columns: 4, tiles: 12, width: 3.5, height: 4.7 },
    },
    task_below: 16.0,
};

const SENTENCE_KEY: &str = "filter-sentence";
const COUNT_KEY: &str = "filter-sentence-count";
const HIDDEN: &str = "hidden";
const OPENING: &str = "([{（「『【〔‘“«";
const VARIABLES: [&str; 6] = ["type", "shape", "size", "folder", "colour", "sort"];

struct Words {
    word: &'static str,
    list: &'static str,
}

const KIND_WORDS: [Words; 4] = [
    Words { word: "filter-sentence-type-all", list: "filter-sentence-list-type-all" },
    Words { word: "filter-sentence-type-static", list: "filter-sentence-list-type-static" },
    Words { word: "filter-sentence-type-video", list: "filter-sentence-list-type-video" },
    Words { word: "filter-sentence-type-we", list: "filter-sentence-list-type-we" },
];
const SHAPE_WORDS: [Words; 3] = [
    Words { word: "filter-sentence-shape-any", list: "filter-sentence-list-shape-any" },
    Words { word: "filter-sentence-shape-wide", list: "filter-sentence-list-shape-wide" },
    Words { word: "filter-sentence-shape-tall", list: "filter-sentence-list-shape-tall" },
];
const SIZE_ANY: Words =
    Words { word: "filter-sentence-size-any", list: "filter-sentence-list-size-any" };
const FOLDER_ANY: Words =
    Words { word: "filter-sentence-folder-all", list: "filter-sentence-list-folder-all" };
const COLOUR_ANY: Words =
    Words { word: "filter-sentence-colour-any", list: "filter-sentence-list-colour-any" };
const COLOUR_WORDS: [&str; 13] = [
    "filter-sentence-colour-red",
    "filter-sentence-colour-orange",
    "filter-sentence-colour-yellow",
    "filter-sentence-colour-lime",
    "filter-sentence-colour-green",
    "filter-sentence-colour-mint",
    "filter-sentence-colour-cyan",
    "filter-sentence-colour-azure",
    "filter-sentence-colour-blue",
    "filter-sentence-colour-purple",
    "filter-sentence-colour-magenta",
    "filter-sentence-colour-pink",
    "filter-sentence-colour-grey",
];
const SORT_WORDS: [&str; 7] = [
    "filter-sentence-sort-date",
    "filter-sentence-sort-recent",
    "filter-sentence-sort-color",
    "filter-sentence-sort-pop",
    "filter-sentence-sort-richness",
    "filter-sentence-sort-minimalist",
    "filter-sentence-sort-res",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clause {
    Kind,
    Shape,
    Size,
    Folder,
    Colour,
    Sort,
}

impl Clause {
    pub const ALL: [Self; 6] =
        [Self::Kind, Self::Shape, Self::Size, Self::Folder, Self::Colour, Self::Sort];

    pub const fn key(self) -> &'static str {
        VARIABLES[self as usize]
    }

    pub const fn group(self) -> Group {
        match self {
            Self::Kind => Group::Kind,
            Self::Shape => Group::Shape,
            Self::Size => Group::Size,
            Self::Folder => Group::Folder,
            Self::Colour => Group::Colour,
            Self::Sort => Group::Sort,
        }
    }

    pub fn columns(self) -> usize {
        if self == Self::Colour { SENTENCE.list.columns } else { 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Plain,
    Swatch(usize),
    Mosaic,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub label: String,
    pub mark: Mark,
    pub count: Option<usize>,
    pub active: bool,
    pub action: BarAction,
}

impl Choice {
    pub fn enabled(&self) -> bool {
        self.active || self.count != Some(0)
    }
}

#[derive(Clone, Debug)]
pub struct List {
    pub clause: Clause,
    pub choices: Vec<Choice>,
    pub cell: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Joint,
    Count,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub text: String,
    pub rect: Rectangle,
    pub tone: Tone,
}

#[derive(Clone, Debug)]
pub struct Sentence {
    pub pieces: Vec<Piece>,
    pub lists: Vec<List>,
    pub folders: Vec<usize>,
    pub open: Option<Clause>,
}

impl Sentence {
    pub fn list(&self, clause: Clause) -> Option<&List> {
        self.lists.iter().find(|list| list.clause == clause)
    }

    pub fn entries(&self, clause: Clause) -> usize {
        if clause == Clause::Folder {
            return self.folders.len();
        }
        self.list(clause).map_or(0, |list| list.choices.len())
    }

    pub fn rows(&self) -> Option<usize> {
        let open = self.open?;
        Some(self.entries(open).div_ceil(open.columns()))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Popup {
    pub rect: Rectangle,
    pub caret: f32,
    pub columns: usize,
    pub cell: f32,
    pub up: bool,
    pub scale: f32,
}

impl Popup {
    pub fn cell_box(&self, index: usize, scroll: f32, rtl: bool) -> Rectangle {
        let list = &SENTENCE.list;
        let scale = self.scale;
        let (row, column) = (index / self.columns, index % self.columns);
        let column = if rtl { self.columns - 1 - column } else { column };
        let gutter = list.gutter * scale;
        let inner = Point::new(self.rect.x + list.pad * scale, self.rect.y + list.pad * scale);
        let x = inner.x + column as f32 * self.cell + if rtl { gutter } else { 0.0 };
        let y = inner.y + row as f32 * list.row * scale - scroll;
        Rectangle::new(
            Point::new(x, y),
            Size::new(self.cell - gutter, (list.row - list.lift) * scale),
        )
    }

    pub fn shows(&self, cell: Rectangle) -> bool {
        let edge = FACETS.plate.hairline;
        let bottom = self.rect.y + self.rect.height - edge;
        cell.y >= self.rect.y + edge && cell.y + cell.height <= bottom
    }
}

pub fn popup(model: &BarModel, clause: Clause, cell: f32, scale: f32) -> Option<Popup> {
    let layout = model.facets.as_ref()?;
    let anchor = model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Clause(word)) if word == clause))?;
    let list = &SENTENCE.list;
    let columns = clause.columns();
    let width = columns as f32 * cell + list.pad * 2.0 * scale;
    let height = (model.menu_visible_rows as f32 * list.row + list.pad * 2.0) * scale;
    let caret = anchor.x + anchor.w * 0.5;
    let x = (caret - width * 0.5).min(model.width - width).max(0.0);
    let plate = layout.plate;
    let gap = list.gap * scale;
    let y = if model.menu_up { plate.y - gap - height } else { plate.y + plate.height + gap };
    let rect = Rectangle::new(Point::new(x, y), Size::new(width, height));
    Some(Popup { rect, caret, columns, cell, up: model.menu_up, scale })
}

pub fn cell_width(lead: f32, label: &str, count: Option<usize>, scale: f32) -> f32 {
    let list = &SENTENCE.list;
    let text = cached_line_width(label, list.text * scale, UI_FONT);
    let number = count.map_or(0.0, |count| {
        let width = cached_line_width(&count.to_string(), list.count * scale, UI_FONT);
        width + list.spread * scale
    });
    let content = lead + text + number + (list.count_inset + list.gutter) * scale;
    content.max(list.cell * scale)
}

pub(super) fn popup_space(
    items: &mut [BarItem],
    swatch_at: &mut Option<(f32, f32)>,
    rows: usize,
    scale: f32,
    menu_up: bool,
) -> f32 {
    let list = &SENTENCE.list;
    let height = (list.gap + list.pad * 2.0 + rows.min(MENU_MAX_ROWS) as f32 * list.row) * scale;
    if menu_up {
        shift_rows(items, swatch_at, height);
    }
    height
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Word(Clause),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Token {
    pub(super) part: Part,
    pub(super) spaced: bool,
}

pub(super) fn phrase(shown: &[Clause]) -> String {
    let mut args = FluentArgs::new();
    for clause in Clause::ALL {
        let mark = sentinel(clause as u32).filter(|_| shown.contains(&clause));
        args.set(clause.key(), mark.map_or_else(|| HIDDEN.to_owned(), String::from));
    }
    format(SENTENCE_KEY, &args)
}

pub(super) fn tokens(resolved: &str, shown: &[Clause]) -> Vec<Token> {
    let slots = Clause::ALL
        .into_iter()
        .map(|clause| {
            let word = CalmPiece::token(clause as u64, "", CalmToken::Menu, ());
            if shown.contains(&clause) { vec![word] } else { Vec::new() }
        })
        .collect();
    let mut tokens = Vec::new();
    let mut spaced = false;
    for piece in split(resolved, slots) {
        match piece {
            CalmPiece::Token { key, .. } => {
                let part = Part::Word(Clause::ALL[key as usize]);
                tokens.push(Token { part, spaced: std::mem::take(&mut spaced) });
            }
            CalmPiece::Plain(text) => {
                for (at, run) in text.split(char::is_whitespace).enumerate() {
                    spaced |= at > 0 && !tokens.is_empty();
                    if !run.is_empty() {
                        let part = Part::Text(run.to_owned());
                        tokens.push(Token { part, spaced: std::mem::take(&mut spaced) });
                    }
                }
            }
            _ => {}
        }
    }
    tokens
}

fn breakable(before: Option<char>, after: Option<char>) -> bool {
    after.is_some_and(char::is_alphanumeric) && before.is_some_and(|ch| !OPENING.contains(ch))
}

fn slot(keys: impl IntoIterator<Item = &'static str>, key: &str) -> Option<usize> {
    keys.into_iter().position(|held| held == key)
}

fn preset_label(key: &str, place: &FacetPlace<'_>) -> String {
    let preset = place.presets.iter().find(|preset| preset.key() == key);
    preset.map_or_else(|| key.to_owned(), |preset| preset.label.clone())
}

fn colour_slot(colour: i64) -> Option<usize> {
    SWATCH_HUES.iter().position(|&hue| hue == colour)
}

fn word_text(clause: Clause, place: &FacetPlace<'_>) -> (String, bool) {
    let filters = place.filters;
    match clause {
        Clause::Kind => {
            let at = slot(TYPES, &filters.kind).unwrap_or_default();
            (tr(KIND_WORDS[at].word).to_owned(), !filters.kind.is_empty())
        }
        Clause::Shape => {
            let at = slot(ORIENTS, &filters.orient).unwrap_or_default();
            (tr(SHAPE_WORDS[at].word).to_owned(), !filters.orient.is_empty())
        }
        Clause::Size if filters.resolution.is_empty() => (tr(SIZE_ANY.word).to_owned(), false),
        Clause::Size => (preset_label(&filters.resolution, place), true),
        Clause::Folder if filters.folder == ALL_WALLPAPERS => {
            (tr(FOLDER_ANY.word).to_owned(), false)
        }
        Clause::Folder => (folder_short_label(&filters.folder, place.folders), true),
        Clause::Colour => match colour_slot(filters.color) {
            Some(at) => (tr(COLOUR_WORDS[at]).to_owned(), true),
            None => (tr(COLOUR_ANY.word).to_owned(), false),
        },
        Clause::Sort => {
            let modes = SORTS.map(|(mode, _)| mode);
            let at = slot(modes, &filters.sort).or_else(|| slot(modes, DEFAULT_SORT));
            (tr(SORT_WORDS[at.unwrap_or_default()]).to_owned(), filters.sort != DEFAULT_SORT)
        }
    }
}

fn word(clause: Clause, place: &FacetPlace<'_>) -> BarItem {
    let (label, changed) = word_text(clause, place);
    BarItem {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
        skew: 0.0,
        label,
        nerd: false,
        text_size: SENTENCE.words.size * place.scale,
        swatch: None,
        notice: None,
        active: changed,
        enabled: true,
        action: Some(BarAction::Clause(clause)),
        z: 1,
    }
}

fn choice_label(item: &BarItem, option: Option<&str>, place: &FacetPlace<'_>) -> String {
    match item.action.as_ref() {
        Some(BarAction::SetType { key, .. }) => {
            tr(KIND_WORDS[slot(TYPES, key).unwrap_or_default()].list).to_owned()
        }
        Some(BarAction::Orient(_)) => {
            let shape = slot(ORIENTS, option.unwrap_or_default()).unwrap_or_default();
            tr(SHAPE_WORDS[shape].list).to_owned()
        }
        Some(BarAction::Resolution(_)) => preset_label(option.unwrap_or_default(), place),
        Some(BarAction::Sort(mode)) => tr(sort_label_key(mode)).to_owned(),
        _ => {
            item.swatch.map_or_else(|| item.label.clone(), |swatch| swatch_title(swatch).to_owned())
        }
    }
}

fn choice(item: &BarItem, place: &FacetPlace<'_>) -> Option<Choice> {
    let action = item.action.clone()?;
    let option = option_of(item, place.filters);
    let count = count_of(item, option.as_deref(), place.facets);
    let label = choice_label(item, option.as_deref(), place);
    let mark = item.swatch.map_or(Mark::Plain, Mark::Swatch);
    Some(Choice { label, mark, count, active: item.active, action })
}

fn any_choice(clause: Clause, place: &FacetPlace<'_>) -> Option<Choice> {
    let filters = place.filters;
    let released = &place.facets.counts.released;
    let (key, count, active, action, mark) = match clause {
        Clause::Shape => (
            SHAPE_WORDS[0].list,
            released.shape,
            filters.orient.is_empty(),
            BarAction::Orient(String::new()),
            Mark::Plain,
        ),
        Clause::Size => (
            SIZE_ANY.list,
            released.size,
            filters.resolution.is_empty(),
            BarAction::Resolution(String::new()),
            Mark::Plain,
        ),
        Clause::Colour => (
            COLOUR_ANY.list,
            released.colour,
            filters.color == ANY_COLOUR,
            BarAction::Color(ANY_COLOUR),
            Mark::Mosaic,
        ),
        Clause::Kind | Clause::Folder | Clause::Sort => return None,
    };
    Some(Choice { label: tr(key).to_owned(), mark, count: Some(count), active, action })
}

fn list(clause: Clause, items: &[BarItem], place: &FacetPlace<'_>) -> Option<List> {
    if clause == Clause::Folder {
        return None;
    }
    let members = items.iter().filter(|item| Group::of(item) == Some(clause.group()));
    let choices: Vec<Choice> = any_choice(clause, place)
        .into_iter()
        .chain(members.filter_map(|item| choice(item, place)))
        .collect();
    let spec = &SENTENCE.list;
    let scale = place.scale;
    let lead = if clause == Clause::Colour { spec.text_at } else { spec.bare_at } * scale;
    let cell = if clause == Clause::Colour {
        spec.cell * scale
    } else {
        choices
            .iter()
            .map(|choice| cell_width(lead, &choice.label, choice.count, scale))
            .fold(spec.cell * scale, f32::max)
    };
    Some(List { clause, choices, cell })
}

enum Unit {
    Word(usize),
    Text(String, Tone),
    Icons(Vec<usize>, &'static IconRun),
}

struct Laid {
    unit: Unit,
    width: f32,
    gap: f32,
    breaks: bool,
}

fn units(shown: &[Clause], items: &[BarItem], place: &FacetPlace<'_>) -> Vec<Laid> {
    let scale = place.scale;
    let words = &SENTENCE.words;
    let size = words.size * scale;
    let measure = |text: &str, size: f32| cached_line_width(text, size, UI_FONT);
    let mut laid = Vec::new();
    let mut before = None;
    for token in tokens(&phrase(shown), shown) {
        let gap = if token.spaced { words.space * scale } else { 0.0 };
        let (unit, text) = match token.part {
            Part::Word(clause) => {
                let index = shown.iter().position(|held| *held == clause).unwrap_or_default();
                (Unit::Word(index), items[index].label.clone())
            }
            Part::Text(text) => (Unit::Text(text.clone(), Tone::Joint), text),
        };
        let breaks = token.spaced || breakable(before, text.chars().next());
        before = text.chars().next_back();
        laid.push(Laid { unit, width: measure(&text, size), gap, breaks });
    }
    let counts = place.facets.counts;
    let count = tr_args!(COUNT_KEY, shown => counts.total, total => counts.library);
    let count_size = SENTENCE.count.size * scale;
    let width = measure(&count, count_size);
    let gap = SENTENCE.count.gap * scale;
    laid.push(Laid { unit: Unit::Text(count, Tone::Count), width, gap, breaks: true });
    let icons = &SENTENCE.icons;
    for (group, run) in [(Group::Pick, &icons.pick), (Group::Tools, &icons.tools)] {
        let members: Vec<usize> =
            (0..items.len()).filter(|&index| Group::of(&items[index]) == Some(group)).collect();
        if members.is_empty() {
            continue;
        }
        let width = members.len() as f32 * icons.pitch * scale;
        laid.push(Laid {
            unit: Unit::Icons(members, run),
            width,
            gap: run.gap * scale,
            breaks: true,
        });
    }
    laid
}

struct Line {
    width: f32,
    icons: bool,
}

fn flow(laid: &[Laid], limit: f32) -> (Vec<(usize, f32)>, Vec<Line>) {
    let mut spots = Vec::with_capacity(laid.len());
    let mut lines = Vec::new();
    let mut line = Line { width: 0.0, icons: false };
    for unit in laid {
        let fresh = spots.is_empty();
        let mut gap = if fresh { 0.0 } else { unit.gap };
        if !fresh && unit.breaks && line.width + gap + unit.width > limit {
            lines.push(std::mem::replace(&mut line, Line { width: 0.0, icons: false }));
            gap = 0.0;
        }
        spots.push((lines.len(), line.width + gap));
        line.width += gap + unit.width;
        line.icons = matches!(unit.unit, Unit::Icons(..));
    }
    lines.push(line);
    (spots, lines)
}

fn place_item(item: &mut BarItem, at: Point, size: Size) {
    (item.x, item.y, item.w, item.h, item.skew) = (at.x, at.y, size.width, size.height, 0.0);
}

fn cells(items: &[BarItem], colour: Option<usize>) -> Vec<Option<FacetCell>> {
    let cell = |look, group| FacetCell { look, group, option: None, count: None };
    items
        .iter()
        .map(|item| match item.action {
            Some(BarAction::Clause(clause)) => {
                let swatch = colour.filter(|_| clause == Clause::Colour);
                Some(cell(Look::Word { swatch }, clause.group()))
            }
            _ => Group::of(item).map(|group| cell(look_of(item), group)),
        })
        .collect()
}

pub(super) fn lay_sentence(items: &mut Vec<BarItem>, place: &FacetPlace<'_>) -> FacetsLayout {
    let scale = place.scale;
    items.sort_by_key(|item| {
        let group = Group::of(item);
        (group.is_none(), group)
    });
    let shown: Vec<Clause> = Clause::ALL
        .into_iter()
        .filter(|clause| items.iter().any(|item| Group::of(item) == Some(clause.group())))
        .collect();
    let lists = shown.iter().filter_map(|&clause| list(clause, items, place)).collect();
    let clausal = |group: Group| shown.iter().any(|clause| clause.group() == group);
    items.retain(|item| Group::of(item).is_none_or(|group| !clausal(group)));
    items.splice(0..0, shown.iter().map(|&clause| word(clause, place)));
    let laid = units(&shown, items, place);
    let plate = &SENTENCE.plate;
    let (height, pad) = (plate.height * scale, plate.pad * scale);
    let limit = if place.max_width > 0.0 { place.max_width - pad * 2.0 } else { f32::MAX };
    let (spots, lines) = flow(&laid, limit);
    let mut rules = Vec::new();
    let mut pieces = Vec::new();
    let pitch = SENTENCE.icons.pitch * scale;
    for (unit, &(line, x)) in laid.into_iter().zip(&spots) {
        let top = line as f32 * height;
        let at = Point::new(pad + x, top);
        match unit.unit {
            Unit::Word(index) => place_item(&mut items[index], at, Size::new(unit.width, height)),
            Unit::Text(text, tone) => {
                let rect = Rectangle::new(at, Size::new(unit.width, height));
                pieces.push(Piece { text, rect, tone });
            }
            Unit::Icons(members, run) => {
                for (step, index) in members.into_iter().enumerate() {
                    let cell = Point::new(at.x + step as f32 * pitch, top);
                    place_item(&mut items[index], cell, Size::new(pitch, height));
                }
                if x > 0.0 {
                    let rule = Point::new(at.x - run.rule * scale, top + plate.rule_top * scale);
                    let size = Size::new(FACETS.plate.hairline, plate.rule_height * scale);
                    rules.push(Rectangle::new(rule, size));
                }
            }
        }
    }
    let width = lines
        .iter()
        .map(|line| pad + line.width + if line.icons { plate.tail * scale } else { pad })
        .fold(0.0, f32::max);
    let size = Size::new(width, lines.len() as f32 * height);
    let colour = colour_slot(place.filters.color);
    let open = place.menu.and_then(|menu| match menu {
        MenuKind::Folders => Some(Clause::Folder),
        MenuKind::Clause(clause) => Some(clause),
        MenuKind::Backends => None,
    });
    let sentence = Sentence {
        pieces,
        lists,
        folders: place.facets.counts.folders.clone(),
        open: open.filter(|clause| shown.contains(clause)),
    };
    let mut layout = FacetsLayout {
        plate: Rectangle::new(Point::ORIGIN, size),
        rules,
        cells: cells(items, colour),
        sequence: Vec::new(),
        kind: place.filters.kind.clone(),
        scale,
        sentence: Some(sentence),
    };
    task_lines(items, &mut layout, SENTENCE.task_below);
    layout
}

#[cfg(test)]
#[path = "sentence_tests.rs"]
mod tests;
