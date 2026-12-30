use iced::widget::canvas::Stroke;
use iced::widget::{Space, button, container, stack};
use iced::{Background, Border, Color, Element, Length, Padding, Point, Rectangle};

#[cfg(test)]
mod tests;

use super::calm::tint;
use super::icon::sketch;
use super::probe::{ControlTag, tagged};
use super::{Flow, UI_FONT, cached_line_width, diamond, label, legible_type_scale, row};
use crate::frontend::components::chamfered;
use crate::frontend::theme::Palette;

pub(crate) struct Mix {
    field: f32,
    rule: f32,
    edge: f32,
    dim: f32,
    ground: f32,
}

const MIX: Mix = Mix { field: 0.4, rule: 0.13, edge: 0.36, dim: 0.61, ground: 0.45 };

pub(crate) struct Legible {
    pub(crate) floor: f32,
    step: f32,
}

pub(crate) const LEGIBLE: Legible = Legible { floor: 3.0, step: 0.05 };

struct Opposite {
    turn: f32,
    saturation: f32,
}

const OPPOSITE: Opposite = Opposite { turn: 180.0, saturation: 0.45 };

fn opposite(accent: Color) -> Color {
    let [red, green, blue, _] = accent.into_rgba8();
    let hex = format!("#{red:02x}{green:02x}{blue:02x}");
    let (hue, saturation, value) = crate::domain::theme::hex_to_hsv(&hex).expect("hex colour");
    let saturation = saturation.max(OPPOSITE.saturation);
    let (red, green, blue) =
        crate::domain::theme::hsv_to_rgb(hue + OPPOSITE.turn, saturation, value);
    Color::from_rgb(red, green, blue)
}

fn rgb(color: Color) -> skwd_palette::Rgb {
    let [red, green, blue, _] = color.into_rgba8();
    skwd_palette::Rgb(red, green, blue)
}

pub(crate) fn contrast(one: Color, other: Color) -> f32 {
    skwd_palette::semantic::contrast(rgb(one), rgb(other))
}

fn legible(tone: Color, grounds: [Color; 2], toward: Color) -> Color {
    let readable =
        |color: Color| grounds.iter().all(|ground| contrast(color, *ground) >= LEGIBLE.floor);
    let mut share = 0.0;
    let mut shown = tone;
    while !readable(shown) && share < 1.0 {
        share += LEGIBLE.step;
        shown = tint(tone, toward, share.min(1.0));
    }
    shown
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tones {
    pub(crate) ground: Color,
    pub(crate) panel: Color,
    pub(crate) raised: Color,
    pub(crate) field: Color,
    pub(crate) rule: Color,
    pub(crate) edge: Color,
    pub(crate) text: Color,
    pub(crate) dim: Color,
    pub(crate) accent: Color,
    pub(crate) ink: Color,
    pub(crate) changed: Color,
}

impl Tones {
    pub(crate) fn of(palette: &Palette) -> Self {
        let panel = palette.surface;
        let text = palette.surface_text;
        let field = tint(panel, palette.surface_container, MIX.field);
        Self {
            ground: tint(palette.background, Color::BLACK, MIX.ground),
            panel,
            raised: palette.surface_container,
            field,
            rule: tint(panel, text, MIX.rule),
            edge: tint(panel, text, MIX.edge),
            text,
            dim: tint(panel, text, MIX.dim),
            accent: palette.primary,
            ink: palette.primary_text,
            changed: legible(opposite(palette.primary), [field, panel], text),
        }
    }

    pub(crate) fn mark(&self, lit: bool) -> Color {
        if lit { self.ink } else { self.changed }
    }
}

pub(crate) struct Leading {
    pub(crate) normal: f32,
    pub(crate) title: f32,
    pub(crate) row: f32,
    pub(crate) topic: f32,
    pub(crate) object: f32,
    pub(crate) rail: f32,
}

pub(crate) const LEADING: Leading =
    Leading { normal: 1.17, title: 1.3, row: 1.25, topic: 1.2, object: 1.1, rail: 1.15 };

pub(crate) fn words<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
    size: f32,
    leading: f32,
    scale: f32,
    color: Color,
) -> iced::widget::Text<'a> {
    label(content, size, scale, color)
        .line_height(iced::widget::text::LineHeight::Relative(leading))
}

