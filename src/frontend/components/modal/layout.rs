use iced::{Color, Point, Rectangle, Size};

use super::motion::Choice;
use super::view::{Passage, Spec};
use crate::frontend::components::{Words, within_slit};
use crate::frontend::ui::{UI_FONT, cached_line_width, wrap_text};

pub struct Plate {
    pub height: f32,
    pub tip: f32,
    pub rim: f32,
    pub pad: f32,
    pub text: f32,
}

pub struct Body {
    pub width: f32,
    pub border: f32,
    pub fill: f32,
    pub top: f32,
    pub side: f32,
    pub bottom: f32,
    pub gap: f32,
}

pub struct Lettering {
    pub title: f32,
    pub title_line: f32,
    pub text: f32,
    pub text_line: f32,
    pub tracking: f32,
}

pub struct Actions {
    pub gap: f32,
    pub lift: f32,
}

pub struct Metrics {
    pub backdrop: f32,
    pub plate: Plate,
    pub body: Body,
    pub lettering: Lettering,
    pub actions: Actions,
}

pub const METRICS: Metrics = Metrics {
    backdrop: 0.62,
    plate: Plate { height: 28.0, tip: 14.0, rim: 1.5, pad: 18.0, text: 11.0 },
    body: Body {
        width: 440.0,
        border: 1.5,
        fill: 0.95,
        top: 30.0,
        side: 32.0,
        bottom: 22.0,
        gap: 10.0,
    },
    lettering: Lettering {
        title: 22.0,
        title_line: 25.0,
        text: 13.0,
        text_line: 19.0,
        tracking: 1.4,
    },
    actions: Actions { gap: 10.0, lift: 8.0 },
};

pub struct Line {
    pub content: String,
    pub lead: usize,
    pub top: f32,
}

pub struct Layout {
    pub topic: String,
    pub header: Rectangle,
    pub body: Rectangle,
    pub title: Vec<String>,
    pub title_top: f32,
    pub text: Vec<Line>,
    pub text_top: f32,
    pub plates: Vec<(Choice, Rectangle)>,
}

fn plate_width(words: Words<'_>) -> f32 {
    let plate = &METRICS.plate;
    words.advance() + 2.0 * (plate.pad + plate.rim)
}

fn label(content: &str, size: f32) -> Words<'_> {
    Words::new(content, Point::ORIGIN, size, Color::BLACK)
}

fn lines(content: &str, size: f32) -> Vec<String> {
    let inner = METRICS.body.width - 2.0 * METRICS.body.side;
    content
        .lines()
        .flat_map(|paragraph| {
            wrap_text(paragraph, inner, |line| cached_line_width(line, size, UI_FONT))
        })
        .collect()
}

fn passages(text: &[Passage<'_>]) -> (Vec<Line>, f32) {
    let Metrics { body, lettering, .. } = &METRICS;
    let mut top = 0.0;
    let mut out = Vec::new();
    for (idx, passage) in text.iter().enumerate() {
        if idx > 0 {
            top += body.gap;
        }
        let joined = match passage.lead {
            "" => passage.body.to_owned(),
            lead => format!("{lead} {}", passage.body),
        };
        for (row, content) in lines(&joined, lettering.text).into_iter().enumerate() {
            let lead =
                if row == 0 && content.starts_with(passage.lead) { passage.lead.len() } else { 0 };
            out.push(Line { content, lead, top });
            top += lettering.text_line;
        }
    }
    (out, top)
}

impl Layout {
    pub fn new<Message>(spec: &Spec<'_, Message>, viewport: Size) -> Self {
        let Metrics { plate, body, lettering, actions, .. } = &METRICS;
        let topic = crate::i18n::capitals(spec.topic);
        let header_width = plate_width(label(&topic, plate.text).tracked(lettering.tracking));
        let title = lines(spec.title, lettering.title);
        let (text, prose) = passages(&spec.text);
        let content = title.len() as f32 * lettering.title_line
            + body.gap
            + prose
            + body.gap
            + actions.lift
            + plate.height;
        let height = 2.0 * body.border + body.top + content + body.bottom;
        let lap = plate.tip - body.border / 2.0;
        let left = (viewport.width - body.width) / 2.0;
        let top = (viewport.height - lap - height) / 2.0;
        let centre = left + body.width / 2.0;
        let header = Rectangle::new(
            Point::new(centre - header_width / 2.0, top),
            Size::new(header_width, plate.height),
        );
        let body_rect = Rectangle::new(Point::new(left, top + lap), Size::new(body.width, height));
        let title_top = body_rect.y + body.border + body.top;
        let text_top = title_top + title.len() as f32 * lettering.title_line + body.gap;
        let row = text_top + prose + body.gap + actions.lift;
        let widths: Vec<(Choice, f32)> = spec
            .labels()
            .map(|(choice, caption)| (choice, plate_width(label(caption, plate.text))))
            .collect();
        let gaps = widths.len().saturating_sub(1) as f32 * actions.gap;
        let span = widths.iter().map(|(_, width)| width).sum::<f32>() + gaps;
        let mut x = centre - span / 2.0;
        let plates = widths
            .into_iter()
            .map(|(choice, width)| {
                let rect = Rectangle::new(Point::new(x, row), Size::new(width, plate.height));
                x += width + actions.gap;
                (choice, rect)
            })
            .collect();
        Self { topic, header, body: body_rect, title, title_top, text, text_top, plates }
    }

    #[cfg(test)]
    pub fn plate(&self, choice: Choice) -> Option<Rectangle> {
        self.plates.iter().find(|(held, _)| *held == choice).map(|(_, rect)| *rect)
    }

    pub fn hit(&self, at: Point) -> Option<Choice> {
        let Plate { rim, tip, .. } = METRICS.plate;
        self.plates
            .iter()
            .find(|(_, rect)| within_slit(rect.shrink(rim), tip, at))
            .map(|(choice, _)| *choice)
    }
}
