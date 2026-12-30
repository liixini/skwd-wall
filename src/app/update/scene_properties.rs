use iced::Task;
use serde_json::json;

use crate::app::helpers::modal::{Answer, Ask, Paragraph};
use crate::app::overlay::Overlay;
use crate::app::{App, Message, Pending};
use crate::domain::scene_properties::{
    ScenePropertyKind, ScenePropertyValue, ShortcutKind, parse_number, parse_vector,
};
use crate::frontend::scene_properties::{
    NUMBER_FIELD, ScenePropMsg, SceneProperties, ShortcutDraft, ShortcutStep, shortcut_caption,
};
use crate::infrastructure::file_picker::{self, FilePicker, Filter};

const TEXTURE_PICKER_TITLE: &str = "scene-props-texture-pick";
const TEXTURE_FILTER: &str = "scene-props-texture-filter";
const SHORTCUT_FILE_TITLE: &str = "scene-props-shortcut-pick-file";
const SHORTCUT_FOLDER_TITLE: &str = "scene-props-shortcut-pick-folder";
const PICK_FAILED: &str = "scene-props-pick-failed";
const SHORTCUT_TOPIC: &str = "scene-props-shortcut-topic";
const SHORTCUT_CONFIRM: &str = "scene-props-shortcut-confirm";
const SHORTCUT_ALLOW: &str = "scene-props-shortcut-allow";
const SHORTCUT_ARGUMENTS: &str = "scene-props-shortcut-arguments-line";
const SECURITY_LEAD: &str = "scene-props-shortcut-security-lead";
const SECURITY_NOTICE: &str = "scene-props-shortcut-security";
const LINK_TOPIC: &str = "scene-props-link-topic";
const LINK_TITLE: &str = "scene-props-link-title";
const LINK_BODY: &str = "scene-props-link-body";
const LINK_WARNING_LEAD: &str = "scene-props-link-warning-lead";
const LINK_WARNING: &str = "scene-props-link-warning";
const LINK_OPEN: &str = "scene-props-link-open";
const LINK_FAILED: &str = "scene-props-link-failed";
const CANCEL: &str = "scene-props-cancel";
const PATTERN_PREFIX: &str = "*.";

impl App {
    pub(in crate::app) fn open_scene_properties(&mut self) {
        let Some((we_id, title)) = self.focused_scene() else {
            return;
        };
        self.panels.scene_properties = Some(SceneProperties::opening(&we_id, &title));
        self.request_scene_properties(&we_id);
        self.retick();
    }

    fn focused_scene(&self) -> Option<(String, String)> {
        let index = self.scene.flipped().unwrap_or_else(|| self.acting());
        let selected = *self.library_session.filtered.get(index)?;
        let item = self.library_session.library.catalog().items.get(selected as usize)?;
        if item.effective_kind() != crate::domain::library::catalog::WallpaperKind::We
            || item.we_id.is_empty()
        {
            return None;
        }
        Some((item.we_id.clone(), item.name.clone()))
    }

    fn request_scene_properties(&mut self, we_id: &str) {
        self.call_tracked(
            wall_proto::rpc::WALL_WE_PROPERTIES,
            json!({ "we_id": we_id, wall_proto::rpc_params::LOCALE: crate::i18n::active_tag() }),
            Pending::SceneProperties { we_id: we_id.to_string(), revision: 0, writes: Vec::new() },
        );
    }

    fn write_scene_property(&mut self, name: &str, value: ScenePropertyValue) {
        let Some(panel) = self.panels.scene_properties.as_mut() else {
            return;
        };
        let we_id = panel.we_id.clone();
        let encoded = crate::infrastructure::scene_properties::encode(&value);
        panel.set_local(name, value);
        let revision = panel.revision;
        self.call_tracked(
            wall_proto::rpc::WALL_SET_WE_PROPERTY,
            json!({
                "we_id": we_id,
                "name": name,
                "value": encoded,
                wall_proto::rpc_params::LOCALE: crate::i18n::active_tag(),
            }),
            Pending::SceneProperties { we_id, revision, writes: vec![name.to_string()] },
        );
        self.retick();
    }

