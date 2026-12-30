use iced::widget::canvas::Frame;
use iced::widget::{canvas, container};
use iced::{Alignment, Color, Element, Length, Padding, Point, Rectangle, Size, Vector};

use super::modal::{Coat, METRICS, plate};
use super::{Ink, Pen, Unclipped, Words, with_alpha};
use crate::frontend::theme::Palette;
use crate::frontend::ui::Painted;

pub struct BannerMetrics {
    pub top: f32,
    pub height: f32,
    pub width: f32,
    pub pad: f32,
    pub text: f32,
    pub fill: f32,
}

pub const BANNER: BannerMetrics =
    BannerMetrics { top: 48.0, height: 34.0, width: 760.0, pad: 26.0, text: 13.0, fill: 0.97 };

pub struct Banner<'a> {
    pub text: &'a str,
    pub palette: &'a Palette,
}

pub fn width(text: &str) -> f32 {
    let wide = Words::new(text, Point::ORIGIN, BANNER.text, Color::BLACK).advance();
    (wide + 2.0 * (BANNER.pad + METRICS.plate.rim)).max(BANNER.width)
}

impl<'a> Banner<'a> {
    pub fn view<Message: 'a>(self) -> Element<'a, Message> {
        let Self { text, palette } = self;
        let painted = Painted(move |frame: &mut Frame, area: Size| {
            let rect = Rectangle::with_size(area);
            let mut sheet = Unclipped::new(frame, rect);
            let mut pen = Pen::new(&mut sheet, Vector::ZERO, 1.0, Ink::Shapes);
            let coat = Coat {
                rim: palette.primary,
                face: with_alpha(palette.surface, BANNER.fill),
                text: palette.background_text,
            };
            plate(&mut pen, rect, &coat);
            pen.words(Words::new(text, rect.center(), BANNER.text, coat.text).centered().middle());
        });
        let plate =
            canvas(painted).width(Length::Fixed(width(text))).height(Length::Fixed(BANNER.height));
        container(plate)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .padding(Padding { top: BANNER.top, ..Padding::ZERO })
            .into()
    }
}
