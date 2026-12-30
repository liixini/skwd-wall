use std::borrow::Cow;
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Action};
use iced::{Event, Point, Rectangle, mouse, touch, window};

use super::{FINGER_LIFT, surface_scale};

pub const TAP_SLOP: f32 = 12.0;
pub const LONG_PRESS: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Tap,
    Hold,
    Pan { from: Point, to: Point, start: bool },
    Lift,
}

impl Gesture {
    pub fn mouse(self) -> Event {
        let scale = surface_scale();
        Event::Mouse(match self {
            Self::Tap => mouse::Event::ButtonPressed(mouse::Button::Left),
            Self::Hold => mouse::Event::ButtonPressed(mouse::Button::Right),
            Self::Pan { from, to, .. } => mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels {
                    x: (to.x - from.x) * scale,
                    y: (to.y - from.y) * scale,
                },
            },
            Self::Lift => mouse::Event::WheelScrolled { delta: FINGER_LIFT },
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Pressed,
    Panning,
    Spent,
    Dragging,
}

#[derive(Clone, Copy)]
struct Contact {
    id: touch::Finger,
    origin: Point,
    last: Point,
    since: Instant,
    stage: Stage,
}

impl Contact {
    fn new(id: touch::Finger, at: Point, stage: Stage) -> Self {
        Self { id, origin: at, last: at, since: Instant::now(), stage }
    }
}

#[derive(Default)]
pub struct Touch(Option<Contact>);

impl Touch {
    pub fn gesture(&mut self, event: &Event, bounds: Rectangle) -> Option<Gesture> {
        match event {
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                let held = self.0;
                if held.is_none_or(|contact| contact.id == *id) {
                    self.0 = bounds
                        .contains(*position)
                        .then(|| Contact::new(*id, *position, Stage::Pressed));
                } else if let Some(contact) = self.0.as_mut() {
                    contact.stage = Stage::Spent;
                }
                held.filter(|contact| contact.stage == Stage::Panning).map(|_| Gesture::Lift)
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let contact = self.0.as_mut().filter(|contact| contact.id == *id)?;
                let from = contact.last;
                let start = contact.stage == Stage::Pressed;
                let still = start && contact.origin.distance(*position) <= TAP_SLOP;
                if still || contact.stage == Stage::Spent || from == *position {
                    return None;
                }
                contact.stage = Stage::Panning;
                contact.last = *position;
                Some(Gesture::Pan { from, to: *position, start })
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                match self.0.take_if(|contact| contact.id == *id)?.stage {
                    Stage::Pressed => Some(Gesture::Tap),
                    Stage::Panning => Some(Gesture::Lift),
                    Stage::Spent | Stage::Dragging => None,
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                let contact = self.0.take_if(|contact| contact.id == *id)?;
                (contact.stage == Stage::Panning).then_some(Gesture::Lift)
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let contact = self.0.as_mut()?;
                if contact.stage != Stage::Pressed || *now < contact.since + LONG_PRESS {
                    return None;
                }
                contact.stage = Stage::Spent;
                Some(Gesture::Hold)
            }
            _ => None,
        }
    }

    pub fn cursor(&self, event: &Event, real: mouse::Cursor) -> mouse::Cursor {
        let at = match event {
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerMoved { position, .. }
                | touch::Event::FingerLifted { position, .. }
                | touch::Event::FingerLost { position, .. },
            ) => Some(*position),
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.0.filter(|contact| contact.stage == Stage::Pressed).map(|contact| contact.last)
            }
            _ => None,
        };
        at.map_or(real, mouse::Cursor::Available)
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.0
            .filter(|contact| contact.stage == Stage::Pressed)
            .map(|contact| contact.since + LONG_PRESS)
    }

    pub fn wake(&self, other: Option<Instant>) -> Option<Instant> {
        other.into_iter().chain(self.deadline()).min()
    }

