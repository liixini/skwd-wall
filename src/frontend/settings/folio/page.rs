#[cfg(test)]
mod tests;

use iced::widget::container::{self};
use iced::widget::{Space, button, mouse_area, stack};
use iced::{Alignment, Element, Length, Padding};

use crate::app::Message;
use crate::frontend::ui::calm::{self, DashedSpec, Piece, Token};
use crate::frontend::ui::{
    UI_FONT, box_style, cached_line_width, column, container, label, legible_type_scale,
    logical_padding, row,
};
use crate::i18n::{capitals, tr};

use super::super::pages::{CATEGORIES, Category, POINTER};
use super::super::{
    ActionId, Cell, Control, GroupKind, Place, Row, Section, SectionId, SettingsFocus, SettingsMsg,
    Span, page_section, place,
};
use super::sections::{
    self, BODY, Paint, Staggered, group_heading, line_cells, listed, pack_cells, section_identity,
    stacked,
};

pub(super) struct PageMetrics {
    pub crumb: f32,
    pub crumb_gap: f32,
    pub columns_gap: f32,
    pub group_gap: f32,
    pub title: f32,
    pub desc: f32,
    pub desc_alpha: f32,
    pub label_gap: f32,
    pub lit_fill: f32,
    pub lit_edge: f32,
    pub pointer_padding: [f32; 2],
    pub pointer_gap: f32,
    pub pointer_edge: f32,
    pub pointer_fill: f32,
    pub opens: f32,
    pub summary_gap: f32,
    pub single_rows: usize,
}

pub(super) const PAGE: PageMetrics = PageMetrics {
    crumb: 10.5,
    crumb_gap: 8.0,
    columns_gap: 30.0,
    group_gap: 4.0,
    title: 12.3,
    desc: 10.2,
    desc_alpha: 0.6,
    label_gap: 2.0,
    lit_fill: 0.16,
    lit_edge: 0.7,
    pointer_padding: [9.0, 12.0],
    pointer_gap: 14.0,
    pointer_edge: 0.55,
    pointer_fill: 0.05,
    opens: 10.0,
    summary_gap: 10.0,
    single_rows: 3,
};

pub(super) struct RailMetrics {
    pub row: f32,
    pub glyph: f32,
    pub sub_row: f32,
    pub sub_size: f32,
    pub sub_inset: f32,
    pub sub_gap: f32,
    pub guide: f32,
    pub sub_fill: f32,
    pub sub_glyph: f32,
    pub studio_padding: [f32; 2],
    pub studio_title: f32,
    pub studio_aside: f32,
    pub studio_desc: f32,
    pub studio_edge: f32,
    pub studio_fill: f32,
    pub studio_gap: f32,
}

pub(super) const RAIL: RailMetrics = RailMetrics {
    row: 28.0,
    glyph: 8.0,
    sub_row: 25.0,
    sub_size: 11.2,
    sub_inset: 13.0,
    sub_gap: 9.0,
    guide: 0.45,
    sub_fill: 0.18,
    sub_glyph: 0.55,
    studio_padding: [9.0, 10.0],
    studio_title: 12.0,
    studio_aside: 9.0,
    studio_desc: 10.0,
    studio_edge: 0.65,
    studio_fill: 0.06,
    studio_gap: 4.0,
};

const HALF_HEADING: &str = " ";
const OPEN_GLYPH: &str = "▾";
const SHUT_GLYPH: &str = "▸";
const PAGE_GLYPH: &str = "◇";
const HERE_GLYPH: &str = "◆";
pub(super) const STUDIO_GLYPH: &str = "⤢";
const OVERVIEW: &str = "settings-overview-title";
const STUDIO_TITLE: &str = "arrange-title";
const STUDIO_ASIDE: &str = "settings-rail-studio-aside";
const STUDIO_DESC: &str = "settings-rail-studio-desc";

const BODY_ID: &str = "settings-page-body";

pub(super) fn body_id() -> iced::widget::Id {
    iced::widget::Id::new(BODY_ID)
}

pub(super) fn studio_path() -> String {
    crate::contracts::settings::keys::selector::DISPLAY_MODE.to_string()
}

pub(super) fn copy<'a>(row: &Row, paint: Paint<'a>) -> Element<'a, Message> {
    let plane = paint.open_plane();
    let title = calm::worded(
        row.title.clone(),
        PAGE.title,
        paint.scale,
        paint.ink().surface_text,
        calm::PLAIN_LEADING,
    );
    let hint = row.hint();
    if hint.is_empty() {
        return title;
    }
    let desc = calm::worded(
        hint.to_string(),
        PAGE.desc,
        paint.scale,
        paint.muted(plane, PAGE.desc_alpha),
        calm::PLAIN_LEADING,
    );
    column![title, desc].spacing(paint.size(PAGE.label_gap)).into()
}

pub(super) fn lit<'a>(
    cell: container::Container<'a, Message>,
    paint: Paint<'a>,
) -> container::Container<'a, Message> {
    let plane = paint.surface();
    let fill = calm::tint(plane, paint.palette.primary, PAGE.lit_fill);
    let edge = calm::tint(plane, paint.palette.primary, PAGE.lit_edge);
    cell.style(move |_| box_style(fill, edge))
}

