use iced::Task;
use serde_json::json;

use crate::app::state::CardTextEdit;

use super::super::{App, Message, Pending, card_text_input_id};

pub(crate) fn begin_card_text(app: &mut App) -> Task<Message> {
    let Some(key) = app.flipped_pin_key().map(str::to_owned) else {
        return Task::none();
    };
    let saved = app.scene.card_text(&key).unwrap_or_default().to_owned();
    app.scene.set_text_editing(Some(&key));
    app.panels.card_text = Some(CardTextEdit { key, input: saved.clone(), saved });
    app.retick();
    iced::widget::operation::focus(card_text_input_id())
}

pub(crate) fn save_card_text(app: &mut App) {
    let Some(edit) = drop_card_text(app) else { return };
    let stored = wall_proto::transitions::stored_text(&edit.input);
    if stored.as_deref().unwrap_or_default() == edit.saved {
        return;
    }
    app.scene.set_card_text(&edit.key, stored);
    app.call_tracked(
        wall_proto::rpc::TRANSITION_TEXT,
        json!(wall_proto::transitions::TextRequest { key: edit.key, text: edit.input }),
        Pending::TransitionText,
    );
}

pub(crate) fn drop_card_text(app: &mut App) -> Option<CardTextEdit> {
    let edit = app.panels.card_text.take()?;
    app.scene.set_text_editing(None);
    app.retick();
    Some(edit)
}
