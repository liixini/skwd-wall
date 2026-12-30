use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

#[cfg(test)]
pub use crate::contracts::display::set_surface_scale;
pub use crate::contracts::display::surface_scale;
use iced::mouse::ScrollDelta;
use iced::widget::canvas::Path;
use iced::{Color, Point};

static LAST_NOTCH_MS: AtomicU64 = AtomicU64::new(0);
const NOTCH_ECHO_MS: u64 = 100;
const MS_PER_SECOND: f32 = 1000.0;
pub(super) const AXIS_GAP_MS: u64 =
    (crate::frontend::scene::glide::REST_LIFT_GAP * MS_PER_SECOND) as u64;
const AXIS_SLOP: f32 = 10.0;
static AXIS_LOCK: AxisLock = AxisLock::new();
pub const FINGER_LIFT: ScrollDelta = ScrollDelta::Pixels { x: 0.0, y: 0.0 };

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    X,
    Y,
}

#[derive(Clone, Copy)]
struct Travel {
    x: f32,
    y: f32,
    locked: Option<Axis>,
    last_ms: u64,
}

const FRESH: Travel = Travel { x: 0.0, y: 0.0, locked: None, last_ms: 0 };

pub(super) struct AxisLock(Mutex<Travel>);

impl AxisLock {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(FRESH))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, Travel> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn reset(&self) {
        let mut travel = self.state();
        *travel = Travel { last_ms: travel.last_ms, ..FRESH };
    }
}

pub fn lock_axis(delta: &ScrollDelta) -> Option<ScrollDelta> {
    lock_axis_tracked(delta, wheel_now_ms(), &AXIS_LOCK)
}

pub(super) fn lock_axis_tracked(
    delta: &ScrollDelta,
    now_ms: u64,
    lock: &AxisLock,
) -> Option<ScrollDelta> {
    let ScrollDelta::Pixels { x, y } = *delta else {
        lock.reset();
        return Some(*delta);
    };
    if x == 0.0 && y == 0.0 {
        lock.reset();
        return Some(*delta);
    }
    let mut travel = lock.state();
    if now_ms.saturating_sub(travel.last_ms) > AXIS_GAP_MS {
        *travel = FRESH;
    }
    travel.last_ms = now_ms;
    if travel.locked.is_none() {
        travel.x += x.abs();
        travel.y += y.abs();
        if travel.x >= AXIS_SLOP || travel.y >= AXIS_SLOP {
            travel.locked = Some(if travel.x > travel.y { Axis::X } else { Axis::Y });
        }
    }
    let axis = travel.locked.unwrap_or(if travel.x > travel.y { Axis::X } else { Axis::Y });
    let (x, y) = if axis == Axis::X { (x, 0.0) } else { (0.0, y) };
    (x != 0.0 || y != 0.0).then_some(ScrollDelta::Pixels { x, y })
}

fn whole_notches(val: f32, sf: f32) -> f32 {
    if val == 0.0 {
        return 0.0;
    }
    let notches = (val / sf).round();
    if notches == 0.0 { val.signum() } else { notches }
}

fn wheel_now_ms() -> u64 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

pub enum Tap {
    Down(Option<Point>),
    Up(Option<Point>),
}

pub fn tap(
    event: &iced::widget::canvas::Event,
    pointer: Option<Point>,
    local: impl Fn(Point) -> Point,
) -> Option<Tap> {
    use iced::widget::canvas::Event;
    use iced::{mouse, touch};
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(Tap::Down(pointer)),
        Event::Touch(touch::Event::FingerPressed { position, .. }) => {
            Some(Tap::Down(Some(local(*position))))
        }
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Some(Tap::Up(pointer)),
        Event::Touch(touch::Event::FingerLifted { position, .. }) => {
            Some(Tap::Up(Some(local(*position))))
        }
        Event::Touch(touch::Event::FingerLost { .. }) => Some(Tap::Up(None)),
        _ => None,
    }
}

pub fn pointer_when(over: bool) -> iced::mouse::Interaction {
    if over { iced::mouse::Interaction::Pointer } else { iced::mouse::Interaction::default() }
}

