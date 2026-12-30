use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const STEAMAPPS: &str = "steamapps";

#[cfg(test)]
thread_local! {
    pub static LOCATES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub struct AssetsQuery<'a> {
    pub home: &'a str,
    pub setting: &'a str,
    pub env: Option<&'a str>,
    pub scene: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AssetsKey {
    setting: String,
    library: Option<PathBuf>,
}

#[derive(Default)]
pub struct AssetsCache {
    known: HashMap<AssetsKey, bool>,
    asking: HashSet<AssetsKey>,
    warn: Option<AssetsKey>,
}

impl AssetsCache {
    pub fn known(&self, key: &AssetsKey) -> Option<bool> {
        self.known.get(key).copied()
    }

    pub fn ask(&mut self, key: AssetsKey) -> bool {
        self.asking.insert(key)
    }

    #[cfg(test)]
    pub fn waiting(&self) -> bool {
        !self.asking.is_empty()
    }

    pub fn warn_when(&mut self, key: AssetsKey) {
        self.warn = Some(key);
    }

    pub fn answer(&mut self, key: AssetsKey, missing: bool) -> bool {
        self.asking.remove(&key);
        let warn = self.warn.as_ref() == Some(&key);
        if warn {
            self.warn = None;
        }
        self.known.insert(key, missing);
        warn && missing
    }
}

pub fn assets_key(query: &AssetsQuery) -> AssetsKey {
    let scene = PathBuf::from(skwd_config::resolve(query.scene));
    let library = scene
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == STEAMAPPS))
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    AssetsKey { setting: query.setting.to_owned(), library }
}

pub fn we_assets_missing(query: &AssetsQuery) -> bool {
    #[cfg(test)]
    LOCATES.with(|count| count.set(count.get() + 1));
    let configured = if query.setting.is_empty() {
        query.env.unwrap_or_default().to_owned()
    } else {
        skwd_config::resolve(query.setting)
    };
    let scene = skwd_config::resolve(query.scene);
    paper_control::we_assets::locate(
        Some(&configured),
        Some(Path::new(query.home)),
        Some(Path::new(&scene)),
    )
    .root
    .is_none()
}

#[cfg(test)]
#[path = "we_assets_tests.rs"]
mod tests;