pub(super) fn crumb<'a>(place: &Place, paint: Paint<'a>) -> Element<'a, Message> {
    let muted = paint.muted(paint.surface(), PAGE.desc_alpha);
    let home = button(label(tr(OVERVIEW), PAGE.crumb, paint.scale, paint.palette.primary))
        .padding(0)
        .style(button::text)
        .on_press(Message::Settings(SettingsMsg::SelectTab(place::HOME.to_string())));
    let rest = format!("{}{}", super::super::CRUMB, place.crumb.unwrap_or_default());
    row![home, label(rest, PAGE.crumb, paint.scale, muted)].align_y(Alignment::Center).into()
}

fn valued(pieces: Vec<Piece<'_, Message>>) -> Vec<Piece<'_, Message>> {
    pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Value(text) => Piece::token(
                sections::token_key_for(&text),
                text,
                Token::Shown,
                Message::Settings(SettingsMsg::ClosePop),
            ),
            other => other,
        })
        .collect()
}

pub(super) fn summary<'a>(lead: &Section, paint: Paint<'a>) -> Element<'a, Message> {
    sections::say(lead, usize::MAX, 0.0, paint, valued)
}

fn pointer<'a>(section: &Section, index: usize, paint: Paint<'a>) -> Element<'a, Message> {
    let Some(row) = section.head.first() else {
        return Space::new().into();
    };
    let plane = paint.surface();
    let focused = paint.calm.section == index && paint.focus.lit(SettingsFocus::Controls, 0);
    let copy = column![
        calm::worded(
            row.title.clone(),
            PAGE.title,
            paint.scale,
            paint.palette.surface_text,
            calm::PLAIN_LEADING
        ),
        calm::worded(
            row.desc.clone(),
            PAGE.desc,
            paint.scale,
            paint.muted(plane, PAGE.desc_alpha),
            calm::PLAIN_LEADING
        ),
    ]
    .spacing(paint.size(PAGE.label_gap));
    let mut line = row![container(copy).width(Length::Fill)]
        .spacing(paint.size(PAGE.pointer_gap))
        .align_y(Alignment::Center)
        .push(label(section.desc.clone(), PAGE.opens, paint.scale, paint.palette.primary));
    if let Control::ActionBtn { id, label: caption } = &row.control {
        let caption = format!("{caption} {STUDIO_GLYPH}");
        line = line.push(sections::accent_button(id.clone(), caption, focused, paint));
    }
    let [vertical, horizontal] = PAGE.pointer_padding.map(|px| paint.size(px));
    calm::dashed(
        line,
        DashedSpec {
            edge: calm::tint(plane, paint.palette.primary, PAGE.pointer_edge),
            fill: calm::tint(plane, paint.palette.primary, PAGE.pointer_fill),
            padding: Padding::from([vertical, horizontal]),
            scale: paint.scale,
        },
    )
}

pub(super) struct Parts<'p, 'a> {
    pub lead: &'p dyn Fn(SectionId, usize, Paint<'a>) -> Vec<Element<'a, Message>>,
    pub sheet: &'p dyn Fn(&Section, Paint<'a>) -> Option<Element<'a, Message>>,
    pub hidden: &'p [&'static str],
}

fn scoped(id: SectionId, index: usize, width: f32, paint: Paint<'_>) -> Paint<'_> {
    let focus = if paint.calm.section == index {
        paint.focus
    } else {
        super::FocusCtx { keyboard_focus: SettingsFocus::Index, ..paint.focus }
    };
    let calm = super::CalmCtx { open: Some(id), ..paint.calm };
    Paint { owner: section_identity(id), focus, calm, body: width, ..paint }
}

fn group<'a>(
    section: Section,
    index: usize,
    parts: &Parts<'_, 'a>,
    width: f32,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let identity = section_identity(section.id);
    let paint = scoped(section.id, index, width, paint);
    if let Some(sheet) = (parts.sheet)(&section, paint) {
        return sheet;
    }
    let id = section.id;
    let heading: Element<'a, Message> =
        if paint.calm.section == index && paint.focus.keyboard_focus == SettingsFocus::Sections {
            label(capitals(&section.title), BODY.heading, paint.scale, paint.palette.primary).into()
        } else {
            group_heading(&section.title, None, paint)
        };
    let mut content = column![].width(Length::Fill);
    if !section.title.is_empty() {
        content = content.push(heading);
    }
    for part in (parts.lead)(section.id, section.rows().count(), paint) {
        content = content.push(part);
    }
    let mut flat = section.header_rows();
    let mut stagger = Staggered { identity, open: true, order: 0 };
    for cells in group_cells(section.groups, &mut flat, &mut stagger, width, paint) {
        content = content.push(cells);
    }
    if let Some(foot) = section.foot {
        content = content.push(sections::hint(foot, paint));
    }
    container(content.spacing(paint.size(PAGE.group_gap)))
        .id(sections::section_widget_id(id))
        .into()
}

fn group_cells<'a>(
    groups: Vec<super::super::Group>,
    flat: &mut usize,
    stagger: &mut Staggered,
    width: f32,
    paint: Paint<'a>,
) -> Vec<Element<'a, Message>> {
    groups
        .into_iter()
        .map(|group| {
            let paint = Paint { dim: group.greyed, ..paint };
            let note = group.note.as_deref();
            let blank = group.blank.as_deref();
            match group.kind {
                GroupKind::Lines => {
                    listed(None, note, line_cells(group.rows, flat, blank, stagger, paint), paint)
                }
                GroupKind::Displays => super::displays::picture(group.rows, flat, stagger, paint),
                _ => stacked(
                    None,
                    note,
                    pack_cells(group.rows, blank, width, flat, stagger, paint),
                    paint,
                ),
            }
        })
        .collect()
}

