use iced::{Point, Rectangle, Size};

use crate::domain::library::filter::{FacetAxes, Filters, ResolutionPreset};
use crate::i18n::capitals;

use super::super::super::misc::{UI_FONT, cached_line_width};
use super::super::action::BarAction;
use super::super::catalog::{ORIENTS, SWATCH_HUES, TYPES, orient_label};
use super::super::menu::MenuKind;
use super::super::plate::HAIRLINE;
use super::super::view::split_icon_label;
use super::sentence::Sentence;
use super::types::{BarFacets, BarItem, BarShow};

pub struct PlateSpec {
    pub height: f32,
    pub pad: f32,
    pub group_gap: f32,
    pub rule_at: f32,
    pub rule_inset: f32,
    pub hairline: f32,
}

pub struct CellSpec {
    pub label: f32,
    pub count: f32,
    pub glyph: f32,
    pub rise: f32,
    pub fall: f32,
    pub text_pad: f32,
    pub icon_w: f32,
    pub underline: f32,
    pub text_inset: f32,
    pub icon_inset: f32,
}

pub struct DropSpec {
    pub pad: f32,
    pub glyph: f32,
    pub glyph_at: f32,
    pub text_at: f32,
    pub arrow_at: f32,
    pub arrow: f32,
}

pub struct BarsSpec {
    pub pitch: f32,
    pub width: f32,
    pub inset: f32,
    pub pad: f32,
    pub floor: f32,
    pub least: f32,
    pub range: f32,
}

pub struct TaskSpec {
    pub below: f32,
    pub pitch: f32,
    pub height: f32,
    pub dot: f32,
    pub text_at: f32,
    pub text: f32,
    pub rule_at: f32,
    pub lead: f32,
    pub step: f32,
}

pub struct FacetInk {
    pub plate: f32,
    pub tip: f32,
    pub edge: f32,
    pub rule: f32,
    pub dim: f32,
    pub faint: f32,
    pub ghost: f32,
}

pub struct FacetSpec {
    pub plate: PlateSpec,
    pub cell: CellSpec,
    pub drop: DropSpec,
    pub bars: BarsSpec,
    pub task: TaskSpec,
    pub ink: FacetInk,
}

