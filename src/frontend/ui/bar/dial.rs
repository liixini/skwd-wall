use std::f32::consts::TAU;

use iced::widget::canvas::{Path, Stroke};
use iced::{Alignment, Color, Point, Rectangle, Size};

use crate::frontend::animation::lerp;
use crate::frontend::scene::lighthouse::{DEG, Dial, FAN, WAIT};
use crate::frontend::theme::Palette;

use super::super::color::swatch_color;
use super::super::misc::{FadeFrame, NERD_FONT, UI_FONT, cached_line_width, diamond, mid_text};
use super::super::tip::TIP;
use super::super::with_alpha;
use super::canvas::FilterBar;
use super::model::{BarItem, DIAL, DialPose, MOTION, RingLayout, Sector};
use super::plate::{Outline, plate};
use super::view::{draw_item, draw_swatch_strip, split_icon_label};

pub struct Line {
    pub at: f32,
    pub size: f32,
}

pub struct FaceSpec {
    pub hub_alpha: f32,
    pub tick_alpha: f32,
    pub tick_step: f32,
    pub tick_len: f32,
    pub tick_inset: f32,
    pub mark: f32,
    pub cell_alpha: f32,
    pub cell_edge: f32,
    pub core_inset: f32,
    pub core_edge: f32,
    pub core_text: f32,
    pub rank: Line,
    pub folder: Line,
    pub total: Line,
    pub hairline: f32,
    pub accent_line: f32,
    pub flash_line: f32,
    pub arc_step: f32,
    pub plane_alpha: f32,
    pub plane_edge: f32,
}

pub const FACE: FaceSpec = FaceSpec {
    hub_alpha: 0.92,
    tick_alpha: 0.35,
    tick_step: 6.0 * DEG,
    tick_len: 5.0,
    tick_inset: 1.0,
    mark: 5.0,
    cell_alpha: 0.96,
    cell_edge: 0.14,
    core_inset: 3.0,
    core_edge: 0.3,
    core_text: 50.0,
    rank: Line { at: -16.0, size: 42.0 },
    folder: Line { at: 14.0, size: 8.5 },
    total: Line { at: 30.0, size: 11.0 },
    hairline: 1.0,
    accent_line: 1.5,
    flash_line: 2.0,
    arc_step: 2.0 * DEG,
    plane_alpha: 0.94,
    plane_edge: 0.3,
};

#[derive(Debug, Clone)]
pub struct DialFace {
    pub dial: Dial,
    pub reveal: f32,
    pub rank: usize,
    pub total: usize,
    pub folder: String,
    pub flash: Option<usize>,
}

impl DialFace {
    pub fn pose(&self, ring: &RingLayout) -> DialPose {
        ring.pose(self.reveal, &self.dial)
    }
}

fn tip_size(label: &str, scale: f32) -> Size {
    let width = cached_line_width(label, TIP.text * scale, UI_FONT) + TIP.pad * scale;
    Size::new(width, TIP.height * scale)
}

pub(super) const TIP_OUTLINE: Outline = Outline::Centered;

pub(crate) fn plate_colors(palette: &Palette) -> (Color, Color) {
    (
        with_alpha(palette.surface, FACE.plane_alpha),
        with_alpha(palette.surface_text, FACE.plane_edge),
    )
}

pub(super) fn plane(frame: &mut FadeFrame<'_>, rect: Rectangle, palette: &Palette) {
    plate(frame, rect, plate_colors(palette), TIP_OUTLINE);
}

fn sector_path(ring: &RingLayout, r0: f32, r1: f32, a0: f32, a1: f32) -> Path {
    let steps = ((a1 - a0).abs() / FACE.arc_step).ceil().max(1.0) as usize;
    let along = |from: f32, to: f32, step: usize| lerp(from, to, step as f32 / steps as f32);
    Path::new(|builder| {
        builder.move_to(ring.at(a0, r1));
        for step in 1..=steps {
            builder.line_to(ring.at(along(a0, a1, step), r1));
        }
        for step in 0..=steps {
            builder.line_to(ring.at(along(a1, a0, step), r0.max(0.0)));
        }
        builder.close();
    })
}

