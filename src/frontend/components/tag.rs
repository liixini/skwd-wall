use iced::widget::canvas::{self, Action, Event};
use iced::{Color, Element, Length, Point, Rectangle, Size, Vector, mouse};

use super::modal::{Choice, METRICS, coat, plate};
use super::{Ink, Pen, Sheet, Tap, Words, tap, with_alpha, within_slit};
use crate::frontend::theme::Palette;

pub struct TagMetrics {
    pub height: f32,
    pub border: f32,
    pub left: f32,
    pub right: f32,
    pub gap: f32,
    pub text: f32,
    pub track: f32,
    pub track_alpha: f32,
    pub fill: f32,
    pub plate: f32,
    pub lift: f32,
}

pub const TAG: TagMetrics = TagMetrics {
    height: 32.0,
    border: 1.0,
    left: 12.0,
    right: 6.0,
    gap: 12.0,
    text: 12.0,
    track: 3.0,
    track_alpha: 0.35,
    fill: 0.95,
    plate: 24.0,
    lift: 9.0,
};

pub struct Tag<'a, Message> {
    pub text: String,
    pub action: String,
    pub done: f32,
    pub on_press: Message,
    pub palette: &'a Palette,
}

pub(super) struct Parts {
    pub size: Size,
    pub text: Point,
    pub plate: Rectangle,
    pub track: Rectangle,
}

pub(super) fn parts(text: &str, action: &str) -> Parts {
    let floor = TAG.height - TAG.border - TAG.track;
    let middle = f32::midpoint(TAG.border, floor);
    let left = TAG.border + TAG.left;
    let wide = Words::new(text, Point::ORIGIN, TAG.text, Color::BLACK).advance();
    let label = Words::new(action, Point::ORIGIN, METRICS.plate.text, Color::BLACK).advance();
    let plate = Rectangle::new(
        Point::new(left + wide + TAG.gap, middle - TAG.plate / 2.0),
        Size::new(label + 2.0 * (METRICS.plate.pad + METRICS.plate.rim), TAG.plate),
    );
    let width = plate.x + plate.width + TAG.right + TAG.border;
    let track = Rectangle::new(
        Point::new(TAG.border, floor),
        Size::new(width - 2.0 * TAG.border, TAG.track),
    );
    Parts { size: Size::new(width, TAG.height), text: Point::new(left, middle), plate, track }
}

impl<'a, Message: Clone + 'a> Tag<'a, Message> {
    pub fn size(&self) -> Size {
        parts(&self.text, &self.action).size
    }

    pub fn view(self) -> Element<'a, Message> {
        let size = self.size();
        canvas::Canvas::new(self)
            .width(Length::Fixed(size.width))
            .height(Length::Fixed(size.height))
            .into()
    }

    fn hit(&self, at: Option<Point>) -> bool {
        let rect = parts(&self.text, &self.action).plate;
        at.is_some_and(|at| within_slit(rect.shrink(METRICS.plate.rim), METRICS.plate.tip, at))
    }
}

impl<Message: Clone> canvas::Program<Message> for Tag<'_, Message> {
    type State = bool;

    fn update(
        &self,
        held: &mut bool,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let local = |at: Point| at - Vector::new(bounds.x, bounds.y);
        let inside = |at: Option<Point>| {
            at.is_some_and(|at| Rectangle::with_size(bounds.size()).contains(at))
        };
        match tap(event, cursor.position_in(bounds), local)? {
            Tap::Down(at) if inside(at) => {
                *held = self.hit(at);
                Some(Action::request_redraw().and_capture())
            }
            Tap::Up(at) if *held => {
                *held = false;
                Some(if self.hit(at) {
                    Action::publish(self.on_press.clone()).and_capture()
                } else {
                    Action::request_redraw().and_capture()
                })
            }
            Tap::Down(_) | Tap::Up(_) => None,
        }
    }

    fn draw(
        &self,
        held: &bool,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let palette = self.palette;
        let parts = parts(&self.text, &self.action);
        let mut sheet = Sheet::new(renderer, Rectangle::with_size(bounds.size()));
        let mut pen = Pen::new(&mut sheet, Vector::ZERO, 1.0, Ink::Shapes);
        let outer = Rectangle::with_size(parts.size);
        pen.fill_rect(outer, with_alpha(palette.surface, TAG.fill));
        pen.ring(outer, 0.0, TAG.border, palette.outline);
        pen.words(Words::new(&self.text, parts.text, TAG.text, palette.surface_text).middle());
        let coat = coat(palette, Choice::Dismiss, *held);
        plate(&mut pen, parts.plate, &coat);
        let label = Words::new(&self.action, parts.plate.center(), METRICS.plate.text, coat.text);
        pen.words(label.centered().middle());
        pen.fill_rect(parts.track, with_alpha(palette.outline, TAG.track_alpha));
        let filled = Size::new(parts.track.width * self.done.clamp(0.0, 1.0), TAG.track);
        pen.fill_rect(Rectangle::new(parts.track.position(), filled), palette.primary);
        sheet.finish()
    }

    fn mouse_interaction(
        &self,
        _held: &bool,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        super::pointer_when(self.hit(cursor.position_in(bounds)))
    }
}
