#[cfg(test)]
mod tests;

use iced::widget::canvas::{self, Frame, Path, Stroke};
use iced::{Point, Rectangle};

use crate::app::Message;
use crate::frontend::components::with_alpha;
use crate::frontend::settings::SETTINGS_MOTION;
use crate::frontend::theme::Palette;

pub(super) struct Metrics {
    pub width: f32,
    pub height: f32,
    pub margin: f32,
    pub index: f32,
    pub emblem: f32,
    pub atmosphere: f32,
    pub sheet_rule: f32,
    pub index_rule: f32,
    pub editor: f32,
    pub row_gap: f32,
}

pub(super) const METRICS: Metrics = Metrics {
    width: 1_344.0,
    height: 746.0,
    margin: 22.0,
    index: 318.0,
    emblem: 48.0,
    atmosphere: 0.045,
    sheet_rule: 0.58,
    index_rule: 0.46,
    editor: crate::frontend::ui::cut_field::WIDTH,
    row_gap: 25.0,
};

pub(super) struct IndexMetrics {
    pub padding: [f32; 4],
    pub gap: f32,
    pub head_gap: f32,
    pub title: f32,
    pub note: f32,
    pub note_leading: f32,
    pub note_alpha: f32,
    pub row_padding: f32,
    pub row_gap: f32,
    pub row_size: f32,
    pub glyph_width: f32,
    pub search_glyph: f32,
    pub search_size: f32,
    pub shortcut: f32,
    pub shortcut_alpha: f32,
    pub rail: f32,
    pub rail_gap: f32,
    pub fill: f32,
    pub travel: f32,
}

pub(super) const INDEX: IndexMetrics = IndexMetrics {
    padding: [25.0, 20.0, 20.0, 22.0],
    gap: 17.0,
    head_gap: 7.0,
    title: 20.0,
    note: 11.0,
    note_leading: 1.4,
    note_alpha: 0.56,
    row_padding: 8.0,
    row_gap: 9.0,
    row_size: 12.5,
    glyph_width: 10.0,
    search_glyph: 15.0,
    search_size: 11.5,
    shortcut: 9.0,
    shortcut_alpha: 0.42,
    rail: 14.0,
    rail_gap: 9.0,
    fill: 0.9,
    travel: 6.0,
};

pub(super) struct EmblemSpec {
    pub diamonds: [(f32, f32); 2],
    pub screen: [f32; 4],
    pub screen_stroke: f32,
}

pub(super) const EMBLEM: EmblemSpec = EmblemSpec {
    diamonds: [(22.0, 2.0), (15.0, 1.4)],
    screen: [18.0, 19.0, 12.0, 9.0],
    screen_stroke: 1.6,
};
const SURFACE_ALPHA: f32 = 0.99;

pub(super) fn portrait(viewport: (f32, f32)) -> bool {
    viewport.1 > viewport.0
}

fn frame(viewport: (f32, f32)) -> (f32, f32) {
    if portrait(viewport) {
        (METRICS.height, METRICS.width)
    } else {
        (METRICS.width, METRICS.height)
    }
}

pub(super) fn sheet_scale(viewport: (f32, f32), requested: f32) -> f32 {
    let (width, height) = frame(viewport);
    requested.min((viewport.0 - METRICS.margin) / width).min((viewport.1 - METRICS.margin) / height)
}

pub(super) fn sheet_size(viewport: (f32, f32), scale: f32) -> (f32, f32) {
    let (width, height) = frame(viewport);
    (
        (width * scale).min(viewport.0 - METRICS.margin),
        (height * scale).min(viewport.1 - METRICS.margin),
    )
}

pub(super) fn surface(palette: &Palette, fade: f32) -> iced::widget::container::Style {
    crate::frontend::ui::bg_style(iced::Background::Color(with_alpha(
        palette.surface,
        SURFACE_ALPHA * fade,
    )))
}

