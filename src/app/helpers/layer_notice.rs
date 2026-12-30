use serde_json::json;
use skwd_config::keys::paper::WALLPAPER_LAYER;

use crate::app::helpers::modal::{Answer, Ask, Paragraph};
use crate::app::{App, Message};
use crate::frontend::settings::SettingsMsg;
use crate::i18n::tr;

pub(crate) const ASKED: &str = "notices.backgroundLayerAsked";
const OLD_DEFAULT: &str = "bottom";
const TOPIC: &str = "layer-notice-topic";
const TITLE: &str = "layer-notice-title";
const WHY: &str = "layer-notice-why";
const TEXT: &str = "layer-notice-text";
const SAVED: &str = "layer-notice-saved";
const KEEP: &str = "layer-notice-keep";
const SWITCH: &str = "layer-notice-switch";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Keep,
    Switch,
}

pub(crate) fn ask(app: &mut App) {
    if app.runtime_state.stashed || app.runtime_state.layer_asking || !due(app) {
        return;
    }
    app.runtime_state.layer_asking = true;
    log::info!("layer: config still holds the old Bottom default, asking once");
    let answer = |key, reply| Answer::of(key, Some(Message::LayerNotice(reply)));
    crate::app::helpers::modal::ask(
        app,
        Ask {
            topic: tr(TOPIC).to_owned(),
            title: tr(TITLE).to_owned(),
            text: vec![
                Paragraph { lead: tr(WHY).to_owned(), body: tr(TEXT).to_owned() },
                tr(SAVED).to_owned().into(),
            ],
            dismiss: Some(answer(KEEP, Reply::Keep)),
            alternative: None,
            confirm: answer(SWITCH, Reply::Switch),
        },
    );
}

fn due(app: &App) -> bool {
    app.config.str_path(WALLPAPER_LAYER) == OLD_DEFAULT
        && !skwd_config::bool_at(app.config.state.root(), ASKED, false)
}

pub(crate) fn answered(app: &mut App, reply: Reply) -> Option<Message> {
    app.runtime_state.layer_asking = false;
    app.config.save_state(ASKED, json!(true));
    log::info!("layer: answered {reply:?}");
    let default = skwd_config::schema::text_default(WALLPAPER_LAYER)?;
    (reply == Reply::Switch).then(|| {
        Message::Settings(SettingsMsg::Pick(WALLPAPER_LAYER.to_owned(), default.to_owned()))
    })
}