fn blocks(mut section: Section, index: usize, paint: Paint<'_>) -> Element<'_, Message> {
    let gap = paint.size(PAGE.columns_gap);
    let width = (paint.body - gap) / 2.0;
    let identity = section_identity(section.id);
    let paint = scoped(section.id, index, width, paint);
    let ends: Vec<usize> = section
        .groups
        .iter()
        .enumerate()
        .filter(|(_, group)| group.kind == GroupKind::Lines)
        .map(|(at, _)| at + 1)
        .collect();
    let split = ends[ends.len().div_ceil(2) - 1];
    let right = section.groups.split_off(split);
    let mut flat = section.header_rows();
    let mut stagger = Staggered { identity, open: true, order: 0 };
    let mut half = |groups| {
        let cells = group_cells(groups, &mut flat, &mut stagger, width, paint);
        iced::widget::Column::with_children(cells)
            .spacing(paint.size(PAGE.group_gap))
            .width(Length::FillPortion(1))
    };
    let left = column![group_heading(&section.title, None, paint), half(section.groups)]
        .width(Length::FillPortion(1));
    let right = column![group_heading(HALF_HEADING, None, paint), half(right)]
        .width(Length::FillPortion(1));
    container(row![left, right].spacing(gap).align_y(Alignment::Start))
        .id(sections::section_widget_id(section.id))
        .into()
}

fn weight(section: &Section) -> f32 {
    (section.rows().count() + 1) as f32
}

fn balanced(sections: &[Section]) -> usize {
    let total: f32 = sections.iter().map(weight).sum();
    let mut used = 0.0;
    let mut split = 0;
    for section in sections {
        let rows = weight(section) - 1.0;
        if split > 0 && used + rows / 2.0 >= total / 2.0 {
            break;
        }
        used += weight(section);
        split += 1;
    }
    if split == sections.len() && sections.len() > 1 { split - 1 } else { split }
}

fn halves(section: &Section) -> Option<usize> {
    let [group] = section.groups.as_slice() else {
        return None;
    };
    let joined = |row: &Row| matches!(row.look.cell, Cell::Joined | Cell::Beside);
    let starts: Vec<usize> =
        group.rows.iter().enumerate().filter(|(_, row)| !joined(row)).map(|(at, _)| at).collect();
    let alone = group.kind == GroupKind::Column && page_section(section.id).is_none();
    (alone && starts.len() > PAGE.single_rows).then(|| starts[starts.len().div_ceil(2)])
}

fn halved(
    mut section: Section,
    index: usize,
    split: usize,
    width: f32,
    paint: Paint<'_>,
) -> Element<'_, Message> {
    let gap = paint.size(PAGE.columns_gap);
    let identity = section_identity(section.id);
    let paint = scoped(section.id, index, width, paint);
    let foot = section.foot.take();
    let mut rows = section.groups.remove(0).rows;
    let right = rows.split_off(split);
    let mut flat = section.header_rows();
    let mut stagger = Staggered { identity, open: true, order: 0 };
    let mut cells = |rows| {
        stacked(None, None, pack_cells(rows, None, width, &mut flat, &mut stagger, paint), paint)
    };
    let left = column![group_heading(&section.title, None, paint), cells(rows)]
        .width(Length::FillPortion(1));
    let right = column![group_heading(HALF_HEADING, None, paint), cells(right)]
        .width(Length::FillPortion(1));
    let mut content = column![row![left, right].spacing(gap).align_y(Alignment::Start)];
    if let Some(foot) = foot {
        content = content.push(sections::hint(foot, paint));
    }
    container(content).id(sections::section_widget_id(section.id)).into()
}

fn columns<'a>(
    run: Vec<(usize, Section)>,
    parts: &Parts<'_, 'a>,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let gap = paint.size(PAGE.columns_gap);
    let width = (paint.body - gap) / 2.0;
    if paint.single() {
        let stacked =
            run.into_iter().map(|(index, section)| group(section, index, parts, paint.body, paint));
        return iced::widget::Column::with_children(stacked)
            .spacing(paint.size(PAGE.group_gap))
            .width(Length::Fill)
            .into();
    }
    if let [(index, section)] = run.as_slice()
        && let Some(split) = halves(section)
    {
        return halved(section.clone(), *index, split, width, paint);
    }
    let plain: Vec<Section> = run.iter().map(|(_, section)| section.clone()).collect();
    let split = balanced(&plain);
    let mut left = column![].spacing(paint.size(PAGE.group_gap)).width(Length::FillPortion(1));
    let mut right = column![].spacing(paint.size(PAGE.group_gap)).width(Length::FillPortion(1));
    for (at, (index, section)) in run.into_iter().enumerate() {
        let cell = group(section, index, parts, width, paint);
        if at < split {
            left = left.push(cell);
        } else {
            right = right.push(cell);
        }
    }
    row![left, right].spacing(gap).align_y(Alignment::Start).into()
}

fn fold_head<'a>(section: &Section, index: usize, paint: Paint<'a>) -> Element<'a, Message> {
    let paint = scoped(section.id, index, paint.body, paint);
    let mut flat = 0;
    let mut stagger = Staggered { identity: section_identity(section.id), open: true, order: 0 };
    let cells = pack_cells(section.head.clone(), None, paint.body, &mut flat, &mut stagger, paint);
    stacked(None, None, cells, paint)
}

