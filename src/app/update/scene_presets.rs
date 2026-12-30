use iced::Task;
use serde_json::{Value, json};

use crate::app::helpers::modal::{Answer, Ask, Paragraph};
use crate::app::{App, Message, Pending};
use crate::domain::scene_properties::Pasted;
use crate::frontend::scene_properties::{
    PresetPanel, PresetView, ScenePropMsg, ShareForm, default_options, seed_value,
};
use crate::i18n::{tr, tr_args};
use crate::infrastructure::scene_properties as codec;
use wall_proto::{rpc, rpc_params};

const NAME_LIMIT: usize = 64;
const TOPIC: &str = "scene-props-preset-topic";
const OVERWRITE_TITLE: &str = "scene-props-preset-overwrite-title";
const OVERWRITE_BODY: &str = "scene-props-preset-overwrite-body";
const OVERWRITE: &str = "scene-props-preset-overwrite";
const CANCEL: &str = "scene-props-cancel";
const COPIED: &str = "scene-props-share-copied";

impl App {
    pub(in crate::app) fn request_scene_presets(&mut self, we_id: &str) {
        self.preset_call(rpc::WALL_WE_PRESETS, json!({ rpc_params::WE_ID: we_id }));
    }

    fn preset_call(&mut self, method: &str, mut params: Value) {
        let Some(panel) = self.panels.scene_properties.as_ref() else {
            return;
        };
        let we_id = panel.we_id.clone();
        params[rpc_params::WE_ID] = Value::from(we_id.clone());
        params[rpc_params::LOCALE] = Value::from(crate::i18n::active_tag());
        self.call_tracked(method, params, Pending::ScenePresets { we_id });
    }

    fn preset_write(&mut self, method: &str, mut params: Value) {
        let Some(panel) = self.panels.scene_properties.as_mut() else {
            return;
        };
        panel.preset = None;
        let we_id = panel.we_id.clone();
        let writes = panel.rows.iter().map(|row| row.name.clone()).collect();
        params[rpc_params::WE_ID] = Value::from(we_id.clone());
        params[rpc_params::LOCALE] = Value::from(crate::i18n::active_tag());
        let revision = panel.revision;
        self.call_tracked(method, params, Pending::SceneProperties { we_id, revision, writes });
        self.retick();
    }

    pub(in crate::app) fn on_scene_presets(
        &mut self,
        we_id: &str,
        presets: crate::domain::scene_properties::ScenePresets,
    ) {
        if let Some(panel) =
            self.panels.scene_properties.as_mut().filter(|panel| panel.we_id == we_id)
        {
            panel.presets = presets;
        }
        self.retick();
    }
}

fn open(app: &mut App, view: PresetView) -> Task<Message> {
    let Some(panel) = app.panels.scene_properties.as_mut() else {
        return Task::none();
    };
    if panel.preset.as_ref().map(PresetPanel::view) == Some(view) {
        panel.preset = None;
        app.retick();
        return Task::none();
    }
    panel.preset = Some(match view {
        PresetView::Save => PresetPanel::Save { name: String::new() },
        PresetView::Load => PresetPanel::Load,
        PresetView::Share => PresetPanel::Share { text: codec::share(&panel.rows), pasted: None },
        PresetView::Defaults => {
            PresetPanel::Defaults { options: default_options(&panel.rows), everywhere: true }
        }
    });
    app.retick();
    if view == PresetView::Save {
        return iced::widget::operation::focus(iced::widget::Id::new(
            crate::frontend::scene_properties::PRESET_NAME_FIELD,
        ));
    }
    Task::none()
}

fn save(app: &mut App, confirmed: bool) {
    let Some(panel) = app.panels.scene_properties.as_ref() else {
        return;
    };
    let Some(PresetPanel::Save { name }) = &panel.preset else {
        return;
    };
    let name = name.trim().to_owned();
    if name.is_empty() {
        return;
    }
    if !confirmed && panel.presets.local.contains(&name) {
        crate::app::helpers::modal::ask(
            app,
            Ask {
                topic: tr(TOPIC).to_owned(),
                title: tr_args!(OVERWRITE_TITLE, name => name.as_str()),
                text: vec![Paragraph::from(tr_args!(OVERWRITE_BODY, name => name.as_str()))],
                dismiss: Some(Answer::of(CANCEL, None)),
                alternative: None,
                confirm: Answer::of(
                    OVERWRITE,
                    Some(Message::SceneProps(ScenePropMsg::PresetOverwrite)),
                ),
            },
        );
        return;
    }
    if let Some(panel) = app.panels.scene_properties.as_mut() {
        panel.preset = None;
    }
    app.preset_call(rpc::WALL_SAVE_WE_PRESET, json!({ rpc_params::NAME: name }));
}