fn draw_hub(
    frame: &mut FadeFrame<'_>,
    palette: &Palette,
    hub: &RingLayout,
    face: &DialFace,
    pose: &DialPose,
) {
    let scale = hub.scale;
    frame.fill(&Path::circle(hub.hub, pose.outer), with_alpha(palette.background, FACE.hub_alpha));
    let turn = (face.dial.scroll * FAN.unit_wide + face.dial.hub.ticks) % FACE.tick_step;
    let ticks = Path::new(|builder| {
        let mut angle = -FAN.half - FACE.tick_step;
        while angle <= FAN.half + FACE.tick_step {
            builder.move_to(hub.at(angle - turn, pose.outer - FACE.tick_inset * scale));
            builder.line_to(hub.at(angle - turn, pose.outer - FACE.tick_len * scale));
            angle += FACE.tick_step;
        }
    });
    frame.stroke(
        &ticks,
        Stroke::default()
            .with_color(with_alpha(palette.surface_text, FACE.tick_alpha))
            .with_width(FACE.hairline),
    );
    let aim = face.dial.aim + face.dial.hub.aim;
    frame.fill(&diamond(hub.at(aim, pose.outer), FACE.mark * scale), palette.primary);
}

fn draw_cell(
    frame: &mut FadeFrame<'_>,
    bar: &FilterBar<'_>,
    hub: &RingLayout,
    (index, item, sector): (usize, &BarItem, Sector),
    progress: f32,
    face: &DialFace,
) {
    let scale = hub.scale;
    let palette = bar.pal;
    let band = hub.bands[sector.band];
    let grown = progress.clamp(0.0, 1.0);
    let r0 = lerp((DIAL.core + MOTION.start_gap) * scale, band.r0, progress);
    let r1 = r0 + (band.r1 - band.r0) * grown;
    let odd = sector.band % 2 == 1;
    let lean = if odd { 1.0 } else { -1.0 };
    let spin = face.dial.hub.spin;
    let turn = if face.dial.hub.counter && odd { -spin } else { spin };
    let twist = (1.0 - grown) * MOTION.twist * lean + turn;
    let gap = DIAL.cell_gap * scale / ((r0 + r1) * 0.5);
    let (a0, a1) = (sector.a0 + twist + gap * 0.5, sector.a1 + twist - gap * 0.5);
    let path = sector_path(hub, r0, r1, a0, a1);
    let hovered = bar.hover == Some(index);
    let flashed = face.flash == Some(index);
    let fill = match item.swatch {
        Some(swatch) => swatch_color(swatch, item.active || hovered),
        None if item.active => palette.primary,
        None => with_alpha(palette.surface, FACE.cell_alpha),
    };
    frame.fill(&path, fill);
    let line = |color, width| Stroke::default().with_color(color).with_width(width);
    if item.swatch.is_none() && !item.active {
        let edge = with_alpha(palette.surface_text, FACE.cell_edge);
        frame.stroke(&path, line(edge, FACE.hairline));
    }
    if flashed {
        frame.stroke(&path, line(palette.surface_text, FACE.flash_line));
    } else if hovered || (item.active && item.swatch.is_some()) {
        frame.stroke(&path, line(palette.primary, FACE.accent_line));
    }
    let ink = MOTION.ink(progress);
    if item.swatch.is_some() || ink <= 0.0 {
        return;
    }
    let (content, font) = if item.nerd {
        (split_icon_label(&item.label).0, NERD_FONT)
    } else {
        (item.label.as_str(), UI_FONT)
    };
    let color = if item.active { palette.background } else { palette.surface_text };
    frame.fill_text(mid_text(
        content,
        hub.at((a0 + a1) * 0.5, (r0 + r1) * 0.5),
        with_alpha(color, ink),
        item.text_size,
        font,
        Alignment::Center,
    ));
}