pub(crate) struct Type {
    pub(crate) mark: f32,
    pub(crate) object: f32,
    pub(crate) topic: f32,
    pub(crate) row: f32,
    pub(crate) control: f32,
    pub(crate) small: f32,
    pub(crate) hint: f32,
}

pub(crate) const TYPE: Type = Type {
    mark: 13.0,
    object: 22.0,
    topic: 16.0,
    row: 13.0,
    control: 12.0,
    small: 11.0,
    hint: 12.0,
};

pub(crate) struct KitSpec {
    pub(crate) segment_gap: f32,
    pub(crate) segment_pad: [f32; 2],
    pub(crate) toggle: f32,
    pub(crate) toggle_pad: f32,
    pub(crate) small: f32,
    pub(crate) small_pad: [f32; 2],
    pub(crate) cut: f32,
    pub(crate) chip_pad: [f32; 4],
    pub(crate) chip_gap: f32,
    pub(crate) chip_mark: f32,
    pub(crate) edge: f32,
    pub(crate) slack: f32,
}

pub(crate) const KIT: KitSpec = KitSpec {
    segment_gap: 3.0,
    segment_pad: [5.0, 4.0],
    toggle: 54.0,
    toggle_pad: 4.0,
    small: 26.0,
    small_pad: [3.0, 6.0],
    cut: 7.0,
    chip_pad: [5.0, 9.0, 5.0, 7.0],
    chip_gap: 6.0,
    chip_mark: 3.5,
    edge: 1.0,
    slack: 4.0,
};

#[derive(Clone, Copy)]
pub(crate) struct Face {
    pub(crate) fill: Color,
    pub(crate) edge: Color,
    pub(crate) text: Color,
}

impl Face {
    pub(crate) fn field(tones: &Tones) -> Self {
        Self { fill: tones.field, edge: tones.edge, text: tones.text }
    }

    pub(crate) fn lit(tones: &Tones) -> Self {
        Self { fill: tones.accent, edge: tones.accent, text: tones.ink }
    }

    pub(crate) fn picked(on: bool, tones: &Tones) -> Self {
        if on { Self::lit(tones) } else { Self::field(tones) }
    }

    pub(crate) fn bare(text: Color) -> Self {
        Self { fill: Color::TRANSPARENT, edge: Color::TRANSPARENT, text }
    }
}

pub(crate) struct Framed<'a, M> {
    pub(crate) content: Element<'a, M>,
    pub(crate) face: Face,
    pub(crate) hover: Color,
    pub(crate) padding: Padding,
    pub(crate) width: Length,
    pub(crate) message: Option<M>,
    pub(crate) scale: f32,
}

