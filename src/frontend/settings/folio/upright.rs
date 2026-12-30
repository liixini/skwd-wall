use iced::widget::{button, mouse_area, opaque};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::Message;
use crate::frontend::animation::MotionProfile;
use crate::frontend::components::with_alpha;
use crate::frontend::theme::Palette;
use crate::frontend::ui::calm::{self, tint};
use crate::frontend::ui::{Flow, column, container, label, row, start};
use crate::i18n::tr;

use super::super::pages::CATEGORIES;
use super::super::{ActionId, SettingsMsg, category_of, place, place_crumb};
use super::appearance::INDEX;
use super::control::{ButtonHeight, ButtonSpec, button_width, fixed_button};
use super::sections::SURFACE;

pub(super) struct UprightMetrics {
    pub bar_padding: [f32; 4],
    pub bar_gap: f32,
    pub control: f32,
    pub crumb: f32,
    pub crumb_padding: f32,
    pub crumb_glyph: f32,
    pub crumb_edge: f32,
    pub crumb_alpha: f32,
    pub chip: f32,
    pub chip_padding: f32,
    pub chip_size: f32,
    pub chip_gap: f32,
    pub chip_edge: f32,
    pub chip_fill: f32,
    pub chip_lit: f32,
    pub rule: f32,
    pub rule_alpha: f32,
    pub drawer: f32,
    pub drawer_padding: [f32; 4],
    pub scrim: f32,
    pub page_padding: [f32; 4],
    pub heading: f32,
}

pub(super) const UPRIGHT: UprightMetrics = UprightMetrics {
    bar_padding: [18.0, 20.0, 12.0, 20.0],
    bar_gap: 10.0,
    control: 36.0,
    crumb: 13.0,
    crumb_padding: 12.0,
    crumb_glyph: 10.0,
    crumb_edge: 0.6,
    crumb_alpha: 0.6,
    chip: 26.0,
    chip_padding: 10.0,
    chip_size: 11.0,
    chip_gap: 6.0,
    chip_edge: 0.35,
    chip_fill: 0.2,
    chip_lit: 0.6,
    rule: 1.0,
    rule_alpha: 0.5,
    drawer: 420.0,
    drawer_padding: [16.0, 18.0, 16.0, 18.0],
    scrim: 0.72,
    page_padding: [20.0, 22.0, 22.0, 22.0],
    heading: 36.0,
};

const INDEX_TITLE: &str = "settings-index-title";
const OVERVIEW: &str = "settings-overview-title";
const STUDIO_TITLE: &str = "arrange-title";
const SHUT: &str = "▾";
const OPEN: &str = "▴";

pub(super) fn heading(portrait: bool) -> f32 {
    if portrait { UPRIGHT.heading } else { SURFACE.heading }
}

pub(super) fn bar_height(portrait: bool) -> f32 {
    if !portrait {
        return 0.0;
    }
    let [top, _, bottom, _] = UPRIGHT.bar_padding;
    top + UPRIGHT.control + UPRIGHT.bar_gap + UPRIGHT.chip + bottom + UPRIGHT.rule
}

pub(super) fn padding(portrait: bool) -> [f32; 4] {
    if portrait { UPRIGHT.page_padding } else { SURFACE.padding }
}

pub(super) struct Bar<'a> {
    pub selected: &'a str,
    pub drawer: bool,
    pub search: Element<'a, Message>,
    pub scale: f32,
    pub palette: &'a Palette,
    pub motion: MotionProfile,
    pub fade: f32,
    pub hidden: &'a [&'static str],
}

fn edged(
    palette: &Palette,
    fill: Option<Color>,
    edge: Color,
    width: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style + '_ {
    move |_theme, status| {
        let mut style = calm::style::item(palette.background, palette, false, status);
        if let Some(fill) = fill {
            style.background = Some(Background::Color(fill));
        }
        style.border = Border { color: edge, width, radius: 0.0.into() };
        style
    }
}

fn index_button<'a>(input: &Bar<'a>) -> Element<'a, Message> {
    let Bar { selected, drawer, scale, palette, .. } = *input;
    let plane = palette.background;
    let crumb =
        if selected == place::HOME { tr(OVERVIEW).to_string() } else { place_crumb(selected) };
    let line = row![
        label(tr(INDEX_TITLE), UPRIGHT.crumb, scale, palette.surface_text),
        label(if drawer { OPEN } else { SHUT }, UPRIGHT.crumb_glyph, scale, palette.primary),
        label(crumb, UPRIGHT.crumb, scale, tint(plane, palette.surface_text, UPRIGHT.crumb_alpha)),
    ]
    .spacing(UPRIGHT.bar_gap * scale)
    .align_y(Alignment::Center);
    let edge = tint(plane, palette.primary, UPRIGHT.crumb_edge);
    button(
        container(line).height(Length::Fixed(UPRIGHT.control * scale)).align_y(Alignment::Center),
    )
    .padding(Padding::from([0.0, UPRIGHT.crumb_padding * scale]))
    .on_press(Message::Settings(SettingsMsg::Drawer))
    .style(edged(palette, None, edge, UPRIGHT.rule * scale))
    .into()
}

