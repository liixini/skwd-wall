use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::backend::picker::library::LibraryState;
use crate::domain::library::catalog::Catalog;
use crate::domain::library::filter::{FacetAxes, FacetCounts, Filters};

pub(crate) enum Deferred {
    List(Box<Catalog>),
    Event(String, serde_json::Value),
}

pub(crate) type PlaylistFilter = (i64, String, HashSet<String>);

#[derive(Default)]
pub(crate) struct PreheatState {
    sent: Option<String>,
    pending: Option<(String, Instant)>,
}

impl PreheatState {
    pub(crate) fn poll(
        &mut self,
        target: Option<&str>,
        now: Instant,
        delay: Duration,
    ) -> Option<String> {
        let Some(target) = target else {
            self.pending = None;
            return None;
        };
        if self.sent.as_deref() == Some(target) {
            self.pending = None;
            return None;
        }
        if let Some((pending, due)) = self.pending.as_ref()
            && pending == target
        {
            if now < *due {
                return None;
            }
            let path = pending.clone();
            self.pending = None;
            self.sent = Some(path.clone());
            return Some(path);
        }
        self.pending = Some((target.to_string(), now + delay));
        None
    }
}

pub(crate) struct LibrarySession {
    pub(crate) library: LibraryState,
    pub(crate) filters: Filters,
    pub(crate) applied: Filters,
    pub(crate) held: Option<Filters>,
    pub(crate) filtered: Vec<u32>,
    pub(crate) lifted: Option<String>,
    pub(crate) preheat: PreheatState,
    pub(crate) wallpaper_dir: String,
    pub(crate) video_dir: String,
    pub(crate) folder_options: Vec<String>,
    pub(crate) folder_hidden: Vec<bool>,
    pub(crate) all_folders: Vec<String>,
    pub(crate) folder_roots: Vec<String>,
    pub(crate) profile_override: Option<String>,
    pub(crate) playlist_filter: Option<PlaylistFilter>,
    pub(crate) browse_filter: Option<i64>,
    pub(crate) restore: Option<i64>,
    pub(crate) filter_transition_pending: bool,
    pub(crate) visible_count: usize,
    pub(crate) facets: RefCell<Option<(FacetKey, Rc<FacetCounts>)>>,
    pub(crate) list_dirty: bool,
    pub(crate) selection_restored: bool,
    pub(crate) start_layout: Option<String>,
    pub(crate) deferred: Vec<Deferred>,
    pub(crate) leaving: HashSet<String>,
}

pub(crate) struct FacetKey {
    pub(crate) filters: Filters,
    pub(crate) axes: FacetAxes,
    pub(crate) listed: usize,
    pub(crate) items: usize,
    pub(crate) tags: u64,
}

impl LibrarySession {
    pub(crate) fn shown_playlist(&self) -> Option<i64> {
        self.playlist_filter.as_ref().map(|(id, _, _)| *id)
    }

    pub(crate) fn set_playlist_filter(&mut self, filter: Option<PlaylistFilter>) {
        self.restore = None;
        if filter.is_none() {
            self.browse_filter = None;
        }
        self.playlist_filter = filter;
    }

    pub(crate) fn new(filters: Filters, wallpaper_dir: String, video_dir: String) -> Self {
        Self {
            library: LibraryState::default(),
            applied: filters.clone(),
            held: None,
            filters,
            filtered: Vec::new(),
            lifted: None,
            preheat: PreheatState::default(),
            wallpaper_dir,
            video_dir,
            folder_options: Vec::new(),
            folder_hidden: Vec::new(),
            all_folders: Vec::new(),
            folder_roots: Vec::new(),
            profile_override: crate::infrastructure::runtime::startup_profile(),
            playlist_filter: None,
            browse_filter: None,
            restore: None,
            filter_transition_pending: false,
            visible_count: 0,
            facets: RefCell::new(None),
            list_dirty: false,
            selection_restored: false,
            start_layout: None,
            deferred: Vec::new(),
            leaving: HashSet::new(),
        }
    }
}

impl LibrarySession {
    pub(crate) fn slot_of(&self, list: &[u32], key: &str) -> Option<usize> {
        let items = &self.library.catalog().items;
        list.iter().position(|&store| items[store as usize].key == key)
    }

    pub(crate) fn lifts(&self, slot: usize) -> bool {
        slot == 0 && self.lifted.is_some()
    }

    pub(crate) fn lift(&mut self, slot: usize) {
        let store = self.filtered[slot] as usize;
        self.lifted = Some(self.library.catalog().items[store].key.clone());
        self.filtered[..=slot].rotate_right(1);
    }

    pub(crate) fn apply_filters(&mut self) -> Filters {
        std::mem::replace(&mut self.applied, self.filters.clone())
    }

    pub(crate) fn shown_filters(&self, holding: bool) -> &Filters {
        self.held.as_ref().filter(|_| holding).unwrap_or(&self.filters)
    }
}

#[cfg(test)]
mod tests;
