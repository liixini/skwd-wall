use log::warn;
use serde_json::{Value, json};

use crate::infrastructure::ipc::IpcMsg;

use super::super::{App, LibraryLoad, Pending};

impl App {
    pub(in crate::app) fn handle_ipc(&mut self, msg: IpcMsg) -> bool {
        match msg {
            IpcMsg::Connected { list_id } => {
                self.ipc_connected(list_id);
                true
            }
            IpcMsg::Disconnected => {
                self.ipc_disconnected();
                true
            }
            IpcMsg::Response { id, result, error } => self.ipc_response(id, result, error),
            IpcMsg::Event { name, data } => {
                self.on_event(&name, &data);
                true
            }
        }
    }

    fn ipc_connected(&mut self, list_id: u64) {
        self.daemon.connected = true;
        self.daemon.ever_connected = true;
        self.daemon.plan = None;
        self.daemon.library_load = LibraryLoad::Loading;
        if list_id > 0 {
            self.daemon.pending.insert(list_id, Pending::List);
        }
        self.call_tracked("effects.list", json!({}), Pending::EffectThemes);
        self.call_tracked("wall.outputs", json!({}), Pending::Outputs);
        crate::app::helpers::request_activities(self);
        self.call_tracked("status", json!({}), Pending::Status);
        crate::app::update::strand::resume(self);
        self.call_tracked(wall_proto::rpc::WALL_WEATHER, json!({}), Pending::Weather);
        if self.panels.settings.open || self.flipped_pin_key().is_some() {
            self.request_drawing_status();
        } else {
            self.call_tracked(
                wall_proto::rpc::DRAWING_STATUS,
                json!(wall_proto::drawing::KeyRequest::default()),
                Pending::DrawingStatus,
            );
        }
        if self.coverage_wanted() {
            self.request_coverage();
        }
        self.call_tracked(wall_proto::rpc::PLAYLIST_LIST, json!({}), Pending::WeatherPlaylists);
        self.call_tracked("task.list", json!({}), Pending::TaskList);
        crate::app::helpers::layer_notice::ask(self);
        if self.source_browser.browser.is_some() {
            self.run_browser_search(false);
        }
        if self.panels.audio.is_some() {
            self.call_tracked("wall.outputs", json!({}), Pending::AudioOutputs);
        }
        if self.theme.audition_open {
            self.request_theme_previews();
        }
        crate::infrastructure::observability::log_startup_checkpoint("ipc_connected");
    }

    fn ipc_disconnected(&mut self) {
        self.daemon.weather = None;
        self.daemon.drawing = None;
        self.daemon.coverage = None;
        self.daemon.plan = None;
        self.daemon.again = crate::app::state::Refetch::default();
        self.scene.clear_card_transition();
        self.daemon.steam_client_available = None;
        self.daemon.steam_refresh_needed = false;
        self.scene.touch();
        self.library_session.list_dirty = true;
        self.daemon.library_load = LibraryLoad::Loading;
        let dropped: Vec<Pending> = self.daemon.pending.drain().map(|(_, kind)| kind).collect();
        if self.daemon.app_theme_write.take().is_some() {
            self.rpc_error(Pending::AppThemeSet, crate::i18n::tr("status-daemon-lost").to_string());
        }
        for kind in dropped.into_iter().filter(|kind| !matches!(kind, Pending::Apply { .. })) {
            self.rpc_error(kind, crate::i18n::tr("status-daemon-lost").to_string());
        }
        self.fail_activity_requests(crate::i18n::tr("status-daemon-lost"));
        self.theme.job_pending = None;
        self.theme.audition_pending_backend = None;
        if self.daemon.connected {
            self.daemon.connected = false;
            self.show_toast(crate::i18n::tr("status-daemon-lost"));
        }
    }

    fn ipc_response(
        &mut self,
        id: u64,
        result: Option<Value>,
        error: Option<wall_proto::ErrorInfo>,
    ) -> bool {
        let Some(kind) = self.daemon.pending.remove(&id) else {
            return false;
        };
        if matches!(kind, Pending::ArrangeOutputs)
            && self.panels.arrange.as_ref().is_none_or(|session| session.outputs.request != id)
        {
            return false;
        }
        if matches!(kind, Pending::Activities | Pending::ActivityOutputs { .. })
            && !self.panels.effects.as_ref().is_some_and(|effects| {
                if matches!(kind, Pending::Activities) {
                    effects.activity.list_request == id
                } else {
                    effects.activity.output_request == id
                }
            })
        {
            return false;
        }
        if matches!(kind, Pending::Activities)
            && let Some(effects) = self.panels.effects.as_mut()
        {
            effects.activity.list_request = 0;
        }
        let quiet = matches!(kind, Pending::Diag);
        if let Some(error) = error {
            let message = wall_proto::redact_sensitive(&error.message);
            warn!("rpc error for {kind:?}: {message} (code {})", error.code);
            self.rpc_error(kind, message);
            return !quiet;
        }
        let Some(result) = result else {
            if matches!(
                kind,
                Pending::List
                    | Pending::Status
                    | Pending::WeatherAction
                    | Pending::LockScreenSet { .. }
                    | Pending::ArrangeOutputs
                    | Pending::LighthouseApply { .. }
                    | Pending::LighthouseMirror
            ) {
                self.rpc_error(kind, crate::i18n::tr("status-daemon-lost").to_string());
            } else if matches!(
                kind,
                Pending::Activities
                    | Pending::ActivityOutputs { .. }
                    | Pending::ActivityApply { .. }
            ) {
                self.rpc_error(kind, crate::i18n::tr("effects-activity-unavailable").to_string());
            }
            return !quiet;
        };
        self.on_result(kind, &result);
        !quiet
    }
}
