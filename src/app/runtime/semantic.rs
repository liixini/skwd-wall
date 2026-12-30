use log::{info, warn};

use crate::infrastructure::semantic::{
    SemanticPaths, SemanticQuery, SemanticResult, SemanticService,
};

use super::super::{App, SearchMode, sync_library_search};
use crate::domain::library::search::{
    FieldQuery, WORKSHOP_KEY, is_workshop_query, parse_field_query,
};

impl App {
    fn ensure_semantic_service(&mut self) -> bool {
        if !self.config.flag_default_true(skwd_config::keys::semantic::ENABLED) {
            self.sync_semantic_enabled();
            return false;
        }
        if self.runtime_state.semantic.is_none() {
            let paths = match SemanticPaths::discover(
                &self.config.cache_dir(),
                &self.config.str_path(skwd_config::keys::semantic::MANIFEST),
                &self.config.str_path(skwd_config::keys::semantic::INDEX_PROFILE),
            ) {
                Ok(paths) => paths,
                Err(error) => {
                    self.tags.semantic.pending = false;
                    self.tags.semantic.error = Some(error);
                    self.tags.semantic.ranked.clear();
                    self.tags.semantic.exclusions.clear();
                    self.refilter_from_start();
                    return false;
                }
            };
            let wake = self.runtime_state.wake_tx.clone();
            let threads = if self.config.battery_saver_active() {
                1
            } else {
                std::thread::available_parallelism().map_or(1, usize::from).min(4)
            };
            info!(
                "semantic search ready: model={} index={} threads={threads}",
                paths.manifest.display(),
                paths.index.display()
            );
            self.runtime_state.semantic =
                Some(SemanticService::start(paths, threads, move |result| {
                    let _ =
                        wake.unbounded_send(crate::infrastructure::runtime::Wake::Semantic(result));
                }));
        }
        true
    }

    pub(in crate::app) fn prewarm_semantic_search(&mut self) {
        if !self.ensure_semantic_service() {
            return;
        }
        let generation = u64::MAX;
        let top_k = self.library_session.library.catalog().items.len().max(1);
        if let Some(service) = self.runtime_state.semantic.as_ref() {
            let queued = service.query(SemanticQuery {
                generation,
                text: String::from("colourful wallpaper"),
                negative: None,
                exclusions: Vec::new(),
                top_k,
                max_results: 1,
                debounce: std::time::Duration::ZERO,
            });
            if !queued {
                warn!("semantic prewarm skipped: search service stopped");
                self.runtime_state.semantic = None;
            }
        }
    }

    pub(in crate::app) fn request_semantic_search(&mut self) {
        if !self.config.flag_default_true(skwd_config::keys::semantic::ENABLED)
            || self.tags.search_mode != SearchMode::Describe
        {
            self.clear_semantic_search();
            self.refilter_from_start();
            return;
        }
        self.tags.semantic.generation = self.tags.semantic.generation.wrapping_add(1);
        let generation = self.tags.semantic.generation;
        let query = self.tags.semantic.search.trim().to_string();
        if query.is_empty() {
            self.clear_semantic_search();
            self.refilter_from_start();
            return;
        }
        if let Some(id) = described_id(&query) {
            if id.is_valid() && !self.holds_described() {
                self.rank_workshop(&id);
            }
            return;
        }
        self.tags.semantic.sort_override = false;
        self.tags.semantic.resolved = false;
        let semantic_query = crate::domain::library::search::semantic_query(
            &query,
            &self.library_session.library.catalog().tag_vocab,
        );
        if !self.ensure_semantic_service() {
            return;
        }
        self.tags.semantic.pending = true;
        self.tags.semantic.error = None;
        let top_k = self.library_session.library.catalog().items.len().max(1);
        let debounce = if self.runtime_state.demo.is_some() {
            std::time::Duration::ZERO
        } else {
            crate::infrastructure::semantic::QUERY_DEBOUNCE
        };
        let queued = self.runtime_state.semantic.as_ref().is_some_and(|service| {
            service.query(SemanticQuery {
                generation,
                text: semantic_query.positive,
                negative: semantic_query.negative,
                exclusions: semantic_query.exclusions,
                top_k,
                max_results: 256,
                debounce,
            })
        });
        if !queued {
            self.tags.semantic.pending = false;
            self.tags.semantic.resolved = false;
            self.tags.semantic.error = Some(String::from("semantic search service stopped"));
            self.tags.semantic.ranked.clear();
            self.tags.semantic.exclusions.clear();
            self.runtime_state.semantic = None;
        }
    }

