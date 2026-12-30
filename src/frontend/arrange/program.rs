use iced::widget::canvas::{self, Action, Event, Frame};
use iced::{Rectangle, mouse};

use super::model::{ArrangeMsg, Pointer};
use super::state::{Arrange, Hit, Press};
use crate::domain::strand::CORNERS;
use crate::frontend::components::{Ink, Sheet};
use crate::frontend::theme::Palette;
use crate::frontend::ui::{EditBar, draw_edit_bar};

pub struct ArrangeCanvas<'a> {
    pub arrange: &'a Arrange,
    pub menu: bool,
}

pub struct EditBarCanvas<'a> {
    pub bar: EditBar,
    pub palette: &'a Palette,
}

fn emit(pointer: Pointer) -> Action<ArrangeMsg> {
    Action::publish(ArrangeMsg::Pointer(pointer)).and_capture()
}

fn share(pointer: Pointer) -> Action<ArrangeMsg> {
    Action::publish(ArrangeMsg::Pointer(pointer))
}

fn dragging(press: Option<&Press>) -> bool {
    press.is_some_and(|press| !matches!(press, Press::Empty))
}

impl canvas::Program<ArrangeMsg> for ArrangeCanvas<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<ArrangeMsg>> {
        let zoom = self.arrange.zoom;
        let at = cursor.position_in(bounds).map(|at| [at.x / zoom, at.y / zoom]);
        let arrange = self.arrange;
        let moved = matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
        let same = moved
            && arrange.press.is_none()
            && at.is_some_and(|at| arrange.hit(at) == arrange.hover.map(|(hit, _)| hit));
        let held = dragging(arrange.press.as_ref());
        let send = |pointer| if held { emit(pointer) } else { share(pointer) };
        if same {
            return held.then(Action::capture);
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) if self.menu => None,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let at = at?;
                Some(if arrange.grips(at) {
                    emit(Pointer::Press(at))
                } else {
                    share(Pointer::Press(at))
                })
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Some(send(Pointer::Move(at?))),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(send(at.map_or(Pointer::Leave, Pointer::Release)))
            }
            Event::Mouse(mouse::Event::CursorLeft) => Some(share(Pointer::Leave)),
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        Sheet::drawn(renderer, bounds.size(), Ink::Shapes, |pen| {
            super::draw::chrome(pen, self.arrange);
        })
    }

    fn mouse_interaction(
        &self,
        _state: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let arrange = self.arrange;
        match &arrange.press {
            Some(Press::Object { moved: true, .. } | Press::Button { moved: true, .. }) => {
                return mouse::Interaction::Grabbing;
            }
            Some(Press::Gem { corner, .. }) => return resizing(*corner),
            _ => {}
        }
        let Some(at) = cursor.position_in(bounds) else {
            return mouse::Interaction::default();
        };
        let at = [at.x / arrange.zoom, at.y / arrange.zoom];
        if self.menu || !arrange.grips(at) {
            return mouse::Interaction::default();
        }
        match arrange.hit(at) {
            Some(Hit::Gem(corner)) => resizing(corner),
            Some(Hit::Object(_)) => mouse::Interaction::Grab,
            Some(_) => mouse::Interaction::Pointer,
            None => mouse::Interaction::default(),
        }
    }
}

impl canvas::Program<ArrangeMsg> for EditBarCanvas<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        draw_edit_bar(&mut frame, &self.bar, self.palette);
        vec![frame.into_geometry()]
    }
}

fn resizing(corner: usize) -> mouse::Interaction {
    let [x, y] = CORNERS[corner];
    if x * y > 0.0 {
        mouse::Interaction::ResizingDiagonallyDown
    } else {
        mouse::Interaction::ResizingDiagonallyUp
    }
}