pub(crate) fn framed<'a, M: Clone + 'a>(spec: Framed<'a, M>) -> Element<'a, M> {
    let Framed { content, face, hover, padding, width, message, scale } = spec;
    button(content)
        .padding(bordered(padding, face, scale))
        .width(width)
        .on_press_maybe(message)
        .style(move |_, status| {
            let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let edge = if lit && face.edge.a > 0.0 { hover } else { face.edge };
            button::Style {
                background: Some(Background::Color(face.fill)),
                text_color: face.text,
                border: Border { color: edge, width: KIT.edge * scale, radius: 0.0.into() },
                ..button::Style::default()
            }
        })
        .into()
}

fn bordered(padding: Padding, face: Face, scale: f32) -> Padding {
    if face.edge.a == 0.0 {
        return padding;
    }
    let edge = KIT.edge * scale;
    Padding {
        top: padding.top + edge,
        right: padding.right + edge,
        bottom: padding.bottom + edge,
        left: padding.left + edge,
    }
}

pub(crate) struct Choice<M> {
    pub(crate) caption: String,
    pub(crate) on: bool,
    pub(crate) message: Option<M>,
    pub(crate) tag: Option<ControlTag>,
}

pub(crate) struct Segments<M> {
    pub(crate) choices: Vec<Choice<M>>,
    pub(crate) padding: [f32; 2],
    pub(crate) even: bool,
    pub(crate) scale: f32,
    pub(crate) tones: Tones,
}

pub(crate) fn segments<'a, M: Clone + 'a>(spec: Segments<M>) -> Element<'a, M> {
    let Segments { choices, padding, even, scale, tones } = spec;
    let width = if even { Length::FillPortion(1) } else { Length::Shrink };
    let cells = choices.into_iter().map(|choice| {
        let face = Face::picked(choice.on, &tones);
        let caption = words(choice.caption, TYPE.control, LEADING.normal, scale, face.text);
        let content =
            if even { container(caption).center_x(Length::Fill).into() } else { caption.into() };
        let cell = framed(Framed {
            content,
            face,
            hover: tones.accent,
            padding: Padding::from(padding.map(|px| px * scale)),
            width,
            message: choice.message,
            scale,
        });
        match choice.tag {
            Some(tag) => tagged(cell, &tag),
            None => cell,
        }
    });
    let line = Flow::new(cells.collect::<Vec<_>>()).spacing(KIT.segment_gap * scale);
    if even { line.width(Length::Fill).into() } else { line.into() }
}

pub(crate) fn even_fits(captions: &[&str], width: f32, scale: f32) -> bool {
    let count = captions.len() as f32;
    if count == 0.0 {
        return false;
    }
    let cell = (width - KIT.segment_gap * scale * (count - 1.0)) / count;
    let room = cell - 2.0 * (KIT.segment_pad[1] + KIT.edge) * scale;
    let size = TYPE.control * crate::frontend::ui::legible_type_scale(scale);
    captions.iter().all(|caption| {
        crate::frontend::ui::cached_line_width(caption, size, crate::frontend::ui::UI_FONT) <= room
    })
}

pub(crate) fn switch<'a, M: Clone + 'a>(
    on: bool,
    caption: &str,
    message: M,
    scale: f32,
    tones: Tones,
) -> Element<'a, M> {
    let face = Face::picked(on, &tones);
    framed(Framed {
        content: container(words(
            caption.to_owned(),
            TYPE.control,
            LEADING.normal,
            scale,
            face.text,
        ))
        .center_x(Length::Fill)
        .into(),
        face,
        hover: tones.accent,
        padding: Padding::from([KIT.toggle_pad * scale, 0.0]),
        width: Length::Fixed(KIT.toggle * scale),
        message: Some(message),
        scale,
    })
}

pub(crate) fn small<'a, M: Clone + 'a>(
    caption: &str,
    message: Option<M>,
    scale: f32,
    tones: Tones,
) -> Element<'a, M> {
    let face = Face::field(&tones);
    let [vertical, horizontal] = KIT.small_pad.map(|px| px * scale);
    let natural = cached_line_width(caption, TYPE.row * legible_type_scale(scale), UI_FONT)
        + 2.0 * (horizontal + KIT.edge * scale);
    let text = words(caption.to_owned(), TYPE.row, LEADING.normal, scale, face.text);
    framed(Framed {
        content: container(text).center_x(Length::Fill).into(),
        face,
        hover: tones.accent,
        padding: Padding::from([vertical, 0.0]),
        width: Length::Fixed(natural.max(KIT.small * scale)),
        message,
        scale,
    })
}

pub(crate) struct Plate<M> {
    pub(crate) caption: String,
    pub(crate) accent: bool,
    pub(crate) size: f32,
    pub(crate) padding: [f32; 2],
    pub(crate) width: Length,
    pub(crate) message: Option<M>,
    pub(crate) tag: Option<ControlTag>,
    pub(crate) scale: f32,
    pub(crate) tones: Tones,
}