pub const FACETS: FacetSpec = FacetSpec {
    plate: PlateSpec {
        height: 52.0,
        pad: 14.0,
        group_gap: 14.0,
        rule_at: 6.0,
        rule_inset: 12.0,
        hairline: HAIRLINE,
    },
    cell: CellSpec {
        label: 10.0,
        count: 9.0,
        glyph: 14.0,
        rise: 6.0,
        fall: 10.0,
        text_pad: 24.0,
        icon_w: 28.0,
        underline: 8.0,
        text_inset: 8.0,
        icon_inset: 6.0,
    },
    drop: DropSpec {
        pad: 44.0,
        glyph: 12.0,
        glyph_at: 14.0,
        text_at: 26.0,
        arrow_at: 30.0,
        arrow: 9.0,
    },
    bars: BarsSpec {
        pitch: 15.0,
        width: 12.0,
        inset: 1.0,
        pad: 4.0,
        floor: 12.0,
        least: 4.0,
        range: 26.0,
    },
    task: TaskSpec {
        below: 24.0,
        pitch: 24.0,
        height: 20.0,
        dot: 2.5,
        text_at: 10.0,
        text: 10.0,
        rule_at: 9.0,
        lead: 18.0,
        step: 14.0,
    },
    ink: FacetInk {
        plate: 0.94,
        tip: 0.98,
        edge: 0.28,
        rule: 0.16,
        dim: 0.72,
        faint: 0.42,
        ghost: 0.22,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Kind,
    Shape,
    Size,
    Folder,
    Sort,
    Pick,
    Colour,
    Tools,
}

impl Group {
    pub(in crate::frontend::ui::bar) fn of(item: &BarItem) -> Option<Self> {
        if item.swatch.is_some() {
            return Some(Self::Colour);
        }
        item.edit_id()?;
        Some(match item.action {
            Some(BarAction::SetType { .. }) => Self::Kind,
            Some(BarAction::Orient(_)) => Self::Shape,
            Some(BarAction::Resolution(_)) => Self::Size,
            Some(BarAction::FolderToggle) => Self::Folder,
            Some(BarAction::Sort(_)) => Self::Sort,
            Some(BarAction::Favs | BarAction::Random) => Self::Pick,
            _ => Self::Tools,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Text,
    Icon,
    Drop,
    Bar { swatch: usize, fill: Option<f32> },
    Word { swatch: Option<usize> },
}

#[derive(Clone)]
pub struct FacetCell {
    pub look: Look,
    pub group: Group,
    pub option: Option<String>,
    pub count: Option<usize>,
}

#[derive(Clone)]
pub struct FacetsLayout {
    pub plate: Rectangle,
    pub rules: Vec<Rectangle>,
    pub cells: Vec<Option<FacetCell>>,
    pub sequence: Vec<String>,
    pub kind: String,
    pub scale: f32,
    pub sentence: Option<Sentence>,
}

impl FacetsLayout {
    pub fn translate(&mut self, dx: f32, dy: f32) {
        let shift = |rect: &mut Rectangle| {
            rect.x += dx;
            rect.y += dy;
        };
        shift(&mut self.plate);
        self.rules.iter_mut().for_each(shift);
        if let Some(sentence) = self.sentence.as_mut() {
            sentence.pieces.iter_mut().for_each(|piece| shift(&mut piece.rect));
        }
    }

    pub(super) fn mirror(&mut self, extent: f32) {
        let flip = |rect: &mut Rectangle| rect.x = extent - rect.x - rect.width;
        flip(&mut self.plate);
        self.rules.iter_mut().for_each(flip);
        if let Some(sentence) = self.sentence.as_mut() {
            sentence.pieces.iter_mut().for_each(|piece| flip(&mut piece.rect));
        }
    }
}

pub fn facet_axes(show: &BarShow, folders: &[String]) -> FacetAxes {
    FacetAxes {
        kinds: TYPES.map(String::from).to_vec(),
        shapes: ORIENTS[1..].iter().map(|shape| String::from(*shape)).collect(),
        sizes: show.resolution_presets.iter().map(ResolutionPreset::key).collect(),
        folders: folders.to_vec(),
        colours: SWATCH_HUES.to_vec(),
    }
}

pub(super) fn shape_cells(orient: &str) -> impl Iterator<Item = (&'static str, bool, BarAction)> {
    ORIENTS[1..].iter().map(move |&shape| {
        let active = orient == shape;
        let next = if active { "" } else { shape };
        (orient_label(shape), active, BarAction::Orient(next.to_string()))
    })
}

pub(super) fn size_cells<'a>(
    current: &'a str,
    show: &'a BarShow,
    shape: &'a str,
) -> impl Iterator<Item = (String, bool, BarAction)> + 'a {
    show.resolution_presets.iter().filter_map(move |preset| {
        let key = preset.key();
        let active = current == key;
        (active || preset.matches_shape(shape)).then(|| {
            let next = if active { String::new() } else { key };
            (capitals(&preset.label), active, BarAction::Resolution(next))
        })
    })
}

pub(super) fn option_of(item: &BarItem, filters: &Filters) -> Option<String> {
    let own = |current: &str, next: &str| String::from(if item.active { current } else { next });
    match item.action.as_ref()? {
        BarAction::Orient(next) => Some(own(&filters.orient, next)),
        BarAction::Resolution(next) => Some(own(&filters.resolution, next)),
        _ => None,
    }
}

pub(super) fn count_of(
    item: &BarItem,
    option: Option<&str>,
    facets: BarFacets<'_>,
) -> Option<usize> {
    let BarFacets { axes, counts, .. } = facets;
    let at = |options: &[String], option: &str| options.iter().position(|held| held == option);
    match item.action.as_ref()? {
        BarAction::SetType { key, .. } => counts.kinds.get(at(&axes.kinds, key)?).copied(),
        BarAction::Orient(_) => counts.shapes.get(at(&axes.shapes, option?)?).copied(),
        BarAction::Resolution(_) => counts.sizes.get(at(&axes.sizes, option?)?).copied(),
        BarAction::FolderToggle => Some(counts.total),
        BarAction::Color(_) => counts.colours.get(item.swatch?).copied(),
        _ => None,
    }
}

pub(super) fn look_of(item: &BarItem) -> Look {
    if let Some(swatch) = item.swatch {
        Look::Bar { swatch, fill: None }
    } else if item.nerd && item.label.contains(' ') {
        Look::Drop
    } else if item.nerd {
        Look::Icon
    } else {
        Look::Text
    }
}

fn cell_width(item: &BarItem, cell: &FacetCell, scale: f32) -> f32 {
    let spec = &FACETS.cell;
    match cell.look {
        Look::Text => {
            let label = cached_line_width(&item.label, spec.label * scale, UI_FONT);
            let count = cell.count.map_or(0.0, |count| {
                cached_line_width(&count.to_string(), spec.count * scale, UI_FONT)
            });
            label.max(count) + spec.text_pad * scale
        }
        Look::Icon => spec.icon_w * scale,
        Look::Drop => {
            let caption = split_icon_label(&item.label).1;
            cached_line_width(caption, spec.label * scale, UI_FONT) + FACETS.drop.pad * scale
        }
        Look::Bar { .. } => FACETS.bars.pitch * scale,
        Look::Word { .. } => 0.0,
    }
}

pub(super) struct FacetPlace<'a> {
    pub(super) facets: BarFacets<'a>,
    pub(super) filters: &'a Filters,
    pub(super) folders: &'a [String],
    pub(super) presets: &'a [ResolutionPreset],
    pub(super) menu: Option<MenuKind>,
    pub(super) scale: f32,
    pub(super) max_width: f32,
}

struct Lane {
    cells: Vec<(usize, f32, f32)>,
    rules: Vec<f32>,
    width: f32,
}

impl Lane {
    const fn new() -> Self {
        Self { cells: Vec::new(), rules: Vec::new(), width: 0.0 }
    }
}

struct Block {
    group: Group,
    members: Vec<(usize, f32)>,
    width: f32,
}

impl Block {
    fn pad(&self, scale: f32) -> f32 {
        if self.group == Group::Colour { FACETS.bars.pad * scale } else { 0.0 }
    }
}

fn blocks(items: &[BarItem], cells: &[Option<FacetCell>], scale: f32) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for (index, cell) in cells.iter().enumerate() {
        let Some(cell) = cell else { continue };
        let width = cell_width(&items[index], cell, scale);
        match blocks.last_mut() {
            Some(block) if block.group == cell.group => {
                block.members.push((index, width));
                block.width += width;
            }
            _ => blocks.push(Block { group: cell.group, members: vec![(index, width)], width }),
        }
    }
    for block in &mut blocks {
        block.width += block.pad(scale) * 2.0;
    }
    blocks
}

