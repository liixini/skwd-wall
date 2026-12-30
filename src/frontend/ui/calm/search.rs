use iced::widget::{container, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::frontend::theme::Palette;
use crate::frontend::ui::probe::Pressable;
use crate::frontend::ui::{
    UI_FONT, box_style, folio_action, label, legible_type_scale, logical_padding, row, start,
};

use super::tint::tint;

const SEARCH_GLYPH: &str = "⌕";
const CLEAR_GLYPH: &str = "×";

struct FieldMetrics {
    height: f32,
    pad_start: f32,
    pad_end: f32,
    gap: f32,
    glyph: f32,
    input: f32,
    clear: f32,
    clear_scale: f32,
    rule: f32,
    fill: f32,
    placeholder: f32,
}

const FIELD: FieldMetrics = FieldMetrics {
    height: 32.0,
    pad_start: 8.0,
    pad_end: 4.0,
    gap: 7.0,
    glyph: 15.0,
    input: 12.0,
    clear: 24.0,
    clear_scale: 0.8,
    rule: 0.28,
    fill: 0.58,
    placeholder: 0.48,
};

pub struct SearchSpec<'a, Message, Input> {
    pub query: &'a str,
    pub placeholder: &'a str,
    pub id: iced::widget::Id,
    pub input: Input,
    pub submit: Option<Message>,
    pub clear: Message,
    pub scale: f32,
    pub palette: &'a Palette,
}

pub fn search_field<'a, Message, Input>(
    spec: SearchSpec<'a, Message, Input>,
) -> Element<'a, Message>
where
    Message: Clone + Pressable + 'a,
    Input: Fn(String) -> Message + 'a,
{
    let SearchSpec { query, placeholder, id, input, submit, clear, scale, palette } = spec;
    let (ink, accent) = (palette.surface_text, palette.primary);
    let fill = crate::frontend::components::with_alpha(Color::BLACK, FIELD.fill);
    let edge = tint(palette.background, ink, FIELD.rule);
    let hint = tint(palette.background, ink, FIELD.placeholder);
    let mut field = text_input(placeholder, query)
        .id(id)
        .font(UI_FONT)
        .on_input(input)
        .size(FIELD.input * legible_type_scale(scale))
        .padding(0.0)
        .align_x(start())
        .width(Length::Fill)
        .style(move |_, _| {
            let mut style = crate::frontend::ui::workbench_input_style(ink, accent);
            style.background = Color::TRANSPARENT.into();
            style.border.width = 0.0;
            style.placeholder = hint;
            style
        });
    if let Some(submit) = submit {
        field = field.on_submit(submit);
    }
    let clear = folio_action(
        CLEAR_GLYPH,
        false,
        Some(clear),
        Length::Fixed(FIELD.clear * scale),
        scale * FIELD.clear_scale,
        palette,
    );
    let line = row![label(SEARCH_GLYPH, FIELD.glyph, scale, accent), field, clear]
        .spacing(FIELD.gap * scale)
        .align_y(Alignment::Center);
    container(line)
        .padding(logical_padding(0.0, FIELD.pad_end * scale, 0.0, FIELD.pad_start * scale))
        .height(Length::Fixed(FIELD.height * scale))
        .center_y(Length::Fixed(FIELD.height * scale))
        .width(Length::Fill)
        .style(move |_| box_style(fill, edge))
        .into()
}
