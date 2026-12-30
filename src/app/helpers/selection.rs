use std::sync::PoisonError;

use iced::Task;
use log::info;
use paper_control::VideoStart;
use serde_json::json;
use wall_proto::apply_fields::{ANCHOR_MS, START_MS};
use wall_proto::rpc_params::{HIDDEN, KEY};

use crate::app::state::Pick;
use crate::domain::library::catalog::{Wallpaper, WallpaperKind};

use super::super::{App, Message};
use crate::infrastructure::capabilities::{AssetsKey, AssetsQuery};
use crate::infrastructure::runtime::Wake;

const ASSETS_THREAD: &str = "skwd-we-assets";
use wall_proto::apply_fields;

const CONCEAL_PAD_MS: u64 = 700;

pub(crate) fn apply_params(
    item: &Wallpaper,
    neighbors: Vec<String>,
    start: Option<VideoStart>,
) -> serde_json::Value {
    let mut params = match item.kind.as_str() {
        wall_proto::kind::WE => {
            json!({"type": wall_proto::kind::WE, "we_id": item.we_id.clone(), "screens": []})
        }
        wall_proto::kind::VIDEO => {
            let mut params = json!({"type": wall_proto::kind::VIDEO, "path": item.path.clone()});
            if let Some(start) = start {
                params[START_MS] = json!(start.start_ms);
                if let Some(anchor) = start.anchor_ms {
                    params[ANCHOR_MS] = json!(anchor);
                }
            }
            params
        }
        _ => json!({"type": wall_proto::kind::STATIC, "path": item.path.clone()}),
    };
    if !neighbors.is_empty() && item.kind != WallpaperKind::We {
        let list = neighbors.into_iter().map(serde_json::Value::String).collect();
        params["neighbors"] = serde_json::Value::Array(list);
    }
    params
}

pub(crate) fn toggle_favourite(app: &mut App, filtered_index: usize) {
    let Some(&source_index) = app.library_session.filtered.get(filtered_index) else {
        return;
    };
    let key = app.library_session.library.catalog().items[source_index as usize].key.clone();
    let favourite = app.library_session.library.toggle_favourite(&key);
    app.send("wall.set_favourite", json!({ "key": key, "favourite": favourite }));
    app.scene.set_favourite(favourite);
    app.retick();
}

pub(crate) fn send_hidden(app: &mut App, key: &str, hidden: bool) {
    app.send(wall_proto::rpc::WALL_SET_HIDDEN, json!({ KEY: key, HIDDEN: hidden }));
}

pub(crate) fn toggle_hidden(app: &mut App, filtered_index: usize) {
    let Some(&source_index) = app.library_session.filtered.get(filtered_index) else {
        return;
    };
    let key = app.library_session.library.catalog().items[source_index as usize].key.clone();
    let hidden = app.library_session.library.toggle_hidden(&key);
    send_hidden(app, &key, hidden);
    if hidden && !app.library_session.filters.reveal {
        app.close_flip_after_removal();
    }
    app.rebuild_folder_options();
    app.refilter();
    app.chrome.cache.clear();
    app.chrome.bar.cache.clear();
    app.retick();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Pick,
    Other,
}

impl App {
    pub(in crate::app) fn acting(&self) -> usize {
        self.scene.acting(self.library_session.filtered.len())
    }
}

pub(crate) fn apply_task(app: &mut App, filtered_index: usize) -> Task<Message> {
    apply_at(app, filtered_index, Origin::Other)
}

pub(crate) fn pick_task(app: &mut App, filtered_index: usize) -> Task<Message> {
    let origin = if filtered_index == app.scene.current { Origin::Pick } else { Origin::Other };
    apply_at(app, filtered_index, origin)
}

fn apply_at(app: &mut App, filtered_index: usize, origin: Origin) -> Task<Message> {
    let Some(&catalog_index) = app.library_session.filtered.get(filtered_index) else {
        return Task::none();
    };
    app.scene.set_current(filtered_index, app.library_session.filtered.len());
    let item = app.library_session.library.catalog().items[catalog_index as usize].clone();
    let start = shown_start(app, catalog_index);
    apply(app, &item, origin, start)
}