    fn write_scene_fps(&mut self, fps: Option<u32>) {
        let Some(panel) = self.panels.scene_properties.as_mut() else {
            return;
        };
        panel.set_fps_local(fps);
        let we_id = panel.we_id.clone();
        let revision = panel.revision;
        let fps = panel.fps;
        self.call_tracked(
            wall_proto::rpc::WALL_SET_WE_PROPERTY,
            json!({ "we_id": we_id, "fps": fps, wall_proto::rpc_params::LOCALE: crate::i18n::active_tag() }),
            Pending::SceneProperties { we_id, revision, writes: Vec::new() },
        );
        self.retick();
    }

    pub(in crate::app) fn on_scene_properties(
        &mut self,
        result: crate::contracts::daemon::ScenePropertiesResult,
        revision: u64,
        writes: &[String],
    ) {
        let first = self
            .panels
            .scene_properties
            .as_ref()
            .is_some_and(|panel| panel.loading && panel.we_id == result.we_id);
        if let Some(panel) = self.panels.scene_properties.as_mut() {
            panel.accept_fps(&result.we_id, revision, result.fps, result.global_fps);
            panel.accept(&result.we_id, revision, writes, result.rows);
        }
        if first {
            self.request_scene_presets(&result.we_id);
        }
        self.retick();
    }

    pub(in crate::app) fn on_scene_properties_error(&mut self, error: &str) {
        if let Some(panel) = self.panels.scene_properties.as_mut() {
            panel.fail(error);
        }
        self.retick();
    }
}

pub(in crate::app) fn cancel_number(app: &mut App) -> bool {
    let Some(panel) = app.panels.scene_properties.as_mut() else {
        return false;
    };
    let editing = panel.draft.take().is_some() || panel.shortcut.take().is_some();
    if editing {
        app.retick();
    }
    editing
}

fn commit_draft(app: &mut App) {
    let Some(panel) = app.panels.scene_properties.as_mut() else {
        return;
    };
    let Some((name, text)) = panel.draft.take() else {
        return;
    };
    let Some(row) = panel.row(&name) else {
        return;
    };
    let value = match row.kind {
        ScenePropertyKind::Range => {
            parse_number(&text).map(|typed| ScenePropertyValue::Number(row.clamp(typed)))
        }
        ScenePropertyKind::TextInput => Some(ScenePropertyValue::Text(text)),
        _ => None,
    };
    match value.filter(|value| *value != row.value) {
        Some(value) => app.write_scene_property(&name, value),
        None => app.retick(),
    }
}

fn blurs(message: &ScenePropMsg) -> bool {
    !matches!(
        message,
        ScenePropMsg::FieldInput(..)
            | ScenePropMsg::FieldCommit
            | ScenePropMsg::TextureChosen(..)
            | ScenePropMsg::ShortcutPathChosen(_)
            | ScenePropMsg::LinkOpened(_)
            | ScenePropMsg::PresetName(_)
            | ScenePropMsg::SharePasted(_)
    )
}

fn texture_picker(app: &mut App, name: String) -> Task<Message> {
    let start = app
        .panels
        .scene_properties
        .as_ref()
        .and_then(|panel| panel.row(&name))
        .map(|row| std::path::PathBuf::from(row.value.text()))
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf));
    let title = crate::i18n::tr(TEXTURE_PICKER_TITLE);
    let filter = crate::i18n::tr(TEXTURE_FILTER);
    super::settings::pick_file(app, move || {
        let patterns: Vec<String> =
            paper_control::STILL_EXTS.iter().map(|ext| format!("{PATTERN_PREFIX}{ext}")).collect();
        let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let result = file_picker::choose(&FilePicker {
            title,
            directory: false,
            filters: &[Filter { name: filter, patterns: &patterns }],
            start: start.as_deref(),
        });
        Message::SceneProps(ScenePropMsg::TextureChosen(name, result))
    })
}

fn shortcut_picker(app: &mut App) -> Task<Message> {
    let Some(draft) =
        app.panels.scene_properties.as_ref().and_then(|panel| panel.shortcut.as_ref())
    else {
        return Task::none();
    };
    let directory = draft.kind == Some(ShortcutKind::Directory);
    let title =
        crate::i18n::tr(if directory { SHORTCUT_FOLDER_TITLE } else { SHORTCUT_FILE_TITLE });
    let start = std::path::PathBuf::from(&draft.path);
    super::settings::pick_file(app, move || {
        let start = if start.is_dir() { Some(start) } else { start.parent().map(Into::into) };
        let result = file_picker::choose(&FilePicker {
            title,
            directory,
            filters: &[],
            start: start.as_deref(),
        });
        Message::SceneProps(ScenePropMsg::ShortcutPathChosen(result))
    })
}

