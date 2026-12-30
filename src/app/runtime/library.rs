use log::info;
use serde_json::json;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::app::state::{FacetKey, SemanticSearchState};
use crate::domain::library::catalog::Wallpaper;
use crate::domain::library::filter::{FacetAxes, FacetCounts, Filters, facet_counts, filter_sort};
use crate::frontend::scene::layout::Mode;

use super::super::{App, Deferred, LibraryLoad, SearchMode};

impl App {
    pub(in crate::app) fn demo_allows_key(&self, key: &str) -> bool {
        self.runtime_state
            .demo
            .as_ref()
            .and_then(|session| session.allowed_keys.as_ref())
            .is_none_or(|keys| keys.contains(key))
    }

    pub(in crate::app) fn demo_showcase_index(&self, count: usize) -> usize {
        if self.runtime_state.demo.is_none() || count == 0 {
            return 0;
        }
        if self.scene.mode == Mode::Hex {
            let rows = self.config.hex_rows();
            let cols = self.config.hex_cols();
            return ((cols / 2) * rows + rows / 2).min(count / 2);
        }
        (count / 2).min(6)
    }

    pub(in crate::app) fn on_list(&mut self, catalog: crate::domain::library::catalog::Catalog) {
        if self.scene.exiting() {
            self.library_session.deferred.push(Deferred::List(Box::new(catalog)));
            return;
        }
        self.finish_removals();
        self.remapped(|app| app.library_session.library.replace(catalog));
        self.daemon.library_load = LibraryLoad::Ready;
        self.migrate_hidden_folders();
        self.apply_library_profile();
        if (self.tags.editing || self.tags.card_drawer_open)
            && let Some(key) = self.tags.card_key.as_deref()
            && self.library_session.library.catalog().items.iter().any(|item| item.key == key)
        {
            self.library_session.library.replace_tags(key, self.tags.card_locked.clone());
        }
        self.theme.cache.clear();
        self.theme.preview_target = None;
        crate::infrastructure::observability::log_startup_checkpoint("list_received");
        self.rebuild_folder_options();
        self.refilter();
        self.sync_output_art();
        self.warm_we_assets();
        let count = self.library_session.library.catalog().items.len();
        self.restore_start_position();
        self.open_on_applied();
        self.preview_resources.carry_atlas(&self.scene, count, |_| None);
        if count == 0 {
            info!(
                "list ready but EMPTY - scanner index not built yet; waiting for scan_done to refresh"
            );
        } else {
            info!("list ready: {} items, {} filtered", count, self.library_session.filtered.len());
        }
        if self.coverage_wanted() {
            self.request_coverage();
        }
        crate::shell::trim_heap();
    }

    pub(in crate::app) fn remapped<R>(&mut self, change: impl FnOnce(&mut Self) -> R) -> R {
        let keys: Vec<String> = self
            .library_session
            .library
            .catalog()
            .items
            .iter()
            .map(|item| item.key.clone())
            .collect();
        let out = change(self);
        let moved: std::collections::HashMap<&str, u32> = self
            .library_session
            .library
            .catalog()
            .items
            .iter()
            .enumerate()
            .map(|(idx, item)| (item.key.as_str(), idx as u32))
            .collect();
        let moved =
            |store: u32| keys.get(store as usize).and_then(|key| moved.get(key.as_str())).copied();
        self.scene.remap_lighthouse(moved);
        self.scene.remap_nest(moved);
        self.scene.remap_sharp(moved);
        self.scene.remap_cards(moved);
        self.scene.remap_desktop(moved);
        let count = self.library_session.library.catalog().items.len();
        self.preview_resources.carry_atlas(&self.scene, count, moved);
        out
    }

    pub(in crate::app) fn flush_deferred(&mut self) {
        if !self.scene.nest_replaying() {
            self.finish_removals();
        }
    }

    pub(super) fn finish_removals(&mut self) {
        if self.scene.exiting() || self.library_session.deferred.is_empty() {
            return;
        }
        for change in std::mem::take(&mut self.library_session.deferred) {
            match change {
                Deferred::List(catalog) => self.on_list(*catalog),
                Deferred::Event(name, data) => self.drop_removed(&name, &data),
            }
        }
        self.library_session.leaving.clear();
    }

