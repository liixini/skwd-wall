mod board;
mod controls;
mod core;
pub(in crate::app) mod desk;
mod displays;
mod effects;
pub(in crate::app) mod inventory;
pub(in crate::app) mod live;
pub(in crate::app) mod placement;
mod studio;
pub(in crate::app) use effects::move_button;
#[cfg(test)]
pub(in crate::app) use studio::spot_of;
pub(in crate::app) use studio::{edited, every_card, open_at, opened_cards, preview_size};

pub(in crate::app::update) use core::SAVE_ERROR;
pub(in crate::app) use core::sync;
use core::{
    CSV_SEPARATOR, STEP_BUTTON, STEP_DENSITY, STEP_MOVE, STEP_ORDER, STEP_RESET, STEP_SIZE,
    STEP_STYLE, apply_rect, changed, document, restore, search_rect, set_frame,
};
pub(in crate::app) use core::{
    animating, area_rect, browsing, follow, key, picker_rect, record, saved, snapshot, tick,
};

pub(in crate::app) fn update(
    app: &mut crate::app::App,
    message: crate::frontend::arrange::ArrangeMsg,
) -> iced::Task<crate::app::Message> {
    if inventory::defer(app, &message) { iced::Task::none() } else { core::dispatch(app, message) }
}