    fn mouse<'a, Message>(
        &mut self,
        event: &'a Event,
        bounds: Rectangle,
    ) -> Result<Cow<'a, Event>, Action<Message>> {
        self.translate(event, bounds, |_| false)
    }

    pub fn pointer<'a>(&mut self, event: &'a Event, bounds: Rectangle) -> Cow<'a, Event> {
        self.translate::<()>(event, bounds, |_| true).unwrap_or(Cow::Borrowed(event))
    }

    pub fn translate<'a, Message>(
        &mut self,
        event: &'a Event,
        bounds: Rectangle,
        drags: impl FnOnce(Point) -> bool,
    ) -> Result<Cow<'a, Event>, Action<Message>> {
        let grabs = match event {
            Event::Touch(touch::Event::FingerPressed { position, .. }) => {
                self.0.is_none() && bounds.contains(*position) && drags(*position)
            }
            _ => false,
        };
        if grabs || self.0.is_some_and(|contact| contact.stage == Stage::Dragging) {
            return Ok(self.drag(event).map_or(Cow::Borrowed(event), Cow::Owned));
        }
        if let Some(gesture) = self.gesture(event, bounds) {
            return Ok(Cow::Owned(gesture.mouse()));
        }
        match (event, self.deadline()) {
            (
                Event::Touch(touch::Event::FingerPressed { .. })
                | Event::Window(window::Event::RedrawRequested(_)),
                Some(at),
            ) => Err(Action::request_redraw_at(at)),
            _ => Ok(Cow::Borrowed(event)),
        }
    }

    fn drag(&mut self, event: &Event) -> Option<Event> {
        let holds = |contact: Option<Contact>, id| contact.is_some_and(|held| held.id == id);
        let mapped = match event {
            Event::Touch(touch::Event::FingerPressed { id, position }) if self.0.is_none() => {
                self.0 = Some(Contact::new(*id, *position, Stage::Dragging));
                mouse::Event::ButtonPressed(mouse::Button::Left)
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) if holds(self.0, *id) => {
                mouse::Event::CursorMoved { position: *position }
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) if holds(self.0, *id) => {
                self.0 = None;
                mouse::Event::ButtonReleased(mouse::Button::Left)
            }
            _ => return None,
        };
        Some(Event::Mouse(mapped))
    }
}

pub struct Touched<P> {
    program: P,
    drags: bool,
    covers: bool,
}

impl<P> Touched<P> {
    pub fn taps(program: P) -> Self {
        Self { program, drags: false, covers: false }
    }

    pub fn scrolls(program: P) -> Self {
        Self { program, drags: false, covers: true }
    }

    pub fn drags(program: P) -> Self {
        Self { program, drags: true, covers: false }
    }
}

impl<P> Touched<P> {
    fn grabs<Message>(&self, state: &P::State, event: &Event, bounds: Rectangle) -> bool
    where
        P: canvas::Program<Message>,
    {
        let Event::Touch(touch::Event::FingerPressed { position, .. }) = event else {
            return false;
        };
        bounds.contains(*position)
            && (self.covers
                || self.program.mouse_interaction(
                    state,
                    bounds,
                    mouse::Cursor::Available(*position),
                ) != mouse::Interaction::default())
    }
}

impl<Message, P: canvas::Program<Message>> canvas::Program<Message> for Touched<P> {
    type State = (Touch, P::State);

    fn update(
        &self,
        (touch, state): &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let cursor = touch.cursor(event, cursor);
        if self.drags {
            return self.program.update(state, &touch.pointer(event, bounds), bounds, cursor);
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && touch.deadline().is_none_or(|due| *now < due)
        {
            let own = self.program.update(state, event, bounds, cursor);
            return own.or_else(|| touch.deadline().map(Action::request_redraw_at));
        }
        let grabbed = self.grabs(state, event, bounds);
        match touch.mouse(event, bounds) {
            Ok(event) => self.program.update(state, &event, bounds, cursor),
            Err(wait) if grabbed => Some(wait.and_capture()),
            Err(wait) => Some(wait),
        }
    }

    fn draw(
        &self,
        (_, state): &Self::State,
        renderer: &iced::Renderer,
        theme: &iced::Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        self.program.draw(state, renderer, theme, bounds, cursor)
    }

    fn mouse_interaction(
        &self,
        (_, state): &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        self.program.mouse_interaction(state, bounds, cursor)
    }
}

#[cfg(test)]
#[path = "touch_tests.rs"]
mod tests;
