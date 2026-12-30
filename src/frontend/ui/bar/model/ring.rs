use std::f32::consts::FRAC_PI_2;

use iced::{Point, Rectangle, Size};

use crate::contracts::picker::LighthouseEdge;
use crate::frontend::animation::{ease_out_back, lerp, linear};
use crate::frontend::scene::lighthouse::{CORE_RADIUS, DEG, Dial, EdgeFrame};

use super::super::super::misc::{UI_FONT, cached_line_width};
use super::super::action::BarAction;
use super::super::catalog::{MENU_CHROME_H, MENU_ROW_H};
use super::builder::{ROW_GAP, ROW_HEIGHT, mirror_model};
use super::layout::{flow_theme, wrap_items};
use super::types::{BarItem, BarModel};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub r0: f32,
    pub r1: f32,
    pub half: f32,
    pub capacity: f32,
}

pub struct DialSpec {
    pub hub_inset: f32,
    pub core: f32,
    pub rim_pad: f32,
    pub cell_gap: f32,
    pub bands: [Band; 3],
    pub fit_slack: f32,
    pub icon_weight: f32,
    pub swatch_weight: f32,
    pub text_pad: f32,
    pub text_unit: f32,
    pub gap: f32,
    pub margin: f32,
}

pub const DIAL: DialSpec = DialSpec {
    hub_inset: 6.0,
    core: CORE_RADIUS,
    rim_pad: 7.0,
    cell_gap: 1.5,
    bands: [
        Band { r0: 99.0, r1: 135.0, half: 68.0 * DEG, capacity: 8.7 },
        Band { r0: 139.0, r1: 173.0, half: 84.0 * DEG, capacity: 14.85 },
        Band { r0: 177.0, r1: 209.0, half: 43.0 * DEG, capacity: 8.0 },
    ],
    fit_slack: 0.05,
    icon_weight: 1.0,
    swatch_weight: 0.45,
    text_pad: 13.5,
    text_unit: 27.5,
    gap: 18.0,
    margin: 12.0,
};

pub struct MotionSpec {
    pub stagger: f32,
    pub grow: f32,
    pub back: f32,
    pub twist: f32,
    pub ink_from: f32,
    pub ink_span: f32,
    pub ring_min: f32,
    pub start_gap: f32,
    pub rise_until: f32,
    pub rise_back: f32,
    pub rise_pad: f32,
    pub flash: f32,
}

pub const MOTION: MotionSpec = MotionSpec {
    stagger: 0.12,
    grow: 0.45,
    back: 1.2,
    twist: 26.0 * DEG,
    ink_from: 0.6,
    ink_span: 0.4,
    ring_min: 0.01,
    start_gap: 2.0,
    rise_until: 0.5,
    rise_back: 1.4,
    rise_pad: 40.0,
    flash: 0.3,
};

pub struct TipReach {
    pub out: f32,
    pub turn: f32,
}

pub const TIP_REACH: TipReach = TipReach { out: 10.0, turn: 10.0 * DEG };

impl DialSpec {
    pub fn reach(&self) -> f32 {
        self.bands[self.bands.len() - 1].r1 + self.rim_pad
    }
}

impl MotionSpec {
    pub fn reveal_seconds(&self) -> f32 {
        self.stagger * (DIAL.bands.len() - 1) as f32 + self.grow
    }

    pub fn progress(&self, reveal: f32, band: usize, extent: f32) -> f32 {
        let slot = band.min(DIAL.bands.len() - 1) as f32 * self.stagger;
        let age = reveal * self.reveal_seconds();
        let grown = if reveal >= 1.0 {
            1.0
        } else {
            ease_out_back(linear(age, slot, self.grow), self.back)
        };
        grown * extent
    }

