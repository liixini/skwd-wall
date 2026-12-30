use iced::widget::canvas::{Path, Stroke};
use iced::{Alignment, Point, Rectangle, Size};

use super::super::color::swatch_color;
use super::super::misc::{FadeFrame, NERD_FONT, UI_FONT, cached_line_width, mid_text};
use super::super::{mirror_x_for, with_alpha};
use super::action::BarAction;
use super::canvas::FilterBar;
use super::catalog::ICON_HIDDEN;
use super::facets::{Ink, Paint, bar};
use super::model::{BarItem, Choice, FACETS, Mark, Popup, SENTENCE, Sentence, Tone};
use super::plate::{Outline, plate};
use super::view::{draw_scrolled, lead, lead_x};

struct Row<'a> {
    label: &'a str,
    mark: Mark,
    count: Option<usize>,
    active: bool,
    enabled: bool,
    lead: f32,
    hidden: bool,
}

pub(super) fn draw_pieces(frame: &mut FadeFrame<'_>, sentence: &Sentence, paint: Paint<'_>) {
    let ink = Ink::of(paint.palette);
    for piece in &sentence.pieces {
        let (tint, size) = match piece.tone {
            Tone::Joint => (ink.faint, SENTENCE.words.size),
            Tone::Count => (ink.dim, SENTENCE.count.size),
        };
        let centre = piece.rect.center();
        let size = size * paint.scale;
        frame.fill_text(mid_text(&piece.text, centre, tint, size, UI_FONT, Alignment::Center));
    }
}

pub(super) fn draw_word(
    frame: &mut FadeFrame<'_>,
    item: &BarItem,
    swatch: Option<usize>,
    lit: bool,
    paint: Paint<'_>,
) {
    let ink = Ink::of(paint.palette);
    let words = &SENTENCE.words;
    let middle = item.y + item.h * 0.5;
    let tint = if item.active { ink.accent } else { ink.text };
    let centre = Point::new(item.x + item.w * 0.5, middle);
    let size = words.size * paint.scale;
    frame.fill_text(mid_text(&item.label, centre, tint, size, UI_FONT, Alignment::Center));
    let hair = FACETS.plate.hairline;
    let (thick, rule) = match (item.active, lit) {
        (true, _) => (words.accent, ink.accent),
        (false, true) => (hair, ink.dim),
        (false, false) => (hair, ink.edge),
    };
    let y = middle + words.underline * paint.scale;
    bar(frame, Rectangle::new(Point::new(item.x, y), Size::new(item.w, thick)), rule);
    let open = matches!(item.action, Some(BarAction::Clause(clause)) if paint.open == Some(clause));
    if let Some(swatch) = swatch.filter(|_| open) {
        let at = Point::new(item.x, y - words.swatch_rise);
        bar(frame, Rectangle::new(at, Size::new(item.w, words.accent)), swatch_color(swatch, true));
    }
}

fn caret(frame: &mut FadeFrame<'_>, popup: &Popup, (fill, edge): (iced::Color, iced::Color)) {
    let size = SENTENCE.list.caret * popup.scale;
    let half = FACETS.plate.hairline * 0.5;
    let rect = popup.rect;
    let (base, tip) = if popup.up {
        let base = rect.y + rect.height - half;
        (base, base + size + half)
    } else {
        let base = rect.y + half;
        (base, base - size - half)
    };
    let left = Point::new(popup.caret - size, base);
    let apex = Point::new(popup.caret, tip);
    let right = Point::new(popup.caret + size, base);
    let wedge = Path::new(|builder| {
        builder.move_to(left);
        builder.line_to(apex);
        builder.line_to(right);
        builder.close();
    });
    frame.fill(&wedge, fill);
    let sides = Path::new(|builder| {
        builder.move_to(left);
        builder.line_to(apex);
        builder.line_to(right);
    });
    frame.stroke(&sides, Stroke::default().with_color(edge).with_width(FACETS.plate.hairline));
}

fn draw_mark(frame: &mut FadeFrame<'_>, cell: Rectangle, row: &Row<'_>, paint: Paint<'_>) {
    let list = &SENTENCE.list;
    let scale = paint.scale;
    let top = cell.y + list.swatch_y * scale;
    let tile = |offset: f32, width: f32| {
        cell.x + mirror_x_for(paint.rtl, list.swatch_x * scale + offset, width, cell.width)
    };
    match row.mark {
        Mark::Plain => {}
        Mark::Swatch(index) => {
            let side = list.swatch * scale;
            let alpha = if row.enabled { 1.0 } else { list.empty };
            let colour = with_alpha(swatch_color(index, row.enabled), alpha);
            let at = Point::new(tile(0.0, side), top);
            frame.fill(&Path::rectangle(at, Size::new(side, side)), colour);
        }
        Mark::Mosaic => {
            let mosaic = &list.mosaic;
            let size = Size::new(mosaic.width * scale, mosaic.height * scale);
            for index in 0..mosaic.tiles {
                let (column, line) = (index % mosaic.columns, index / mosaic.columns);
                let x = tile(column as f32 * size.width, size.width);
                let at = Point::new(x, top + line as f32 * size.height);
                frame.fill(&Path::rectangle(at, size), swatch_color(index, false));
            }
        }
    }
}

