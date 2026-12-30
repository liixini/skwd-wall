use log::{info, warn};
use serde::Deserialize;
use serde_json::{Value, json};
use wall_proto::ev;

use crate::contracts::browser::{ApplyTarget, DownloadStatus, DownloadUpdate};
use crate::contracts::daemon::{TaskState, TaskStatus};
use crate::domain::library::filter::insert_index;
use crate::frontend::theme::Palette;
use crate::infrastructure::library::{LibraryPaths, decode_cached};

use super::super::{App, Deferred, Pending, SearchMode, needs_list_refresh};
use super::{APPLY_FAILED, apply_error_message};

const SCAN_FAILURES: &str = "status-scan-failed";
const THEME_NOT_APPLIED: &str = "status-theme-failed-detail";
const THEME_FELL_BACK: &str = "status-theme-backend-failed";
const THEME_NOTE: &str = "status-theme-note";
const THEME_FAILED: &str = "status-theme-failed";
const THEME_BACKEND_MISSING: &str = "status-theme-backend-missing";
const THEME_NOCTALIA_STOPPED: &str = "status-theme-noctalia-stopped";
const THEME_DMS_STOPPED: &str = "status-theme-dms-stopped";
const THEME_STUDIO_FELL_BACK: &str = "status-theme-studio-fell-back";
const THEME_CUSTOM_EMPTY: &str = "status-theme-custom-empty";
const THEME_NOT_FOUND: &str = "status-theme-not-found";
const THEME_NOCTALIA_REFUSED: &str = "status-theme-noctalia-refused";
const THEME_NOCTALIA_SETTINGS: &str = "status-theme-noctalia-settings";
const THEME_SHELL_NOT_STARTED: &str = "status-theme-shell-not-started";
const THEME_OUTPUT_INVALID: &str = "status-theme-output-invalid";
const THEME_PROGRAM_FAILED: &str = "status-theme-program-failed";
const THEME_FALLBACK_FAILED: &str = "status-theme-fallback-failed";
const THEME_DMS_DISABLED: &str = "status-theme-dms-disabled";
const THEME_DMS_TEMPLATES: &str = "status-theme-dms-templates";
const THEME_DMS_SETTINGS: &str = "status-theme-dms-settings";
const THEME_PALETTE_INCOMPLETE: &str = "status-theme-palette-incomplete";
const THEME_IMAGE_UNREADABLE: &str = "status-theme-image-unreadable";
const THEME_WRITE_FAILED: &str = "status-theme-write-failed";

