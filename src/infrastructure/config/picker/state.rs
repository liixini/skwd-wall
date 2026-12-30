use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use log::warn;
use serde_json::{Map, Value};
use skwd_config::keys::{filter_bar, selector};

use super::saver::{Job, lock};

pub(super) const STATE_FILE: &str = "picker.json";
const STATE_MODE: u32 = 0o600;

const MOVED: [&str; 10] = [
    filter_bar::LAST_COLOR,
    filter_bar::LAST_FAVOURITES_ONLY,
    filter_bar::LAST_FOLDER,
    filter_bar::LAST_KIND,
    filter_bar::LAST_ORIENT,
    filter_bar::LAST_RESOLUTION,
    filter_bar::LAST_SHOW_HIDDEN_FOLDERS,
    filter_bar::LAST_SORT,
    selector::LAST_APPLIED_KEY,
    selector::LAST_BROWSE_POSITION,
];

pub(super) type Legacy = Arc<Mutex<Option<Value>>>;

#[derive(Clone)]
pub struct PickerState {
    pub(super) data: Value,
    pub path: PathBuf,
    held: Option<Value>,
    pub(super) legacy: Legacy,
}

impl PickerState {
    pub fn load(path: PathBuf) -> Self {
        let data = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| Value::Object(Map::new()));
        Self { data, path, held: None, legacy: Legacy::default() }
    }

    #[cfg(test)]
    pub(crate) fn empty(path: PathBuf) -> Self {
        Self { data: Value::Object(Map::new()), path, held: None, legacy: Legacy::default() }
    }

    skwd_config::getters! {
        last_filter_favourites: off_unless_on(filter_bar::LAST_FAVOURITES_ONLY);
        last_filter_kind: str(filter_bar::LAST_KIND, "");
        last_filter_orient: str(filter_bar::LAST_ORIENT, "");
        last_filter_resolution: str(filter_bar::LAST_RESOLUTION, "");
        last_applied_key: str(selector::LAST_APPLIED_KEY, "");
    }

    pub fn last_filter_sort(&self) -> String {
        skwd_config::str_at(
            &self.data,
            filter_bar::LAST_SORT,
            crate::domain::library::filter::DEFAULT_SORT,
        )
    }

    pub fn hidden_folders_shown(&self) -> bool {
        skwd_config::bool_at(&self.data, filter_bar::LAST_SHOW_HIDDEN_FOLDERS, true)
    }

    pub fn last_filter_color(&self) -> i64 {
        skwd_config::num_at(&self.data, filter_bar::LAST_COLOR, -1.0) as i64
    }

    pub fn root(&self) -> &Value {
        &self.data
    }

    pub(super) fn set(&mut self, path: &str, value: Value) {
        skwd_config::set(&mut self.data, path, value);
    }

    pub(super) fn clear(&mut self, path: &str) {
        remove(&mut self.data, path);
    }

    pub(super) fn hold(&mut self) {
        if self.held.is_none() {
            self.held = Some(self.data.clone());
        }
    }

    pub(super) fn release(&mut self) -> bool {
        let Some(data) = self.held.take() else { return false };
        self.data = data;
        true
    }

    pub(super) fn take_legacy(&mut self, config: &mut Value) -> bool {
        let mut moved = Value::Object(Map::new());
        for path in MOVED {
            let Some(value) = skwd_config::get(config, path) else { continue };
            if skwd_config::get(&self.data, path).is_none() {
                skwd_config::set(&mut self.data, path, value.clone());
            }
            skwd_config::set(&mut moved, path, value.clone());
        }
        if moved.as_object().is_some_and(Map::is_empty) {
            return false;
        }
        strip(config);
        *lock(&self.legacy) = Some(moved);
        true
    }

    pub(super) fn holds_legacy(&self) -> bool {
        lock(&self.legacy).is_some()
    }

    pub(super) fn job(&self) -> Job {
        let job = Job::new(&self.path, self.data.clone(), STATE_MODE, state_written);
        match lock(&self.legacy).clone() {
            Some(moved) => job.releasing(&self.legacy, moved),
            None => job,
        }
    }
}

fn state_written(_path: &std::path::Path, result: Result<bool, String>) {
    if let Err(error) = result {
        warn!("state: {error}");
    }
}

fn strip(config: &mut Value) {
    for path in MOVED {
        remove(config, path);
    }
    if skwd_config::get(config, filter_bar::LAST)
        .and_then(Value::as_object)
        .is_some_and(Map::is_empty)
    {
        remove(config, filter_bar::LAST);
    }
}

pub(super) fn restore(moved: &Value, config: &mut Value) {
    for path in MOVED {
        if let Some(value) = skwd_config::get(moved, path) {
            skwd_config::set(config, path, value.clone());
        }
    }
}

fn remove(root: &mut Value, path: &str) -> Option<Value> {
    let (parent, leaf) = path.rsplit_once('.')?;
    parent.split('.').try_fold(root, |cur, part| cur.get_mut(part))?.as_object_mut()?.remove(leaf)
}

#[cfg(all(test, unix))]
mod tests;
