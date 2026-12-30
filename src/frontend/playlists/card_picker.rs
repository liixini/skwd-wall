use iced::widget::{Column, column, container, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::app::Message;
use crate::frontend::theme::Palette;
use crate::frontend::ui::row;
use crate::i18n::{tr, tr_args};

use super::model::{CardPicker, CardPickerMsg};
use super::widgets::{field, hint_line, row_chip};

pub(super) struct Metrics {
    pub caption: f32,
    pub caption_alpha: f32,
    pub bar_gap: f32,
}

pub(super) const METRICS: Metrics = Metrics { caption: 12.0, caption_alpha: 0.6, bar_gap: 6.0 };
pub(super) const SELECTED_MARK: &str = "\u{2713} ";

pub(super) fn header<'a>(
    title: &'a str,
    name: &'a str,
    close: Message,
    scale: f32,
    palette: &'a Palette,
) -> Column<'a, Message> {
    column![
        row![
            text(title).size(13.0 * scale).color(palette.surface_text).width(Length::Fill),
            crate::frontend::ui::pl_chip("×", false, close, scale, palette),
        ]
        .align_y(Alignment::Center),
        text(name)
            .size(METRICS.caption * scale)
            .color(crate::frontend::ui::with_alpha(palette.surface_text, METRICS.caption_alpha)),
    ]
    .spacing(5.0 * scale)
}

pub fn card_picker_view<'a>(
    picker: &'a CardPicker,
    viewport: (f32, f32),
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let close = Message::CardPicker(CardPickerMsg::Close);
    let mut column =
        header(tr("playlists-card-add-title"), &picker.name, close.clone(), scale, palette);
    let mut curated = 0;
    for playlist in &picker.lists {
        if playlist.kind.is_smart() {
            continue;
        }
        curated += 1;
        let id = playlist.id;
        let member = picker.member_ids.contains(&id);
        let display = if playlist.name.is_empty() {
            tr("playlists-unnamed").to_owned()
        } else {
            playlist.name.clone()
        };
        let display = tr_args!("playlists-picker-entry", name => display, id => id.to_string());
        let label = if member { format!("{SELECTED_MARK}{display}") } else { display };
        column = column.push(row_chip(
            label,
            member,
            Message::CardPicker(CardPickerMsg::Toggle(id)),
            scale,
            palette,
        ));
    }
    let hint = if curated == 0 { tr("playlists-card-none") } else { tr("playlists-card-new") };
    column = column.push(hint_line(hint, scale, palette));
    column = column.push(
        row![
            field(
                &picker.new_buf,
                tr("playlists-new-name"),
                |text| Message::CardPicker(CardPickerMsg::NewInput(text)),
                Message::CardPicker(CardPickerMsg::NewSubmit),
                Length::Fill,
                scale,
                palette
            ),
            crate::frontend::ui::pl_chip(
                "＋",
                true,
                Message::CardPicker(CardPickerMsg::NewSubmit),
                scale,
                palette
            ),
        ]
        .spacing(6.0 * scale)
        .align_y(Alignment::Center),
    );
    framed(column, None, close, viewport, scale, palette)
}

pub(super) fn framed<'a>(
    column: Column<'a, Message>,
    scroll: Option<iced::widget::Id>,
    close: Message,
    viewport: (f32, f32),
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let panel_width = (viewport.0 * 0.32).clamp(260.0, 380.0);
    let list_height = (viewport.1 * 0.55).clamp(180.0, 420.0);
    let mut list = scrollable(column)
        .direction(crate::frontend::ui::spaced_vbar(METRICS.bar_gap * scale))
        .style(crate::frontend::ui::scroll_style(palette.primary));
    if let Some(id) = scroll {
        list = list.id(id);
    }
    let panel = container(list)
        .width(Length::Fixed(panel_width))
        .max_height(list_height)
        .padding(14.0 * scale)
        .style(move |_theme| crate::frontend::ui::panel_style(palette));
    let scrim = container(iced::widget::mouse_area(panel).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_theme| crate::frontend::ui::scrim_style(0.55));
    crate::frontend::ui::inert_backdrop(scrim, close)
}
