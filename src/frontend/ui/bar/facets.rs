use iced::widget::canvas::Path;
use iced::{Alignment, Color, Point, Rectangle, Size};

use crate::contracts::settings::wallpaper_kind::{STATIC, VIDEO, WE};
use crate::frontend::theme::Palette;
use crate::i18n::tr_args;

use super::super::color::{swatch_color, swatch_title};
use super::super::misc::{FadeFrame, NERD_FONT, UI_FONT, cached_line_width, mid_text};
use super::super::tip::{TipFace, TipSpec};
use super::super::{mirror_x_for, with_alpha};
use super::BarVisualStyle;
use super::canvas::FilterBar;
use super::model::{BarItem, Clause, FACETS, FacetCell, FacetsLayout, Group, Look};
use super::plate::{Outline, plate};
use super::reorder::EditBar;
use super::sentence::{draw_pieces, draw_word};
use super::view::{
    draw_item, draw_swatch_strip, draw_swatch_strip_colors, lead, lead_x, notice_accent,
    split_icon_label,
};

const AROUND: BarVisualStyle = BarVisualStyle::Wall;
const TIP_ALL: &str = "filter-facets-tip-all";
const TIP_STATIC: &str = "filter-facets-tip-static";
const TIP_VIDEO: &str = "filter-facets-tip-video";
const TIP_WE: &str = "filter-facets-tip-we";

const FACET_TIP: TipSpec = TipSpec { height: 28.0, text: 11.0, pad: 24.0, gap: 10.0, stripe: 2.0 };

fn tip_key(kind: &str) -> &'static str {
    match kind {
        STATIC => TIP_STATIC,
        VIDEO => TIP_VIDEO,
        WE => TIP_WE,
        _ => TIP_ALL,
    }
}

pub(super) fn facet_tip(
    item: &BarItem,
    cell: Option<&FacetCell>,
    layout: &FacetsLayout,
    palette: &Palette,
) -> Option<(String, TipFace)> {
    let fill = with_alpha(palette.surface, FACETS.ink.tip);
    let edge = with_alpha(palette.surface_text, FACETS.ink.edge);
    let face = TipFace { spec: &FACET_TIP, fill, edge, accent: None };
    let (Some(swatch), Some(count)) = (item.swatch, cell.and_then(|cell| cell.count)) else {
        return Some((item.tip()?, face));
    };
    let colour = swatch_title(swatch);
    let label = tr_args!(tip_key(&layout.kind), colour => colour, count => count);
    Some((label, TipFace { accent: Some(swatch_color(swatch, true)), ..face }))
}

#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub(super) text: Color,
    pub(super) dim: Color,
    pub(super) faint: Color,
    pub(super) ghost: Color,
    pub(super) edge: Color,
    pub(super) accent: Color,
}

