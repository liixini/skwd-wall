use iced::widget::{Stack, canvas};
use iced::{Element, Length};

use super::draw::PARTS;
use super::program::StrandCanvas;
use super::state::Strand;
use crate::app::Message;
use crate::frontend::components::touch::Touched;

impl Strand {
    pub fn view(&self) -> Element<'_, Message> {
        let last = PARTS.len() - 1;
        let layers = PARTS.iter().enumerate().map(|(index, part)| {
            let program = StrandCanvas { strand: self, part: *part, top: index == last };
            Element::from(canvas(Touched::drags(program)).width(Length::Fill).height(Length::Fill))
        });
        Stack::with_children(layers).width(Length::Fill).height(Length::Fill).into()
    }

    #[cfg(test)]
    pub fn pointer(&self, event: &iced::widget::canvas::Event, at: iced::Point) -> Option<Message> {
        use iced::widget::canvas::Program;
        let program = StrandCanvas { strand: self, part: PARTS[PARTS.len() - 1], top: true };
        let bounds = iced::Rectangle::new(
            iced::Point::ORIGIN,
            iced::Size::new(self.output[0], self.output[1]),
        );
        let cursor = iced::mouse::Cursor::Available(at);
        program.update(&mut (), event, bounds, cursor)?.into_inner().0
    }
}