impl App {
    pub(in crate::app) fn on_event(&mut self, name: &str, data: &Value) {
        match name {
            ev::REMOVED | ev::FILE_REMOVED | ev::FOLDER_REMOVED => self.on_removal(name, data),
            ev::PLAYBACK => {
                if let Ok(mut status) =
                    serde_json::from_value::<crate::contracts::daemon::PlaybackStatus>(data.clone())
                {
                    status.available_processes =
                        std::mem::take(&mut self.daemon.playback.available_processes);
                    self.daemon.playback = status;
                    if self.panels.audio.is_some() {
                        self.call_tracked("wall.outputs", json!({}), Pending::AudioOutputs);
                    }
                    if self.panels.effects.is_some() || self.panels.settings.open {
                        self.call_tracked("wall.outputs", json!({}), Pending::Outputs);
                    }
                    self.retick();
                }
            }
            ev::REMOTE_THUMB => self.on_remote_thumb(data),
            ev::PREVIEW_READY => {
                let Ok(payload) = ev::PreviewReady::deserialize(data) else { return };
                let source = crate::contracts::browser::Source::from_key(&payload.source)
                    .or_else(|| self.source_browser.media.key.as_ref().map(|key| key.source));
                let Some(source) = source else { return };
                let url = if payload.url.is_empty() {
                    let Some(active) = self.source_browser.media.key.as_ref() else { return };
                    active.url.clone()
                } else {
                    payload.url
                };
                self.adopt_browser_preview(
                    &crate::contracts::browser::PreviewIdentity { source, id: payload.id, url },
                    &payload.path,
                    (!payload.error.is_empty()).then_some(payload.error),
                );
            }
            ev::DOWNLOAD => self.on_download(data),
            ev::TASK_STATUS => self.on_task_status(data),
            ev::WATCH_STATUS => {
                let Ok(status) = crate::infrastructure::rpc_results::decode_library_watch(data)
                else {
                    return;
                };
                self.daemon.library_watch = Some(status);
                self.scene.touch();
                self.retick();
            }
            ev::CACHED => {
                self.finish_removals();
                self.on_cached(data);
            }
            ev::THUMBNAIL_UPDATED => {
                let Ok(event) = ev::ThumbnailUpdated::deserialize(data) else { return };
                let Some(index) = self.library_session.library.update_thumbnail(
                    &event.key,
                    event.thumb.as_deref(),
                    event.generated,
                ) else {
                    return;
                };
                if let Some(atlas) = self.preview_resources.atlas.as_mut() {
                    atlas.near.release(index);
                    atlas.far.release(index);
                    atlas.failed.remove(&index);
                    atlas.near_failed.remove(&index);
                }
                self.scene.touch();
                self.retick();
            }
            ev::UNSUBSCRIBED => {
                if ev::Unsubscribed::deserialize(data).unwrap_or_default().warn {
                    self.show_toast(crate::i18n::tr("status-unsubscribe-failed"));
                    self.scene.touch();
                    self.retick();
                }
            }
            ev::FILE_RENAMED => {
                self.finish_removals();
                let payload = ev::FileRenamed::deserialize(data).unwrap_or_default();
                if !payload.old_name.is_empty() && !payload.new_name.is_empty() {
                    let paths = LibraryPaths::new(
                        &self.library_session.wallpaper_dir,
                        &self.library_session.video_dir,
                    );
                    let new_path = paths.renamed_static_path(&payload.new_name);
                    self.library_session.library.rename_file(
                        &payload.old_name,
                        &payload.new_name,
                        &new_path,
                        crate::backend::picker::library::RenameMetadata {
                            mtime: payload.mtime,
                            filesize: payload.filesize as i64,
                            width: i64::from(payload.width),
                            height: i64::from(payload.height),
                        },
                    );
                    if self
                        .runtime_state
                        .demo
                        .as_ref()
                        .is_some_and(|session| session.allowed_keys.is_some())
                    {
                        self.refilter_after_removal();
                    }
                }
            }
            ev::APPLIED => self.on_applied(data),
            ev::THEME_DONE => self.on_theme_done(data),
            ev::APP_THEME_WRITTEN | ev::APP_THEMES_REFRESHED => {
                let decoded = if name == ev::APP_THEME_WRITTEN {
                    crate::infrastructure::rpc_results::decode_app_theme_written(data)
                } else {
                    crate::infrastructure::rpc_results::decode_app_themes_refreshed(data)
                };
                let Ok((target, reply)) = decoded else { return };
                if self.daemon.app_theme_write.as_ref() == Some(&target) {
                    self.adopt_app_themes(reply);
                }
            }
            ev::APPLY_RESULT => self.on_apply_result(data),
            ev::TRANSITION_START => {
                if let Ok(payload) = ev::TransitionStart::deserialize(data) {
                    crate::app::helpers::handover::started(self, &payload);
                }
            }
            ev::HIDE | ev::TOGGLE => {
                info!("daemon requested hide");
                crate::app::warm::request_hide(self);
            }
            ev::SCAN_DONE => self.on_scan_done(data),
            ev::SEMANTIC_INDEX_READY => {
                info!("semantic index updated by daemon");
                self.runtime_state.semantic = None;
                if self.tags.search_mode == SearchMode::Describe
                    && !self.tags.semantic.search.trim().is_empty()
                {
                    self.request_semantic_search();
                }
            }
            ev::CONFIG_CHANGED => {
                let outdoor_mode = self.outdoor_mode();
                let location_key = self.outdoor_location_key();
                if self.adopt_external_config() {
                    crate::app::update::reread_search(self);
                }
                if self.panels.settings.open || self.flipped_pin_key().is_some() {
                    let key = self.drawing_selection().unwrap_or_default().to_string();
                    self.request_plan(key);
                }
                let context_changed = outdoor_mode != self.outdoor_mode()
                    || (self.outdoor_mode() && location_key != self.outdoor_location_key());
                if context_changed {
                    self.daemon.weather = None;
                }
                self.call_tracked(wall_proto::rpc::WALL_WEATHER, json!({}), Pending::Weather);
                self.call_tracked(
                    wall_proto::rpc::PLAYLIST_LIST,
                    json!({}),
                    Pending::WeatherPlaylists,
                );
                if ev::ConfigChanged::deserialize(data).unwrap_or_default().library_changed
                    && outdoor_mode == self.outdoor_mode()
                {
                    self.daemon.pending.retain(|_, pending| *pending != Pending::List);
                    self.request_library_list();
                }
            }
            ev::WEATHER_CHANGED => {
                self.call_tracked(wall_proto::rpc::WALL_WEATHER, json!({}), Pending::Weather);
            }
            ev::DRAWING_STATUS => {
                let decoded = crate::infrastructure::rpc_results::decode_drawing_status(data);
                if let Ok(status) = &decoded {
                    crate::app::helpers::upgrade::status(self, status);
                }
                if self.panels.settings.open {
                    self.request_drawing_status();
                } else if let Ok(status) = decoded
                    && self.flipped_pin_key() == Some(status.key.as_str())
                {
                    if matches!(
                        status.phase,
                        wall_proto::drawing::Phase::Ready
                            | wall_proto::drawing::Phase::Failed
                            | wall_proto::drawing::Phase::Cancelled
                            | wall_proto::drawing::Phase::Paused
                    ) {
                        self.request_drawing_status();
                    } else {
                        self.adopt_drawing_status(status);
                    }
                }
            }
            ev::OUTPUTS_CHANGED => {
                self.call_tracked("wall.outputs", json!({}), Pending::Outputs);
                crate::app::helpers::request_activities(self);
                if self.panels.audio.is_some() {
                    self.call_tracked("wall.outputs", json!({}), Pending::AudioOutputs);
                }
            }
            ev::POWER_CHANGED => {
                let Ok(payload) = ev::PowerChanged::deserialize(data) else { return };
                if self.config.set_on_battery_power(payload.on_battery) {
                    info!(
                        "picker power policy changed to {}",
                        if payload.on_battery { "battery" } else { "external power" }
                    );
                    self.scene.set_live_preview_fps(self.config.video_preview_fps());
                    self.chrome.bar.cache.clear();
                    self.scene.touch();
                    self.retick();
                }
            }
            _ => {}
        }
    }