fn draw_row(
    frame: &mut FadeFrame<'_>,
    cell: Rectangle,
    row: &Row<'_>,
    hovered: bool,
    paint: Paint<'_>,
) {
    let ink = Ink::of(paint.palette);
    let list = &SENTENCE.list;
    let (rtl, scale) = (paint.rtl, paint.scale);
    let palette = paint.palette;
    if row.active {
        plate(frame, cell, (palette.surface_container, palette.primary), Outline::Inset);
    } else if hovered && row.enabled {
        frame.fill(&Path::rectangle(cell.position(), cell.size()), palette.surface_container);
    }
    draw_mark(frame, cell, row, paint);
    let middle = cell.y + cell.height * 0.5;
    let tint = match (row.enabled, row.active) {
        (false, _) => ink.ghost,
        (true, true) => ink.accent,
        (true, false) => ink.text,
    };
    let at = Point::new(lead_x(rtl, cell.x, cell.width, row.lead), middle);
    frame.fill_text(mid_text(row.label, at, tint, list.text * scale, UI_FONT, lead(rtl)));
    let inset = list.count_inset * scale;
    let mut trail = inset;
    if let Some(count) = row.count {
        let number = count.to_string();
        let size = list.count * scale;
        let tint = if row.enabled { ink.faint } else { ink.ghost };
        let at = Point::new(lead_x(!rtl, cell.x, cell.width, inset), middle);
        trail += cached_line_width(&number, size, UI_FONT) + list.spread * scale;
        frame.fill_text(mid_text(number, at, tint, size, UI_FONT, lead(!rtl)));
    }
    if row.hidden {
        let at = Point::new(lead_x(!rtl, cell.x, cell.width, trail), middle);
        let size = list.count * scale;
        frame.fill_text(mid_text(ICON_HIDDEN, at, ink.faint, size, NERD_FONT, lead(!rtl)));
    }
}

fn choice_row(choice: &Choice, scale: f32) -> Row<'_> {
    let list = &SENTENCE.list;
    let inset = if choice.mark == Mark::Plain { list.bare_at } else { list.text_at };
    Row {
        label: &choice.label,
        mark: choice.mark,
        count: choice.count,
        active: choice.active,
        enabled: choice.enabled(),
        lead: inset * scale,
        hidden: false,
    }
}

pub(super) fn draw_popup(
    frame: &mut FadeFrame<'_>,
    bar: &FilterBar<'_>,
    popup: &Popup,
    sentence: &Sentence,
) {
    let palette = bar.pal;
    let ink = Ink::of(palette);
    let fill = with_alpha(palette.surface, SENTENCE.list.fill);
    let paint = Paint { palette, rtl: bar.model.rtl, scale: popup.scale, open: None };
    let list = bar.open_clause().and_then(|clause| sentence.list(clause));
    let folders = bar.folder_options.iter().filter(|_| list.is_none());
    let labels: Vec<String> = folders.map(|folder| bar.folder_row_label(folder)).collect();
    let rows: Vec<Row<'_>> = match list {
        Some(list) => list.choices.iter().map(|choice| choice_row(choice, popup.scale)).collect(),
        None => bar
            .folder_options
            .iter()
            .zip(&labels)
            .enumerate()
            .map(|(index, (folder, label))| Row {
                label,
                mark: Mark::Plain,
                count: sentence.folders.get(index).copied(),
                active: folder == bar.selected_folder,
                enabled: bar.menu_enabled(index),
                lead: (SENTENCE.list.bare_at + bar.folder_indent(folder)) * popup.scale,
                hidden: bar.folder_hidden.get(index).copied().unwrap_or(false),
            })
            .collect(),
    };
    let panel = |frame: &mut FadeFrame<'_>| {
        plate(frame, popup.rect, (fill, ink.edge), Outline::Inset);
        caret(frame, popup, (fill, ink.edge));
    };
    draw_scrolled(frame, bar, popup.rect, panel, |frame| {
        for (index, row) in rows.iter().enumerate() {
            if let Some(cell) = bar.menu_cell(popup, index) {
                draw_row(frame, cell, row, bar.menu_hover == Some(index), paint);
            }
        }
    });
}
