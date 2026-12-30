use iced::widget::{Space, canvas, shader, stack};
use iced::{Element, Length, Size};

use crate::app::controls::Surface;
use crate::app::scene::SceneProgram;
use crate::frontend::components::clipped;
use crate::frontend::strand::draw::stage_alpha;
use crate::frontend::ui::probe::scoped;

use super::super::{App, Message, swatch_overlay};
use super::chrome::{bar_ring, filter_bar_layer, overview_set};
use super::panels::panel_layers;
use super::tags::{
    card_tag_drawer, card_tag_remove_overlay, card_text_overlay, selection_marks, tag_add_overlay,
    tag_cloud_layer, tag_mode_panel,
};
use super::transient::{help_layer, hud_layer, library_hint, toast_layer};
use super::{BarExtent, filter_bar_geometry};

const OVERLAY_VISIBILITY: f32 = 0.02;

pub(crate) fn filter_bar_mounted(app: &App) -> bool {
    let reveal =
        if app.scene.lighthouse_dial().is_some() { 1.0 } else { app.chrome.filter_bar_fade() };
    app.panels.strand.is_none()
        && app.scene.chrome_fade() * reveal > OVERLAY_VISIBILITY
        && app.scene.viewport.1 > 0.0
        && !app.panels.settings.open
        && app.panels.theme_designer.is_none()
        && app.chrome.bar.reorder.is_none()
}

static VIEWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn view_count() -> u64 {
    VIEWS.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn view(app: &App, window: iced::window::Id) -> Element<'_, Message> {
    if app.runtime_state.overlay != Some(window) || app.runtime_state.stashed {
        return iced::widget::Space::new().into();
    }
    crate::app::warm::note_overlay_drawn();
    overlay_view(app)
}

pub fn view_single(app: &App) -> Element<'_, Message> {
    if app.runtime_state.stashed {
        return iced::widget::Space::new().into();
    }
    overlay_view(app)
}

pub(crate) fn floats_shown(app: &App, overlays_clear: bool, settled: bool) -> bool {
    overlays_clear && settled && !app.scene.peek_held() && !app.scene.exiting()
}

pub(crate) fn entry_shown(app: &App, overlays_clear: bool, settled: bool) -> bool {
    floats_shown(app, overlays_clear, settled)
        && app.chrome.bar.menu.is_none()
        && crate::app::update::arrange::placement::present(
            &app.config,
            crate::frontend::arrange::Target::Arrange,
        )
}

pub(crate) fn scene_fade(app: &App) -> f32 {
    app.panels.strand.as_ref().map_or(1.0, |strand| 1.0 - stage_alpha(strand))
}

fn overlay_view(app: &App) -> Element<'_, Message> {
    crate::zone!("overlay_view");
    VIEWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let surface = surface_view(app);
    let modal = crate::app::helpers::modal::layer(app).unwrap_or_else(|| Space::new().into());
    stack![surface, modal].into()
}