pub(crate) fn plate<'a, M: Clone + 'a>(spec: Plate<M>) -> Element<'a, M> {
    let Plate { caption, accent, size, padding, width, message, tag, scale, tones } = spec;
    let (fill, text) = if accent { (tones.accent, tones.ink) } else { (tones.rule, tones.text) };
    let [vertical, horizontal] = padding.map(|px| px * scale);
    let type_size = size * legible_type_scale(scale);
    let height = type_size * LEADING.normal + 2.0 * vertical;
    let width = match width {
        Length::Shrink => Length::Fixed(
            cached_line_width(&caption, type_size, UI_FONT) + 2.0 * horizontal + KIT.slack * scale,
        ),
        other => other,
    };
    let shown = words(caption, size, LEADING.normal, scale, text);
    let face = button(container(shown).center(Length::Fill))
        .padding(0.0)
        .width(Length::Fill)
        .height(Length::Fill)
        .on_press_maybe(message)
        .style(move |_, _| button::Style { text_color: text, ..button::Style::default() });
    let corner = [KIT.cut * scale; 2];
    let cut = sketch(
        move |frame, size| {
            let none = [0.0; 2];
            let shape = chamfered(Rectangle::with_size(size), [none, corner, none, corner]);
            frame.fill(&shape, fill);
        },
        Length::Fill,
        Length::Fill,
    );
    let shaped: Element<'a, M> =
        container(stack![cut, face]).width(width).height(Length::Fixed(height)).into();
    match tag {
        Some(tag) => tagged(shaped, &tag),
        None => shaped,
    }
}

pub(crate) fn gem<'a, M: 'a>(fill: Option<Color>, edge: Color, scale: f32) -> Element<'a, M> {
    let side = 2.0 * KIT.chip_mark * std::f32::consts::SQRT_2 * scale;
    let draw = move |frame: &mut iced::widget::canvas::Frame, size: iced::Size| {
        let radius = size.width.min(size.height) / 2.0 - KIT.edge / 2.0;
        let shape = diamond(Point::new(size.width / 2.0, size.height / 2.0), radius);
        if let Some(fill) = fill {
            frame.fill(&shape, fill);
        }
        frame.stroke(&shape, Stroke::default().with_color(edge).with_width(KIT.edge));
    };
    sketch(draw, Length::Fixed(side), Length::Fixed(side))
}

pub(crate) fn chip<'a, M: Clone + 'a>(
    choice: Choice<M>,
    scale: f32,
    tones: Tones,
) -> Element<'a, M> {
    let Choice { caption, on, message, tag } = choice;
    let (text, fill, mark) = if on {
        (tones.text, tones.raised, gem(Some(tones.accent), tones.accent, scale))
    } else {
        (tones.dim, Color::TRANSPARENT, gem(None, tones.dim, scale))
    };
    let [top, right, bottom, left] = KIT.chip_pad.map(|px| px * scale);
    let body = row![mark, words(caption, TYPE.control, LEADING.normal, scale, text)]
        .spacing(KIT.chip_gap * scale)
        .align_y(iced::Alignment::Center);
    let cell = framed(Framed {
        content: body.into(),
        face: Face { fill, edge: tones.edge, text },
        hover: tones.accent,
        padding: Padding { top, right, bottom, left },
        width: Length::Shrink,
        message,
        scale,
    });
    match tag {
        Some(tag) => tagged(cell, &tag),
        None => cell,
    }
}

pub(crate) fn hairline<'a, M: 'a>(color: Color, scale: f32, across: bool) -> Element<'a, M> {
    let thick = Length::Fixed(KIT.edge * scale.max(1.0));
    let (width, height) = if across { (Length::Fill, thick) } else { (thick, Length::Fill) };
    container(Space::new())
        .width(width)
        .height(height)
        .style(move |_| crate::frontend::ui::bg_style(color))
        .into()
}

pub(crate) fn boxed<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    face: Face,
    padding: Padding,
    scale: f32,
) -> Element<'a, M> {
    container(content)
        .padding(bordered(padding, face, scale))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(face.fill)),
            border: Border { color: face.edge, width: KIT.edge * scale, radius: 0.0.into() },
            ..container::Style::default()
        })
        .into()
}