    fn on_remote_thumb(&mut self, data: &Value) {
        let Ok(payload) = ev::RemoteThumb::deserialize(data) else {
            return;
        };
        let motion = self.source_browser.motion;
        let active =
            self.source_browser.browser.as_ref().is_some_and(|browser| {
                browser.session.items.iter().any(|item| item.id == payload.id)
            });
        let br = if active {
            self.source_browser.browser.as_mut()
        } else {
            self.source_browser
                .tabs
                .values_mut()
                .find(|browser| browser.session.items.iter().any(|item| item.id == payload.id))
        };
        let Some(br) = br else {
            return;
        };
        if payload.path.is_empty() {
            if let Some(it) = br.item_mut(&payload.id) {
                it.thumb_failed = true;
            }
            return;
        }
        let mut became_ready = false;
        if let Some(it) = br.item_mut(&payload.id) {
            it.thumb_path.clone_from(&payload.path);
            it.thumb_failed = false;
            if !it.thumb_ready {
                it.thumb_ready = true;
                became_ready = true;
            }
        }
        if !became_ready {
            return;
        }
        let source = br.source.key().to_string();
        let mut spring = motion.spring(0.0, crate::frontend::animation::MotionTier::Standard);
        spring.retarget(1.0);
        br.view.thumb_fades.insert(payload.id.clone(), spring);
        if active {
            self.source_browser.wall.update_thumb(&source, &payload.id, &payload.path);
        }
        self.retick();
    }

    fn on_download(&mut self, data: &Value) {
        let Some(update) = crate::infrastructure::browser::decode_download_event(data) else {
            return;
        };
        let state = match update.status {
            DownloadStatus::Done => TaskState::Completed,
            DownloadStatus::Failed => TaskState::Failed,
            _ => TaskState::Running,
        };
        let mut task = TaskStatus::running(
            format!("download:{}", update.id),
            "download",
            crate::i18n::tr("status-download-wallpaper"),
        );
        task.state = state;
        task.progress = update.progress.map_or(0, |value| (value * 100.0) as u64);
        task.total = u64::from(update.progress.is_some()) * 100;
        task.detail = update.message.clone().unwrap_or_else(|| update.id.clone());
        self.daemon.tasks.update(task);
        self.chrome.bar.cache.clear();
        let apply = self
            .source_browser
            .browser_for_download_mut(&update.id)
            .and_then(|br| download_update(br, &update));
        if let Some(target) = apply {
            let mut params = crate::infrastructure::browser::encode_apply(&target);
            if !self.scope_picker_apply(&mut params) {
                return;
            }
            self.apply_from_browser(params);
        }
    }

