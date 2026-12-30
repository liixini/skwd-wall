use std::cell::Cell;
use std::rc::Rc;

use iced::advanced::text::{Renderer as TextRenderer, Wrapping};
use iced::widget::{Space, Stack, container, responsive, stack, text};
use iced::{Color, Element, Font, Length, Padding};

use super::cloud::TagIntent as Message;
use super::header::INPUT_FONT;
use crate::frontend::ui::cached_line_width;

const CURSOR_ROOM: f32 = 5.0;

#[derive(Debug, Clone, Copy)]
pub struct GhostRoom {
    width: f32,
    size: f32,
}

impl GhostRoom {
    pub fn new(width: f32, size: f32) -> Self {
        Self { width, size }
    }

    pub fn fits(self, ghost: &str) -> bool {
        cached_line_width(ghost, self.size, INPUT_FONT) + CURSOR_ROOM <= self.width
    }
}

pub type SeenRoom = Rc<Cell<Option<GhostRoom>>>;

pub(super) struct Ghost {
    pub text: String,
    pub size: f32,
    pub inset: f32,
    pub color: Color,
    pub seen: SeenRoom,
}

pub(super) fn over_ghost<'a, Renderer>(
    input: Element<'a, Message, iced::Theme, Renderer>,
    ghost: Ghost,
) -> Stack<'a, Message, iced::Theme, Renderer>
where
    Renderer: TextRenderer<Font = Font> + 'a,
{
    let Ghost { text: shown, size, inset, color, seen } = ghost;
    let under = responsive(move |space| {
        let room = GhostRoom::new(space.width, size);
        seen.set(Some(room));
        if !room.fits(&shown) {
            return Space::new().into();
        }
        let line =
            text(shown.clone()).font(INPUT_FONT).size(size).color(color).wrapping(Wrapping::None);
        container(line).center_y(Length::Fill).into()
    });
    let inset = Padding { left: inset, right: inset, ..Padding::ZERO };
    stack![input].push_under(container(under).padding(inset)).width(Length::Fill)
}