pub(super) enum Ornament {
    Frame { palette: Palette, progress: f32, index_width: f32 },
    Emblem { palette: Palette, elapsed_ms: f32 },
}

impl canvas::Program<Message> for Ornament {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        match self {
            Self::Frame { palette, progress, index_width } => {
                frame_trace(&mut frame, bounds, palette, *progress, *index_width);
            }
            Self::Emblem { palette, elapsed_ms } => {
                emblem_trace(&mut frame, bounds, palette, *elapsed_ms);
            }
        }
        vec![frame.into_geometry()]
    }
}

fn frame_trace(
    frame: &mut Frame,
    bounds: Rectangle,
    palette: &Palette,
    progress: f32,
    index_width: f32,
) {
    let end = Point::new(bounds.width - 1.0, bounds.height - 1.0);
    let center = Point::new(bounds.width * 0.5, 0.5);
    let bottom = Point::new(center.x, end.y);
    let left = [center, Point::new(0.5, 0.5), Point::new(0.5, end.y), bottom];
    let right = [center, Point::new(end.x, 0.5), end, bottom];
    let rule = Stroke::default().with_color(with_alpha(palette.outline, METRICS.sheet_rule));
    trace(frame, &left, progress, rule);
    trace(frame, &right, progress, rule);
    if index_width <= 0.0 {
        return;
    }
    let divider = divider(crate::frontend::ui::rtl(), index_width, bounds.width, end.y);
    let index_rule = with_alpha(palette.outline, METRICS.index_rule);
    trace(frame, &divider, progress, Stroke::default().with_color(index_rule));
}

fn divider(rtl: bool, index_width: f32, width: f32, bottom: f32) -> [Point; 2] {
    let x = crate::frontend::ui::mirror_x_for(rtl, index_width, 0.0, width);
    [Point::new(x, 0.0), Point::new(x, bottom)]
}

fn emblem_trace(frame: &mut Frame, bounds: Rectangle, palette: &Palette, elapsed_ms: f32) {
    let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
    let scale = bounds.width / METRICS.emblem;
    let progress = |index: usize| {
        SETTINGS_MOTION.stroke.at(((elapsed_ms - index as f32 * SETTINGS_MOTION.emblem_stagger_ms)
            / SETTINGS_MOTION.content_ms)
            .clamp(0.0, 1.0))
    };
    let accent = Stroke::default().with_color(palette.primary);
    for (index, (radius, width)) in EMBLEM.diamonds.into_iter().enumerate() {
        let radius = radius * scale;
        let points = [
            Point::new(center.x, center.y - radius),
            Point::new(center.x + radius, center.y),
            Point::new(center.x, center.y + radius),
            Point::new(center.x - radius, center.y),
            Point::new(center.x, center.y - radius),
        ];
        trace(frame, &points, progress(index), accent.with_width(width * scale));
    }
    let [x, y, w, h] = EMBLEM.screen.map(|px| px * scale);
    let screen = [
        Point::new(x, y),
        Point::new(x + w, y),
        Point::new(x + w, y + h),
        Point::new(x, y + h),
        Point::new(x, y),
    ];
    let ink = Stroke::default().with_color(palette.surface_text);
    let ink = ink.with_width(EMBLEM.screen_stroke * scale);
    trace(frame, &screen, progress(EMBLEM.diamonds.len()), ink);
}

fn trace(frame: &mut Frame, points: &[Point], progress: f32, stroke: Stroke<'_>) {
    let length: f32 = points.windows(2).map(|edge| edge[0].distance(edge[1])).sum();
    let mut remaining = length * progress.clamp(0.0, 1.0);
    for edge in points.windows(2) {
        let distance = edge[0].distance(edge[1]);
        if remaining <= 0.0 {
            break;
        }
        let amount = (remaining / distance.max(f32::EPSILON)).min(1.0);
        let end = edge[0] + (edge[1] - edge[0]) * amount;
        frame.stroke(&Path::line(edge[0], end), stroke);
        remaining -= distance;
    }
}