    fn on_task_status(&mut self, data: &Value) {
        match crate::infrastructure::rpc_results::decode_task_status(data) {
            Ok(task) => {
                self.daemon.tasks.update(task);
                crate::app::helpers::upgrade::task(self);
                self.chrome.bar.cache.clear();
                self.retick();
            }
            Err(error) => warn!("invalid task status event: {error}"),
        }
    }

    fn on_cached(&mut self, data: &Value) {
        let paths =
            LibraryPaths::new(&self.library_session.wallpaper_dir, &self.library_session.video_dir);
        let Some(wallpaper) = decode_cached(data, paths) else {
            return;
        };
        if !self.library_session.library.insert(wallpaper) {
            return;
        }
        self.forget_facets();
        let new_idx = (self.library_session.library.catalog().items.len() - 1) as u32;
        let visible = self.filtered_indices().contains(&new_idx);
        if visible {
            let head = usize::from(self.library_session.lifted.is_some());
            let pos = head
                + insert_index(
                    self.library_session.library.catalog(),
                    &self.library_session.filters,
                    &self.library_session.filtered[head..],
                    new_idx,
                );
            self.library_session.filtered.insert(pos, new_idx);
            self.library_session.visible_count = self.library_session.filtered.len();
            self.scene.shift_after_insert(pos);
            self.scene.touch();
        }
    }

    fn on_removal(&mut self, name: &str, data: &Value) {
        let replays = self.scene.mode.nests();
        if !replays && !self.scene.exiting() {
            self.drop_removed(name, data);
            return;
        }
        self.library_session.deferred.push(Deferred::Event(name.to_owned(), data.clone()));
        if !self.scene.exiting() {
            let leaving = self.removed_keys(name, data);
            self.library_session.leaving.extend(leaving);
            self.refilter_after_removal();
            self.flush_deferred();
        }
    }

    fn removed_keys(&self, name: &str, data: &Value) -> Vec<String> {
        let items = &self.library_session.library.catalog().items;
        if name == ev::REMOVED {
            return ev::Removed::deserialize(data).map(|gone| gone.key).into_iter().collect();
        }
        if name == ev::FILE_REMOVED {
            let gone = ev::FileRemoved::deserialize(data).unwrap_or_default();
            let item = items.iter().rfind(|item| item.name == gone.name);
            return item.map(|item| item.key.clone()).into_iter().collect();
        }
        let gone = ev::FolderRemoved::deserialize(data).unwrap_or_default();
        let inside = items.iter().filter(|item| gone.names.contains(&item.name));
        inside.map(|item| item.key.clone()).collect()
    }

    pub(super) fn drop_removed(&mut self, name: &str, data: &Value) {
        match name {
            ev::REMOVED => {
                let Ok(payload) = ev::Removed::deserialize(data) else { return };
                if !self.remapped(|app| app.library_session.library.remove_by_key(&payload.key)) {
                    return;
                }
                let left = self.library_session.library.catalog().items.len();
                info!("removed {} incrementally ({left} items left)", payload.key);
            }
            ev::FILE_REMOVED => {
                let Ok(payload) = ev::FileRemoved::deserialize(data) else { return };
                self.remapped(|app| app.library_session.library.remove_file(&payload.name));
            }
            _ => {
                let payload = ev::FolderRemoved::deserialize(data).unwrap_or_default();
                if payload.names.is_empty() {
                    return;
                }
                self.remapped(|app| app.library_session.library.remove_folder(&payload.names));
            }
        }
        self.refilter_after_removal();
    }

    fn on_applied(&mut self, data: &Value) {
        let payload = ev::Applied::deserialize(data).unwrap_or_default();
        let active =
            payload.kind == wall_proto::kind::VIDEO || payload.kind == wall_proto::kind::WE;
        let playing = active
            && !payload.mute.unwrap_or_else(|| self.config.wallpaper_mute())
            && payload
                .volume
                .map_or_else(|| self.config.wallpaper_volume(), |volume| volume as u32)
                > 0;
        if active != self.panels.audio_active || playing != self.panels.audio_playing {
            self.panels.audio_active = active;
            self.panels.audio_playing = playing;
            self.chrome.bar.cache.clear();
        }
        let recorded = self.library_session.library.record_applied(
            &payload.key,
            payload.we_id.as_deref().unwrap_or_default(),
            payload.name.as_deref().unwrap_or_default(),
        );
        if recorded.is_some() && self.library_session.filters.sort == "recent" {
            self.refilter();
        }
        let played = payload.transition.as_ref();
        let warned =
            played.is_some_and(|played| crate::app::helpers::upgrade::fell_back(self, played));
        if let Some(notice) = played
            .filter(|_| !warned && !self.runtime_state.notice_handed)
            .and_then(crate::frontend::settings::unprepared_notice)
        {
            self.show_toast(notice);
        }
        self.call_tracked("wall.outputs", json!({}), Pending::Outputs);
        self.reload_palette();
        self.theme.preview_target = None;
        self.theme.hover_since = None;
        self.scene.touch();
        crate::app::helpers::lighthouse::event(self, &payload);
    }