fn picked(
    app: &mut App,
    result: Result<Option<std::path::PathBuf>, String>,
) -> (Option<String>, Task<Message>) {
    let library = super::settings::library_after_choice(&result);
    let restored = super::settings::finish_file_pick(app, library);
    match result {
        Ok(path) => (path.map(|path| path.to_string_lossy().into_owned()), restored),
        Err(error) => {
            app.show_toast(crate::i18n::tr_args!(PICK_FAILED, error => error));
            (None, restored)
        }
    }
}

fn ask_shortcut(app: &mut App, step: ShortcutStep) {
    let Some(draft) = app.panels.scene_properties.as_ref().and_then(|panel| panel.shortcut.clone())
    else {
        return;
    };
    let Some(shortcut) = draft.shortcut() else {
        if step == ShortcutStep::Apply {
            app.write_scene_property(&draft.name, ScenePropertyValue::Absent);
            close_shortcut(app);
        }
        return;
    };
    let mut text = vec![Paragraph {
        lead: format!("{}:", shortcut_caption(shortcut.kind)),
        body: shortcut.path.clone(),
    }];
    if !shortcut.arguments.is_empty() {
        text.push(Paragraph {
            lead: crate::i18n::tr(SHORTCUT_ARGUMENTS).to_owned(),
            body: shortcut.arguments.clone(),
        });
    }
    text.push(Paragraph {
        lead: crate::i18n::tr(SECURITY_LEAD).to_owned(),
        body: crate::i18n::tr(SECURITY_NOTICE).to_owned(),
    });
    crate::app::helpers::modal::ask(
        app,
        Ask {
            topic: crate::i18n::tr(SHORTCUT_TOPIC).to_owned(),
            title: crate::i18n::tr(SHORTCUT_CONFIRM).to_owned(),
            text,
            dismiss: Some(Answer::of(CANCEL, None)),
            alternative: None,
            confirm: Answer::of(
                SHORTCUT_ALLOW,
                Some(Message::SceneProps(ScenePropMsg::ShortcutAllowed(step))),
            ),
        },
    );
}

fn run_shortcut(app: &mut App, step: ShortcutStep) {
    let Some(draft) = app.panels.scene_properties.as_ref().and_then(|panel| panel.shortcut.clone())
    else {
        return;
    };
    let Some(shortcut) = draft.shortcut() else {
        return;
    };
    match step {
        ShortcutStep::Apply => {
            app.write_scene_property(&draft.name, ScenePropertyValue::Shortcut(shortcut));
            close_shortcut(app);
        }
        ShortcutStep::Test => {
            let wire = crate::infrastructure::scene_properties::wire_shortcut(&shortcut);
            app.send(
                wall_proto::rpc::WALL_TEST_WE_SHORTCUT,
                json!({ wall_proto::rpc_params::VALUE: wire }),
            );
        }
    }
}

fn close_shortcut(app: &mut App) {
    if let Some(panel) = app.panels.scene_properties.as_mut() {
        panel.shortcut = None;
    }
    app.retick();
}

fn edit_shortcut(app: &mut App, edit: impl FnOnce(&mut ShortcutDraft)) {
    if let Some(draft) =
        app.panels.scene_properties.as_mut().and_then(|panel| panel.shortcut.as_mut())
    {
        edit(draft);
    }
    app.retick();
}

fn bounded(text: &str) -> String {
    text.chars().take(wall_proto::MAX_SHORTCUT_TEXT).collect()
}

fn ask_link(app: &mut App, url: String) {
    crate::app::helpers::modal::ask(
        app,
        Ask {
            topic: crate::i18n::tr(LINK_TOPIC).to_owned(),
            title: crate::i18n::tr(LINK_TITLE).to_owned(),
            text: vec![
                Paragraph { lead: crate::i18n::tr(LINK_BODY).to_owned(), body: url.clone() },
                Paragraph {
                    lead: crate::i18n::tr(LINK_WARNING_LEAD).to_owned(),
                    body: crate::i18n::tr(LINK_WARNING).to_owned(),
                },
            ],
            dismiss: Some(Answer::of(CANCEL, None)),
            alternative: None,
            confirm: Answer::of(
                LINK_OPEN,
                Some(Message::SceneProps(ScenePropMsg::LinkAllowed(url))),
            ),
        },
    );
}

