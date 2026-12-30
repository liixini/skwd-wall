use super::super::{App, LibraryLoad, Message, Pending};
use crate::app::constants::DAEMON_LOST;

pub(in crate::app) const WE_ASSETS_MISSING: &str = "status-we-assets-missing";

impl App {
    pub(in crate::app) fn unsubscribe_block(
        &self,
    ) -> Option<crate::frontend::scene::UnsubscribeBlock> {
        use crate::frontend::scene::UnsubscribeBlock;
        if !self.daemon.connected {
            return Some(UnsubscribeBlock::Unknown);
        }
        match self.daemon.steam_client_available {
            Some(true) => None,
            Some(false) => Some(UnsubscribeBlock::Client),
            None => Some(UnsubscribeBlock::Unknown),
        }
    }

    pub(in crate::app) fn refresh_unsubscribe_status(&mut self) {
        self.daemon.steam_client_available = None;
        self.daemon.steam_refresh_needed = false;
        if self.daemon.connected {
            if self.daemon.pending.values().any(|kind| matches!(kind, Pending::Status)) {
                self.daemon.steam_refresh_needed = true;
            } else {
                self.call_tracked(wall_proto::rpc::STATUS, serde_json::json!({}), Pending::Status);
            }
        }
        self.scene.touch();
        self.retick();
    }

    pub(in crate::app) fn hand_notice(&mut self, params: &mut serde_json::Value) {
        let mut notice = crate::frontend::settings::fallback_notice();
        if self.apply_lacks_assets(params) {
            notice.assets_missing = crate::i18n::tr(WE_ASSETS_MISSING).to_string();
        }
        params[wall_proto::apply_fields::NOTICE] = serde_json::json!(notice);
    }

    pub(in crate::app) fn apply_from_browser(&mut self, mut params: serde_json::Value) {
        let closing = self.config.close_on_selection();
        if closing && self.apply_lacks_assets(&params) {
            self.hand_notice(&mut params);
        }
        let sent = self.call_apply(params) > 0;
        if closing && sent {
            self.clear_browser_previews();
            crate::app::warm::request_hide(self);
        }
    }

    pub(in crate::app) fn call_apply(&mut self, params: serde_json::Value) -> u64 {
        self.track_apply(params, |token| Pending::Apply { token })
    }

    pub(in crate::app) fn track_apply(
        &mut self,
        mut params: serde_json::Value,
        kind: fn(String) -> Pending,
    ) -> u64 {
        let token = match crate::infrastructure::ipc::apply_token() {
            Ok(token) => token,
            Err(error) => {
                self.apply_failed(crate::app::runtime::APPLY_FAILED, &error.to_string());
                return 0;
            }
        };
        params[wall_proto::apply_fields::APPLY_TOKEN] = serde_json::json!(token);
        self.call_tracked(wall_proto::rpc::WALL_APPLY, params, kind(token))
    }

    pub(in crate::app) fn call_tracked(
        &mut self,
        method: &str,
        params: serde_json::Value,
        kind: Pending,
    ) -> u64 {
        let applying = method == wall_proto::rpc::WALL_APPLY;
        let handed = !params[wall_proto::apply_fields::NOTICE].is_null();
        if applying {
            self.runtime_state.notice_handed = handed;
        }
        let lacking = applying && !handed && self.apply_lacks_assets(&params);
        let id = self.daemon.client.call(method, params);
        if id > 0 {
            if matches!(kind, Pending::List) {
                self.daemon.library_load = LibraryLoad::Loading;
            }
            self.daemon.pending.insert(id, kind);
            if lacking {
                self.show_toast(crate::i18n::tr(WE_ASSETS_MISSING));
            }
        } else {
            self.daemon.unsent.extend(kind.unsent());
        }
        id
    }

    pub(in crate::app) fn send(&mut self, method: &str, params: serde_json::Value) {
        if self.daemon.client.call(method, params) == 0 {
            self.daemon.unsent.push(Pending::Write);
        }
    }

    pub(in crate::app) fn fail_unsent(&mut self) {
        while !self.daemon.unsent.is_empty() {
            for kind in std::mem::take(&mut self.daemon.unsent) {
                self.rpc_error(kind, crate::i18n::tr(DAEMON_LOST).to_string());
            }
        }
    }