fn shown_start(app: &App, store: u32) -> Option<VideoStart> {
    let token = app.scene.play_token(store)?;
    app.preview_resources.feed.lock().unwrap_or_else(PoisonError::into_inner).shown(token)
}

pub(crate) fn apply_item(app: &mut App, item: &Wallpaper) -> Task<Message> {
    apply(app, item, Origin::Other, None)
}

fn apply(
    app: &mut App,
    item: &Wallpaper,
    origin: Origin,
    start: Option<VideoStart>,
) -> Task<Message> {
    if app.panels.arrange.is_some() || app.scene.exiting() {
        return Task::none();
    }
    let neighbors = collect_neighbors(app, &item.path);
    let mut params = apply_params(item, neighbors, start);
    let from = start
        .filter(|_| params.get(START_MS).is_some())
        .map(|start| {
            format!(" from {}ms shown at {}ms", start.start_ms, start.anchor_ms.unwrap_or_default())
        })
        .unwrap_or_default();
    info!("apply {} ({}){from}", item.name, item.kind.as_str());
    let applied_key = item.key.clone();
    if !app.scope_picker_apply(&mut params) {
        return Task::none();
    }
    if matches!(
        app.config.str_path(skwd_config::keys::selector::START_POSITION).as_str(),
        "applied" | "browsing"
    ) {
        app.config.save_state(skwd_config::keys::selector::LAST_APPLIED_KEY, json!(applied_key));
    }
    let offer = super::handover::offer(app, item, &params);
    app.scene.offer_handover(offer);
    let exiting = origin == Origin::Pick && app.scene.begin_exit(app.runtime_state.clock.now());
    if exiting || app.config.close_on_selection() {
        app.hand_notice(&mut params);
    }
    if exiting {
        app.runtime_state.mirror.picked = Some(Pick {
            key: item.key.clone(),
            applied_key: item.applied_key(),
            path: item.path.clone(),
        });
        super::handover::begin(app, params.clone());
    } else if app.call_apply(params.clone()) == 0 {
        app.retick();
        return Task::none();
    }
    app.daemon.last_wallpaper = Some(params);
    if app.scene.mode == crate::frontend::scene::layout::Mode::Sandy
        && app.config.flag_default_config(skwd_config::keys::transition::ENABLED)
    {
        let duration = app.config.transition_duration_ms();
        app.scene.conceal_hero(
            std::time::Instant::now() + std::time::Duration::from_millis(duration + CONCEAL_PAD_MS),
        );
    }
    if app.config.close_on_selection() && !exiting {
        crate::app::warm::request_hide(app);
    }
    app.retick();
    Task::none()
}

pub(crate) fn collect_neighbors(app: &App, path: &str) -> Vec<String> {
    let count = app.library_session.filtered.len();
    if count == 0 || path.is_empty() {
        return Vec::new();
    }
    let Some(index) = app.library_session.filtered.iter().position(|&source_index| {
        app.library_session.library.catalog().items[source_index as usize].path == path
    }) else {
        return Vec::new();
    };
    let mut picks = Vec::new();
    let max = 20;
    let mut step = 1;
    while picks.len() < max && step < count {
        let forward = index + step;
        if forward < count {
            push_neighbor(app, forward, path, &mut picks);
            if picks.len() >= max {
                break;
            }
        }
        if let Some(backward) = index.checked_sub(step) {
            push_neighbor(app, backward, path, &mut picks);
        }
        step += 1;
    }
    picks
}

fn push_neighbor(app: &App, filtered_index: usize, path: &str, picks: &mut Vec<String>) {
    let other = &app.library_session.library.catalog().items
        [app.library_session.filtered[filtered_index] as usize]
        .path;
    if !other.is_empty() && other != path {
        picks.push(other.clone());
    }
}

impl App {
    pub(in crate::app) fn we_assets_missing(&mut self, scene: &str) -> bool {
        let setting = self.config.str_path(skwd_config::keys::paths::STEAM_WE_ASSETS);
        let key =
            crate::infrastructure::capabilities::assets_key(&self.assets_query(&setting, scene));
        if let Some(missing) = self.runtime_state.we_assets.known(&key) {
            return missing;
        }
        self.look_up_assets(key, &setting, scene);
        false
    }