fn defaults(
    app: &mut App,
    change: impl FnOnce(&mut Vec<crate::frontend::scene_properties::DefaultOption>, &mut bool),
) {
    if let Some(PresetPanel::Defaults { options, everywhere }) =
        app.panels.scene_properties.as_mut().and_then(|panel| panel.preset.as_mut())
    {
        change(options, everywhere);
    }
    app.retick();
}

pub(super) fn update(app: &mut App, message: ScenePropMsg) -> Task<Message> {
    match message {
        ScenePropMsg::PresetOpen(view) => return open(app, view),
        ScenePropMsg::PresetClose => {
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.preset = None;
            }
            app.retick();
        }
        ScenePropMsg::PresetName(text) => {
            if let Some(PresetPanel::Save { name }) =
                app.panels.scene_properties.as_mut().and_then(|panel| panel.preset.as_mut())
            {
                *name = text.chars().take(NAME_LIMIT).collect();
            }
            app.retick();
        }
        ScenePropMsg::PresetSave => save(app, false),
        ScenePropMsg::PresetOverwrite => save(app, true),
        ScenePropMsg::PresetDelete(name) => {
            app.preset_call(rpc::WALL_DELETE_WE_PRESET, json!({ rpc_params::NAME: name }));
        }
        ScenePropMsg::PresetLoad(name) => {
            app.preset_write(rpc::WALL_LOAD_WE_PRESET, json!({ rpc_params::NAME: name }));
        }
        ScenePropMsg::WorkshopLoad(id) => {
            app.preset_write(rpc::WALL_LOAD_WE_PRESET, json!({ rpc_params::PRESET: id }));
        }
        ScenePropMsg::ShareCopy(form) => {
            let Some(PresetPanel::Share { text, .. }) =
                app.panels.scene_properties.as_ref().and_then(|panel| panel.preset.as_ref())
            else {
                return Task::none();
            };
            let copied = match form {
                ShareForm::Json => text.json.clone(),
                ShareForm::Base64 => text.base64.clone(),
            };
            app.show_toast(tr(COPIED));
            return iced::clipboard::write(copied);
        }
        ScenePropMsg::SharePaste => {
            return iced::clipboard::read()
                .map(|text| Message::SceneProps(ScenePropMsg::SharePasted(text)));
        }
        ScenePropMsg::SharePasted(text) => {
            if let Some(PresetPanel::Share { pasted, .. }) =
                app.panels.scene_properties.as_mut().and_then(|panel| panel.preset.as_mut())
            {
                *pasted = Some(codec::pasted(text));
            }
            app.retick();
        }
        ScenePropMsg::ShareApply => {
            let Some(PresetPanel::Share { pasted: Some(Pasted::Ready { text, .. }), .. }) =
                app.panels.scene_properties.as_ref().and_then(|panel| panel.preset.as_ref())
            else {
                return Task::none();
            };
            let Some(values) = codec::pasted_values(text) else {
                return Task::none();
            };
            app.preset_write(rpc::WALL_LOAD_WE_PRESET, json!({ rpc_params::VALUES: values }));
        }
        ScenePropMsg::DefaultToggle(idx) => defaults(app, |options, _| {
            if let Some(option) = options.get_mut(idx) {
                option.on = !option.on;
            }
        }),
        ScenePropMsg::DefaultRestore => defaults(app, |options, _| {
            for option in options {
                if let Some(shared) = paper_control::we_builtin::shared(option.key) {
                    option.value = seed_value(shared.seed);
                }
            }
        }),
        ScenePropMsg::DefaultScope(all) => defaults(app, |_, everywhere| *everywhere = all),
        ScenePropMsg::DefaultApply => {
            let Some(PresetPanel::Defaults { options, everywhere }) =
                app.panels.scene_properties.as_ref().and_then(|panel| panel.preset.as_ref())
            else {
                return Task::none();
            };
            let chosen: Vec<_> = options
                .iter()
                .filter(|option| option.on)
                .map(|option| (option.key, option.value.clone()))
                .collect();
            let everywhere = *everywhere;
            app.preset_write(
                rpc::WALL_SET_WE_DEFAULTS,
                json!({
                    rpc_params::VALUES: codec::encode_values(&chosen),
                    rpc_params::EVERYWHERE: everywhere,
                }),
            );
            if let Some(we_id) =
                app.panels.scene_properties.as_ref().map(|panel| panel.we_id.clone())
            {
                app.request_scene_presets(&we_id);
            }
        }
        _ => {}
    }
    Task::none()
}
