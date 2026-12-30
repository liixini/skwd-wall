use serde_json::Value;

use super::common::{DecodeError, DecodeResult, envelope};
use crate::contracts::daemon::{
    AppThemeMatch, AppThemeRefreshTarget, AppThemeStatus, AppThemeTarget, AppThemeWrite,
    AppThemesReply, AppThemesResult,
};

const FAMILY: &str = wall_proto::rpc::THEME_APPS;
const APPS_FIELD: &str = "apps";
const APPS_EXPECTED: &str = "app theme statuses";
const WRITE_FIELD: &str = "write";
const WRITE_EXPECTED: &str = "app theme write outcome";

pub fn decode_app_themes(value: &Value) -> DecodeResult<AppThemesReply> {
    envelope(FAMILY, value)?;
    let result: wall_proto::AppThemesResult =
        serde_json::from_value(value.clone()).map_err(|_| DecodeError::InvalidField {
            family: FAMILY,
            field: APPS_FIELD,
            expected: APPS_EXPECTED,
        })?;
    Ok(reply(result))
}

pub fn decode_app_theme_written(data: &Value) -> DecodeResult<(AppThemeTarget, AppThemesReply)> {
    let event: wall_proto::ev::AppThemeWritten = event(wall_proto::ev::APP_THEME_WRITTEN, data)?;
    Ok(settled(AppThemeTarget::App(event.id), event.write, event.result))
}

pub fn decode_app_themes_refreshed(data: &Value) -> DecodeResult<(AppThemeTarget, AppThemesReply)> {
    let event: wall_proto::ev::AppThemesRefreshed =
        event(wall_proto::ev::APP_THEMES_REFRESHED, data)?;
    Ok(settled(AppThemeTarget::Refresh(target(event.request)), event.write, event.result))
}

fn event<T: serde::de::DeserializeOwned>(family: &'static str, data: &Value) -> DecodeResult<T> {
    serde_json::from_value(data.clone()).map_err(|_| DecodeError::InvalidField {
        family,
        field: WRITE_FIELD,
        expected: WRITE_EXPECTED,
    })
}

fn settled(
    target: AppThemeTarget,
    state: wall_proto::AppThemeWrite,
    result: wall_proto::AppThemesResult,
) -> (AppThemeTarget, AppThemesReply) {
    let mut reply = reply(result);
    reply.writes.retain(|(written, _)| *written != target);
    reply.writes.push((target.clone(), write(state)));
    (target, reply)
}

fn target(request: wall_proto::AppThemeRefresh) -> AppThemeRefreshTarget {
    AppThemeRefreshTarget { integration: request.integration, profile: request.profile }
}

fn reply(result: wall_proto::AppThemesResult) -> AppThemesReply {
    let writes = result
        .apps
        .iter()
        .filter_map(|app| {
            app.write.clone().map(|state| (AppThemeTarget::App(app.id.clone()), write(state)))
        })
        .chain(result.refresh.map(|refresh| {
            (AppThemeTarget::Refresh(target(refresh.request)), write(refresh.write))
        }))
        .collect();
    let apps = result
        .apps
        .into_iter()
        .map(|app| AppThemeStatus {
            id: app.id,
            name: app.name,
            installed: app.installed,
            config_found: app.config_found,
            config_path: app.config_path,
            output_path: app.output_path,
            enabled: app.enabled,
            state: app.state,
            detail: app.detail,
            can_enable: app.can_enable,
            can_disable: app.can_disable,
            can_adopt: app.can_adopt,
            confirmation: app.confirmation,
            conflicting_output: app.conflicting_output,
            review_matches: app
                .review_matches
                .into_iter()
                .map(|found| AppThemeMatch { marker: found.marker, line: found.line })
                .collect(),
            review_scheme: app.review_scheme,
            template_path: app.template_path,
            customized: app.customized,
            can_disconnect: app.can_disconnect,
            can_reconnect: app.can_reconnect,
        })
        .collect();
    AppThemesReply { result: AppThemesResult { apps }, in_progress: result.in_progress, writes }
}

fn write(state: wall_proto::AppThemeWrite) -> AppThemeWrite {
    match state {
        wall_proto::AppThemeWrite::Writing => AppThemeWrite::Writing,
        wall_proto::AppThemeWrite::Written => AppThemeWrite::Written,
        wall_proto::AppThemeWrite::Failed { error } => AppThemeWrite::Failed(error),
    }
}