    fn holds_described(&self) -> bool {
        self.tags.pending_value.as_ref().is_some_and(|pending| {
            pending.mode == SearchMode::Describe && pending.text == self.tags.semantic.search
        })
    }

    pub(in crate::app) fn cancel_semantic_request(&mut self) {
        self.tags.semantic.generation = self.tags.semantic.generation.wrapping_add(1);
        self.tags.semantic.pending = false;
    }

    pub(in crate::app) fn rank_workshop(&mut self, fields: &FieldQuery) {
        self.clear_semantic_search();
        self.tags.semantic.ranked = self
            .library_session
            .library
            .catalog()
            .items
            .iter()
            .filter(|item| fields.matches(item))
            .map(|item| item.key.clone())
            .collect();
        self.tags.semantic.resolved = true;
        self.scene.mark_typed();
        self.refilter_semantic_from_start();
    }

    pub(in crate::app) fn apply_semantic_result(&mut self, mut result: SemanticResult) {
        if !self.config.flag_default_true(skwd_config::keys::semantic::ENABLED)
            || self.tags.search_mode != SearchMode::Describe
            || result.generation != self.tags.semantic.generation
        {
            return;
        }
        self.tags.semantic.pending = false;
        self.tags.semantic.query_ms = result.query_ms;
        self.tags.semantic.search_ms = result.search_ms;
        if let Some(error) = result.error {
            warn!("semantic search failed: {error}");
            self.tags.semantic.error = Some(error);
            self.tags.semantic.resolved = false;
            self.tags.semantic.ranked.clear();
            self.tags.semantic.exclusions.clear();
            self.runtime_state.semantic = None;
        } else {
            self.tags.semantic.error = None;
            if !result.exclusions.is_empty() {
                let tags = &self.library_session.library.catalog().tags;
                result.keys.retain(|key| {
                    tags.get(key).is_none_or(|item_tags| {
                        !result
                            .exclusions
                            .iter()
                            .any(|excluded| item_tags.iter().any(|tag| tag == excluded))
                    })
                });
            }
            self.tags.semantic.exclusions = result.exclusions;
            self.tags.semantic.ranked = result.keys;
            self.tags.semantic.resolved = true;
        }
        self.scene.mark_typed();
        self.refilter_semantic_from_start();
        self.retick();
    }

    pub(in crate::app) fn sync_semantic_enabled(&mut self) {
        if !self.config.flag_default_true(skwd_config::keys::semantic::ENABLED) {
            self.clear_semantic_search();
            self.tags.search_mode = SearchMode::Tags;
            self.tags.semantic.search.clear();
            self.tags.tag_search = sync_library_search(
                &self.library_session.filters.tags,
                &self.library_session.filters.fields,
            );
            self.refilter_from_start();
            self.chrome.bar.cache.clear();
            self.retick();
        }
    }

    pub(in crate::app) fn clear_semantic_search(&mut self) {
        self.tags.semantic.generation = self.tags.semantic.generation.wrapping_add(1);
        self.tags.semantic.pending = false;
        self.tags.semantic.resolved = false;
        self.tags.semantic.error = None;
        self.tags.semantic.ranked.clear();
        self.tags.semantic.exclusions.clear();
        self.tags.semantic.sort_override = false;
        self.tags.semantic.query_ms = 0.0;
        self.tags.semantic.search_ms = 0.0;
        self.runtime_state.semantic = None;
    }
}

pub(in crate::app) fn workshop_query(text: &str) -> String {
    if !text.trim().bytes().all(|byte| byte.is_ascii_digit())
        && let Some(id) = wall_proto::workshop_id(text)
    {
        format!("{WORKSHOP_KEY}:{id}")
    } else {
        text.to_string()
    }
}

pub(in crate::app) fn described_id(text: &str) -> Option<FieldQuery> {
    let query = workshop_query(text);
    is_workshop_query(&query).then(|| parse_field_query(&query))
}
