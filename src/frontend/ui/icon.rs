use iced::widget::canvas::{Frame, LineDash, LineJoin, Path, Stroke};
use iced::{Color, Element, Length, Point, Size};

const BOX: f32 = 16.0;

#[derive(Clone, Copy, Debug)]
pub enum Step {
    Move([f32; 2]),
    Line([f32; 2]),
    Cubic([f32; 6]),
    Close,
}

#[derive(Clone, Copy, Debug)]
pub enum Mark {
    Path(&'static [Step]),
    Rect([f32; 4]),
    Circle([f32; 3]),
    Dashed { from: [f32; 2], to: [f32; 2], dash: [f32; 2] },
}

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub marks: &'static [Mark],
    pub weight: f32,
}

fn at(scale: f32, [x, y]: [f32; 2]) -> Point {
    Point::new(x * scale, y * scale)
}

fn traced(step: &[Step], scale: f32) -> Path {
    Path::new(|builder| {
        for step in step {
            match *step {
                Step::Move(point) => builder.move_to(at(scale, point)),
                Step::Line(point) => builder.line_to(at(scale, point)),
                Step::Cubic([ax, ay, bx, by, x, y]) => builder.bezier_curve_to(
                    at(scale, [ax, ay]),
                    at(scale, [bx, by]),
                    at(scale, [x, y]),
                ),
                Step::Close => builder.close(),
            }
        }
    })
}

pub const REVERT: Glyph = Glyph {
    marks: &[
        Mark::Path(&[
            Step::Move([8.0, 3.5]),
            Step::Cubic([5.515, 3.5, 3.5, 5.515, 3.5, 8.0]),
            Step::Cubic([3.5, 10.485, 5.515, 12.5, 8.0, 12.5]),
            Step::Cubic([10.485, 12.5, 12.5, 10.485, 12.5, 8.0]),
        ]),
        Mark::Path(&[Step::Move([10.0, 1.5]), Step::Line([8.0, 3.5]), Step::Line([10.0, 5.5])]),
    ],
    weight: 1.6,
};

pub fn sketch<'a, Message: 'a>(
    draw: impl Fn(&mut Frame, Size) + 'a,
    width: Length,
    height: Length,
) -> Element<'a, Message> {
    iced::widget::canvas(super::Painted(draw)).width(width).height(height).into()
}

fn trace(frame: &mut Frame, size: Size, glyph: Glyph, color: Color) {
    let scale = size.width.min(size.height) / BOX;
    let stroke = Stroke::default()
        .with_color(color)
        .with_width(glyph.weight * scale)
        .with_line_join(LineJoin::Miter);
    for mark in glyph.marks {
        match *mark {
            Mark::Path(steps) => frame.stroke(&traced(steps, scale), stroke),
            Mark::Rect([left, top, wide, high]) => frame.stroke(
                &Path::rectangle(at(scale, [left, top]), Size::new(wide * scale, high * scale)),
                stroke,
            ),
            Mark::Circle([across, down, radius]) => {
                frame.stroke(&Path::circle(at(scale, [across, down]), radius * scale), stroke);
            }
            Mark::Dashed { from, to, dash } => {
                let segments = dash.map(|part| part * scale);
                let dashed =
                    Stroke { line_dash: LineDash { segments: &segments, offset: 0 }, ..stroke };
                frame.stroke(&Path::line(at(scale, from), at(scale, to)), dashed);
            }
        }
    }
}

pub fn icon<'a, Message: 'a>(glyph: Glyph, size: f32, color: Color) -> Element<'a, Message> {
    let side = Length::Fixed(size);
    sketch(move |frame, bounds| trace(frame, bounds, glyph, color), side, side)
}
