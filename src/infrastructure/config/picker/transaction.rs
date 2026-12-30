use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::Config;
use super::document::{CONFIG_MODE, canonicalize_picker_config, config_written, take_layout_edits};
use super::saver::{Job, lock};

const NO_DOCUMENT: &str = "layout document missing";
const UNRESOLVED: &str = "layout conflict unresolved";

pub(super) struct Unresolved;

pub(super) type StudioSave = Arc<Mutex<Option<Result<Committed, LayoutSaveError>>>>;

pub(super) struct Committed {
    queued: Value,
    latest: Value,
}

#[derive(Debug)]
pub(crate) enum LayoutSaveError {
    Conflict(Box<Value>),
    Failure(String),
}

impl LayoutSaveError {
    fn failure(error: impl std::fmt::Display) -> Self {
        Self::Failure(error.to_string())
    }
}

impl Config {
    pub(crate) fn finish_layout(&self, original: &Value) {
        self.queue_layout(original.clone(), self.document().clone());
    }

    pub(crate) fn resolve_layout(
        &self,
        original: &Value,
        reviewed: &Value,
        keep_draft: bool,
    ) -> Result<(), LayoutSaveError> {
        let draft = merge(Some(original), Some(self.document()), Some(reviewed), Some(keep_draft))
            .map_err(|Unresolved| LayoutSaveError::failure(UNRESOLVED))?
            .ok_or_else(|| LayoutSaveError::failure(NO_DOCUMENT))?;
        self.queue_layout(reviewed.clone(), draft);
        Ok(())
    }

    fn queue_layout(&self, original: Value, draft: Value) {
        let path = self.path.clone();
        let queued = self.document().clone();
        let finished = Arc::clone(&self.writes.studio);
        let settled = self.writes.settled();
        self.writer.run(move || {
            let result =
                commit(&path, &original, &draft).map(|latest| Committed { queued, latest });
            *lock(&finished) = Some(result);
            settled();
        });
    }

    pub(crate) fn layout_finished(&mut self) -> Option<Result<(), LayoutSaveError>> {
        let result = lock(&self.writes.studio).take()?;
        Some(result.map(|Committed { queued, latest }| {
            let edited = *self.document() != queued;
            let current = merge(Some(&queued), Some(self.document()), Some(&latest), Some(true))
                .ok()
                .flatten();
            self.wrote(&latest);
            self.restore_transient(current.unwrap_or(latest));
            if self.state.take_legacy(&mut self.data) {
                self.migrate_state();
            } else if edited {
                self.persist();
            }
        }))
    }

    pub(crate) fn drop_layout(&mut self, original: &Value) {
        self.restore_transient(original.clone());
        self.reload();
    }
}

fn commit(path: &Path, original: &Value, draft: &Value) -> Result<Value, LayoutSaveError> {
    let mut latest = match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(LayoutSaveError::failure)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => original.clone(),
        Err(error) => return Err(LayoutSaveError::failure(error)),
    };
    canonicalize_picker_config(&mut latest);
    take_layout_edits(&mut latest);
    latest = merge(Some(original), Some(draft), Some(&latest), None)
        .map_err(|Unresolved| LayoutSaveError::Conflict(Box::new(latest.clone())))?
        .ok_or_else(|| LayoutSaveError::failure(NO_DOCUMENT))?;
    canonicalize_picker_config(&mut latest);
    Job::new(path, latest.clone(), CONFIG_MODE, config_written)
        .settle()
        .map_err(LayoutSaveError::Failure)?;
    Ok(latest)
}

pub(super) fn merge(
    original: Option<&Value>,
    draft: Option<&Value>,
    latest: Option<&Value>,
    choice: Option<bool>,
) -> Result<Option<Value>, Unresolved> {
    if original == draft || latest == draft {
        return Ok(latest.cloned());
    }
    if latest == original {
        return Ok(draft.cloned());
    }
    if let (Some(Value::Object(draft)), Some(Value::Object(latest))) = (draft, latest)
        && original.is_none_or(Value::is_object)
    {
        let empty = serde_json::Map::new();
        let original = original.and_then(Value::as_object).unwrap_or(&empty);
        let keys: BTreeSet<_> = original.keys().chain(draft.keys()).chain(latest.keys()).collect();
        let mut merged = serde_json::Map::new();
        for key in keys {
            if let Some(value) = merge(original.get(key), draft.get(key), latest.get(key), choice)?
            {
                merged.insert(key.clone(), value);
            }
        }
        return Ok(Some(Value::Object(merged)));
    }
    choice.map(|keep| if keep { draft.cloned() } else { latest.cloned() }).ok_or(Unresolved)
}