    pub(in crate::app) fn filtered_indices(&self) -> Vec<u32> {
        let catalog = self.library_session.library.catalog();
        let admit = self.admits();
        let mut filtered = filter_sort(catalog, &self.library_session.filters);
        filtered.retain(|&index| admit(&catalog.items[index as usize]));
        if self.semantic_ranked() && !self.tags.semantic.sort_override {
            let ranks: HashMap<&str, usize> = self
                .tags
                .semantic
                .ranked
                .iter()
                .enumerate()
                .map(|(rank, key)| (key.as_str(), rank))
                .collect();
            filtered.sort_by_key(|index| {
                ranks
                    .get(catalog.items[*index as usize].key.as_str())
                    .copied()
                    .unwrap_or(usize::MAX)
            });
        }
        let lifted = self.library_session.lifted.as_deref();
        if let Some(slot) = lifted.and_then(|key| self.library_session.slot_of(&filtered, key)) {
            filtered[..=slot].rotate_right(1);
        }
        filtered
    }

    fn semantic_ranked(&self) -> bool {
        self.tags.search_mode == SearchMode::Describe
            && !self.tags.semantic.search.trim().is_empty()
            && self.tags.semantic.resolved
    }

    fn admits(&self) -> impl Fn(&Wallpaper) -> bool + '_ {
        let catalog = self.library_session.library.catalog();
        let playlist = self.library_session.playlist_filter.as_ref().map(|(_, _, keys)| keys);
        let semantic = self.semantic_ranked().then_some(&self.tags.semantic);
        let ranked: Option<HashSet<&str>> =
            semantic.map(|search| search.ranked.iter().map(String::as_str).collect());
        move |item| {
            let excluded = |search: &SemanticSearchState| {
                catalog.tags.get(&item.key).is_some_and(|tags| {
                    search.exclusions.iter().any(|excluded| tags.contains(excluded))
                })
            };
            self.demo_allows_key(&item.key)
                && !self.library_session.leaving.contains(&item.key)
                && playlist.is_none_or(|keys| keys.contains(&item.key))
                && semantic.is_none_or(|search| !excluded(search))
                && ranked.as_ref().is_none_or(|ranked| ranked.contains(item.key.as_str()))
        }
    }

    pub(in crate::app) fn forget_facets(&mut self) {
        if self.library_session.facets.take().is_some() {
            self.chrome.bar.cache.repaint();
        }
    }

    pub(in crate::app) fn facet_counts(
        &self,
        filters: &Filters,
        axes: FacetAxes,
    ) -> Rc<FacetCounts> {
        let library = &self.library_session.library;
        let held = &self.library_session.facets;
        let shape = (
            self.library_session.visible_count,
            library.catalog().items.len(),
            library.tag_revision(),
        );
        if let Some((key, counts)) = held.borrow().as_ref()
            && key.filters == *filters
            && key.axes == axes
            && (key.listed, key.items, key.tags) == shape
        {
            return counts.clone();
        }
        let counts = Rc::new(facet_counts(library.catalog(), filters, &axes, self.admits()));
        let (listed, items, tags) = shape;
        let key = FacetKey { filters: filters.clone(), axes, listed, items, tags };
        *held.borrow_mut() = Some((key, counts.clone()));
        counts
    }

    fn store_filtered(&mut self) -> Vec<u32> {
        self.forget_facets();
        let on_lifted = self.library_session.lifts(self.scene.current);
        let filtered = self.filtered_indices();
        self.library_session.visible_count = filtered.len();
        let lifted = self.library_session.lifted.take();
        self.library_session.lifted =
            lifted.filter(|key| self.library_session.slot_of(&filtered, key).is_some());
        if on_lifted && self.library_session.lifted.is_none() {
            self.scene.start_over();
        }
        self.scene.sort_nest(&self.library_session.filters.sort);
        std::mem::replace(&mut self.library_session.filtered, filtered)
    }

    pub(in crate::app) fn refilter(&mut self) {
        self.store_filtered();
        self.scene.relayout(self.library_session.filtered.len());
        self.scene.keep_lighthouse_pick(&self.library_session.filtered);
    }

    pub(in crate::app) fn drop_lift(&mut self) {
        if self.library_session.lifted.take().is_none() {
            return;
        }
        let picked = self.library_session.filtered.get(self.scene.current).copied();
        self.store_filtered();
        let list = &self.library_session.filtered;
        if let Some(slot) = list.iter().position(|&store| Some(store) == picked) {
            self.scene.current = slot;
        }
    }

    pub(in crate::app) fn refilter_after_tag_edit(&mut self) {
        if self.filtered_indices() != self.library_session.filtered {
            self.scene.close_flip();
            self.refilter_from_start();
        }
    }

    pub(in crate::app) fn refilter_from_start(&mut self) {
        if self.scene.filter_swap_active() {
            self.library_session.filter_transition_pending = true;
            self.library_session.visible_count = self.filtered_indices().len();
            return;
        }
        let sandy_from = (self.scene.mode == Mode::Sandy)
            .then(|| {
                self.library_session
                    .filtered
                    .get(self.scene.sandy_displayed())
                    .map(|&store_index| store_index as usize)
            })
            .flatten();
        let list_before = self.store_filtered();
        let count = self.library_session.filtered.len();
        self.scene.reset_to_index(self.demo_showcase_index(count), count);
        let shown = self.library_session.apply_filters();
        if self.library_session.filtered != list_before && !self.library_session.filtered.is_empty()
        {
            self.library_session.held = Some(shown);
            self.scene.filter_storm(sandy_from);
        }
    }

    pub(in crate::app) fn refilter_semantic_from_start(&mut self) {
        let failed = self.tags.semantic.error.is_some();
        if !failed {
            self.library_session.lifted = None;
            self.scene.start_over();
        }
        let list_before = self.store_filtered();
        self.library_session.filter_transition_pending = false;
        if failed && self.library_session.filtered == list_before {
            self.library_session.apply_filters();
            return;
        }
        if self.scene.mode == Mode::Sandy {
            self.scene.sandy_settle_now();
        }
        let count = self.library_session.filtered.len();
        self.scene.reset_to_index(self.demo_showcase_index(count), count);
        let shown = self.library_session.apply_filters();
        if self.library_session.filtered != list_before && !self.library_session.filtered.is_empty()
        {
            self.library_session.held = Some(shown);
            self.scene.filter_storm(None);
        }
    }

    pub(in crate::app) fn flush_pending_filter(&mut self) {
        if self.library_session.filter_transition_pending && !self.scene.filter_swap_active() {
            self.library_session.filter_transition_pending = false;
            self.refilter_from_start();
            self.retick();
        }
    }

    pub(in crate::app) fn close_flip_after_removal(&mut self) {
        if self.scene.flip_open() {
            self.tags.editing = false;
            self.tags.card_drawer_open = false;
            self.scene.set_tag_editing(false);
            self.scene.close_flip();
        }
    }

    pub(in crate::app) fn refilter_after_removal(&mut self) {
        if self.filtered_indices().len() == self.library_session.filtered.len() {
            self.refilter();
            return;
        }
        self.close_flip_after_removal();
        self.refilter();
        if !self.library_session.filtered.is_empty() {
            self.scene.filter_storm(None);
        }
    }

    pub(in crate::app) fn migrate_hidden_folders(&mut self) {
        let catalog = self.library_session.library.catalog();
        if !self.config.filter_bar_sticky()
            || self.config.state.hidden_folders_shown()
            || catalog.items.is_empty()
        {
            return;
        }
        let keys: Vec<String> = catalog
            .items
            .iter()
            .filter(|item| {
                matches!(
                    crate::app::model::library_item(item),
                    skwd_config::LibraryItem::Folder(path) if in_dot_folder(path)
                )
            })
            .filter(|item| !catalog.hidden.contains(&item.key))
            .map(|item| item.key.clone())
            .collect();
        for key in keys {
            self.library_session.library.toggle_hidden(&key);
            crate::app::helpers::send_hidden(self, &key, true);
        }
        self.config.clear_state(skwd_config::keys::filter_bar::LAST_SHOW_HIDDEN_FOLDERS);
    }

    pub(in crate::app) fn show_profile(&mut self, id: Option<String>) {
        self.library_session.profile_override = id;
        self.library_session.filters.reveal = false;
        self.reload_library_profile();
    }

    pub(in crate::app) fn reload_library_profile(&mut self) {
        self.apply_library_profile();
        self.rebuild_folder_options();
        self.refilter_from_start();
        self.chrome.cache.clear();
        self.chrome.bar.cache.clear();
        self.retick();
    }

    pub(in crate::app) fn conceal(&mut self) {
        if !self.library_session.filters.reveal && self.library_session.profile_override.is_none() {
            return;
        }
        self.show_profile(None);
    }

    pub(in crate::app) fn change_filters(&mut self, edit: impl FnOnce(&mut Filters)) {
        let before = self.library_session.filters.clone();
        edit(&mut self.library_session.filters);
        if self.library_session.filters != before && self.config.filter_bar_sticky() {
            self.config.save_state(
                skwd_config::keys::filter_bar::LAST,
                json!({
                    "color": self.library_session.filters.color,
                    "kind": self.library_session.filters.kind,
                    "folder": self.library_session.filters.folder,
                    "sort": self.library_session.filters.sort,
                    "orient": self.library_session.filters.orient,
                    "resolution": self.library_session.filters.resolution,
                    "favouritesOnly": self.library_session.filters.favourites_only,
                }),
            );
        }
        self.refilter_from_start();
        self.chrome.bar.cache.clear();
        self.retick();
    }
}

fn in_dot_folder(path: &std::path::Path) -> bool {
    path.parent()
        .is_some_and(|folder| folder.iter().any(|part| part.to_string_lossy().starts_with('.')))
}