pub(super) fn body<'a>(
    place: Place,
    parts: &Parts<'_, 'a>,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let mut content = column![].spacing(paint.size(PAGE.summary_gap)).width(Length::Fill);
    if let Some(lead) = &place.lead {
        content = content.push(summary(lead, paint));
    }
    let folded = place
        .sections
        .iter()
        .position(|section| section.fold && paint.calm.open == Some(section.id));
    let mut run: Vec<(usize, Section)> = Vec::new();
    for (index, section) in place.sections.into_iter().enumerate() {
        if let Some(at) = folded {
            if index == at {
                content = content.push(fold_head(&section, index, paint));
                let own =
                    page_section(section.id).is_some() || (parts.sheet)(&section, paint).is_some();
                let lines =
                    section.groups.iter().filter(|group| group.kind == GroupKind::Lines).count();
                content = content.push(if own {
                    group(section, index, parts, paint.body, paint)
                } else if lines > 1 && !paint.single() {
                    blocks(section, index, paint)
                } else {
                    columns(vec![(index, section)], parts, paint)
                });
            }
            continue;
        }
        if section.fold {
            continue;
        }
        if section.id.key == POINTER {
            content = content.push(pointer(&section, index, paint));
            continue;
        }
        if section.span == Span::Full {
            if !run.is_empty() {
                content = content.push(columns(std::mem::take(&mut run), parts, paint));
            }
            content = content.push(group(section, index, parts, paint.body, paint));
            continue;
        }
        run.push((index, section));
    }
    if !run.is_empty() {
        content = content.push(columns(run, parts, paint));
    }
    content.into()
}

pub(super) struct RailInput<'a> {
    pub selected: &'a str,
    pub search_open: bool,
    pub scale: f32,
    pub palette: &'a crate::frontend::theme::Palette,
    pub fade: f32,
    pub hidden: &'a [&'static str],
}

fn glyph_room(glyphs: &[&str], size: f32, scale: f32) -> f32 {
    let size = size * legible_type_scale(scale);
    let widths = glyphs.iter().map(|glyph| cached_line_width(glyph, size, UI_FONT).ceil());
    widths.fold(super::appearance::INDEX.glyph_width * scale, f32::max)
}

fn entry<'a>(
    glyph: &'static str,
    title: &'static str,
    tab: &'static str,
    on: bool,
    open: bool,
    input: &RailInput<'a>,
) -> Element<'a, Message> {
    let palette = input.palette;
    let ink = crate::frontend::components::with_alpha(palette.surface_text, input.fade);
    let mark = if open { palette.primary } else { ink };
    let line =
        row![
            container(label(glyph, RAIL.glyph, input.scale, mark)).width(Length::Fixed(
                glyph_room(&[OPEN_GLYPH, SHUT_GLYPH], RAIL.glyph, input.scale)
            )),
            container(label(title, super::appearance::INDEX.row_size, input.scale, ink))
                .width(Length::Fill),
        ]
        .spacing(super::appearance::INDEX.row_gap * input.scale)
        .align_y(Alignment::Center);
    let line = container(line)
        .width(Length::Fill)
        .height(Length::Fixed(RAIL.row * input.scale))
        .align_y(Alignment::Center);
    button(line)
        .width(Length::Fill)
        .padding(Padding::from([0.0, super::appearance::INDEX.row_padding * input.scale]))
        .on_press(Message::Settings(SettingsMsg::SelectTab(tab.to_string())))
        .style(move |_theme, status| calm::style::item(palette.background, palette, on, status))
        .into()
}

fn subs<'a>(category: &'static Category, input: &RailInput<'a>) -> Element<'a, Message> {
    let palette = input.palette;
    let scale = input.scale;
    let mut list = column![].width(Length::Fill);
    for page in category.shown(input.hidden) {
        let on = page.key == input.selected && !input.search_open;
        let glyph = if on { HERE_GLYPH } else { PAGE_GLYPH };
        let mark = if on {
            palette.primary
        } else {
            calm::tint(palette.background, palette.primary, RAIL.sub_glyph)
        };
        let line = row![
            label(glyph, RAIL.glyph, scale, mark),
            label(tr(page.title), RAIL.sub_size, scale, palette.surface_text),
        ]
        .spacing(super::appearance::INDEX.row_padding * scale)
        .align_y(Alignment::Center);
        let fill = calm::tint(palette.background, palette.primary, RAIL.sub_fill);
        list = list.push(
            button(
                container(line)
                    .width(Length::Fill)
                    .height(Length::Fixed(RAIL.sub_row * scale))
                    .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([0.0, super::appearance::INDEX.row_padding * scale]))
            .on_press(Message::Settings(SettingsMsg::SelectTab(page.key.to_string())))
            .style(move |_theme, status| {
                let mut style = calm::style::item(palette.background, palette, false, status);
                if on {
                    style.background = Some(iced::Background::Color(fill));
                }
                style
            }),
        );
    }
    let guide = calm::tint(palette.background, palette.primary, RAIL.guide);
    row![
        container(Space::new())
            .width(Length::Fixed(1.0))
            .height(Length::Fill)
            .style(move |_| crate::frontend::ui::bg_style(guide)),
        list,
    ]
    .spacing(RAIL.sub_gap * scale)
    .height(Length::Shrink)
    .padding(logical_padding(0.0, 0.0, 0.0, RAIL.sub_inset * scale))
    .into()
}

const RAIL_SPACING: f32 = 1.0;

