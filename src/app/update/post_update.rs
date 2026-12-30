use iced::Task;

use super::{App, Message, PLAYLIST_DOCK_W, Pending};

pub(super) fn finish(
    app: &mut App,
    task: Task<Message>,
    detail_was_open: bool,
    sync_settings_preview: bool,
    sync_filter_bar: bool,
) -> Task<Message> {
    let task = Task::batch([task, super::settings::finish_settings_transition(app)]);
    if !app.panels.audio_volumes.is_empty()
        && app.panels.audio.is_none()
        && app.panels.effects.is_none()
        && !(app.panels.settings.open
            && app.panels.settings.tab == crate::frontend::settings::page::WALLPAPERS_DISPLAYS)
    {
        app.panels.audio_volumes.clear();
        app.call_tracked("wall.outputs", serde_json::json!({}), Pending::Outputs);
    }
    super::settings_displays::request(app);
    if detail_was_open != app.detail_open() {
        app.chrome.bar.cache.clear();
    }
    if sync_filter_bar && app.chrome.bar.menu.is_none() && !app.filter_hover_allowed() {
        app.chrome.clear_filter_hover();
    }
    app.sync_filter_bar_chrome();
    let hard_overlay = app.picker_obscured();
    let scene_hidden = hard_overlay || app.panels.settings.open;
    let demo_hidden =
        app.runtime_state.demo.as_ref().is_some_and(|session| session.picker_suppressed);
    app.scene.set_visible(!scene_hidden && !demo_hidden);
    let inset = if app.panels.playlists.is_some() && !scene_hidden { PLAYLIST_DOCK_W } else { 0.0 };
    app.scene.set_reading_direction(crate::i18n::is_rtl());
    app.scene.set_center_inset(inset);
    let bar_fade = app.chrome.filter_bar_fade();
    if sync_filter_bar
        || bar_fade != app.chrome.footprint_fade
        || app.scene.viewport != app.chrome.footprint_viewport
    {
        app.chrome.footprint_fade = bar_fade;
        app.chrome.footprint_viewport = app.scene.viewport;
        let bar_footprint =
            (bar_fade > crate::app::state::BAR_FADE_FLOOR && !hard_overlay).then(|| {
                let (vw, vh) = app.scene.viewport;
                crate::app::view::filter_bar_footprint(app, vw, vh)
            });
        app.scene.set_filter_bar_footprint(bar_footprint);
        let (vw, vh) = app.scene.viewport;
        let rail = crate::app::view::filter_bar_rail(app, vw, vh);
        app.scene.set_filter_bar_rail(rail.map(|rail| (rail, bar_fade)));
    }
    app.sync_browser_media(std::time::Instant::now());
    app.schedule_frame();
    if sync_settings_preview { Task::batch([task, app.sync_settings_preview()]) } else { task }
}
