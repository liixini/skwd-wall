use iced::widget::canvas::{self, Frame, LineDash, Path, Stroke};
use iced::widget::stack;
use iced::{Color, Element, Length, Padding, Point, Rectangle, Size};

use crate::frontend::ui::container;

const DASH: [f32; 2] = [4.0, 3.0];
const EDGE: f32 = 1.0;

#[derive(Clone, Copy)]
pub struct DashedSpec {
    pub edge: Color,
    pub fill: Color,
    pub padding: Padding,
    pub scale: f32,
}

struct Outline {
    edge: Color,
    scale: f32,
    rule: bool,
}

impl<Message> canvas::Program<Message> for Outline {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let half = EDGE * self.scale / 2.0;
        let size = Size::new(bounds.width - half * 2.0, bounds.height - half * 2.0);
        let segments = DASH.map(|px| px * self.scale);
        let stroke = Stroke {
            line_dash: LineDash { segments: &segments, offset: 0 },
            ..Stroke::default().with_color(self.edge).with_width(EDGE * self.scale)
        };
        let path = if self.rule {
            Path::line(Point::new(0.0, half), Point::new(bounds.width, half))
        } else {
            Path::rectangle(Point::new(half, half), size)
        };
        frame.stroke(&path, stroke);
        vec![frame.into_geometry()]
    }
}

pub fn dashed<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    spec: DashedSpec,
) -> Element<'a, Message> {
    let DashedSpec { edge, fill, padding, scale } = spec;
    let body = container(content)
        .padding(padding)
        .width(Length::Fill)
        .style(move |_| crate::frontend::ui::bg_style(iced::Background::Color(fill)));
    stack![
        body,
        iced::widget::canvas(Outline { edge, scale, rule: false })
            .width(Length::Fill)
            .height(Length::Fill)
    ]
    .into()
}

pub fn dashed_rule<'a, Message: 'a>(edge: Color, scale: f32) -> Element<'a, Message> {
    iced::widget::canvas(Outline { edge, scale, rule: true })
        .width(Length::Fill)
        .height(Length::Fixed(EDGE * scale))
        .into()
}
