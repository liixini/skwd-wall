use iced::widget::canvas::{self, Action, Frame, Path, Stroke};
use iced::{Color, Element, Event, Point, Rectangle, mouse};

use crate::frontend::theme::Palette;

use super::{rtl, with_alpha};
use crate::frontend::components::touch::Touched;

#[derive(Clone, Copy, Debug)]
pub struct SliderMetrics {
    pub track: f32,
    pub fill: f32,
    pub radius: f32,
    pub inset: f32,
    pub bleed: f32,
    pub height: f32,
}

const FOLIO: SliderMetrics =
    SliderMetrics { track: 1.0, fill: 2.0, radius: 5.0, inset: 7.0, bleed: 0.0, height: 26.0 };
const FOLIO_TRACK_ALPHA: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct SliderLook {
    pub track: Color,
    pub fill: Color,
    pub knob: Color,
    pub knob_fill: Color,
    pub metrics: SliderMetrics,
}

impl From<&Palette> for SliderLook {
    fn from(pal: &Palette) -> Self {
        Self {
            track: with_alpha(pal.outline, FOLIO_TRACK_ALPHA),
            fill: pal.primary,
            knob: pal.primary,
            knob_fill: pal.surface,
            metrics: FOLIO,
        }
    }
}

fn slider_fraction(min: f64, max: f64, value: f64) -> f32 {
    if max <= min { 0.0 } else { (((value - min) / (max - min)) as f32).clamp(0.0, 1.0) }
}

fn track_x(rtl: bool, x_local: f32, w: f32) -> f32 {
    if rtl { w - x_local } else { x_local }
}

fn marker_snap(raw_x: f32) -> f32 {
    (raw_x * 2.0).round() * 0.5
}

fn slider_value(min: f64, max: f64, step: f64, x_local: f32, w: f32) -> f64 {
    let frac = (x_local / w.max(1.0)).clamp(0.0, 1.0) as f64;
    let raw = min + frac * (max - min);
    let snapped = if step > 0.0 { (raw / step).round() * step } else { raw };
    snapped.clamp(min, max)
}

pub struct FolioSlider<Message> {
    min: f64,
    max: f64,
    value: f64,
    step: f64,
    look: SliderLook,
    on_change: Box<dyn Fn(f64) -> Message>,
    on_release: Message,
}

impl<Message> FolioSlider<Message> {
    fn value_at(&self, rtl: bool, x: f32, width: f32) -> f64 {
        let inset = self.look.metrics.inset;
        let track = width - inset * 2.0;
        slider_value(self.min, self.max, self.step, track_x(rtl, x - inset, track), track)
    }
}

impl<Message: Clone> canvas::Program<Message> for FolioSlider<Message> {
    type State = bool;

    fn update(
        &self,
        dragging: &mut bool,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(point) = cursor.position_in(bounds) {
                    *dragging = true;
                    let value = self.value_at(rtl(), point.x, bounds.width);
                    return Some(Action::publish((self.on_change)(value)).and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if *dragging => {
                let x = cursor.position().map_or(0.0, |point| point.x - bounds.x);
                let value = self.value_at(rtl(), x, bounds.width);
                Some(Action::publish((self.on_change)(value)).and_capture())
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if *dragging => {
                *dragging = false;
                Some(Action::publish(self.on_release.clone()).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &bool,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let SliderLook { track, fill, knob, knob_fill, metrics } = self.look;
        let inset = metrics.inset;
        let mirrored = rtl();
        let start = Point::new(inset, bounds.height * 0.5);
        let end = Point::new((bounds.width - inset).max(inset), start.y);
        let raw_x = start.x
            + track_x(
                mirrored,
                (end.x - start.x) * slider_fraction(self.min, self.max, self.value),
                end.x - start.x,
            );
        let x = marker_snap(raw_x);
        let rail = Point::new(start.x - metrics.bleed, start.y);
        let tip = Point::new(end.x + metrics.bleed, start.y);
        frame.stroke(
            &Path::line(rail, tip),
            Stroke::default().with_color(track).with_width(metrics.track),
        );
        let (fill_from, fill_to) =
            if mirrored { (Point::new(x, start.y), tip) } else { (rail, Point::new(x, start.y)) };
        if fill_from.x < fill_to.x {
            frame.stroke(
                &Path::line(fill_from, fill_to),
                Stroke::default().with_color(fill).with_width(metrics.fill),
            );
        }
        let marker = super::diamond(Point::new(x, start.y), metrics.radius);
        frame.fill(&marker, knob_fill);
        frame.stroke(&marker, Stroke::default().with_color(knob).with_width(metrics.track));
        vec![frame.into_geometry()]
    }
}

pub fn folio_slider<'a, Message: Clone + crate::frontend::ui::probe::Pressable + 'a>(
    min: f64,
    max: f64,
    value: f64,
    step: f64,
    on_change: impl Fn(f64) -> Message + 'static,
    on_release: Message,
    look: impl Into<SliderLook>,
) -> Element<'a, Message> {
    let dragged = on_change(value);
    let look = look.into();
    let slider = iced::widget::canvas(Touched::drags(FolioSlider {
        min,
        max,
        value,
        step,
        look,
        on_change: Box::new(on_change),
        on_release,
    }))
    .width(iced::Length::Fill)
    .height(iced::Length::Fixed(look.metrics.height));
    crate::frontend::ui::probe::pressable(
        slider,
        &dragged,
        crate::frontend::ui::probe::Gesture::Drag,
    )
}

mod tests;