pub(super) fn rail<'a>(input: &RailInput<'a>) -> (Element<'a, Message>, f32, usize) {
    let open = super::super::category_of(input.selected);
    let scale = input.scale;
    let mut list = column![].spacing(RAIL_SPACING).width(Length::Fill);
    let home = input.selected == place::HOME && !input.search_open;
    list = list.push(entry(SHUT_GLYPH, tr(OVERVIEW), place::HOME, home, false, input));
    let mut count = 1;
    let mut top = RAIL.row * scale + RAIL_SPACING;
    let mut centre = RAIL.row * scale * 0.5;
    for category in &CATEGORIES {
        let pages = category.shown(input.hidden);
        let opened = open == Some(category.key) && !input.search_open;
        let many = pages.len() > 1;
        let on = opened && !many;
        if opened {
            centre = top + RAIL.row * scale * 0.5;
        }
        let glyph = if opened && many { OPEN_GLYPH } else { SHUT_GLYPH };
        list = list.push(entry(glyph, tr(category.title), category.key, on, opened && many, input));
        count += 1;
        top += RAIL.row * scale + RAIL_SPACING;
        if opened && many {
            if let Some(index) = pages.iter().position(|page| page.key == input.selected) {
                centre = top + RAIL.sub_row * scale * (index as f32 + 0.5);
            }
            list = list.push(subs(category, input));
            top += RAIL.sub_row * scale * pages.len() as f32 + RAIL_SPACING;
        }
    }
    (list.into(), centre, count)
}

pub(super) fn studio_entry<'a>(input: &RailInput<'a>) -> Element<'a, Message> {
    let palette = input.palette;
    let scale = input.scale;
    let plane = palette.background;
    let muted = calm::tint(plane, palette.surface_text, super::appearance::INDEX.note_alpha);
    let glyph = container(label(STUDIO_GLYPH, RAIL.studio_title, scale, palette.primary))
        .width(Length::Fixed(glyph_room(&[STUDIO_GLYPH], RAIL.studio_title, scale)));
    let head = row![
        glyph,
        container(label(tr(STUDIO_TITLE), RAIL.studio_title, scale, palette.surface_text))
            .width(Length::Fill),
        calm::worded(tr(STUDIO_ASIDE), RAIL.studio_aside, scale, muted, calm::PLAIN_LEADING),
    ]
    .spacing(super::appearance::INDEX.row_padding * scale)
    .align_y(Alignment::Center);
    let desc = calm::worded(tr(STUDIO_DESC), RAIL.studio_desc, scale, muted, calm::PLAIN_LEADING);
    let [vertical, horizontal] = RAIL.studio_padding.map(|px| px * scale);
    let framed = calm::dashed(
        column![head, desc].width(Length::Fill).spacing(RAIL.studio_gap * scale),
        DashedSpec {
            edge: calm::tint(plane, palette.primary, RAIL.studio_edge),
            fill: calm::tint(plane, palette.primary, RAIL.studio_fill),
            padding: Padding::from([vertical, horizontal]),
            scale,
        },
    );
    mouse_area(framed)
        .on_press(Message::Settings(SettingsMsg::Run(ActionId::OpenStudio(studio_path()))))
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

pub(super) struct OverviewMetrics {
    pub card_padding: [f32; 2],
    pub card_gap: f32,
    pub card_title: f32,
    pub card_desc: f32,
    pub card_edge: f32,
    pub chip: f32,
    pub chip_padding: [f32; 2],
    pub chip_edge: f32,
    pub heading_gap: f32,
    pub tasks: usize,
    pub task_gap: f32,
    pub task_padding: [f32; 2],
    pub task_title: f32,
    pub task_crumb: f32,
    pub task_edge: f32,
    pub task_fill: f32,
    pub map_gap: f32,
    pub map_name: f32,
    pub map_name_width: f32,
    pub map_pages: f32,
    pub map_alpha: f32,
    pub map_rule: f32,
    pub map_padding: [f32; 2],
    pub map_studio_edge: f32,
    pub button_max: f32,
    pub studio_gap: f32,
    pub upright_tasks: usize,
    pub card_lines: f32,
    pub card_note_alpha: f32,
    pub card_lines_alpha: f32,
    pub card_edge_alpha: f32,
    pub card_grid: f32,
    pub studio_edge: f32,
    pub studio_fill: f32,
}

pub(super) const OVERVIEW_LOOK: OverviewMetrics = OverviewMetrics {
    card_padding: [12.0, 14.0],
    card_gap: 16.0,
    card_title: 15.0,
    card_desc: 10.5,
    card_edge: 0.5,
    chip: 9.0,
    chip_padding: [0.0, 5.0],
    chip_edge: 0.5,
    heading_gap: 8.0,
    tasks: 4,
    task_gap: 8.0,
    task_padding: [8.0, 11.0],
    task_title: 12.3,
    task_crumb: 9.5,
    task_edge: 0.35,
    task_fill: 0.6,
    map_gap: 24.0,
    map_name: 13.0,
    map_name_width: 118.0,
    map_pages: 10.8,
    map_alpha: 0.72,
    map_rule: 0.22,
    map_padding: [6.0, 2.0],
    map_studio_edge: 0.6,
    button_max: 170.0,
    studio_gap: 6.0,
    upright_tasks: 2,
    card_lines: 11.0,
    card_note_alpha: 0.62,
    card_lines_alpha: 0.88,
    card_edge_alpha: 0.3,
    card_grid: 10.0,
    studio_edge: 0.7,
    studio_fill: 0.07,
};

