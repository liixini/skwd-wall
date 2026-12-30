use iced::widget::{Stack, canvas};
use iced::{Element, Length};

use super::draw::{Chrome, PARTS};
use super::program::{StudioCanvas, StudioControl};
use super::state::ColourStudio;
use crate::app::Message;
use crate::frontend::theme::Palette;

impl ColourStudio {
    pub fn view<'a>(&'a self, palette: &Palette, ui_scale: f32) -> Element<'a, Message> {
        let chrome = Chrome::new(palette);
        let last = PARTS.len() - 1;
        let layers = PARTS.iter().enumerate().map(|(index, part)| {
            let program =
                StudioCanvas { studio: self, chrome, ui_scale, part: *part, top: index == last };
            Element::from(canvas(program).width(Length::Fill).height(Length::Fill))
        });
        Stack::with_children(layers).width(Length::Fill).height(Length::Fill).into()
    }

    fn top<'a>(&'a self, palette: &Palette, ui_scale: f32) -> StudioCanvas<'a> {
        let part = PARTS[PARTS.len() - 1];
        StudioCanvas { studio: self, chrome: Chrome::new(palette), ui_scale, part, top: true }
    }

    pub fn controls(
        &self,
        palette: &Palette,
        ui_scale: f32,
        bounds: iced::Rectangle,
    ) -> Vec<StudioControl> {
        self.top(palette, ui_scale).controls(bounds)
    }

    #[cfg(test)]
    pub fn pointer(
        &self,
        palette: &Palette,
        ui_scale: f32,
        input: &mut super::program::Input,
        event: &iced::widget::canvas::Event,
        bounds: iced::Rectangle,
        at: iced::Point,
    ) -> Option<Message> {
        use iced::widget::canvas::Program;
        let cursor = iced::mouse::Cursor::Available(at);
        let action = self.top(palette, ui_scale).update(input, event, bounds, cursor)?;
        action.into_inner().0
    }
}
