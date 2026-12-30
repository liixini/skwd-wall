use std::sync::Arc;

use iced::widget::shader::{self, Action};
use iced::{Event, Point, Rectangle, mouse, touch, window};

use crate::app::Message;
use crate::contracts::preview::UploadQueue;
use crate::contracts::rendering::{FlipGate, SharedCompiler, SharedFeed, Shutter};
use crate::frontend::components::touch::{Gesture, Touch};
use crate::frontend::scene::RenderSnapshot;
use crate::frontend::scene::layout::Mode;
use crate::infrastructure::runtime::{FrameClock, Wake};
use crate::rendering::scene::BrowserScenePrimitive;
use crate::rendering::scene::ScenePrimitive;

pub struct SceneProgram {
    pub render: Arc<RenderSnapshot>,
    pub uploads: UploadQueue,
    pub feed: SharedFeed,
    pub flips: FlipGate,
    pub shutter: Shutter,
    pub stilled: bool,
    pub frame_clock: FrameClock,
    pub pointer_enabled: bool,
    pub grabs: bool,
    pub fade: f32,
    pub clears: bool,
    pub stage: Option<[f32; 2]>,
    pub compiler: SharedCompiler,
}

pub struct BrowserSceneProgram {
    pub render: Arc<RenderSnapshot>,
    pub uploads: UploadQueue,
    pub compiler: SharedCompiler,
}

pub fn shimmer_eligible(
    mode: u32,
    scene_mode: Mode,
    thumb: bool,
    failed: bool,
    near_failed: bool,
) -> bool {
    mode == 0 && scene_mode == Mode::Grid && thumb && !failed && !near_failed
}

#[derive(Default)]
pub struct WidgetState {
    last_pointer: Option<(f32, f32)>,
    pointer_enabled: bool,
    touch: Touch,
    grabbing: bool,
    shown: Option<u64>,
    cleared: bool,
}

pub(super) fn pointer_motion_changed(last: &mut Option<(f32, f32)>, x: f32, y: f32) -> bool {
    let changed =
        last.is_none_or(|(last_x, last_y)| (x - last_x).abs() > 2.0 || (y - last_y).abs() > 2.0);
    if changed {
        *last = Some((x, y));
    }
    changed
}

pub(super) fn sync_pointer_gate(
    last: &mut Option<(f32, f32)>,
    was_enabled: &mut bool,
    enabled: bool,
) {
    if *was_enabled != enabled {
        *was_enabled = enabled;
        *last = None;
    }
}

pub(super) const LINE_PIXELS: f32 = 60.0;

pub(super) fn wheel_reaches(cursor: mouse::Cursor, bounds: Rectangle) -> bool {
    cursor.position_in(bounds).is_some()
}

pub(super) fn wheel_amount(delta: &mouse::ScrollDelta) -> f32 {
    match delta {
        mouse::ScrollDelta::Lines { y, x } => {
            if *y == 0.0 {
                *x
            } else {
                *y
            }
        }
        mouse::ScrollDelta::Pixels { y, x } => {
            if *y == 0.0 {
                *x / LINE_PIXELS
            } else {
                *y / LINE_PIXELS
            }
        }
    }
}

pub(super) fn wheel_message(delta: &mouse::ScrollDelta) -> Option<Message> {
    let normed = crate::frontend::components::norm_wheel(delta);
    if std::env::var_os("SKWD_WALL_SCROLL_DBG").is_some() {
        log::info!(
            "wheel delta={delta:?} scale={} normed={normed:?}",
            crate::frontend::components::surface_scale()
        );
    }
    if *delta == crate::frontend::components::FINGER_LIFT {
        crate::frontend::components::lock_axis(delta);
        return Some(Message::Lift);
    }
    let normed = crate::frontend::components::lock_axis(&normed?)?;
    let amount = wheel_amount(&normed);
    if amount == 0.0 {
        return None;
    }
    Some(match normed {
        mouse::ScrollDelta::Lines { .. } => Message::Wheel(amount),
        mouse::ScrollDelta::Pixels { .. } => Message::Swipe(amount),
    })
}