const TASKS_HEADING: &str = "settings-overview-shortcuts-heading";
const MAP_HEADING: &str = "settings-overview-map-heading";
const MAP_KEYS: &str = "settings-overview-map-keybinds";
const MAP_STUDIO: &str = "settings-overview-map-studio";
const TASKS_SHORT: &str = "settings-overview-shortcuts-short";
const MAP_EVERYTHING: &str = "settings-overview-map-everything";
const MAP_SHEET: &str = "settings-overview-map-sheet";
const CHANGED_STUDIO: &str = "settings-overview-changed-studio";
const UNDO_LAST: &str = "settings-overview-undo-last";
const REVIEW: &str = "settings-overview-review";

fn chip(count: usize, paint: Paint<'_>) -> Element<'_, Message> {
    let plane = paint.surface();
    let edge = calm::tint(plane, paint.palette.primary, OVERVIEW_LOOK.chip_edge);
    let [vertical, horizontal] = OVERVIEW_LOOK.chip_padding.map(|px| paint.size(px));
    container(label(count.to_string(), OVERVIEW_LOOK.chip, paint.scale, paint.palette.primary))
        .padding(Padding::from([vertical, horizontal]))
        .style(move |_| box_style(plane, edge))
        .into()
}

fn changed<'a>(section: &Section, index: usize, paint: Paint<'a>) -> Element<'a, Message> {
    let plane = paint.surface();
    let count = section
        .rows()
        .filter(|row| {
            matches!(row.control, Control::ActionBtn { id: ActionId::ResetSetting(_), .. })
        })
        .count();
    let focused =
        paint.calm.section == index && paint.focus.keyboard_focus == SettingsFocus::Sections;
    let title = row![
        label(
            section.title.clone(),
            OVERVIEW_LOOK.card_title,
            paint.scale,
            paint.palette.surface_text
        ),
        chip(count, paint)
    ]
    .spacing(paint.size(PAGE.crumb_gap))
    .align_y(Alignment::Center);
    let desc = if count == 0 || paint.portrait {
        section.desc.clone()
    } else {
        crate::i18n::tr_args!(CHANGED_STUDIO, list => section.desc.as_str())
    };
    let desc = calm::worded(
        desc,
        OVERVIEW_LOOK.card_desc,
        paint.scale,
        paint.muted(plane, PAGE.desc_alpha),
        calm::PLAIN_LEADING,
    );
    let undo = sections::action_button(ActionId::UndoLast, tr(UNDO_LAST).to_string(), false, paint);
    let review = pressed(
        tr(REVIEW).to_string(),
        Message::Settings(SettingsMsg::ToggleSection(index)),
        focused,
        paint,
    );
    let line = row![
        column![title, desc].spacing(paint.size(PAGE.label_gap * 2.0)).width(Length::Fill),
        undo,
        review,
    ]
    .spacing(paint.size(OVERVIEW_LOOK.card_gap))
    .align_y(Alignment::Center);
    let edge = calm::tint(plane, paint.palette.primary, OVERVIEW_LOOK.card_edge);
    let [vertical, horizontal] = OVERVIEW_LOOK.card_padding.map(|px| paint.size(px));
    container(line)
        .padding(Padding::from([vertical, horizontal]))
        .width(Length::Fill)
        .style(move |_| box_style(plane, edge))
        .into()
}

fn pressed(
    caption: String,
    message: Message,
    focused: bool,
    paint: Paint<'_>,
) -> Element<'_, Message> {
    let (width, height) =
        super::control::fitted_button(&caption, paint.size(OVERVIEW_LOOK.button_max), paint.scale);
    super::control::fixed_button(super::control::ButtonSpec {
        height,
        ..paint.compact(caption, width, Some(message), focused)
    })
}

fn heading<'a>(key: &'static str, paint: Paint<'a>) -> Element<'a, Message> {
    group_heading(tr(key), None, paint)
}

fn task<'a>(row: &Row, lit: bool, paint: Paint<'a>) -> Element<'a, Message> {
    let plane = paint.surface();
    let copy = column![
        label(row.title.clone(), OVERVIEW_LOOK.task_title, paint.scale, paint.palette.surface_text),
        label(row.desc.clone(), OVERVIEW_LOOK.task_crumb, paint.scale, paint.palette.primary),
    ]
    .spacing(paint.size(PAGE.label_gap));
    let fill = calm::tint(plane, paint.palette.background, OVERVIEW_LOOK.task_fill);
    let edge = calm::tint(plane, paint.palette.outline, OVERVIEW_LOOK.task_edge);
    let [vertical, horizontal] = OVERVIEW_LOOK.task_padding.map(|px| paint.size(px));
    let cell = container(copy).padding(Padding::from([vertical, horizontal])).width(Length::Fill);
    let cell = if lit { lit_cell(cell, paint) } else { cell.style(move |_| box_style(fill, edge)) };
    let press = match &row.control {
        Control::ActionBtn { id, .. } => Some(Message::Settings(SettingsMsg::Run(id.clone()))),
        _ => None,
    };
    button(cell).padding(0).width(Length::Fill).style(button::text).on_press_maybe(press).into()
}

fn lit_cell<'a>(
    cell: container::Container<'a, Message>,
    paint: Paint<'a>,
) -> container::Container<'a, Message> {
    lit(cell, paint)
}

