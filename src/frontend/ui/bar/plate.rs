use iced::widget::canvas::{Path, Stroke};
use iced::{Color, Point, Rectangle, Size};

use super::super::misc::FadeFrame;

pub(super) const HAIRLINE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outline {
    Centered,
    Inset,
}

pub(super) fn outline_rect(rect: Rectangle, outline: Outline) -> Rectangle {
    match outline {
        Outline::Centered => rect,
        Outline::Inset => {
            let inset = HAIRLINE * 0.5;
            Rectangle::new(
                Point::new(rect.x + inset, rect.y + inset),
                Size::new(rect.width - HAIRLINE, rect.height - HAIRLINE),
            )
        }
    }
}

pub(super) fn plate(
    frame: &mut FadeFrame<'_>,
    rect: Rectangle,
    (fill, edge): (Color, Color),
    outline: Outline,
) {
    frame.fill(&Path::rectangle(rect.position(), rect.size()), fill);
    let line = outline_rect(rect, outline);
    let path = Path::rectangle(line.position(), line.size());
    frame.stroke(&path, Stroke::default().with_color(edge).with_width(HAIRLINE));
}