pub fn norm_wheel(delta: &ScrollDelta) -> Option<ScrollDelta> {
    norm_wheel_tracked(delta, wheel_now_ms(), &LAST_NOTCH_MS)
}

#[cfg(test)]
pub fn wheel_test_guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    LAST_NOTCH_MS.store(0, Ordering::Relaxed);
    *AXIS_LOCK.state() = FRESH;
    set_surface_scale(0.0);
    guard
}

pub(super) fn norm_wheel_tracked(
    delta: &ScrollDelta,
    now_ms: u64,
    last_notch: &AtomicU64,
) -> Option<ScrollDelta> {
    let sf = surface_scale();
    match delta {
        ScrollDelta::Lines { x, y } => {
            last_notch.store(now_ms, Ordering::Relaxed);
            Some(ScrollDelta::Lines { x: whole_notches(*x, sf), y: whole_notches(*y, sf) })
        }
        ScrollDelta::Pixels { x, y } => {
            let last = last_notch.load(Ordering::Relaxed);
            if last != 0 && now_ms.saturating_sub(last) < NOTCH_ECHO_MS {
                return None;
            }
            Some(ScrollDelta::Pixels { x: *x / sf, y: *y / sf })
        }
    }
}

pub const DISABLED_ALPHA: f32 = 0.38;

pub fn dimmed(col: Color) -> Color {
    Color { a: col.a * DISABLED_ALPHA, ..col }
}

pub fn with_alpha(col: Color, a: f32) -> Color {
    Color { a, ..col }
}

pub fn lerp_color(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

pub fn parallelogram(x: f32, y: f32, w: f32, h: f32, skew: f32) -> Path {
    Path::new(|builder| {
        builder.move_to(Point::new(x + skew, y));
        builder.line_to(Point::new(x + w, y));
        builder.line_to(Point::new(x + w - skew, y + h));
        builder.line_to(Point::new(x, y + h));
        builder.close();
    })
}

pub fn chamfered(rect: iced::Rectangle, cuts: [[f32; 2]; 4]) -> Path {
    let [top_left, top_right, bottom_right, bottom_left] = cuts;
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.x + rect.width, rect.y + rect.height);
    let points = [
        Point::new(left + top_left[0], top),
        Point::new(right - top_right[0], top),
        Point::new(right, top + top_right[1]),
        Point::new(right, bottom - bottom_right[1]),
        Point::new(right - bottom_right[0], bottom),
        Point::new(left + bottom_left[0], bottom),
        Point::new(left, bottom - bottom_left[1]),
        Point::new(left, top + top_left[1]),
    ];
    Path::new(|builder| {
        builder.move_to(points[0]);
        for point in &points[1..] {
            builder.line_to(*point);
        }
        builder.close();
    })
}

pub const SLIT_CORNERS: usize = 6;

pub fn slit(rect: iced::Rectangle, tip: f32) -> [Point; SLIT_CORNERS] {
    let middle = rect.center_y();
    let (left, right) = (rect.x, rect.x + rect.width);
    let (top, bottom) = (rect.y, rect.y + rect.height);
    [
        Point::new(left + tip, top),
        Point::new(right - tip, top),
        Point::new(right, middle),
        Point::new(right - tip, bottom),
        Point::new(left + tip, bottom),
        Point::new(left, middle),
    ]
}

pub fn within_slit(rect: iced::Rectangle, tip: f32, at: Point) -> bool {
    let half = rect.height / 2.0;
    let rise = (at.y - rect.center_y()).abs();
    let inset = tip * rise / half;
    rise <= half && at.x >= rect.x + inset && at.x <= rect.x + rect.width - inset
}

pub fn cut_rect(x: f32, y: f32, w: f32, h: f32, cut: f32) -> Path {
    Path::new(|builder| {
        builder.move_to(Point::new(x + cut, y));
        builder.line_to(Point::new(x + w, y));
        builder.line_to(Point::new(x + w, y + h - cut));
        builder.line_to(Point::new(x + w - cut, y + h));
        builder.line_to(Point::new(x, y + h));
        builder.line_to(Point::new(x, y + cut));
        builder.close();
    })
}
