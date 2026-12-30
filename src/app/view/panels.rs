use iced::Element;

use super::super::{App, Message};
use super::settings::settings_layer;
use crate::app::controls::Surface;
use crate::frontend::ui::probe::scoped;

pub(crate) fn browser_intent_message(intent: crate::frontend::browser::BrowserIntent) -> Message {
    match intent {
        crate::frontend::browser::BrowserIntent::Update(message) => Message::Browser(message),
        crate::frontend::browser::BrowserIntent::Close => Message::CloseBrowser,
        crate::frontend::browser::BrowserIntent::Capture => Message::Noop,
    }
}

#[expect(clippy::too_many_lines, reason = "panel layer declarative composition")]
pub(super) fn panel_layers(app: &App) -> Vec<Element<'_, Message>> {
    let mut layers = Vec::new();

    if app.panels.settings.open && app.panels.theme_designer.is_none() {
        layers.push(settings_layer(app));
    }
    let mut push = |surface: Surface, layer| layers.push(scoped(surface.key(), layer));
    if let Some(br) = &app.source_browser.browser {
        let availability = crate::infrastructure::browser::source_availability(
            &app.config,
            app.daemon.steam_helper_available,
        );
        push(
            Surface::Workshop,
            crate::frontend::browser::view(
                br,
                &availability,
                app.config.browser_apply_button(br.source),
                app.scene.viewport,
                app.source_browser.wall.layout_grid(),
                crate::app::scene::BrowserSceneProgram {
                    render: app.source_browser.wall.scene.render.clone(),
                    uploads: app.source_browser.wall.uploads.clone(),
                    compiler: app.source_browser.wall.compiler.clone(),
                },
                &app.source_browser.wall.chrome_cache,
                app.source_browser.entrance.x,
                app.source_browser.spinner_phase,
                app.source_browser.shimmer_phase,
                app.source_browser.preview_animation,
                app.config.ui_scale(),
                &app.theme.palette,
                app.daemon.current_wallpaper_art.as_deref(),
            )
            .map(browser_intent_message),
        );
    }
    if let Some(pl) = &app.panels.playlists {
        push(
            Surface::Playlists,
            crate::frontend::playlists::view(
                pl,
                &app.library_session.all_folders,
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
            ),
        );
    }
    if let Some(cp) = &app.panels.card_picker {
        push(
            Surface::CardPicker,
            crate::frontend::playlists::card_picker_view(
                cp,
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
            ),
        );
    }
    if let Some(td) = &app.panels.theme_designer {
        let saved = crate::infrastructure::theme::saved_palettes(
            app.config.array_slice(skwd_config::keys::theme::SAVED_THEMES),
            None,
        );
        push(
            Surface::ThemeDesigner,
            td.view(saved, app.scene.viewport, app.config.ui_scale(), &app.theme.palette),
        );
    }
    if let Some(panel) = &app.panels.scene_properties {
        push(
            Surface::SceneProperties,
            crate::frontend::scene_properties::view(
                panel,
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
            ),
        );
    }
    if let Some(ed) = &app.panels.schedule {
        push(
            Surface::Schedule,
            ed.view(app.scene.viewport, app.config.ui_scale(), &app.theme.palette),
        );
    }
    if let Some(eff) = &app.panels.effects {
        let surface = if eff.mode() == crate::frontend::effects::EffectsMode::Displays {
            Surface::Displays
        } else {
            Surface::Effects
        };
        push(
            surface,
            eff.view(
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
                &crate::rendering::effects::GpuPreviewRenderer,
            ),
        );
    }
    if let Some(panel) = &app.panels.audio {
        push(
            Surface::Mixer,
            panel.view(app.scene.viewport, app.config.ui_scale(), &app.theme.palette),
        );
    }
    if let Some(studio) = &app.panels.colour_studio {
        layers.push(studio.view(&app.theme.palette, app.config.ui_scale()));
    }
    layers
}

mod tests;