impl SceneProgram {
    fn touched(
        &self,
        state: &mut WidgetState,
        gesture: Gesture,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match gesture {
            Gesture::Pan { from, to, start }
                if state.grabbing || (start && self.on_card(from, bounds)) =>
            {
                state.grabbing = true;
                let (from, to) = (from - bounds.position(), to - bounds.position());
                let grab = Message::Grab { from: (from.x, from.y), to: (to.x, to.y) };
                Some(Action::publish(grab).and_capture())
            }
            Gesture::Lift if std::mem::take(&mut state.grabbing) => Some(Action::capture()),
            _ => shader::Program::update(self, state, &gesture.mouse(), bounds, cursor),
        }
    }

    fn on_card(&self, at: Point, bounds: Rectangle) -> bool {
        let at = at - bounds.position();
        self.grabs && self.render.hits.iter().any(|hit| hit.contains(at.x, at.y))
    }
}

impl shader::Program<Message> for SceneProgram {
    type State = WidgetState;
    type Primitive = ScenePrimitive;

    fn update(
        &self,
        state: &mut WidgetState,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        sync_pointer_gate(
            &mut state.last_pointer,
            &mut state.pointer_enabled,
            self.pointer_enabled,
        );
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.frame_clock.acknowledge_redraw();
        }
        let cursor = state.touch.cursor(event, cursor);
        if let Some(gesture) = state.touch.gesture(event, bounds) {
            return self.touched(state, gesture, bounds, cursor);
        }
        match event {
            Event::Window(window::Event::RedrawRequested(_)) if self.clears => {
                Some(if std::mem::replace(&mut state.cleared, true) {
                    Action::publish(Message::Daemon(Wake::Hide))
                } else {
                    Action::request_redraw()
                })
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let feed = self.feed.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(token) = feed.card_shown().filter(|token| state.shown != Some(*token)) {
                    state.shown = Some(token);
                    return Some(Action::publish(Message::Daemon(Wake::Shown(token))));
                }
                state.touch.wake(feed.redraw_at(*now)).map(Action::request_redraw_at)
            }
            Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.touch.deadline().map(|at| Action::request_redraw_at(at).and_capture())
            }
            Event::Window(window::Event::Resized(size)) => {
                Some(Action::publish(Message::Viewport(size.width, size.height)))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if !self.pointer_enabled {
                    return None;
                }
                let pos = cursor.position_in(bounds)?;
                pointer_motion_changed(&mut state.last_pointer, pos.x, pos.y)
                    .then(|| Action::publish(Message::MouseMoved(pos.x, pos.y)))
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                state.last_pointer = None;
                Some(Action::publish(Message::MouseLeft))
            }
            Event::Mouse(mouse::Event::ButtonPressed(btn)) => {
                let button = crate::app::input::mouse_button(*btn)?;
                let pos = cursor.position_in(bounds)?;
                Some(Action::publish(Message::Click(pos.x, pos.y, button)).and_capture())
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if !wheel_reaches(cursor, bounds) {
                    return None;
                }
                wheel_message(delta).map(|message| Action::publish(message).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &WidgetState,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> ScenePrimitive {
        ScenePrimitive {
            render: self.render.renderer.clone(),
            uploads: self.uploads.clone(),
            feed: (!self.stilled).then(|| self.feed.clone()),
            flips: Some(self.flips.clone()),
            shutter: self.stilled.then(|| self.shutter.clone()),
            fade: self.fade,
            stage: self.stage,
            compiler: self.compiler.clone(),
        }
    }
}

impl<Message> shader::Program<Message> for BrowserSceneProgram {
    type State = ();
    type Primitive = BrowserScenePrimitive;

    fn draw(
        &self,
        _state: &(),
        _cursor: mouse::Cursor,
        bounds: Rectangle,
    ) -> BrowserScenePrimitive {
        BrowserScenePrimitive {
            render: self.render.renderer.clone(),
            uploads: self.uploads.clone(),
            origin: [bounds.x, bounds.y],
            compiler: self.compiler.clone(),
        }
    }
}