    fn reload_palette(&mut self) {
        let colors = crate::infrastructure::theme::read_palette(&self.config.cache_dir());
        let spec = colors.as_ref().map(crate::infrastructure::theme::decode_palette);
        self.theme.base_palette = Palette::from_spec(&spec.unwrap_or_default());
        self.theme.colors = colors;
    }

    fn on_theme_done(&mut self, data: &Value) {
        if self.panels.settings.open {
            self.call_tracked("theme.apps", serde_json::json!({}), Pending::AppThemes);
        }
        let payload = ev::ThemeDone::deserialize(data).unwrap_or_default();
        let detail = payload.reason.as_deref().map(wall_proto::redact_sensitive);
        let detail = detail.as_deref();
        if let Some(notice) = theme_notice(&payload, detail) {
            warn!(
                "theme: {:?} asked {}, used {}: {:?} {detail:?}",
                payload.source, payload.requested, payload.backend, payload.reason_kind
            );
            self.show_toast(notice);
        }
        if !payload.ok {
            self.scene.touch();
            self.retick();
            return;
        }
        self.reload_palette();
        info!(
            "theme_done: base primary=({:.2},{:.2},{:.2}) preview_target={:?}",
            self.theme.base_palette.primary.r,
            self.theme.base_palette.primary.g,
            self.theme.base_palette.primary.b,
            self.theme.preview_target
        );
        if self.theme.preview_target.is_none() {
            let palette = self.theme.base_palette;
            self.start_fade(&palette);
        }
        if self.theme.bar_open {
            self.set_base_swatch();
            self.chrome.bar.cache.clear();
        }
        self.scene.touch();
        self.retick();
    }

    fn on_apply_result(&mut self, data: &Value) {
        match crate::infrastructure::rpc_results::decode_activity_event(data) {
            Ok(Some(event)) => {
                self.on_activity_apply_event(event);
                return;
            }
            Err(_) => return,
            Ok(None) => {}
        }
        let Ok(payload) = ev::ApplyResult::deserialize(data) else {
            return;
        };
        if !payload.ok {
            let id = payload.request_id;
            let own = self
                .daemon
                .pending
                .get(&id)
                .and_then(Pending::apply_token)
                .is_some_and(|token| payload.apply_token.as_deref() == Some(token));
            if own && let Some(Pending::LighthouseApply { .. }) = self.daemon.pending.remove(&id) {
                crate::app::helpers::lighthouse::unwind(self);
            }
            let kind = payload.error_kind.as_deref().unwrap_or(APPLY_FAILED);
            self.apply_failed(kind, payload.detail.as_deref().unwrap_or(""));
        }
    }

    pub(in crate::app) fn apply_failed(&mut self, kind: &str, detail: &str) {
        self.scene.reveal_hero();
        self.show_toast(apply_error_message(kind, detail));
        self.scene.touch();
    }

    fn on_scan_done(&mut self, data: &Value) {
        let payload = ev::ScanDone::deserialize(data).unwrap_or_default();
        if payload.disk_full {
            self.show_toast(crate::i18n::tr("status-disk-full"));
        } else if payload.failed > 0 {
            let count = payload.failed.to_string();
            self.show_toast(crate::i18n::tr_args!(SCAN_FAILURES, count => count));
        }
        let count = payload.count as usize;
        let total = payload.total.filter(|val| *val >= 0).map(|val| val as usize);
        let have = self.library_session.library.catalog().items.len();
        if !needs_list_refresh(have, count, total) {
            info!("scan_done: {count} items, library already in sync");
            if self.coverage_wanted() {
                self.request_coverage();
            }
            return;
        }
        info!("scan_done: scanner has {count} items, catalog has {have}; refreshing list");
        self.request_library_list();
    }

    pub(in crate::app) fn request_library_list(&mut self) {
        self.call_tracked(wall_proto::rpc::WALL_LIST, json!({"favourites": false}), Pending::List);
    }
}

