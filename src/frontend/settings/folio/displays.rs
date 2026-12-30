#[cfg(test)]
#[path = "displays/tests.rs"]
mod tests;

use iced::widget::{Space, image, mouse_area};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::app::Message;
use crate::frontend::ui::calm::{self, DashedSpec, PLAIN_LEADING, Piece};
use crate::frontend::ui::{bg_style, box_style, column, container, label};
use crate::i18n::tr;

use super::super::{Control, Row, Screen, SettingsFocus, SettingsMsg};
use super::sections::{Paint, Staggered, action_button, row_widget_id};

struct PictureMetrics {
    scale: f32,
    blank: [i32; 2],
    padding: [f32; 4],
    gap: f32,
    lines: f32,
    drop: f32,
    inset: f32,
    border: f32,
    ring: f32,
    stand: [f32; 2],
    name: f32,
    mark: f32,
    meta: f32,
    meta_alpha: f32,
    gone_alpha: f32,
    gone: f32,
    gone_ink: f32,
    edge: f32,
    gone_edge: f32,
    stand_alpha: f32,
    plane: f32,
    frame: f32,
    panel_edge: f32,
    waiting: f32,
    waiting_title: f32,
    waiting_desc: f32,
    waiting_gap: f32,
}

const PICTURE: PictureMetrics = PictureMetrics {
    scale: 0.085,
    blank: [1920, 1080],
    padding: [12.0, 16.0, 10.0, 16.0],
    gap: 26.0,
    lines: 4.0,
    drop: 6.0,
    inset: 5.0,
    border: 2.0,
    ring: 3.0,
    stand: [34.0, 7.0],
    name: 12.3,
    mark: 9.5,
    meta: 10.2,
    meta_alpha: 0.62,
    gone_alpha: 0.6,
    gone: 11.0,
    gone_ink: 0.55,
    edge: 0.55,
    gone_edge: 0.45,
    stand_alpha: 0.4,
    plane: 0.55,
    frame: 0.85,
    panel_edge: 0.28,
    waiting: 150.0,
    waiting_title: 13.0,
    waiting_desc: 10.5,
    waiting_gap: 6.0,
};

const SELECTED: &str = "settings-displays-selected";
const NOT_CONNECTED: &str = "settings-displays-offline";
const SELECTED_MARK: &str = "◆";
const MARK_GAP: &str = "\u{2002}";

fn true_size(size: [i32; 2]) -> [f32; 2] {
    let size = if size.iter().all(|side| *side > 0) { size } else { PICTURE.blank };
    size.map(|side| side as f32)
}

pub fn picture_size(size: [i32; 2], scale: f32) -> [u32; 2] {
    true_size(size).map(|side| (side * PICTURE.scale * scale).round() as u32)
}

fn scale_for(screens: &[&Screen], room: f32) -> f32 {
    let edges = PICTURE.inset + PICTURE.border;
    let fixed =
        screens.len().saturating_sub(1) as f32 * PICTURE.gap + screens.len() as f32 * edges * 2.0;
    let across: f32 = screens.iter().map(|screen| true_size(screen.size)[0]).sum();
    if across <= 0.0 {
        return PICTURE.scale;
    }
    ((room - fixed) / across).clamp(0.0, PICTURE.scale)
}

fn framed(screen: &Screen, scale: f32) -> [f32; 2] {
    let edges = (PICTURE.inset + PICTURE.border) * 2.0;
    true_size(screen.size).map(|side| (side * scale).round() + edges)
}

fn frame<'a>(screen: &Screen, size: [f32; 2], paint: Paint<'a>) -> Element<'a, Message> {
    let [width, height] = size.map(|px| paint.size(px));
    let plane = paint.open_plane();
    let ground = calm::tint(plane, Color::BLACK, PICTURE.frame);
    if !screen.connected {
        let words = label(
            tr(NOT_CONNECTED),
            PICTURE.gone,
            paint.scale,
            paint.muted(plane, PICTURE.gone_ink),
        );
        let boxed = calm::dashed(
            container(words).center(Length::Fill),
            DashedSpec {
                edge: calm::tint(plane, paint.palette.outline, PICTURE.gone_edge),
                fill: ground,
                padding: Padding::ZERO,
                scale: paint.scale,
            },
        );
        return container(boxed).width(Length::Fixed(width)).height(Length::Fixed(height)).into();
    }
    let picture: Element<'a, Message> = screen.picture.clone().map_or_else(
        || Space::new().into(),
        |handle| {
            image(handle)
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(iced::ContentFit::Cover)
                .into()
        },
    );
    let (edge, border) = if screen.selected {
        (paint.palette.primary, PICTURE.ring)
    } else {
        (paint.muted(plane, PICTURE.edge), PICTURE.border)
    };
    let inset = PICTURE.inset + PICTURE.border - border;
    container(container(picture).clip(true))
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .padding(paint.size(inset) + paint.size(border))
        .style(move |_| {
            let mut style = box_style(ground, edge);
            style.border.width = border * paint.scale;
            style
        })
        .into()
}