fn studio_button<'a>(input: &Bar<'a>) -> Element<'a, Message> {
    let caption = format!("{} {}", tr(STUDIO_TITLE), super::page::STUDIO_GLYPH);
    let open = ActionId::OpenStudio(super::page::studio_path());
    fixed_button(ButtonSpec {
        width: button_width(&caption, input.scale),
        label: caption,
        active: false,
        destructive: false,
        message: Some(Message::Settings(SettingsMsg::Run(open))),
        focused: false,
        scale: input.scale,
        palette: input.palette,
        fade: input.fade,
        height: ButtonHeight::Fixed(UPRIGHT.control),
        motion: input.motion,
        accent: true,
    })
}

fn chip<'a>(
    title: &'static str,
    key: &'static str,
    on: bool,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let plane = palette.background;
    let (fill, edge) = if on {
        let lit = tint(plane, palette.primary, UPRIGHT.chip_lit);
        (Some(tint(plane, palette.primary, UPRIGHT.chip_fill)), lit)
    } else {
        (None, tint(plane, palette.outline, UPRIGHT.chip_edge))
    };
    let caption = label(tr(title), UPRIGHT.chip_size, scale, palette.surface_text);
    button(
        container(caption).height(Length::Fixed(UPRIGHT.chip * scale)).align_y(Alignment::Center),
    )
    .padding(Padding::from([0.0, UPRIGHT.chip_padding * scale]))
    .on_press(Message::Settings(SettingsMsg::SelectTab(key.to_string())))
    .style(edged(palette, fill, edge, UPRIGHT.rule * scale))
    .into()
}

fn chips<'a>(input: &Bar<'a>) -> Option<Element<'a, Message>> {
    let (selected, scale, palette) = (input.selected, input.scale, input.palette);
    let open = category_of(selected)?;
    let category = CATEGORIES.iter().find(|category| category.key == open)?;
    let pages = category.shown(input.hidden);
    if pages.len() < 2 {
        return None;
    }
    let cells = pages
        .into_iter()
        .map(|page| chip(page.title, page.key, page.key == selected, scale, palette))
        .collect();
    let gap = UPRIGHT.chip_gap * scale;
    let strip = Flow::new(cells).spacing(gap).wrap().vertical_spacing(gap);
    Some(container(strip).width(Length::Fill).align_x(start()).into())
}

pub(super) fn bar(input: Bar<'_>) -> Element<'_, Message> {
    let scale = input.scale;
    let palette = input.palette;
    let index = index_button(&input);
    let studio = studio_button(&input);
    let chips = chips(&input);
    let search = container(input.search).width(Length::Fill).height(UPRIGHT.control * scale);
    let line =
        row![index, search, studio].spacing(UPRIGHT.bar_gap * scale).align_y(Alignment::Center);
    let [top, right, bottom, left] = UPRIGHT.bar_padding.map(|px| px * scale);
    let fill = with_alpha(palette.background, INDEX.fill * input.fade);
    let rule = tint(palette.background, palette.outline, UPRIGHT.rule_alpha);
    let mut lines = column![line].spacing(UPRIGHT.bar_gap * scale);
    if let Some(chips) = chips {
        lines = lines.push(chips);
    }
    let top_bar = container(lines)
        .padding(Padding { top, right, bottom, left })
        .width(Length::Fill)
        .style(move |_| crate::frontend::ui::bg_style(Background::Color(fill)));
    column![top_bar, crate::frontend::ui::folio_horizontal_rule(rule)].into()
}

pub(super) fn drawer<'a>(
    index: Element<'a, Message>,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let fill = palette.background;
    let scrim = with_alpha(palette.background, UPRIGHT.scrim);
    let edge = tint(palette.background, palette.outline, UPRIGHT.rule_alpha);
    let panel = container(index)
        .width(Length::Fixed(UPRIGHT.drawer * scale))
        .height(Length::Fill)
        .style(move |_| crate::frontend::ui::bg_style(Background::Color(fill)));
    let rule = container(iced::widget::Space::new())
        .width(Length::Fixed(UPRIGHT.rule * scale))
        .height(Length::Fill)
        .style(move |_| crate::frontend::ui::bg_style(Background::Color(edge)));
    mouse_area(
        container(row![opaque(panel), rule])
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(start())
            .style(move |_| crate::frontend::ui::bg_style(Background::Color(scrim))),
    )
    .on_press(Message::Settings(SettingsMsg::Drawer))
    .into()
}