fn tasks<'a>(section: &Section, index: usize, paint: Paint<'a>) -> Element<'a, Message> {
    let mut grid = column![].spacing(paint.size(OVERVIEW_LOOK.task_gap));
    let rows: Vec<&Row> = section.head.iter().collect();
    let across = if paint.portrait { OVERVIEW_LOOK.upright_tasks } else { OVERVIEW_LOOK.tasks };
    for (line, chunk) in rows.chunks(across).enumerate() {
        let mut cells = row![].spacing(paint.size(OVERVIEW_LOOK.task_gap));
        for (at, row) in chunk.iter().enumerate() {
            let flat = line * across + at;
            let lit = paint.calm.section == index && paint.focus.lit(SettingsFocus::Controls, flat);
            cells = cells.push(container(task(row, lit, paint)).width(Length::FillPortion(1)));
        }
        grid = grid.push(cells);
    }
    grid.into()
}

fn link<'a>(
    caption: &'static str,
    tab: &'static str,
    size: f32,
    ink: iced::Color,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    button(label(caption, size, paint.scale, ink))
        .padding(0)
        .style(button::text)
        .on_press(Message::Settings(SettingsMsg::SelectTab(tab.to_string())))
        .into()
}

fn page_line<'a>(
    category: &'static Category,
    size: f32,
    single: Element<'a, Message>,
    hidden: &[&'static str],
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let pages = category.shown(hidden);
    if pages.len() < 2 {
        return single;
    }
    let mut pieces = Vec::new();
    for (at, page) in pages.into_iter().enumerate() {
        if at > 0 {
            pieces.push(Piece::plain(super::super::places::SUMMARY_JOINER));
        }
        let open = Message::Settings(SettingsMsg::SelectTab(page.key.to_string()));
        let mention = Token::Mention { underlined: false };
        pieces.push(Piece::token(sections::token_key_for(page.key), tr(page.title), mention, open));
    }
    calm::sentence(calm::SentenceSpec {
        pieces,
        size,
        leading: calm::PLAIN_LEADING,
        scale: paint.scale,
        palette: *paint.palette,
        plane: paint.surface(),
        focused: None,
        ring: false,
        popover: None,
        centred: false,
    })
}

fn mapped<'a>(
    category: &'static Category,
    hidden: &[&'static str],
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let plane = paint.surface();
    let muted = paint.muted(plane, OVERVIEW_LOOK.map_alpha);
    let name = container(link(
        tr(category.title),
        category.key,
        OVERVIEW_LOOK.map_name,
        paint.palette.surface_text,
        paint,
    ))
    .width(Length::Fixed(paint.size(OVERVIEW_LOOK.map_name_width)));
    let keys = label(tr(MAP_KEYS), OVERVIEW_LOOK.map_pages, paint.scale, muted).into();
    let pages = page_line(category, OVERVIEW_LOOK.map_pages, keys, hidden, paint);
    let [vertical, horizontal] = OVERVIEW_LOOK.map_padding.map(|px| paint.size(px));
    let line = row![name, container(pages).width(Length::Fill)]
        .spacing(paint.size(PAGE.pointer_gap))
        .align_y(Alignment::Start);
    column![
        sections::rule(paint, OVERVIEW_LOOK.map_rule),
        container(line).padding(Padding::from([vertical, horizontal]))
    ]
    .into()
}

struct Card<'a> {
    content: Element<'a, Message>,
    frame: Element<'a, Message>,
}

fn card<'a>(category: &'static Category, hidden: &[&'static str], paint: Paint<'a>) -> Card<'a> {
    let plane = paint.surface();
    let ink = paint.muted(plane, OVERVIEW_LOOK.card_lines_alpha);
    let title = link(
        tr(category.title),
        category.key,
        OVERVIEW_LOOK.card_title,
        paint.palette.surface_text,
        paint,
    );
    let note = calm::worded(
        tr(category.desc),
        OVERVIEW_LOOK.card_desc,
        paint.scale,
        paint.muted(plane, OVERVIEW_LOOK.card_note_alpha),
        calm::PLAIN_LEADING,
    );
    let sheet = calm::worded(
        tr(MAP_SHEET),
        OVERVIEW_LOOK.card_lines,
        paint.scale,
        ink,
        calm::PLAIN_LEADING,
    );
    let pages = page_line(category, OVERVIEW_LOOK.card_lines, sheet, hidden, paint);
    let fill = calm::tint(plane, paint.palette.background, OVERVIEW_LOOK.task_fill);
    let edge = calm::tint(plane, paint.palette.outline, OVERVIEW_LOOK.card_edge_alpha);
    let [vertical, horizontal] = OVERVIEW_LOOK.card_padding.map(|px| paint.size(px));
    let content =
        container(column![title, note, pages].spacing(paint.size(OVERVIEW_LOOK.studio_gap)))
            .padding(Padding::from([vertical, horizontal]))
            .width(Length::Fill);
    let frame = container(Space::new().width(Length::Fill).height(Length::Fill))
        .style(move |_| box_style(fill, edge));
    Card { content: content.into(), frame: frame.into() }
}