fn stand(paint: Paint<'_>) -> Element<'_, Message> {
    let ink = calm::tint(paint.open_plane(), paint.palette.outline, PICTURE.stand_alpha);
    let [width, height] = PICTURE.stand.map(|px| paint.size(px));
    container(
        container(Space::new())
            .width(Length::Fixed(width))
            .height(Length::Fixed(height))
            .style(move |_| bg_style(ink)),
    )
    .width(Length::Fill)
    .align_x(Alignment::Center)
    .into()
}

fn named<'a>(screen: &Screen, paint: Paint<'a>) -> Element<'a, Message> {
    let plane = paint.open_plane();
    let ink = if screen.connected {
        paint.ink().surface_text
    } else {
        paint.muted(plane, PICTURE.gone_alpha)
    };
    let mut pieces = vec![Piece::inked(screen.heading.clone(), paint.size(PICTURE.name), ink)];
    if screen.selected {
        let mark = format!("{MARK_GAP}{SELECTED_MARK} {}", tr(SELECTED));
        pieces.push(Piece::inked(mark, paint.size(PICTURE.mark), paint.palette.primary));
    }
    calm::sentence(calm::prose(pieces, PLAIN_LEADING))
}

struct Shown<'a> {
    screen: Box<Screen>,
    forget: Option<Element<'a, Message>>,
}

fn screen_cell<'a>(shown: Shown<'a>, scale: f32, paint: Paint<'a>) -> Element<'a, Message> {
    let Shown { screen, forget } = shown;
    let size = framed(&screen, scale);
    let meta = calm::worded(
        screen.shows.clone(),
        PICTURE.meta,
        paint.scale,
        paint.muted(paint.open_plane(), PICTURE.meta_alpha),
        PLAIN_LEADING,
    );
    let mut cell = column![frame(&screen, size, paint), stand(paint), named(&screen, paint), meta]
        .spacing(paint.size(PICTURE.lines))
        .width(Length::Fixed(paint.size(size[0])));
    if let Some(forget) = forget {
        cell = cell.push(container(forget).padding(Padding::ZERO.top(paint.size(PICTURE.drop))));
    }
    if !screen.connected {
        return cell.into();
    }
    mouse_area(cell)
        .on_press(Message::Settings(SettingsMsg::PickDisplay(screen.name)))
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

fn waiting<'a>(row: &Row, paint: Paint<'a>) -> Element<'a, Message> {
    let plane = paint.open_plane();
    let words = column![
        label(row.title.clone(), PICTURE.waiting_title, paint.scale, paint.ink().surface_text),
        calm::worded(
            row.desc.clone(),
            PICTURE.waiting_desc,
            paint.scale,
            paint.muted(plane, PICTURE.meta_alpha),
            PLAIN_LEADING
        ),
    ]
    .spacing(paint.size(PICTURE.waiting_gap))
    .align_x(Alignment::Center);
    let boxed = calm::dashed(
        container(words).center(Length::Fill),
        DashedSpec {
            edge: calm::tint(plane, paint.palette.outline, PICTURE.gone_edge),
            fill: Color::TRANSPARENT,
            padding: Padding::ZERO,
            scale: paint.scale,
        },
    );
    container(boxed).height(Length::Fixed(paint.size(PICTURE.waiting))).into()
}

pub(super) fn picture<'a>(
    rows: Vec<Row>,
    flat: &mut usize,
    stagger: &mut Staggered,
    paint: Paint<'a>,
) -> Element<'a, Message> {
    let [top, right, bottom, left] = PICTURE.padding.map(|px| paint.size(px));
    let [_, inset_right, _, inset_left] = PICTURE.padding;
    let mut shown: Vec<Shown<'a>> = Vec::new();
    let mut lead: Option<Element<'a, Message>> = None;
    for row in rows {
        let at = *flat;
        *flat += 1;
        match row.control {
            Control::Screen(screen) => shown.push(Shown { screen, forget: None }),
            Control::ActionBtn { id, label } => {
                let focused = paint.focus.lit(SettingsFocus::Controls, at);
                let button = container(action_button(id, label, focused, paint))
                    .id(row_widget_id(paint.owner, at));
                if let Some(last) = shown.last_mut() {
                    last.forget = Some(button.into());
                }
            }
            Control::Static => lead = Some(waiting(&row, paint)),
            _ => {}
        }
    }
    let screens: Vec<&Screen> = shown.iter().map(|shown| shown.screen.as_ref()).collect();
    let room = paint.body / paint.scale - inset_right - inset_left;
    let scale = scale_for(&screens, room);
    let content: Element<'a, Message> = lead.unwrap_or_else(|| {
        let cells = shown.into_iter().map(|shown| screen_cell(shown, scale, paint)).collect();
        crate::frontend::ui::Flow::new(cells)
            .spacing(paint.size(PICTURE.gap))
            .align_y(Alignment::Start)
            .into()
    });
    let plane = paint.open_plane();
    let ground = calm::tint(plane, Color::BLACK, PICTURE.plane);
    let edge = calm::tint(plane, paint.palette.outline, PICTURE.panel_edge);
    let panel = container(content)
        .padding(Padding { top, right, bottom, left })
        .width(Length::Fill)
        .style(move |_| box_style(ground, edge));
    stagger.wrap(panel.into(), paint)
}