    pub fn ink(&self, progress: f32) -> f32 {
        linear(progress, self.ink_from, self.ink_span)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellFlash {
    pub cell: usize,
    pub age: f32,
}

impl CellFlash {
    pub fn lit(&mut self, dt: f32) -> bool {
        self.age += dt;
        self.age < MOTION.flash
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sector {
    pub band: usize,
    pub a0: f32,
    pub a1: f32,
}

impl Sector {
    pub fn mid(&self) -> f32 {
        (self.a0 + self.a1) * 0.5
    }
}

#[derive(Debug, Clone)]
pub struct RingLayout {
    pub hub: Point,
    pub frame: EdgeFrame,
    pub vertical: bool,
    pub bands: Vec<Band>,
    pub cells: Vec<Option<Sector>>,
    pub block: Option<Rectangle>,
    pub scale: f32,
}

pub struct DialPose {
    pub rings: Vec<f32>,
    pub outer: f32,
    pub rise: f32,
}

pub struct RingPlace {
    pub edge: LighthouseEdge,
    pub screen: [f32; 2],
    pub scale: f32,
}

impl RingLayout {
    pub fn outer(&self) -> f32 {
        self.bands.last().map_or(DIAL.core * self.scale, |band| band.r1) + DIAL.rim_pad * self.scale
    }

    pub fn inward(&self) -> [f32; 2] {
        self.frame.ray(0.0)
    }

    pub fn edge_point(&self) -> Point {
        let [dx, dy] = self.inward();
        let inset = DIAL.hub_inset * self.scale;
        Point::new(self.hub.x - dx * inset, self.hub.y - dy * inset)
    }

    pub fn at(&self, angle: f32, radius: f32) -> Point {
        let [dx, dy] = self.frame.ray(angle);
        Point::new(self.hub.x + dx * radius, self.hub.y + dy * radius)
    }

    pub fn angle_of(&self, point: Point) -> (f32, f32) {
        let (qx, qy) = (point.x - self.hub.x, point.y - self.hub.y);
        let (lx, ly) =
            (qx * self.frame.cos + qy * self.frame.sin, -qx * self.frame.sin + qy * self.frame.cos);
        (lx.atan2(-ly), qx.hypot(qy))
    }

    pub fn contains(&self, sector: Sector, point: Point) -> bool {
        let band = self.bands[sector.band];
        let (angle, radius) = self.angle_of(point);
        (band.r0..=band.r1).contains(&radius) && (sector.a0..=sector.a1).contains(&angle)
    }

    pub fn sector_bounds(&self, sector: Sector) -> Rectangle {
        let band = self.bands[sector.band];
        let mut points = vec![
            self.at(sector.a0, band.r0),
            self.at(sector.a0, band.r1),
            self.at(sector.a1, band.r0),
            self.at(sector.a1, band.r1),
        ];
        let quarter = FRAC_PI_2;
        let mut turn = (sector.a0 / quarter).ceil() * quarter;
        while turn < sector.a1 {
            points.push(self.at(turn, band.r1));
            turn += quarter;
        }
        enclose(&points)
    }

    pub fn hub_bounds(&self, screen: Size) -> Rectangle {
        let reach = self.outer();
        let disc = Rectangle::new(
            Point::new(self.hub.x - reach, self.hub.y - reach),
            Size::new(reach * 2.0, reach * 2.0),
        );
        disc.intersection(&Rectangle::with_size(screen)).unwrap_or(disc)
    }

    pub fn span(&self, size: Size) -> (f32, f32) {
        if self.vertical { (size.height, size.width) } else { (size.width, size.height) }
    }

    pub fn gap(&self) -> f32 {
        DIAL.gap * self.scale
    }

    pub fn reach(&self) -> f32 {
        DIAL.hub_inset * self.scale + self.clearance(self.outer()) + self.gap()
    }

    pub fn beyond(&self, distance: f32, angle: f32, size: Size) -> Point {
        let (along, deep) = self.span(size);
        let reach = (angle.sin().abs() * along + angle.cos().abs() * deep) * 0.5;
        self.at(angle, distance + reach)
    }

    pub fn clearance(&self, outer: f32) -> f32 {
        self.block.map_or(outer, |block| {
            let [dx, dy] = self.inward();
            let corners = [
                Point::new(block.x, block.y),
                Point::new(block.x + block.width, block.y + block.height),
            ];
            corners
                .iter()
                .map(|corner| (corner.x - self.hub.x) * dx + (corner.y - self.hub.y) * dy)
                .fold(outer, f32::max)
        })
    }

    pub fn pose(&self, reveal: f32, dial: &Dial) -> DialPose {
        let scale = self.scale;
        let rings: Vec<f32> = (0..self.bands.len())
            .map(|band| MOTION.progress(reveal, band, dial.hub.rings))
            .collect();
        let core = DIAL.core * scale;
        let outer = self
            .bands
            .iter()
            .zip(&rings)
            .map(|(band, progress)| lerp(core, band.r1, progress.clamp(0.0, 1.0)))
            .fold(core, f32::max)
            + DIAL.rim_pad * scale;
        let rising =
            1.0 - ease_out_back(linear(dial.opening, 0.0, MOTION.rise_until), MOTION.rise_back);
        let rise = rising * (DIAL.core + MOTION.rise_pad) * scale
            + dial.hub.sink * (self.outer() + MOTION.rise_pad * scale);
        DialPose { rings, outer, rise }
    }

    pub fn menu_origin(&self, anchor: Rectangle, size: Size, screen: Size) -> Point {
        let tangent = self.frame.rotate([1.0, 0.0]);
        let anchor_at = anchor.center();
        let offset =
            (anchor_at.x - self.hub.x) * tangent[0] + (anchor_at.y - self.hub.y) * tangent[1];
        let side = if offset < 0.0 { -1.0 } else { 1.0 };
        let (along, deep) = self.span(size);
        let reach = side * (self.outer() + self.gap() + along * 0.5);
        let edge = self.edge_point();
        let [dx, dy] = self.inward();
        let centre = Point::new(
            edge.x + tangent[0] * reach + dx * deep * 0.5,
            edge.y + tangent[1] * reach + dy * deep * 0.5,
        );
        let beside = fit(
            Point::new(centre.x - size.width * 0.5, centre.y - size.height * 0.5),
            size,
            screen,
        );
        match self.block {
            Some(block) if block.intersects(&Rectangle::new(beside, size)) => {
                let x = (anchor_at.x - size.width * 0.5)
                    .min(block.x + block.width - size.width)
                    .max(block.x);
                let y = if self.past_block(block, screen).1 {
                    block.y - self.gap() - size.height
                } else {
                    block.y + block.height + self.gap()
                };
                fit(Point::new(x, y), size, screen)
            }
            _ => beside,
        }
    }

    fn past_block(&self, block: Rectangle, screen: Size) -> (f32, bool) {
        let above = block.y - self.gap();
        let below = screen.height - block.y - block.height - self.gap();
        let up = if self.vertical { above >= below } else { self.inward()[1] < 0.0 };
        (if up { above } else { below }, up)
    }

    pub fn menu_rows(&self, screen: Size) -> usize {
        let room = if self.vertical {
            screen.height * 0.5 - self.outer() - self.gap()
        } else {
            screen.height
        };
        let room = self.block.map_or(room, |block| room.min(self.past_block(block, screen).0));
        ((room - MENU_CHROME_H) / (MENU_ROW_H * self.scale)).floor().max(1.0) as usize
    }

    pub fn tip_rect(&self, sector: Sector, size: Size, screen: Size) -> Rectangle {
        let mid = sector.mid();
        let turn = if mid.abs() <= f32::EPSILON { 0.0 } else { TIP_REACH.turn.copysign(mid) };
        let centre = self.beyond(self.outer() + TIP_REACH.out * self.scale, mid + turn, size);
        let origin = Point::new(centre.x - size.width * 0.5, centre.y - size.height * 0.5);
        Rectangle::new(fit(origin, size, screen), size)
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.hub = Point::new(self.hub.x + dx, self.hub.y + dy);
        self.frame.origin = [self.frame.origin[0] + dx, self.frame.origin[1] + dy];
        if let Some(block) = self.block.as_mut() {
            block.x += dx;
            block.y += dy;
        }
    }
}

impl BarModel {
    pub fn translate(&mut self, dx: f32, dy: f32) {
        for item in &mut self.items {
            item.x += dx;
            item.y += dy;
        }
        if let Some((x, y)) = self.swatch_at.as_mut() {
            *x += dx;
            *y += dy;
        }
        if let Some(ring) = self.ring.as_mut() {
            ring.translate(dx, dy);
        }
        if let Some(facets) = self.facets.as_mut() {
            facets.translate(dx, dy);
        }
    }
}

fn fit(origin: Point, size: Size, screen: Size) -> Point {
    Point::new(
        origin.x.clamp(0.0, (screen.width - size.width).max(0.0)),
        origin.y.clamp(0.0, (screen.height - size.height).max(0.0)),
    )
}

fn enclose(points: &[Point]) -> Rectangle {
    let (lo, hi) = points.iter().fold(
        (Point::new(f32::MAX, f32::MAX), Point::new(f32::MIN, f32::MIN)),
        |(lo, hi), point| {
            (
                Point::new(lo.x.min(point.x), lo.y.min(point.y)),
                Point::new(hi.x.max(point.x), hi.y.max(point.y)),
            )
        },
    );
    Rectangle::new(lo, Size::new(hi.x - lo.x, hi.y - lo.y))
}

fn reading(edge: LighthouseEdge, rtl: bool) -> f32 {
    let (towards, vertical) = match edge {
        LighthouseEdge::Bottom => (1.0, false),
        LighthouseEdge::Left => (1.0, true),
        LighthouseEdge::Top => (-1.0, false),
        LighthouseEdge::Right => (-1.0, true),
    };
    if rtl && !vertical { -towards } else { towards }
}

fn group(item: &BarItem) -> usize {
    match item.action {
        Some(
            BarAction::SetType { .. }
            | BarAction::Orient(_)
            | BarAction::Resolution(_)
            | BarAction::FolderToggle
            | BarAction::ShowHidden,
        ) => 0,
        Some(BarAction::Sort(_) | BarAction::Favs | BarAction::Random | BarAction::Color(_)) => 1,
        _ => 2,
    }
}

fn cell_weight(item: &BarItem, scale: f32) -> f32 {
    if item.swatch.is_some() {
        DIAL.swatch_weight
    } else if item.nerd {
        DIAL.icon_weight
    } else {
        let width = cached_line_width(&item.label, item.text_size, UI_FONT) / scale;
        (width + DIAL.text_pad) / DIAL.text_unit
    }
}

fn band_at(index: usize, scale: f32) -> Band {
    let design = DIAL.bands;
    let last = design[design.len() - 1];
    let band = design.get(index).copied().unwrap_or_else(|| {
        let step = last.r1 - design[design.len() - 2].r1;
        let r0 = last.r0 + (index + 1 - design.len()) as f32 * step;
        let r1 = r0 + last.r1 - last.r0;
        let capacity = last.capacity * (r0 + r1) / (last.r0 + last.r1);
        Band { r0, r1, capacity, ..last }
    });
    Band { r0: band.r0 * scale, r1: band.r1 * scale, ..band }
}

struct Rings {
    bands: Vec<Band>,
    cells: Vec<Option<Sector>>,
    weights: Vec<f32>,
    reading: f32,
    scale: f32,
}

impl Rings {
    fn fill(&mut self, pending: &[usize]) -> Vec<usize> {
        let band = band_at(self.bands.len(), self.scale);
        let limit = band.capacity * (1.0 + DIAL.fit_slack);
        let mut total = 0.0;
        let mut taken = 0;
        for &index in pending {
            if taken > 0 && total + self.weights[index] > limit {
                break;
            }
            total += self.weights[index];
            taken += 1;
        }
        let span = (total * 2.0 * band.half / band.capacity).min(2.0 * band.half);
        let mut at = -span * 0.5;
        for &index in &pending[..taken] {
            let a0 = at;
            at += self.weights[index] * span / total;
            let (a0, a1) = if self.reading > 0.0 { (a0, at) } else { (-at, -a0) };
            self.cells[index] = Some(Sector { band: self.bands.len(), a0, a1 });
        }
        self.bands.push(band);
        pending[taken..].to_vec()
    }
}

fn assign(items: &[BarItem], scale: f32, reading: f32) -> Rings {
    let mut groups: [Vec<usize>; 3] = Default::default();
    for (index, item) in items.iter().enumerate() {
        if item.edit_id().is_some() {
            groups[group(item)].push(index);
        }
    }
    let mut rings = Rings {
        bands: Vec::new(),
        cells: vec![None; items.len()],
        weights: items.iter().map(|item| cell_weight(item, scale)).collect(),
        reading,
        scale,
    };
    let mut carry = Vec::new();
    for members in groups {
        carry.extend(members);
        if !carry.is_empty() {
            carry = rings.fill(&carry);
        }
    }
    while !carry.is_empty() {
        carry = rings.fill(&carry);
    }
    rings
}

pub(super) struct Block {
    pub(super) straight: Vec<usize>,
    pub(super) max_width: f32,
    pub(super) scale: f32,
    pub(super) screen: [f32; 2],
}

pub(super) fn place_block(
    model: &mut BarModel,
    block: &Block,
    centre: impl Fn(Size) -> Point,
) -> Option<Rectangle> {
    let Block { straight, max_width, scale, screen: [screen_w, screen_h] } = block;
    let (scale, max_width) = (*scale, *max_width);
    if straight.is_empty() {
        return None;
    }
    let (tasks, theme): (Vec<usize>, Vec<usize>) =
        straight.iter().partition(|&&index| model.items[index].is_task());
    let order: Vec<usize> = tasks.iter().chain(&theme).copied().collect();
    let mut items: Vec<BarItem> = order.iter().map(|&index| model.items[index].clone()).collect();
    let (bar_h, gap) = (ROW_HEIGHT * scale, ROW_GAP * scale);
    let (mut width, mut height) = (0.0f32, 0.0f32);
    if !tasks.is_empty() {
        let (row, widest, _) = wrap_items(&mut items[..tasks.len()], max_width, bar_h, gap, 0.0);
        width = widest;
        height = (row as f32 + 1.0) * bar_h + row as f32 * gap;
    }
    let mut swatch_at = None;
    if model.swatch_at.is_some() {
        let top = if tasks.is_empty() { 0.0 } else { height + gap };
        let flow = flow_theme(&mut items[tasks.len()..], scale, max_width, bar_h, gap, top);
        width = width.max(flow.widest.min(max_width));
        height = top + flow.height;
        swatch_at = Some(flow.swatch);
    }
    let mut flowed = BarModel {
        items,
        width: width.max(1.0),
        height: height.max(1.0),
        menu_up: false,
        menu_visible_rows: 0,
        menu_slot: None,
        swatch_at,
        rtl: false,
        ring: None,
        facets: None,
    };
    let (extent, rtl) = (flowed.width, model.rtl);
    mirror_model(&mut flowed, rtl, extent, scale);
    let size = Size::new(flowed.width, flowed.height);
    let centre = centre(size);
    let origin = fit(
        Point::new(centre.x - size.width * 0.5, centre.y - size.height * 0.5),
        size,
        Size::new(*screen_w, *screen_h),
    );
    for (&index, item) in order.iter().zip(flowed.items) {
        model.items[index] = BarItem { x: item.x + origin.x, y: item.y + origin.y, ..item };
    }
    model.swatch_at = flowed.swatch_at.map(|(x, y)| (x + origin.x, y + origin.y));
    Some(Rectangle::new(origin, size))
}

pub fn ringify_bar(model: &mut BarModel, place: &RingPlace) -> Point {
    let scale = place.scale;
    if model.rtl {
        let extent = model.width;
        mirror_model(model, true, extent, scale);
    }
    let frame = EdgeFrame::new(place.edge, place.screen);
    let rings = assign(&model.items, scale, reading(place.edge, model.rtl));
    let [hx, hy] = frame.along(0.0, DIAL.hub_inset * scale);
    let mut layout = RingLayout {
        hub: Point::new(hx, hy),
        frame,
        vertical: matches!(place.edge, LighthouseEdge::Left | LighthouseEdge::Right),
        bands: rings.bands,
        cells: rings.cells,
        block: None,
        scale,
    };
    for (item, cell) in model.items.iter_mut().zip(&layout.cells) {
        if let Some(sector) = cell {
            let bounds = layout.sector_bounds(*sector);
            (item.x, item.y, item.w, item.h) = (bounds.x, bounds.y, bounds.width, bounds.height);
            item.skew = 0.0;
        }
    }
    let block = Block {
        straight: (0..model.items.len()).filter(|&index| layout.cells[index].is_none()).collect(),
        max_width: if layout.vertical {
            place.screen[0] - layout.outer() - (DIAL.hub_inset + DIAL.gap + DIAL.margin) * scale
        } else {
            place.screen[0] - 2.0 * DIAL.margin * scale
        }
        .max(1.0),
        scale,
        screen: place.screen,
    };
    layout.block =
        place_block(model, &block, |size| layout.beyond(layout.outer() + layout.gap(), 0.0, size));
    let screen = Size::new(place.screen[0], place.screen[1]);
    let hub = layout.hub_bounds(screen);
    let bounds = layout.block.map_or(hub, |block| hub.union(&block));
    model.width = bounds.width.max(1.0);
    model.height = bounds.height.max(1.0);
    model.menu_up = false;
    model.menu_visible_rows = model.menu_visible_rows.min(layout.menu_rows(screen));
    model.ring = Some(layout);
    model.translate(-bounds.x, -bounds.y);
    bounds.position()
}

mod tests;