fn studio_card(paint: Paint<'_>) -> Card<'_> {
    let plane = paint.surface();
    let glyph = label(STUDIO_GLYPH, OVERVIEW_LOOK.card_title, paint.scale, paint.palette.primary);
    let title = row![
        glyph,
        label(tr(STUDIO_TITLE), OVERVIEW_LOOK.card_title, paint.scale, paint.palette.surface_text)
    ]
    .spacing(paint.size(PAGE.crumb_gap))
    .align_y(Alignment::Center);
    let note = calm::worded(
        tr(STUDIO_DESC),
        OVERVIEW_LOOK.card_desc,
        paint.scale,
        paint.muted(plane, OVERVIEW_LOOK.card_note_alpha),
        calm::PLAIN_LEADING,
    );
    let [vertical, horizontal] = OVERVIEW_LOOK.card_padding.map(|px| paint.size(px));
    let content = container(column![title, note].spacing(paint.size(OVERVIEW_LOOK.studio_gap)))
        .padding(Padding::from([vertical, horizontal]))
        .width(Length::Fill);
    let content = mouse_area(content)
        .on_press(Message::Settings(SettingsMsg::Run(ActionId::OpenStudio(studio_path()))))
        .interaction(iced::mouse::Interaction::Pointer);
    let frame = calm::dashed(
        Space::new().width(Length::Fill).height(Length::Fill),
        DashedSpec {
            edge: calm::tint(plane, paint.palette.primary, OVERVIEW_LOOK.studio_edge),
            fill: calm::tint(plane, paint.palette.primary, OVERVIEW_LOOK.studio_fill),
            padding: Padding::ZERO,
            scale: paint.scale,
        },
    );
    Card { content: content.into(), frame }
}

fn cards<'a>(hidden: &[&'static str], paint: Paint<'a>) -> Element<'a, Message> {
    let gap = paint.size(OVERVIEW_LOOK.card_grid);
    let all: Vec<Card<'_>> = CATEGORIES
        .iter()
        .map(|category| card(category, hidden, paint))
        .chain(std::iter::once(studio_card(paint)))
        .collect();
    let mut grid = column![].spacing(gap).width(Length::Fill);
    let mut all = all.into_iter();
    while let Some(first) = all.next() {
        let second = all.next();
        let blank = || Element::from(Space::new().width(Length::Fill));
        let (content, frame) =
            second.map_or_else(|| (blank(), blank()), |card| (card.content, card.frame));
        let contents = row![
            container(first.content).width(Length::FillPortion(1)),
            container(content).width(Length::FillPortion(1))
        ]
        .spacing(gap);
        let frames = row![
            container(first.frame).width(Length::FillPortion(1)).height(Length::Fill),
            container(frame).width(Length::FillPortion(1)).height(Length::Fill)
        ]
        .spacing(gap);
        grid = grid.push(stack![contents].push_under(frames));
    }
    grid.into()
}

fn studio_line(paint: Paint<'_>) -> Element<'_, Message> {
    let plane = paint.surface();
    let muted = paint.muted(plane, OVERVIEW_LOOK.map_alpha);
    let glyph = label(STUDIO_GLYPH, OVERVIEW_LOOK.map_name, paint.scale, paint.palette.primary);
    let name = row![
        container(glyph).width(Length::Fixed(glyph_room(
            &[STUDIO_GLYPH],
            OVERVIEW_LOOK.map_name,
            paint.scale
        ))),
        container(calm::worded(
            tr(STUDIO_TITLE),
            OVERVIEW_LOOK.map_name,
            paint.scale,
            paint.palette.surface_text,
            calm::PLAIN_LEADING
        ))
        .width(Length::Fill),
    ]
    .spacing(paint.size(OVERVIEW_LOOK.studio_gap));
    let name = button(name)
        .padding(0)
        .style(button::text)
        .on_press(Message::Settings(SettingsMsg::Run(ActionId::OpenStudio(studio_path()))));
    let [vertical, horizontal] = OVERVIEW_LOOK.map_padding.map(|px| paint.size(px));
    let line = row![
        container(name).width(Length::Fixed(paint.size(OVERVIEW_LOOK.map_name_width))),
        container(calm::worded(
            tr(MAP_STUDIO),
            OVERVIEW_LOOK.map_pages,
            paint.scale,
            muted,
            calm::PLAIN_LEADING
        ))
        .width(Length::Fill),
    ]
    .spacing(paint.size(PAGE.pointer_gap));
    let edge = calm::tint(plane, paint.palette.primary, OVERVIEW_LOOK.map_studio_edge);
    column![
        calm::dashed_rule(edge, paint.scale),
        container(line).padding(Padding::from([vertical, horizontal]))
    ]
    .into()
}

pub(super) fn overview<'a>(
    place: Place,
    parts: &Parts<'_, 'a>,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let mut content = column![].spacing(paint.size(OVERVIEW_LOOK.heading_gap)).width(Length::Fill);
    for (index, section) in place.sections.into_iter().enumerate() {
        if section.id.key == super::super::home::SHORTCUTS {
            let title = if paint.portrait { TASKS_SHORT } else { TASKS_HEADING };
            content = content.push(heading(title, paint)).push(tasks(&section, index, paint));
            continue;
        }
        content = content.push(changed(&section, index, paint));
        if paint.calm.open == Some(section.id) {
            content = content.push(group(section, index, parts, paint.body, paint));
        }
    }
    let title = if paint.portrait { MAP_EVERYTHING } else { MAP_HEADING };
    if paint.portrait {
        return content.push(heading(title, paint)).push(cards(parts.hidden, paint)).into();
    }
    let gap = paint.size(OVERVIEW_LOOK.map_gap);
    let mut map = column![].width(Length::Fill);
    let cells: Vec<Element<'a, Message>> = CATEGORIES
        .iter()
        .map(|category| mapped(category, parts.hidden, paint))
        .chain(std::iter::once(studio_line(paint)))
        .collect();
    let mut cells = cells.into_iter();
    while let Some(first) = cells.next() {
        let second = cells.next().unwrap_or_else(|| Space::new().into());
        map = map.push(
            row![
                container(first).width(Length::FillPortion(1)),
                container(second).width(Length::FillPortion(1))
            ]
            .spacing(gap),
        );
    }
    content.push(heading(title, paint)).push(map).into()
}
