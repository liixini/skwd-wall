use iced::widget::canvas::{self, Action, Event};
use iced::{Color, Element, Length, Point, Rectangle, Size, Vector, mouse};

use super::layout::{Layout, Lettering, Line, METRICS, Metrics};
use super::motion::{Choice, Pose};
use crate::frontend::components::{Ink, Pen, Sheet, Tap, Words, slit, tap, with_alpha};
use crate::frontend::theme::Palette;

#[derive(Clone, Copy)]
pub struct Passage<'a> {
    pub lead: &'a str,
    pub body: &'a str,
}

#[cfg(test)]
impl<'a> Passage<'a> {
    pub const fn plain(body: &'a str) -> Self {
        Self { lead: "", body }
    }
}

pub struct Spec<'a, Message> {
    pub topic: &'a str,
    pub title: &'a str,
    pub text: Vec<Passage<'a>>,
    pub dismiss: Option<&'a str>,
    pub alternative: Option<&'a str>,
    pub confirm: &'a str,
    pub on_choice: fn(Choice) -> Message,
}

impl<Message> Spec<'_, Message> {
    pub(super) fn labels(&self) -> impl Iterator<Item = (Choice, &str)> {
        [
            self.dismiss.map(|caption| (Choice::Dismiss, caption)),
            self.alternative.map(|caption| (Choice::Alternative, caption)),
            Some((Choice::Confirm, self.confirm)),
        ]
        .into_iter()
        .flatten()
    }
}

pub struct Modal<'a, Message> {
    pub spec: Spec<'a, Message>,
    pub pose: Pose,
    pub palette: &'a Palette,
    pub scale: f32,
}

#[derive(Default)]
pub struct Held(Option<Choice>);

pub struct Coat {
    pub rim: Color,
    pub face: Color,
    pub text: Color,
}

pub fn coat(palette: &Palette, choice: Choice, pressed: bool) -> Coat {
    match (choice, pressed) {
        (Choice::Confirm, false) => {
            Coat { rim: palette.primary, face: palette.surface, text: palette.primary }
        }
        (Choice::Confirm, true) => {
            Coat { rim: palette.primary, face: palette.primary, text: palette.primary_text }
        }
        (Choice::Dismiss | Choice::Alternative, false) => {
            Coat { rim: palette.outline, face: palette.surface, text: palette.surface_text }
        }
        (Choice::Dismiss | Choice::Alternative, true) => {
            Coat { rim: palette.outline, face: palette.outline, text: palette.surface }
        }
    }
}

pub fn plate(pen: &mut Pen<'_>, rect: Rectangle, coat: &Coat) {
    let tip = METRICS.plate.tip;
    pen.polygon(&slit(rect, tip), coat.rim);
    pen.polygon(&slit(rect.shrink(METRICS.plate.rim), tip), coat.face);
}

fn draw_line(pen: &mut Pen<'_>, row: &Line, at: Point, palette: &Palette) {
    let Lettering { text: size, text_line: line, .. } = METRICS.lettering;
    let words = |content, at, color| Words::new(content, at, size, color).line(line / size);
    let (lead, rest) = row.content.split_at(row.lead);
    if lead.is_empty() {
        pen.words(words(rest, at, palette.surface_variant_text).centered());
        return;
    }
    let half = words(&row.content, at, palette.background_text).advance() / 2.0;
    let led = words(lead, at, palette.background_text).advance();
    if crate::i18n::is_rtl() {
        let right = at.x + half;
        pen.words(words(lead, Point::new(right, at.y), palette.background_text).right());
        pen.words(words(rest, Point::new(right - led, at.y), palette.surface_variant_text).right());
    } else {
        let left = at.x - half;
        pen.words(words(lead, Point::new(left, at.y), palette.background_text));
        pen.words(words(rest, Point::new(left + led, at.y), palette.surface_variant_text));
    }
}