fn flow(blocks: &[Block], limit: f32, scale: f32) -> Vec<Lane> {
    let gap = FACETS.plate.group_gap * scale;
    let mut lanes = Vec::new();
    let mut lane = Lane::new();
    for block in blocks {
        let pad = block.pad(scale);
        if !lane.cells.is_empty() && lane.width + gap + block.width > limit {
            lanes.push(std::mem::replace(&mut lane, Lane::new()));
        }
        if !lane.cells.is_empty() {
            lane.rules.push(lane.width);
            lane.width += gap;
        }
        lane.width += pad;
        for &(index, width) in &block.members {
            if !lane.cells.is_empty() && lane.width + width + pad > limit {
                lanes.push(std::mem::replace(&mut lane, Lane::new()));
            }
            lane.cells.push((index, lane.width, width));
            lane.width += width;
        }
        lane.width += pad;
    }
    lanes.push(lane);
    lanes
}

fn bar_heights(cells: &mut [Option<FacetCell>]) {
    let bar = |cell: &FacetCell| matches!(cell.look, Look::Bar { .. });
    let counts = cells.iter().flatten().filter(|cell| bar(cell)).filter_map(|cell| cell.count);
    let most = counts.max().unwrap_or(0).max(1) as f32;
    for cell in cells.iter_mut().flatten() {
        if let Look::Bar { swatch, .. } = cell.look {
            let fill =
                cell.count.filter(|&count| count > 0).map(|count| (count as f32 / most).sqrt());
            cell.look = Look::Bar { swatch, fill };
        }
    }
}