fn surface_view(app: &App) -> Element<'_, Message> {
    if app.theme.audition_open {
        let current_value = app
            .theme
            .audition_previews
            .first()
            .map(|preview| match preview.key.as_str() {
                skwd_config::keys::theme::SCHEME => {
                    let value = app.config.str_path(skwd_config::keys::theme::SCHEME);
                    if value.is_empty() { String::from("tonal-spot") } else { value }
                }
                skwd_config::keys::theme::STYLE => {
                    let value = app.config.str_path(skwd_config::keys::theme::STYLE);
                    if value.is_empty() { String::from("natural") } else { value }
                }
                skwd_config::keys::theme::STATIC_THEME => {
                    let value = app.config.str_path(skwd_config::keys::theme::STATIC_THEME);
                    if value.is_empty() { String::from("nord") } else { value }
                }
                skwd_config::keys::theme::WALLUST_PALETTE => {
                    let value = app.config.str_path(skwd_config::keys::theme::WALLUST_PALETTE);
                    if value.is_empty() { String::from("dark") } else { value }
                }
                skwd_config::keys::matugen::SCHEME_TYPE => {
                    let value = app.config.str_path(skwd_config::keys::matugen::SCHEME_TYPE);
                    if value.is_empty() { String::from("scheme-fidelity") } else { value }
                }
                key => app.config.str_path(key),
            })
            .unwrap_or_default();
        return scoped(
            Surface::ThemeAudition.key(),
            crate::frontend::theme_audition::view(
                &app.theme.audition_previews,
                &app.theme.audition_backends,
                &app.theme.audition_backend,
                &app.config.theme_backend(),
                &current_value,
                app.theme.audition_loading,
                app.theme.audition_error.as_deref(),
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
            ),
        );
    }
    let (vw, vh) = app.scene.viewport;
    let vis = app.scene.render.vis;
    let settled = vis > 0.985;
    let bare = app.scene.exit_bare();
    let clears = app.scene.exit_clears();
    let scene: Element<'_, Message> = shader(SceneProgram {
        render: app.scene.render.clone(),
        uploads: app.preview_resources.uploads.clone(),
        feed: app.preview_resources.feed.clone(),
        flips: app.scene.flips.clone(),
        shutter: app.scene.shutter.clone(),
        stilled: app.scene.stilled(),
        frame_clock: app.runtime_state.frame_clock.clone(),
        pointer_enabled: !app.detail_open() && !app.menu_capturing(),
        grabs: app.hand_grabs(),
        fade: if bare { 0.0 } else { scene_fade(app) * app.scene.scene_peek() },
        clears,
        stage: app.panels.arrange.as_ref().map(|_| [vw, vh]),
        compiler: app.preview_resources.compiler.clone(),
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into();
    if bare {
        let toast = toast_layer(app).filter(|_| !clears);
        return stack(std::iter::once(scene).chain(toast)).into();
    }
    if let Some(strand) = app.panels.strand.as_ref() {
        return stack![scene, strand.view()].into();
    }
    let fade = app.scene.chrome_fade();
    let folio_sheet_open = app.panels.settings.open || app.panels.theme_designer.is_some();
    let mut layers = stack![scene];

    if fade > OVERLAY_VISIBILITY {
        let size = Size::new(vw, vh);
        let chrome = canvas(crate::frontend::ui::ChromeCanvas {
            render: app.scene.render.clone(),
            pal: &app.theme.palette,
            cache: &app.chrome.cache,
            overview_set: overview_set(app),
            show_type_badges: app
                .config
                .flag_default_config(skwd_config::keys::selector::SHOW_TYPE_BADGES)
                && !app
                    .runtime_state
                    .demo
                    .as_ref()
                    .is_some_and(|session| session.type_badges_suppressed),
            show_video_indicators: !app
                .runtime_state
                .demo
                .as_ref()
                .is_some_and(|session| session.type_badges_suppressed),
            fade,
        })
        .width(Length::Fill)
        .height(Length::Fill);
        let drawn = crate::frontend::ui::chrome_bounds(&app.scene.render, size);
        layers = layers.push(clipped(chrome, size, drawn));
    }
    if settled
        && app.tags.mode
        && let Some(marks) = selection_marks(app)
    {
        layers = layers.push(marks);
    }
    if settled {
        for layer in [
            card_tag_remove_overlay(app),
            tag_add_overlay(app),
            card_text_overlay(app),
            card_tag_drawer(app),
        ] {
            let layer = layer.unwrap_or_else(|| iced::widget::Space::new().into());
            layers = layers.push(scoped(Surface::TagEditor.key(), layer));
        }
    }
    let bar_drawn = filter_bar_mounted(app);
    let cloud_drawn = tag_cloud_visible(
        app.tags.cloud_open || app.panels.arrange.is_some(),
        folio_sheet_open,
        vh,
    );
    let dial_open = app.scene.lighthouse_dial().is_some();
    let geometry = (bar_drawn || (cloud_drawn && dial_open))
        .then(|| filter_bar_geometry(app, vw, vh, BarExtent::Expanded));
    let ring = geometry.as_ref().and_then(|(model, rect)| bar_ring(model, *rect));
    let overlays_clear = !folio_sheet_open
        && !app.detail_open()
        && app.source_browser.browser.is_none()
        && app.panels.playlists.is_none()
        && app.panels.effects.is_none()
        && app.panels.card_picker.is_none()
        && app.panels.transition_chooser.is_none()
        && app.panels.colour_studio.is_none();
    let swatch = floats_shown(app, overlays_clear, settled).then(|| swatch_overlay(app)).flatten();
    let hung = geometry.as_ref().is_some_and(|(model, _)| model.menu_slot.is_some());
    let (under, over) = if hung { (swatch, None) } else { (None, swatch) };
    layers = layers.push(under.unwrap_or_else(|| iced::widget::Space::new().into()));
    if bar_drawn && let Some(geometry) = geometry {
        layers = layers.push(filter_bar_layer(app, vw, vh, geometry));
    }
    if let Some(swatch) = over {
        layers = layers.push(swatch);
    }
    if settled
        && overlays_clear
        && let Some(hint) = library_hint(app)
    {
        layers = layers.push(hint);
    }

    for panel in panel_layers(app) {
        layers = layers.push(panel);
    }
    if cloud_drawn {
        layers =
            layers.push(scoped(Surface::TagCloud.key(), tag_cloud_layer(app, vh, ring.as_ref())));
    }
    if let Some(help) = help_layer(app) {
        layers = layers.push(scoped(Surface::Help.key(), help));
    }
    if let Some(hud) = hud_layer(app) {
        layers = layers.push(hud);
    }
    if let Some(toast) = toast_layer(app) {
        layers = layers.push(toast);
    }
    if settled && app.tags.mode {
        layers = layers.push(tag_mode_panel(app));
    }

    if entry_shown(app, overlays_clear, settled) {
        layers = layers.push(super::arrange::entry(app));
    }
    if floats_shown(app, overlays_clear, settled)
        && let Some(progress) = crate::app::helpers::upgrade::progress(app)
    {
        layers = layers.push(super::arrange::preparing(app, progress));
    }
    if let Some(text) = crate::app::helpers::upgrade::banner(app) {
        let banner =
            crate::frontend::components::banner::Banner { text, palette: &app.theme.palette };
        layers = layers.push(banner.view());
    }
    if app.panels.arrange.is_some() {
        return super::arrange::studio(app, layers);
    }
    let chooser: Element<'_, Message> = app.panels.transition_chooser.as_ref().map_or_else(
        || iced::widget::Space::new().into(),
        |chooser| {
            crate::frontend::playlists::transition_chooser_view(
                chooser,
                app.scene.viewport,
                app.config.ui_scale(),
                &app.theme.palette,
            )
        },
    );
    stack![layers, scoped(Surface::TransitionChooser.key(), chooser)].into()
}

pub(crate) fn tag_cloud_visible(
    cloud_open: bool,
    settings_open: bool,
    viewport_height: f32,
) -> bool {
    cloud_open && !settings_open && viewport_height > 0.0
}