impl<'a, Message: 'a> Modal<'a, Message> {
    pub fn view(self) -> Element<'a, Message> {
        crate::frontend::ui::probe::covering(
            canvas::Canvas::new(self).width(Length::Fill).height(Length::Fill),
        )
    }

    fn layout(&self, bounds: Rectangle) -> Layout {
        Layout::new(&self.spec, bounds.size() * (1.0 / self.scale))
    }

    fn local(&self, bounds: Rectangle, at: Point) -> Point {
        Point::new((at.x - bounds.x) / self.scale, (at.y - bounds.y) / self.scale)
    }

    fn draw_body(&self, pen: &mut Pen<'_>, layout: &Layout, held: Option<Choice>) {
        let Metrics { body, lettering, .. } = &METRICS;
        let palette = self.palette;
        pen.fill_rect(layout.body, with_alpha(palette.surface_container, body.fill));
        pen.ring(layout.body, 0.0, body.border, palette.primary);
        let centre = layout.body.center_x();
        let (size, line) = (lettering.title, lettering.title_line);
        for (idx, content) in layout.title.iter().enumerate() {
            let at = Point::new(centre, layout.title_top + idx as f32 * line);
            let words = Words::new(content, at, size, palette.background_text);
            pen.words(words.centered().line(line / size));
        }
        for row in &layout.text {
            draw_line(pen, row, Point::new(centre, layout.text_top + row.top), palette);
        }
        let pressed = held.or(self.pose.chosen);
        for ((choice, rect), (_, caption)) in layout.plates.iter().zip(self.spec.labels()) {
            let coat = coat(palette, *choice, pressed == Some(*choice));
            plate(pen, *rect, &coat);
            let label = Words::new(caption, rect.center(), METRICS.plate.text, coat.text);
            pen.words(label.centered().middle());
        }
    }

    fn draw_header(&self, pen: &mut Pen<'_>, layout: &Layout) {
        let palette = self.palette;
        let header = layout.header;
        plate(
            pen,
            header,
            &Coat { rim: palette.primary, face: palette.primary, text: palette.primary_text },
        );
        if self.pose.topic {
            let topic = Words::new(
                &layout.topic,
                header.center(),
                METRICS.plate.text,
                palette.primary_text,
            );
            pen.words(topic.centered().middle().tracked(METRICS.lettering.tracking));
        }
    }
}

impl<Message> canvas::Program<Message> for Modal<'_, Message> {
    type State = Held;

    fn update(
        &self,
        held: &mut Held,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let layout = self.layout(bounds);
        let local = |at| self.local(bounds, at);
        let pointer = cursor.position().map(local);
        let hit = |at: Option<Point>| at.and_then(|at| layout.hit(at));
        match tap(event, pointer, local) {
            Some(Tap::Down(at)) => {
                if self.pose.chosen.is_none() {
                    held.0 = hit(at);
                }
                Some(Action::request_redraw().and_capture())
            }
            Some(Tap::Up(at)) => {
                let choice = held.0.take().filter(|choice| hit(at) == Some(*choice));
                Some(match choice {
                    Some(choice) => Action::publish((self.spec.on_choice)(choice)).and_capture(),
                    None => Action::request_redraw().and_capture(),
                })
            }
            None => matches!(event, Event::Mouse(_) | Event::Touch(_)).then(Action::capture),
        }
    }

    fn draw(
        &self,
        held: &Held,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let layout = self.layout(bounds);
        let pose = self.pose;
        let mut sheet = Sheet::new(renderer, Rectangle::with_size(bounds.size()));
        let mut pen = Pen::new(&mut sheet, Vector::ZERO, self.scale, Ink::Shapes);
        let backdrop = with_alpha(self.palette.background, METRICS.backdrop * pose.backdrop);
        pen.fill_rect(Rectangle::with_size(bounds.size() * (1.0 / self.scale)), backdrop);
        if pose.body > 0.0 {
            let body = layout.body;
            let unrolled =
                Rectangle::new(body.position(), Size::new(body.width, body.height * pose.body));
            pen.clipped(unrolled, |pen| self.draw_body(pen, &layout, held.0));
        }
        if pose.header > 0.0 {
            let header = layout.header;
            let width = header.width * pose.header;
            let unfurled = Rectangle::new(
                Point::new(header.center_x() - width / 2.0, header.y),
                Size::new(width, header.height),
            );
            pen.clipped(unfurled, |pen| self.draw_header(pen, &layout));
        }
        sheet.finish()
    }

    fn mouse_interaction(
        &self,
        _held: &Held,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let over = cursor
            .position()
            .and_then(|at| self.layout(bounds).hit(self.local(bounds, at)))
            .is_some();
        if over && self.pose.chosen.is_none() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