impl Ink {
    pub(super) fn of(palette: &Palette) -> Self {
        let text = palette.surface_text;
        let ink = &FACETS.ink;
        Self {
            text,
            dim: with_alpha(text, ink.dim),
            faint: with_alpha(text, ink.faint),
            ghost: with_alpha(text, ink.ghost),
            edge: with_alpha(text, ink.edge),
            accent: palette.primary,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Paint<'a> {
    pub(super) palette: &'a Palette,
    pub(super) rtl: bool,
    pub(super) scale: f32,
    pub(super) open: Option<Clause>,
}

pub(super) fn bar(frame: &mut FadeFrame<'_>, rect: Rectangle, color: Color) {
    frame.fill(&Path::rectangle(rect.position(), rect.size()), color);
}

fn underline(frame: &mut FadeFrame<'_>, item: &BarItem, inset: f32, paint: Paint<'_>) {
    let scale = paint.scale;
    let y = item.y + item.h - FACETS.cell.underline * scale;
    let at = Point::new(item.x + inset * scale, y);
    let size = Size::new(item.w - inset * scale * 2.0, FACETS.plate.hairline);
    bar(frame, Rectangle::new(at, size), paint.palette.primary);
}

fn draw_layout(frame: &mut FadeFrame<'_>, layout: &FacetsLayout, palette: &Palette) {
    let ink = &FACETS.ink;
    let colours =
        (with_alpha(palette.surface, ink.plate), with_alpha(palette.surface_text, ink.edge));
    plate(frame, layout.plate, colours, Outline::Inset);
    let rule = with_alpha(palette.surface_text, ink.rule);
    for line in &layout.rules {
        bar(frame, *line, rule);
    }
}

fn draw_text(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    cell: &FacetCell,
    lit: bool,
    paint: Paint<'_>,
) {
    let ink = Ink::of(paint.palette);
    let spec = &FACETS.cell;
    let scale = paint.scale;
    let (label, count) = if !item.enabled {
        (ink.ghost, ink.ghost)
    } else if item.active {
        (ink.accent, ink.accent)
    } else {
        (ink.text, if lit { ink.dim } else { ink.faint })
    };
    let middle = item.y + item.h * 0.5;
    let centre = item.x + item.w * 0.5;
    let top = Point::new(centre, middle - spec.rise * scale);
    frame.fill_text(mid_text(
        &item.label,
        top,
        label,
        spec.label * scale,
        UI_FONT,
        Alignment::Center,
    ));
    if let Some(number) = cell.count {
        let low = Point::new(centre, middle + spec.fall * scale);
        let size = spec.count * scale;
        frame.fill_text(mid_text(number.to_string(), low, count, size, UI_FONT, Alignment::Center));
    }
    if item.active {
        underline(frame, item, spec.text_inset, paint);
    }
}

fn draw_icon(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    cell: &FacetCell,
    lit: bool,
    paint: Paint<'_>,
) {
    let ink = Ink::of(paint.palette);
    let color = if !item.enabled {
        ink.ghost
    } else if item.active {
        ink.accent
    } else if lit {
        ink.text
    } else {
        ink.dim
    };
    let centre = Point::new(item.x + item.w * 0.5, item.y + item.h * 0.5);
    let size = FACETS.cell.glyph * paint.scale;
    frame.fill_text(mid_text(&item.label, centre, color, size, NERD_FONT, Alignment::Center));
    if item.active && cell.group == Group::Sort {
        underline(frame, item, FACETS.cell.icon_inset, paint);
    }
}

fn draw_drop(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    cell: &FacetCell,
    lit: bool,
    paint: Paint<'_>,
) {
    let ink = Ink::of(paint.palette);
    let (spec, drop) = (&FACETS.cell, &FACETS.drop);
    let (rtl, scale) = (paint.rtl, paint.scale);
    let (glyph, caption, arrow) = split_icon_label(&item.label);
    let (words, quiet) = if item.active { (ink.accent, ink.accent) } else { (ink.text, ink.faint) };
    let middle = item.y + item.h * 0.5;
    let top = middle - spec.rise * scale;
    let glyph_at = Point::new(lead_x(rtl, item.x, item.w, drop.glyph_at * scale), top);
    let icon = if item.active || lit { words } else { ink.dim };
    let glyph_size = drop.glyph * scale;
    frame.fill_text(mid_text(glyph, glyph_at, icon, glyph_size, NERD_FONT, Alignment::Center));
    let text_x = lead_x(rtl, item.x, item.w, drop.text_at * scale);
    let size = spec.label * scale;
    frame.fill_text(mid_text(caption, Point::new(text_x, top), words, size, UI_FONT, lead(rtl)));
    let arrow_inset = item.w - (drop.pad - drop.arrow_at) * scale;
    let arrow_at = Point::new(lead_x(rtl, item.x, item.w, arrow_inset), top);
    frame.fill_text(mid_text(arrow, arrow_at, quiet, drop.arrow * scale, UI_FONT, lead(rtl)));
    if let Some(number) = cell.count {
        let low = Point::new(text_x, middle + spec.fall * scale);
        let tint = if lit && !item.active { ink.dim } else { quiet };
        frame.fill_text(mid_text(
            number.to_string(),
            low,
            tint,
            spec.count * scale,
            UI_FONT,
            lead(rtl),
        ));
    }
    if item.active {
        underline(frame, item, spec.text_inset, paint);
    }
}

fn draw_bar(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    (swatch, fill): (usize, Option<f32>),
    lit: bool,
    paint: Paint<'_>,
) {
    let spec = &FACETS.bars;
    let scale = paint.scale;
    let left = item.x + spec.inset * scale;
    let width = spec.width * scale;
    let base = item.y + item.h - spec.floor * scale;
    let Some(fill) = fill else {
        let hair = FACETS.plate.hairline;
        let line = Rectangle::new(Point::new(left, base - hair), Size::new(width, hair));
        bar(frame, line, Ink::of(paint.palette).ghost);
        return;
    };
    let height = (spec.least + spec.range * fill) * scale;
    let column = Rectangle::new(Point::new(left, base - height), Size::new(width, height));
    bar(frame, column, swatch_color(swatch, item.active || lit));
    if item.active {
        let y = item.y + item.h - FACETS.cell.underline * scale;
        let line = Rectangle::new(Point::new(left, y), Size::new(width, FACETS.plate.hairline));
        bar(frame, line, paint.palette.primary);
    }
}

fn draw_cell(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    cell: &FacetCell,
    lit: bool,
    paint: Paint<'_>,
) {
    match cell.look {
        Look::Text => draw_text(frame, item, cell, lit, paint),
        Look::Icon => draw_icon(frame, item, cell, lit, paint),
        Look::Drop => draw_drop(frame, item, cell, lit, paint),
        Look::Bar { swatch, fill } => draw_bar(frame, item, (swatch, fill), lit, paint),
        Look::Word { swatch } => draw_word(frame, item, swatch, lit, paint),
    }
}

fn draw_task(frame: &mut FadeFrame<'_>, item: &BarItem, lit: bool, paint: Paint<'_>) {
    let ink = Ink::of(paint.palette);
    let task = &FACETS.task;
    let (rtl, scale) = (paint.rtl, paint.scale);
    let middle = item.y + item.h * 0.5;
    let size = task.text * scale;
    let Some(notice) = item.notice.as_ref() else {
        let start = Point::new(lead_x(rtl, item.x, item.w, 0.0), middle);
        let tint = if lit { ink.text } else { ink.dim };
        frame.fill_text(mid_text(&item.label, start, tint, size, UI_FONT, lead(rtl)));
        return;
    };
    let accent = notice_accent(notice, paint.palette);
    let dot = task.dot * scale;
    let centre = Point::new(lead_x(rtl, item.x, item.w, dot), middle);
    frame.fill(&Path::circle(centre, dot), accent);
    let label_x = lead_x(rtl, item.x, item.w, task.text_at * scale);
    let at = Point::new(label_x, middle);
    frame.fill_text(mid_text(&item.label, at, ink.text, size, UI_FONT, lead(rtl)));
    let Some(progress) = notice.progress else { return };
    let width = cached_line_width(&item.label, size, UI_FONT);
    let left = if rtl { label_x - width } else { label_x };
    let y = middle + task.rule_at * scale;
    let hair = FACETS.plate.hairline;
    bar(frame, Rectangle::new(Point::new(left, y), Size::new(width, hair)), ink.ghost);
    let done = width * progress.clamp(0.0, 1.0);
    let from = left + mirror_x_for(rtl, 0.0, done, width);
    bar(frame, Rectangle::new(Point::new(from, y), Size::new(done, hair)), accent);
}

fn draw_loose(frame: &mut FadeFrame<'_>, item: &BarItem, lit: bool, paint: Paint<'_>) {
    if item.is_task() {
        draw_task(frame, item, lit, paint);
    } else {
        draw_item(frame, item, lit, paint.palette, AROUND, paint.rtl);
    }
}

pub(super) fn draw_facets(frame: &mut FadeFrame<'_>, bar: &FilterBar<'_>, layout: &FacetsLayout) {
    let open = bar.open_clause();
    let paint = Paint { palette: bar.pal, rtl: bar.model.rtl, scale: layout.scale, open };
    draw_layout(frame, layout, bar.pal);
    if let Some(sentence) = layout.sentence.as_ref() {
        draw_pieces(frame, sentence, paint);
    }
    for (index, item) in bar.model.items.iter().enumerate() {
        let lit = bar.hover == Some(index);
        match layout.cells[index].as_ref() {
            Some(cell) => draw_cell(frame, item, cell, lit, paint),
            None => draw_loose(frame, item, lit, paint),
        }
    }
    if let Some((x, y)) = bar.model.swatch_at
        && !bar.theme_swatch.is_empty()
    {
        draw_swatch_strip(frame, bar, x, y);
    }
}

pub(super) fn draw_facet_edit(
    frame: &mut FadeFrame<'_>,
    edit: &EditBar,
    layout: &FacetsLayout,
    palette: &Palette,
) {
    let paint = Paint { palette, rtl: edit.rtl, scale: layout.scale, open: None };
    draw_layout(frame, layout, palette);
    if let Some(sentence) = layout.sentence.as_ref() {
        draw_pieces(frame, sentence, paint);
    }
    let order = (0..edit.items.len()).filter(|&index| index != edit.lifted).chain([edit.lifted]);
    for index in order {
        let item = &edit.items[index];
        match layout.cells[index].as_ref() {
            Some(cell) => draw_cell(frame, item, cell, false, paint),
            None => draw_loose(frame, item, false, paint),
        }
    }
    if let Some((x, y)) = edit.swatch_at {
        draw_swatch_strip_colors(frame, &edit.swatches, x, y, edit.scale, AROUND, edit.rtl);
    }
}