    fn apply_assets_missing(&mut self, scene: &str) -> bool {
        let setting = self.config.str_path(skwd_config::keys::paths::STEAM_WE_ASSETS);
        let key =
            crate::infrastructure::capabilities::assets_key(&self.assets_query(&setting, scene));
        let known = self.runtime_state.we_assets.known(&key);
        if known.is_none() {
            self.runtime_state.we_assets.warn_when(key.clone());
        }
        self.look_up_assets(key, &setting, scene);
        known.unwrap_or(false)
    }

    pub(in crate::app) fn look_up_assets(&mut self, key: AssetsKey, setting: &str, scene: &str) {
        if !self.runtime_state.we_assets.ask(key.clone()) {
            return;
        }
        let (home, setting, scene) =
            (self.runtime_state.home.clone(), setting.to_owned(), scene.to_owned());
        let env = self.runtime_state.we_assets_env.clone();
        let wake = self.runtime_state.wake_tx.clone();
        let spawned =
            std::thread::Builder::new().name(String::from(ASSETS_THREAD)).spawn(move || {
                let missing =
                    crate::infrastructure::capabilities::we_assets_missing(&AssetsQuery {
                        home: &home,
                        setting: &setting,
                        env: env.as_deref(),
                        scene: &scene,
                    });
                let _ = wake.unbounded_send(Wake::WeAssets(key, missing));
            });
        if let Err(error) = spawned {
            log::warn!("we assets: lookup thread failed: {error}");
        }
    }

    fn assets_query<'a>(&'a self, setting: &'a str, scene: &'a str) -> AssetsQuery<'a> {
        AssetsQuery {
            home: &self.runtime_state.home,
            setting,
            env: self.runtime_state.we_assets_env.as_deref(),
            scene,
        }
    }

    pub(in crate::app) fn workshop_dir(&self) -> String {
        skwd_config::workshop_dir(
            &self.config.str_path(skwd_config::keys::paths::STEAM_WORKSHOP),
            &self.config.str_path(skwd_config::keys::paths::STEAM),
            &self.runtime_state.home,
        )
        .to_string_lossy()
        .into_owned()
    }

    pub(in crate::app) fn apply_lacks_assets(&mut self, params: &serde_json::Value) -> bool {
        if params[apply_fields::TYPE] != wall_proto::kind::WE {
            return false;
        }
        let Some(id) = params[apply_fields::WE_ID].as_str() else {
            return false;
        };
        let items = &self.library_session.library.catalog().items;
        let scanned =
            items.iter().find(|item| item.kind == WallpaperKind::We && item.engine_id() == id);
        let scene = match scanned {
            Some(item) if item.effective_kind() == WallpaperKind::We => item.path.clone(),
            None if self.source_browser.is_workshop_scene(id) => self.workshop_dir(),
            _ => return false,
        };
        self.apply_assets_missing(&scene)
    }

    pub(in crate::app) fn warm_we_assets(&mut self) {
        let scenes: std::collections::BTreeSet<String> = self
            .library_session
            .library
            .catalog()
            .items
            .iter()
            .filter(|item| item.effective_kind() == WallpaperKind::We)
            .map(|item| item.path.clone())
            .collect();
        for scene in scenes {
            self.we_assets_missing(&scene);
        }
    }

    pub(crate) fn scope_picker_apply(&mut self, params: &mut serde_json::Value) -> bool {
        if !self.config.flag_default_config(skwd_config::keys::general::APPLY_ON_PICKER_MONITOR) {
            return true;
        }
        self.runtime_state.picker_output = self.runtime_state.picker_output();
        let Some(output) =
            self.runtime_state.picker_output.as_deref().filter(|name| !name.is_empty())
        else {
            self.show_toast(crate::i18n::tr("status-picker-monitor-unavailable"));
            return false;
        };
        params[super::handover::OUTPUT_FIELD] = json!(output);
        if let Some(fields) = params.as_object_mut() {
            fields.remove("screens");
        }
        true
    }
}