#[expect(clippy::too_many_lines, reason = "scene properties message reducer")]
pub(super) fn update(app: &mut App, message: ScenePropMsg) -> Task<Message> {
    if blurs(&message) {
        commit_draft(app);
    }
    match message {
        message @ (ScenePropMsg::PresetOpen(_)
        | ScenePropMsg::PresetClose
        | ScenePropMsg::PresetName(_)
        | ScenePropMsg::PresetSave
        | ScenePropMsg::PresetOverwrite
        | ScenePropMsg::PresetLoad(_)
        | ScenePropMsg::PresetDelete(_)
        | ScenePropMsg::WorkshopLoad(_)
        | ScenePropMsg::ShareCopy(_)
        | ScenePropMsg::SharePaste
        | ScenePropMsg::SharePasted(_)
        | ScenePropMsg::ShareApply
        | ScenePropMsg::DefaultToggle(_)
        | ScenePropMsg::DefaultRestore
        | ScenePropMsg::DefaultScope(_)
        | ScenePropMsg::DefaultApply) => return super::scene_presets::update(app, message),
        ScenePropMsg::EditNumber(name) => {
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.edit_number(&name);
            }
            app.retick();
            return iced::widget::operation::focus(iced::widget::Id::new(NUMBER_FIELD));
        }
        ScenePropMsg::FieldInput(name, text) => {
            let elsewhere = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.draft.as_ref())
                .is_some_and(|(editing, _)| *editing != name);
            if elsewhere {
                commit_draft(app);
            }
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.type_into(&name, text);
            }
            app.retick();
        }
        ScenePropMsg::FieldCommit => commit_draft(app),
        ScenePropMsg::PickTexture(name) => return texture_picker(app, name),
        ScenePropMsg::TextureChosen(name, result) => {
            let (path, restored) = picked(app, result);
            if let Some(path) = path {
                app.write_scene_property(&name, ScenePropertyValue::Text(path));
            }
            return restored;
        }
        ScenePropMsg::RevealTexture(name) => {
            let Some(path) = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.row(&name))
                .map(|row| std::path::PathBuf::from(row.value.text()))
                .filter(|path| path.is_absolute())
            else {
                return Task::none();
            };
            return super::picker::reveal_path(path);
        }
        ScenePropMsg::ClearFile(name) => {
            app.write_scene_property(&name, ScenePropertyValue::Absent);
        }
        ScenePropMsg::EditShortcut(name) => {
            if let Some(panel) = app.panels.scene_properties.as_mut()
                && let Some(current) = panel.row(&name).map(|row| row.value.shortcut().cloned())
            {
                panel.shortcut = Some(ShortcutDraft::of(&name, current.as_ref()));
            }
            app.retick();
        }
        ScenePropMsg::ShortcutKind(kind) => edit_shortcut(app, |draft| draft.choose(kind)),
        ScenePropMsg::ShortcutPath(text) => edit_shortcut(app, |draft| draft.path = bounded(&text)),
        ScenePropMsg::ShortcutArguments(text) => {
            edit_shortcut(app, |draft| draft.arguments = bounded(&text));
        }
        ScenePropMsg::PickShortcutPath => return shortcut_picker(app),
        ScenePropMsg::ShortcutPathChosen(result) => {
            let (path, restored) = picked(app, result);
            if let Some(path) = path {
                edit_shortcut(app, |draft| draft.path = bounded(&path));
            }
            return restored;
        }
        ScenePropMsg::ShortcutConfirm(step) => ask_shortcut(app, step),
        ScenePropMsg::ShortcutAllowed(step) => run_shortcut(app, step),
        ScenePropMsg::ShortcutClear => {
            if let Some(name) = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.shortcut.as_ref())
                .map(|draft| draft.name.clone())
            {
                app.write_scene_property(&name, ScenePropertyValue::Absent);
            }
            close_shortcut(app);
        }
        ScenePropMsg::ShortcutCancel => close_shortcut(app),
        ScenePropMsg::OpenLink(url) => ask_link(app, url),
        ScenePropMsg::LinkAllowed(url) => {
            return super::blocking(move |mut sender| {
                let opened = crate::infrastructure::browser::open_link(&url);
                let _ = sender.try_send(Message::SceneProps(ScenePropMsg::LinkOpened(opened)));
            });
        }
        ScenePropMsg::LinkOpened(result) => {
            if let Err(error) = result {
                app.show_toast(crate::i18n::tr_args!(LINK_FAILED, error => error));
            }
        }
        ScenePropMsg::ToggleGroup(name) => {
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.toggle_group(&name);
            }
            app.retick();
        }
        ScenePropMsg::Close => app.close_overlay(Overlay::SceneProperties),
        ScenePropMsg::Toggle(name) => {
            let Some(current) = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.row(&name).map(|row| row.value.flag()))
            else {
                return Task::none();
            };
            app.write_scene_property(&name, ScenePropertyValue::Flag(!current));
        }
        ScenePropMsg::Choose(name, idx) => {
            let Some(value) = app.panels.scene_properties.as_ref().and_then(|panel| {
                panel.row(&name)?.choices.get(idx).map(|choice| choice.value.clone())
            }) else {
                return Task::none();
            };
            app.write_scene_property(&name, value);
        }
        ScenePropMsg::Slide(name, value) => {
            if let Some(panel) = app.panels.scene_properties.as_mut()
                && let Some(snapped) = panel.row(&name).map(|row| row.snap(value))
            {
                panel.set_local(&name, ScenePropertyValue::Number(snapped));
            }
            app.retick();
        }
        ScenePropMsg::Commit(name) => {
            let Some(value) = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.row(&name).map(|row| row.value.clone()))
            else {
                return Task::none();
            };
            app.write_scene_property(&name, value);
        }
        ScenePropMsg::ColourSlide(name, channel, value) => {
            if let Some(panel) = app.panels.scene_properties.as_mut()
                && let Some(mut colour) = panel.row(&name).and_then(|row| row.value.colour())
                && let Some(component) = colour.get_mut(channel)
                && value.is_finite()
            {
                *component = value.clamp(0.0, 1.0) as f32;
                panel.set_local(&name, ScenePropertyValue::Vector(colour.to_vec()));
            }
            app.retick();
        }
        ScenePropMsg::ColourInput(name, text) => {
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.set_colour_draft(&name, &text);
            }
            app.retick();
        }
        ScenePropMsg::ColourCommit(name) => {
            let Some(text) = app
                .panels
                .scene_properties
                .as_ref()
                .and_then(|panel| panel.colour_draft(&name).map(str::to_string))
            else {
                return Task::none();
            };
            let Some(parts) = parse_vector(&text).filter(|parts| parts.len() == 3) else {
                return Task::none();
            };
            let parts = parts.into_iter().map(|part| part.clamp(0.0, 1.0)).collect();
            app.write_scene_property(&name, ScenePropertyValue::Vector(parts));
        }
        ScenePropMsg::Fps(fps) => app.write_scene_fps(fps),
        ScenePropMsg::FpsSlide(fps) => {
            if let Some(panel) = app.panels.scene_properties.as_mut() {
                panel.set_fps_local(Some(fps));
            }
            app.retick();
        }
        ScenePropMsg::FpsCommit => {
            if let Some(panel) = app.panels.scene_properties.as_ref() {
                app.write_scene_fps(panel.fps);
            }
        }
        ScenePropMsg::Reset => {
            let Some(panel) = app.panels.scene_properties.as_mut() else {
                return Task::none();
            };
            panel.reset_local();
            let we_id = panel.we_id.clone();
            let revision = panel.revision;
            let writes = panel.rows.iter().map(|row| row.name.clone()).collect();
            app.call_tracked(
                wall_proto::rpc::WALL_SET_WE_PROPERTY,
                json!({
                    "we_id": we_id,
                    "reset": true,
                    wall_proto::rpc_params::LOCALE: crate::i18n::active_tag(),
                }),
                Pending::SceneProperties { we_id, revision, writes },
            );
            app.retick();
        }
    }
    Task::none()
}