    pub(in crate::app) fn show_toast(&mut self, message: impl Into<String>) {
        self.runtime_state.toast = Some((message.into(), std::time::Instant::now()));
    }

    pub(in crate::app) fn toast_rise(&self) -> f32 {
        let Some((_, since)) = &self.runtime_state.toast else {
            return 1.0;
        };
        let clock = self.runtime_state.last_tick.unwrap_or(*since);
        let elapsed = clock.duration_since(*since).as_secs_f32();
        (elapsed / crate::frontend::ui::TOAST.fade).min(1.0)
    }

    pub(in crate::app) fn close_settings(&mut self) {
        if !self.panels.settings.open {
            return;
        }
        self.panels.settings.open = false;
        self.panels.settings.close_sections();
        self.panels.settings.previous = None;
        self.panels.settings.pending = None;
        self.panels.settings.input_edit = None;
        self.panels.settings.keybind_capture = None;
        self.panels.settings.search_open = false;
        self.panels.settings.search_query.clear();
        self.panels.settings.search_results.clear();
        self.panels.settings.search_at = None;
        self.panels.settings.search_index = None;
        self.panels.settings.focused_choice = None;
        self.panels.settings.armed = None;
        self.panels.settings.sddm_themes.clear();
        self.panels.settings.folder_undo = None;
        self.panels.settings.pictures.clear();
        crate::app::update::settings_policy::flush_staged(self);
        self.release_settings_preview();
        self.retick();
    }

    pub(in crate::app) fn settings_preview_path(&self) -> &str {
        let applied = (self.config.settings_wallpaper() == skwd_config::SettingsWallpaper::Applied)
            .then(|| self.applied_thumb())
            .flatten();
        applied.unwrap_or_else(|| self.selected_item().map_or("", |item| item.thumb.as_str()))
    }

    pub(in crate::app) fn selected_item(
        &self,
    ) -> Option<&crate::domain::library::catalog::Wallpaper> {
        self.library_session.filtered.get(self.scene.current).and_then(|&source_index| {
            self.library_session.library.catalog().items.get(source_index as usize)
        })
    }

    pub(in crate::app) fn selected_picture(&self) -> &str {
        self.selected_item().map_or("", |item| {
            let still = item.kind == crate::domain::library::catalog::WallpaperKind::Static
                && !item.path.is_empty();
            if still { &item.path } else { &item.thumb }
        })
    }

    pub(in crate::app) fn sync_settings_preview(&mut self) -> iced::Task<Message> {
        if !self.panels.settings.open {
            self.release_settings_preview();
            return iced::Task::none();
        }
        let desired = self.settings_preview_path().to_string();
        self.panels.settings.preview_desired_path.clone_from(&desired);
        if desired.is_empty() {
            self.release_settings_preview();
            return iced::Task::none();
        }
        if self.panels.settings.preview_allocated_path == desired
            || !self.panels.settings.preview_in_flight_path.is_empty()
        {
            return iced::Task::none();
        }
        self.panels.settings.preview_in_flight_path.clone_from(&desired);
        iced_runtime::image::allocate(iced::widget::image::Handle::from_path(&desired))
            .map(move |result| Message::SettingsPreviewAllocated(desired.clone(), result.ok()))
    }

    pub(in crate::app) fn release_settings_preview(&mut self) {
        self.panels.settings.preview_desired_path.clear();
        self.panels.settings.preview_in_flight_path.clear();
        self.panels.settings.preview_allocated_path.clear();
        self.panels.settings.preview_allocation = None;
    }

    pub(in crate::app) fn finish_settings_preview(
        &mut self,
        path: &str,
        allocation: Option<iced_runtime::image::Allocation>,
    ) {
        if self.panels.settings.preview_in_flight_path == path {
            self.panels.settings.preview_in_flight_path.clear();
        }
        if self.panels.settings.preview_desired_path == path {
            self.panels.settings.preview_allocated_path = path.to_string();
            self.panels.settings.preview_allocation = allocation;
        }
    }
}
