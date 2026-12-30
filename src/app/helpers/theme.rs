use serde_json::json;

use super::super::{App, Pending};
use crate::contracts::daemon::{AppThemeRefreshTarget, AppThemeTarget};

pub(crate) fn app_theme_busy(app: &App) -> bool {
    app.daemon.app_theme_write.is_some()
        || app.daemon.pending.values().any(|pending| matches!(pending, Pending::AppThemeSet))
}

pub(crate) fn mark_app_busy(entry: &mut crate::contracts::daemon::AppThemeStatus) {
    entry.state = crate::contracts::daemon::APP_THEME_BUSY.into();
    entry.can_enable = false;
    entry.can_disable = false;
}

pub(crate) fn write_app_theme(app: &mut App, target: AppThemeTarget) {
    if app_theme_busy(app) {
        if !app.daemon.app_theme_queue.contains(&target) {
            app.daemon.app_theme_queue.push(target);
        }
        return;
    }
    match target {
        AppThemeTarget::App(id) => {
            let enabled = app.daemon.app_themes.as_ref().is_some_and(|result| {
                result.apps.iter().any(|entry| entry.id == id && entry.enabled)
            });
            if enabled {
                app.call_tracked(
                    wall_proto::rpc::THEME_APP_SET,
                    json!(wall_proto::AppThemeSet {
                        id,
                        enabled: true,
                        adopt: false,
                        confirm: None
                    }),
                    Pending::AppThemeSet,
                );
            }
        }
        AppThemeTarget::Refresh(AppThemeRefreshTarget { integration, profile }) => {
            app.call_tracked(
                wall_proto::rpc::THEME_APPS_REFRESH,
                json!(wall_proto::AppThemeRefresh { integration, profile }),
                Pending::AppThemeSet,
            );
        }
    }
}

pub(crate) fn resume_app_theme_writes(app: &mut App) {
    while !app_theme_busy(app) && !app.daemon.app_theme_queue.is_empty() {
        let target = app.daemon.app_theme_queue.remove(0);
        write_app_theme(app, target);
    }
}

pub(crate) fn local_static_palette(
    app: &App,
    name: &str,
) -> Option<crate::frontend::theme::Palette> {
    use crate::domain::theme::Candidate;
    use crate::infrastructure::theme::find_saved;

    let saved = app.config.array_slice(skwd_config::keys::theme::SAVED_THEMES);
    let candidate = match find_saved(saved, name) {
        Some(candidate) => candidate,
        None => Candidate::from_preset(name)?,
    };
    Some(crate::frontend::theme::Palette::from_candidate(&candidate))
}

pub(crate) fn theme_designer_open(app: &mut App) {
    use crate::domain::theme::Candidate;
    use crate::infrastructure::theme::find_saved;

    let saved = app.config.array_slice(skwd_config::keys::theme::SAVED_THEMES);
    let current = app.config.str_path(skwd_config::keys::theme::STATIC_THEME);
    let designer = if let Some(candidate) = find_saved(saved, &current) {
        crate::frontend::theme_designer::ThemeDesigner::new(candidate, current)
    } else if let Some(preset) = Candidate::from_preset(&current) {
        crate::frontend::theme_designer::ThemeDesigner::new_from_preset(preset, current)
    } else {
        crate::frontend::theme_designer::ThemeDesigner::new_from_preset(
            Candidate::from_preset("nord").unwrap_or_default(),
            String::from("nord"),
        )
    };
    app.panels.theme_designer = Some(designer);
    app.call_tracked(
        "theme.current",
        json!({}),
        Pending::CurrentTheme { load: app.config.theme_backend() != "static" },
    );
    app.retick();
}

pub(crate) fn theme_designer_save(app: &mut App, apply: bool) -> bool {
    use crate::infrastructure::theme::upsert_saved;

    let Some(designer) = &app.panels.theme_designer else {
        return false;
    };
    let name = designer.name_buf.trim().to_string();
    if name.is_empty() {
        return false;
    }
    let candidate = designer.candidate.clone();
    let themes = upsert_saved(
        &app.config.array_values(skwd_config::keys::theme::SAVED_THEMES),
        &name,
        &candidate,
    );
    app.config.set_key(skwd_config::keys::theme::SAVED_THEMES, serde_json::Value::Array(themes));
    if apply {
        let wallpaper = crate::app::update::theme::selected_wallpaper_key(app);
        let mode = if candidate.dark { "dark" } else { "light" };
        crate::app::update::theme::save_theme_settings(
            app,
            wallpaper.as_deref(),
            vec![
                (skwd_config::keys::theme::POLICY, json!("fixed")),
                (skwd_config::keys::theme::STATIC_THEME, json!(name)),
                (skwd_config::keys::theme::MODE, json!(mode)),
            ],
        );
    } else {
        app.config.persist();
    }
    app.call_tracked("effects.list", json!({}), Pending::EffectThemes);
    if apply {
        app.send("wall.retheme", json!({}));
        app.invalidate_swatch();
    }
    if crate::infrastructure::theme::profile_in_use(app.config.root(), &name) {
        let target = AppThemeRefreshTarget { integration: None, profile: Some(name.clone()) };
        write_app_theme(app, AppThemeTarget::Refresh(target));
    }
    if let Some(designer) = app.panels.theme_designer.as_mut() {
        designer.mark_saved(name);
    }
    true
}
