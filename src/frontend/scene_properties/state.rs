use std::path::PathBuf;

use crate::domain::scene_properties::{
    Pasted, ScenePresets, SceneProperty, ScenePropertyKind, ScenePropertyValue, SceneShortcut,
    ShareText, ShortcutKind, slider_text, visible,
};

pub const NUMBER_FIELD: &str = "scene-props-number";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutStep {
    Apply,
    Test,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScenePropMsg {
    Toggle(String),
    Slide(String, f64),
    Commit(String),
    Choose(String, usize),
    EditNumber(String),
    FieldInput(String, String),
    FieldCommit,
    PickTexture(String),
    TextureChosen(String, Result<Option<PathBuf>, String>),
    RevealTexture(String),
    ClearFile(String),
    EditShortcut(String),
    ShortcutKind(ShortcutKind),
    ShortcutPath(String),
    ShortcutArguments(String),
    PickShortcutPath,
    ShortcutPathChosen(Result<Option<PathBuf>, String>),
    ShortcutConfirm(ShortcutStep),
    ShortcutAllowed(ShortcutStep),
    ShortcutClear,
    ShortcutCancel,
    OpenLink(String),
    LinkAllowed(String),
    LinkOpened(Result<(), String>),
    ToggleGroup(String),
    ColourInput(String, String),
    ColourSlide(String, usize, f64),
    ColourCommit(String),
    Fps(Option<u32>),
    FpsSlide(u32),
    FpsCommit,
    Reset,
    Close,
    PresetOpen(PresetView),
    PresetClose,
    PresetName(String),
    PresetSave,
    PresetOverwrite,
    PresetLoad(String),
    PresetDelete(String),
    WorkshopLoad(String),
    ShareCopy(ShareForm),
    SharePaste,
    SharePasted(Option<String>),
    ShareApply,
    DefaultToggle(usize),
    DefaultRestore,
    DefaultScope(bool),
    DefaultApply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetView {
    Save,
    Load,
    Share,
    Defaults,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareForm {
    Json,
    Base64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultOption {
    pub key: &'static str,
    pub value: ScenePropertyValue,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PresetPanel {
    Save { name: String },
    Load,
    Share { text: ShareText, pasted: Option<Pasted> },
    Defaults { options: Vec<DefaultOption>, everywhere: bool },
}

impl PresetPanel {
    #[must_use]
    pub fn view(&self) -> PresetView {
        match self {
            Self::Save { .. } => PresetView::Save,
            Self::Load => PresetView::Load,
            Self::Share { .. } => PresetView::Share,
            Self::Defaults { .. } => PresetView::Defaults,
        }
    }
}

#[must_use]
pub fn default_options(rows: &[SceneProperty]) -> Vec<DefaultOption> {
    paper_control::we_builtin::SHARED
        .iter()
        .filter_map(|shared| {
            let row = rows.iter().find(|row| row.name == shared.key)?;
            Some(DefaultOption { key: shared.key, value: row.value.clone(), on: shared.on })
        })
        .collect()
}

#[must_use]
pub fn seed_value(seed: paper_control::we_builtin::Seed) -> ScenePropertyValue {
    match seed {
        paper_control::we_builtin::Seed::Number(number) => {
            ScenePropertyValue::Number(number as f64)
        }
        paper_control::we_builtin::Seed::Flag(flag) => ScenePropertyValue::Flag(flag),
        paper_control::we_builtin::Seed::Text(text) => ScenePropertyValue::Text(text.to_owned()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutDraft {
    pub name: String,
    pub kind: Option<ShortcutKind>,
    pub path: String,
    pub arguments: String,
}

impl ShortcutDraft {
    #[must_use]
    pub fn of(name: &str, current: Option<&SceneShortcut>) -> Self {
        Self {
            name: name.to_owned(),
            kind: current.map(|shortcut| shortcut.kind),
            path: current.map(|shortcut| shortcut.path.clone()).unwrap_or_default(),
            arguments: current.map(|shortcut| shortcut.arguments.clone()).unwrap_or_default(),
        }
    }

    pub fn choose(&mut self, kind: ShortcutKind) {
        if self.kind != Some(kind) {
            self.kind = Some(kind);
            self.path.clear();
            self.arguments.clear();
        }
    }

    #[must_use]
    pub fn shortcut(&self) -> Option<SceneShortcut> {
        let kind = self.kind?;
        let path = self.path.trim();
        (!path.is_empty()).then(|| SceneShortcut {
            kind,
            path: path.to_owned(),
            arguments: if kind == ShortcutKind::File {
                self.arguments.clone()
            } else {
                String::new()
            },
        })
    }
}

#[cfg_attr(test, derive(Debug))]
pub struct SceneProperties {
    pub we_id: String,
    pub title: String,
    pub rows: Vec<SceneProperty>,
    pub loading: bool,
    pub error: Option<String>,
    pub fps: Option<u32>,
    pub global_fps: Option<u32>,
    fps_revision: u64,
    pub revision: u64,
    accepted_revision: u64,
    edits: std::collections::BTreeMap<String, u64>,
    pub colour_drafts: std::collections::BTreeMap<String, String>,
    pub draft: Option<(String, String)>,
    pub shortcut: Option<ShortcutDraft>,
    pub groups_open: std::collections::BTreeMap<String, bool>,
    pub presets: ScenePresets,
    pub preset: Option<PresetPanel>,
}

impl SceneProperties {
    #[must_use]
    pub fn opening(we_id: &str, title: &str) -> Self {
        Self {
            we_id: we_id.to_string(),
            title: title.to_string(),
            rows: Vec::new(),
            loading: true,
            error: None,
            fps: None,
            global_fps: None,
            fps_revision: 0,
            revision: 0,
            accepted_revision: 0,
            edits: std::collections::BTreeMap::new(),
            colour_drafts: std::collections::BTreeMap::new(),
            draft: None,
            shortcut: None,
            groups_open: std::collections::BTreeMap::new(),
            presets: ScenePresets::default(),
            preset: None,
        }
    }

    pub fn accept(
        &mut self,
        we_id: &str,
        revision: u64,
        writes: &[String],
        mut rows: Vec<SceneProperty>,
    ) {
        if we_id != self.we_id {
            return;
        }
        if revision < self.accepted_revision {
            self.edits.retain(|name, edited| *edited > revision || !writes.contains(name));
            return;
        }
        for property in &mut rows {
            if let Some(current) = self.row(&property.name) {
                if self
                    .edits
                    .get(&property.name)
                    .is_some_and(|edited| *edited > revision || !writes.contains(&property.name))
                {
                    property.value = current.value.clone();
                    property.overridden = current.overridden;
                }
                if property.kind == ScenePropertyKind::Colour
                    && self.colour_draft(&property.name) == Some(current.value.display().as_str())
                {
                    self.colour_drafts.insert(property.name.clone(), property.value.display());
                }
            } else if property.kind == ScenePropertyKind::Colour {
                self.colour_drafts.insert(property.name.clone(), property.value.display());
            }
        }
        self.edits.retain(|name, edited| *edited > revision || !writes.contains(name));
        for group in rows.iter().filter(|row| row.is_group()) {
            self.groups_open.entry(group.name.clone()).or_insert(group.open);
        }
        self.accepted_revision = revision;
        self.rows = rows;
        self.loading = false;
        self.error = None;
    }

    pub fn accept_fps(
        &mut self,
        we_id: &str,
        revision: u64,
        fps: Option<u32>,
        global: Option<u32>,
    ) {
        if we_id != self.we_id || revision < self.accepted_revision || revision < self.fps_revision
        {
            return;
        }
        self.fps = fps;
        self.global_fps = global;
    }

    pub fn set_fps_local(&mut self, fps: Option<u32>) {
        self.revision += 1;
        self.fps_revision = self.revision;
        self.fps = fps.map(|fps| fps.clamp(1, 240));
        self.error = None;
    }

    pub fn fail(&mut self, error: &str) {
        self.loading = false;
        self.error = Some(error.to_string());
    }

    #[must_use]
    pub fn row(&self, name: &str) -> Option<&SceneProperty> {
        self.rows.iter().find(|row| row.name == name)
    }

    #[must_use]
    pub fn shown_rows(&self) -> Vec<&SceneProperty> {
        let mut folded = false;
        self.rows
            .iter()
            .zip(visible(&self.rows))
            .filter(|(row, shown)| {
                match row.kind {
                    ScenePropertyKind::Group => folded = !self.group_open(&row.name),
                    ScenePropertyKind::GroupEnd => folded = false,
                    _ if folded => return false,
                    _ => {}
                }
                *shown
            })
            .map(|(row, _)| row)
            .collect()
    }

    #[must_use]
    pub fn group_open(&self, name: &str) -> bool {
        self.groups_open.get(name).copied().unwrap_or(false)
    }

    pub fn toggle_group(&mut self, name: &str) {
        let open = !self.group_open(name);
        self.groups_open.insert(name.to_string(), open);
    }

    #[must_use]
    pub fn editable_count(&self) -> usize {
        self.rows
            .iter()
            .zip(visible(&self.rows))
            .filter(|(row, shown)| row.editable() && *shown)
            .count()
            + usize::from(self.global_fps.is_some())
    }

    pub fn edit_number(&mut self, name: &str) {
        if let Some(row) = self.row(name) {
            self.draft = Some((name.to_string(), slider_text(row.value.number())));
        }
    }

    pub fn type_into(&mut self, name: &str, text: String) {
        self.draft = Some((name.to_string(), text));
    }

    #[must_use]
    pub fn draft(&self, name: &str) -> Option<&str> {
        self.draft.as_ref().filter(|(editing, _)| editing == name).map(|(_, text)| text.as_str())
    }

    #[must_use]
    pub fn changed_count(&self) -> usize {
        self.rows.iter().filter(|row| row.changed()).count() + usize::from(self.fps.is_some())
    }

    #[must_use]
    pub fn colour_draft(&self, name: &str) -> Option<&str> {
        self.colour_drafts.get(name).map(String::as_str)
    }

    pub fn set_colour_draft(&mut self, name: &str, text: &str) {
        self.colour_drafts.insert(name.to_string(), text.to_string());
    }

    pub fn reset_local(&mut self) {
        self.set_fps_local(None);
        for row in &mut self.rows {
            row.value = row.default.clone();
            row.overridden = false;
            self.edits.insert(row.name.clone(), self.revision);
            if row.kind == ScenePropertyKind::Colour {
                self.colour_drafts.insert(row.name.clone(), row.value.display());
            }
        }
        self.error = None;
    }

    pub fn set_local(&mut self, name: &str, value: ScenePropertyValue) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.name == name) {
            self.revision += 1;
            self.edits.insert(name.to_string(), self.revision);
            if row.kind == ScenePropertyKind::Colour {
                self.colour_drafts.insert(name.to_string(), value.display());
            }
            row.value = value;
            row.overridden = row.changed();
            self.error = None;
        }
    }
}
