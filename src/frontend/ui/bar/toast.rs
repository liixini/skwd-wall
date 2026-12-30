use iced::widget::canvas::{Frame, Path};
use iced::{Point, Rectangle, Size};

use crate::contracts::picker::LighthouseEdge;
use crate::frontend::components::{Ink, Pen, Unclipped, Words};
use crate::frontend::scene::lighthouse::EdgeFrame;
use crate::frontend::theme::Palette;

use super::super::misc::{FadeFrame, Painted};
use super::super::with_alpha;
use super::dial::plane;
use super::model::DIAL;

pub struct ToastSpec {
    pub height: f32,
    pub pad: f32,
    pub size: f32,
    pub track: f32,
    pub fade: f32,
    pub mark: f32,
    pub room: f32,
    pub gap: f32,
    pub nameplate: f32,
    pub margin: f32,
    pub line: f32,
}

pub const TOAST: ToastSpec = ToastSpec {
    height: 34.0,
    pad: 28.0,
    size: 13.0,
    track: 0.02,
    fade: 0.25,
    mark: 4.0,
    room: 300.0,
    gap: 18.0,
    nameplate: 54.0,
    margin: 20.0,
    line: 16.0,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ToastPlate {
    pub rect: Rectangle,
    pub lines: Vec<String>,
    pub scale: f32,
}

fn words(text: &str, at: Point, scale: f32, color: iced::Color) -> Words<'_> {
    let size = TOAST.size * scale;
    Words::new(text, at, size, color).tracked(TOAST.track * size).centered().middle()
}

fn wrap(text: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let joined = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if fits(&joined) {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for glyph in word.chars() {
            let mut grown = line.clone();
            grown.push(glyph);
            if !line.is_empty() && !fits(&grown) {
                lines.push(std::mem::take(&mut line));
            }
            line.push(glyph);
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn span(vertical: bool, wide: f32, high: f32) -> f32 {
    if vertical { wide * 0.5 } else { high * 0.5 }
}

pub fn toast_plate(edge: LighthouseEdge, screen: Size, scale: f32, message: &str) -> ToastPlate {
    let vertical = matches!(edge, LighthouseEdge::Left | LighthouseEdge::Right);
    let frame = EdgeFrame::new(edge, [screen.width, screen.height]);
    let [dx, dy] = frame.ray(0.0);
    let hub = frame.along(0.0, DIAL.hub_inset * scale);
    let near = DIAL.reach() * scale
        + TOAST.gap * scale * 2.0
        + span(vertical, TOAST.room, TOAST.nameplate) * scale * 2.0;
    let free = if vertical {
        let deep = if dx > 0.0 { screen.width - hub[0] } else { hub[0] };
        deep - TOAST.margin * scale - near
    } else {
        screen.width - TOAST.margin * scale * 2.0
    };
    let text_max = (free - TOAST.pad * scale).max(TOAST.size * scale);
    let advance = |text: &str| words(text, Point::ORIGIN, scale, iced::Color::BLACK).advance();
    let lines = wrap(message, |text| advance(text) <= text_max);
    let widest = lines.iter().map(|line| advance(line)).fold(0.0, f32::max);
    let wide = widest + TOAST.pad * scale;
    let high = (TOAST.height + TOAST.line * (lines.len() - 1) as f32) * scale;
    let reach = near + span(vertical, wide, high);
    let centre = Point::new(hub[0] + dx * reach, hub[1] + dy * reach);
    let rect = Rectangle::new(
        Point::new(centre.x - wide * 0.5, centre.y - high * 0.5),
        Size::new(wide, high),
    );
    ToastPlate { rect, lines, scale }
}

pub fn toast_canvas(
    plate: ToastPlate,
    alpha: f32,
    pal: &Palette,
) -> Painted<impl Fn(&mut Frame, Size) + '_> {
    Painted(move |frame: &mut Frame, area: Size| {
        let ToastPlate { rect, lines, scale } = &plate;
        let mut faded = FadeFrame::new(frame, alpha);
        plane(&mut faded, *rect, pal);
        let mark = Path::rectangle(rect.position(), Size::new(TOAST.mark * scale, rect.height));
        faded.fill(&mark, pal.primary);
        let mut sheet = Unclipped::new(frame, Rectangle::with_size(area));
        let mut pen = Pen::new(&mut sheet, iced::Vector::ZERO, 1.0, Ink::Shapes);
        let ink = with_alpha(pal.surface_text, alpha);
        let first = rect.center_y() - (lines.len() - 1) as f32 * TOAST.line * scale * 0.5;
        for (row, line) in lines.iter().enumerate() {
            let at = Point::new(rect.center_x(), first + row as f32 * TOAST.line * scale);
            pen.words(words(line, at, *scale, ink));
        }
    })
}

#[cfg(test)]
mod tests;