pub(super) fn lay_facets(items: &mut [BarItem], place: &FacetPlace<'_>) -> FacetsLayout {
    let scale = place.scale;
    items.sort_by_key(|item| {
        let group = Group::of(item);
        (group.is_none(), group)
    });
    let mut cells: Vec<Option<FacetCell>> = items
        .iter()
        .map(|item| {
            let group = Group::of(item)?;
            let option = option_of(item, place.filters);
            let count = count_of(item, option.as_deref(), place.facets);
            Some(FacetCell { look: look_of(item), group, option, count })
        })
        .collect();
    for (item, cell) in items.iter_mut().zip(&cells) {
        if cell.as_ref().is_some_and(|cell| cell.count == Some(0)) && !item.active {
            item.enabled = false;
        }
    }
    bar_heights(&mut cells);
    let plate = &FACETS.plate;
    let (pad, height) = (plate.pad * scale, plate.height * scale);
    let limit = if place.max_width > 0.0 { place.max_width - pad * 2.0 } else { f32::MAX };
    let lanes = flow(&blocks(items, &cells, scale), limit, scale);
    let widest = lanes.iter().map(|lane| lane.width).fold(0.0, f32::max);
    let mut rules = Vec::new();
    for (at, lane) in lanes.iter().enumerate() {
        let top = at as f32 * height;
        let left = pad + (widest - lane.width) * 0.5;
        for &(index, x, width) in &lane.cells {
            let item = &mut items[index];
            (item.x, item.y, item.w, item.h, item.skew) = (left + x, top, width, height, 0.0);
        }
        let inset = plate.rule_inset * scale;
        rules.extend(lane.rules.iter().map(|&x| {
            let at = Point::new(left + x + plate.rule_at * scale, top + inset);
            Rectangle::new(at, Size::new(plate.hairline, height - inset * 2.0))
        }));
        rules.extend(baseline(items, &cells, &lane.cells, top, scale));
    }
    let size = Size::new(widest + pad * 2.0, lanes.len() as f32 * height);
    let plate = Rectangle::new(Point::ORIGIN, size);
    let kind = place.filters.kind.clone();
    let sequence = Vec::new();
    let mut layout = FacetsLayout { plate, rules, cells, sequence, kind, scale, sentence: None };
    task_lines(items, &mut layout, FACETS.task.below);
    layout
}

fn baseline(
    items: &[BarItem],
    cells: &[Option<FacetCell>],
    lane: &[(usize, f32, f32)],
    top: f32,
    scale: f32,
) -> Option<Rectangle> {
    let colour =
        |index: usize| cells[index].as_ref().is_some_and(|cell| cell.group == Group::Colour);
    let bars: Vec<&BarItem> = lane
        .iter()
        .filter(|(index, ..)| colour(*index))
        .map(|(index, ..)| &items[*index])
        .collect();
    let first = bars.first()?;
    let right = bars.iter().map(|item| item.x + item.w).fold(first.x, f32::max);
    let y = top + (FACETS.plate.height - FACETS.bars.floor) * scale + FACETS.plate.hairline;
    Some(Rectangle::new(Point::new(first.x, y), Size::new(right - first.x, FACETS.plate.hairline)))
}

pub(super) fn task_lines(items: &mut [BarItem], layout: &mut FacetsLayout, below: f32) {
    let task = &FACETS.task;
    let scale = layout.scale;
    let mut lines: Vec<Vec<(usize, f32)>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if layout.cells[index].is_some() {
            continue;
        }
        let width = cached_line_width(&item.label, task.text * scale, UI_FONT);
        if item.notice.is_some() {
            lines.push(vec![(index, width + task.text_at * scale)]);
        } else if let Some(line) = lines.last_mut() {
            line.push((index, width));
        }
    }
    let right = layout.plate.x + layout.plate.width;
    let height = task.height * scale;
    let gap = |step: usize| {
        scale
            * match step {
                0 => 0.0,
                1 => task.lead,
                _ => task.step,
            }
    };
    for (at, line) in lines.iter().enumerate() {
        let below = (below + at as f32 * task.pitch) * scale;
        let top = layout.plate.y + layout.plate.height + below - height * 0.5;
        let span: f32 = line.iter().enumerate().map(|(step, (_, width))| gap(step) + width).sum();
        let mut x = (right - span).max(0.0);
        for (step, &(index, width)) in line.iter().enumerate() {
            x += gap(step);
            let item = &mut items[index];
            (item.x, item.y, item.w, item.h, item.skew) = (x, top, width, height, 0.0);
            x += width;
        }
    }
}

#[cfg(test)]
#[path = "facets_tests.rs"]
mod tests;
