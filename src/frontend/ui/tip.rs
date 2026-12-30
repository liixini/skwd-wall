#[cfg(test)]
mod tests;

use iced::widget::tooltip::Position;
use iced::widget::{Space, container, stack, text, tooltip};
use iced::{Color, Element, Length, Padding, Rectangle, Size};

use crate::frontend::theme::Palette;

use super::{UI_FONT, bg_style, box_style, plate_colors};

pub struct TipSpec {
    pub height: f32,
    pub text: f32,
    pub pad: f32,
    pub gap: f32,
    pub stripe: f32,
}

pub const TIP: TipSpec = TipSpec { height: 22.0, text: 10.5, pad: 16.0, gap: 6.0, stripe: 0.0 };

#[derive(Clone, Copy)]
pub struct TipFace {
    pub spec: &'static TipSpec,
    pub fill: Color,
    pub edge: Color,
    pub accent: Option<Color>,
}

#[derive(Clone, Copy)]
pub struct TipLook<'p> {
    pub palette: &'p Palette,
    pub scale: f32,
    pub face: Option<TipFace>,
}

pub fn tip<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    label: impl Into<String>,
    side: Position,
    look: TipLook<'_>,
) -> Element<'a, M> {
    let TipLook { palette, scale, face } = look;
    let (fill, edge) = plate_colors(palette);
    let face = face.unwrap_or(TipFace { spec: &TIP, fill, edge, accent: None });
    let spec = face.spec;
    let words =
        text(label.into()).font(UI_FONT).size(spec.text * scale).color(palette.surface_text);
    let plate = container(words)
        .center_y(spec.height * scale)
        .padding(Padding::ZERO.horizontal(spec.pad * scale * 0.5))
        .style(move |_| box_style(face.fill, face.edge));
    let Some(accent) = face.accent else {
        return tooltip(content, plate, side).gap(spec.gap * scale).into();
    };
    let stripe = container(Space::new())
        .width(Length::Fill)
        .height(spec.stripe * scale)
        .style(move |_| bg_style(accent));
    tooltip(content, stack![plate, stripe], side).gap(spec.gap * scale).into()
}

pub fn tip_spot<'a, M: 'a>(
    anchor: Rectangle,
    label: impl Into<String>,
    side: Position,
    look: TipLook<'_>,
) -> Element<'a, M> {
    let spot = Space::new().width(anchor.width).height(anchor.height);
    container(tip(spot, label, side, look))
        .padding(Padding::ZERO.top(anchor.y).left(anchor.x))
        .into()
}

pub fn inward(region: Rectangle, screen: Size) -> Position {
    let centre = region.center();
    if region.width >= region.height {
        if centre.y < screen.height * 0.5 { Position::Bottom } else { Position::Top }
    } else if centre.x < screen.width * 0.5 {
        Position::Right
    } else {
        Position::Left
    }
}