fn draw_core(frame: &mut FadeFrame<'_>, palette: &Palette, hub: &RingLayout, face: &DialFace) {
    let scale = hub.scale;
    let core = Path::circle(hub.hub, (DIAL.core - FACE.core_inset) * scale);
    frame.fill(&core, palette.surface);
    frame.stroke(
        &core,
        Stroke::default()
            .with_color(with_alpha(palette.surface_text, FACE.core_edge))
            .with_width(FACE.hairline),
    );
    draw_wait(frame, palette, hub, face.dial.wait);
    let ink = face.dial.hub.ink;
    if ink <= 0.0 {
        return;
    }
    let anchor = hub.at(0.0, (FACE.core_text - DIAL.hub_inset) * scale);
    for (line, text, color) in [
        (&FACE.rank, format!("{:02}", face.rank), palette.surface_text),
        (&FACE.folder, face.folder.clone(), palette.outline),
        (&FACE.total, format!("/ {}", face.total), palette.primary),
    ] {
        frame.fill_text(mid_text(
            text,
            Point::new(anchor.x, anchor.y + line.at * scale),
            with_alpha(color, color.a * ink),
            line.size * scale,
            UI_FONT,
            Alignment::Center,
        ));
    }
}

fn draw_wait(frame: &mut FadeFrame<'_>, palette: &Palette, hub: &RingLayout, wait: f32) {
    let age = wait - WAIT.delay;
    if age <= 0.0 {
        return;
    }
    let radius = (DIAL.core - FACE.core_inset) * hub.scale;
    let at = WAIT.swing * (age / WAIT.period * TAU).sin();
    let (from, to) = (at - WAIT.arc * 0.5, at + WAIT.arc * 0.5);
    let steps = (WAIT.arc / FACE.arc_step).ceil() as usize;
    let arc = Path::new(|builder| {
        builder.move_to(hub.at(from, radius));
        for step in 1..=steps {
            builder.line_to(hub.at(lerp(from, to, step as f32 / steps as f32), radius));
        }
    });
    let alpha = (age / WAIT.fade).min(1.0);
    frame.stroke(
        &arc,
        Stroke::default().with_color(with_alpha(palette.primary, alpha)).with_width(WAIT.line),
    );
}

pub(super) fn draw_tip(
    frame: &mut FadeFrame<'_>,
    bar: &FilterBar<'_>,
    ring: &RingLayout,
    face: &DialFace,
) {
    let pose = face.pose(ring);
    let Some(index) = bar.hover else { return };
    let (Some(item), Some(Some(sector))) = (bar.model.items.get(index), ring.cells.get(index))
    else {
        return;
    };
    if !item.nerd || MOTION.ink(pose.rings[sector.band]) <= 0.0 {
        return;
    }
    let label = item.edit_title();
    let screen = Size::new(bar.model.width, bar.model.height);
    let rect = ring.tip_rect(*sector, tip_size(&label, ring.scale), screen);
    plane(frame, rect, bar.pal);
    frame.fill_text(mid_text(
        label,
        rect.center(),
        bar.pal.surface_text,
        TIP.text * ring.scale,
        UI_FONT,
        Alignment::Center,
    ));
}

pub(super) fn draw_dial(
    frame: &mut FadeFrame<'_>,
    bar: &FilterBar<'_>,
    ring: &RingLayout,
    face: &DialFace,
) {
    let pose = face.pose(ring);
    let mut hub = ring.clone();
    let [dx, dy] = ring.inward();
    hub.translate(-dx * pose.rise, -dy * pose.rise);
    draw_hub(frame, bar.pal, &hub, face, &pose);
    for (index, item) in bar.model.items.iter().enumerate() {
        if let Some(sector) = ring.cells[index] {
            let progress = pose.rings[sector.band];
            if progress > MOTION.ring_min {
                draw_cell(frame, bar, &hub, (index, item, sector), progress, face);
            }
        }
    }
    draw_core(frame, bar.pal, &hub, face);
    let block_ink = pose.rings.iter().copied().fold(0.0, f32::max);
    frame.with_fade(MOTION.ink(block_ink), |frame| {
        for (index, item) in bar.model.items.iter().enumerate() {
            if ring.cells[index].is_none() {
                let hovered = bar.hover == Some(index);
                draw_item(frame, item, hovered, bar.pal, bar.visual_style, bar.model.rtl);
            }
        }
        if let Some((x, y)) = bar.model.swatch_at
            && !bar.theme_swatch.is_empty()
        {
            draw_swatch_strip(frame, bar, x, y);
        }
    });
}