fn theme_notice(done: &ev::ThemeDone, detail: Option<&str>) -> Option<String> {
    let Some(key) = done.reason_kind.and_then(reason_key) else {
        return if done.ok {
            theme_caveat(&done.requested, &done.backend, detail)
        } else {
            Some(theme_failure(detail))
        };
    };
    Some(crate::i18n::tr_args!(
        key,
        requested => done.requested.as_str(),
        effective => done.backend.as_str(),
        detail => detail.unwrap_or_default(),
    ))
}

const fn reason_key(kind: ev::ThemeReason) -> Option<&'static str> {
    use ev::ThemeReason as Reason;
    Some(match kind {
        Reason::NoctaliaNotRunning => THEME_NOCTALIA_STOPPED,
        Reason::DmsNotRunning => THEME_DMS_STOPPED,
        Reason::BackendUnavailable => THEME_BACKEND_MISSING,
        Reason::GeneratorFailed => THEME_FELL_BACK,
        Reason::StudioMethodFellBack => THEME_STUDIO_FELL_BACK,
        Reason::CustomThemeEmpty => THEME_CUSTOM_EMPTY,
        Reason::ThemeNotFound => THEME_NOT_FOUND,
        Reason::NoctaliaRefused => THEME_NOCTALIA_REFUSED,
        Reason::NoctaliaSettingsUnwritable => THEME_NOCTALIA_SETTINGS,
        Reason::ShellDidNotStart => THEME_SHELL_NOT_STARTED,
        Reason::GeneratorOutputInvalid => THEME_OUTPUT_INVALID,
        Reason::ProgramFailed => THEME_PROGRAM_FAILED,
        Reason::FallbackFailed => THEME_FALLBACK_FAILED,
        Reason::DmsGenerationDisabled => THEME_DMS_DISABLED,
        Reason::DmsTemplatesMissing => THEME_DMS_TEMPLATES,
        Reason::DmsSettingsInvalid => THEME_DMS_SETTINGS,
        Reason::PaletteIncomplete => THEME_PALETTE_INCOMPLETE,
        Reason::ImageUnreadable => THEME_IMAGE_UNREADABLE,
        Reason::WriteFailed => THEME_WRITE_FAILED,
        Reason::Other => return None,
    })
}

fn theme_failure(detail: Option<&str>) -> String {
    detail.map_or_else(
        || crate::i18n::tr(THEME_FAILED).to_owned(),
        |detail| crate::i18n::tr_args!(THEME_NOT_APPLIED, detail => detail),
    )
}

fn theme_caveat(requested: &str, effective: &str, detail: Option<&str>) -> Option<String> {
    let fell_back = !requested.is_empty() && !effective.is_empty() && requested != effective;
    match (fell_back, detail) {
        (true, Some(detail)) => Some(crate::i18n::tr_args!(
            THEME_FELL_BACK,
            requested => requested,
            effective => effective,
            detail => detail,
        )),
        (true, None) => Some(crate::i18n::tr_args!(
            THEME_BACKEND_MISSING,
            requested => requested,
            effective => effective,
        )),
        (false, detail) => detail.map(|detail| crate::i18n::tr_args!(THEME_NOTE, detail => detail)),
    }
}

pub(crate) fn download_update(
    br: &mut crate::frontend::browser::Browser,
    update: &DownloadUpdate,
) -> Option<ApplyTarget> {
    let is_steam = br.is_steam();
    let kind = br.source.apply_kind();
    if let Some(item) = br.item_mut(&update.id) {
        item.apply_download_update(update);
    }
    if matches!(
        update.status,
        DownloadStatus::Downloading | DownloadStatus::Done | DownloadStatus::Queued
    ) {
        br.session.error = None;
    }
    if update.status == DownloadStatus::Failed {
        if br.session.pending_apply.as_deref() == Some(update.id.as_str()) {
            br.session.pending_apply = None;
        }
        if let Some(message) = update.message.as_deref() {
            br.session.error = Some(message.to_string());
        }
    }
    if update.status == DownloadStatus::Done
        && br.session.pending_apply.as_deref() == Some(update.id.as_str())
    {
        br.session.pending_apply = None;
        return if is_steam {
            Some(ApplyTarget::WallpaperEngine { id: update.id.clone() })
        } else {
            update.path.as_ref().map(|path| ApplyTarget::Path { kind, path: path.clone() })
        };
    }
    None
}
