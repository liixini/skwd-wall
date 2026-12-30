use iced::widget::canvas::{self, Frame};
use iced::{Alignment, Color, Point, Size, Vector, mouse};

use super::typography::{NERD_FONT, mid_text};

pub struct Painted<F>(pub F);

impl<Message, F: Fn(&mut Frame, Size)> canvas::Program<Message> for Painted<F> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        (self.0)(&mut frame, bounds.size());
        vec![frame.into_geometry()]
    }
}

pub fn spinner(angle: f32, color: Color, size: f32) -> Painted<impl Fn(&mut Frame, Size)> {
    Painted(move |frame: &mut Frame, area: Size| {
        frame.translate(Vector::new(area.width / 2.0, area.height / 2.0));
        frame.rotate(angle);
        frame.fill_text(mid_text(
            "\u{f051f}".to_string(),
            Point::new(0.0, 0.0),
            color,
            size,
            NERD_FONT,
            Alignment::Center,
        ));
    })
}
