use iced::widget::{canvas, container, stack};
use iced::{Element, Length, Rectangle, Size};

use crate::frontend::scene::layout::Mode;

use super::super::{App, Message};
use crate::frontend::components::layered;
use crate::frontend::components::touch::Touched;

const VERTICAL_MARGIN: f32 = 32.0;
const RAIL_MENU_GAP: f32 = 6.0;

pub(crate) fn bar_intent_message(intent: crate::frontend::ui::BarIntent) -> Message {
    use crate::frontend::ui::{BarAction, BarIntent};
    match intent {
        BarIntent::Hover(hit, menu_hit) => Message::BarHover(hit, menu_hit),
        BarIntent::Press(cell, action) => Message::BarPress(cell, action),
        BarIntent::Activate(action) => match action {
            BarAction::SetType { next, .. } => Message::SetTypeFilter(next),
            BarAction::Sort(mode) => Message::SetSort(mode),
            BarAction::Orient(orientation) => Message::SetOrient(orientation),
            BarAction::Resolution(resolution) => Message::SetResolution(resolution),
            BarAction::Favs => Message::ToggleFavourites,
            BarAction::Color(value) => Message::SetColorFilter(value),
            BarAction::FolderToggle | BarAction::Clause(crate::frontend::ui::Clause::Folder) => {
                Message::FolderMenuToggle
            }
            BarAction::Settings => Message::ToggleSettings,
            BarAction::Stash => Message::Stash,
            BarAction::ShowHidden => Message::ToggleShowHidden,
            BarAction::Download => Message::OpenSourceBrowser,
            BarAction::Playlists => Message::Pl(crate::frontend::playlists::PlMsg::OpenPicker),
            BarAction::ColourStudio => Message::KeyColourStudio,
            BarAction::Widgets => Message::OpenWidgets,
            BarAction::Random => Message::ToggleRandomRotate,
            BarAction::TagCloud => Message::OpenTagCloud,
            BarAction::ThemePanel => Message::ToggleThemePanel,
            BarAction::Audio => Message::ToggleAudio,
            BarAction::AudioPanel => Message::ToggleAudioPanel,
            BarAction::TaskControl { id, action } => Message::TaskControl { id, action },
            BarAction::ThemeBackendToggle => {
                Message::Theme(crate::frontend::theme_designer::ThemeMsg::BackendMenu)
            }
            BarAction::ThemeOpt(key, value) => {
                Message::Theme(crate::frontend::theme_designer::ThemeMsg::Option(key, value))
            }
            BarAction::ThemePinSettings => {
                Message::Theme(crate::frontend::theme_designer::ThemeMsg::ToggleWallpaperSettings)
            }
            BarAction::Clause(clause) => Message::ClauseMenu(clause),
        },
        BarIntent::Choose(action) => Message::BarChoose(action),
        BarIntent::SelectFolder(folder) => Message::SetFolder(folder),
        BarIntent::ToggleFolderMenu => Message::FolderMenuToggle,
        BarIntent::Theme(message) => Message::Theme(message),
        BarIntent::ScrollFolderMenu(delta) => Message::FolderMenuScroll(delta),
        BarIntent::StepVolume(step) => {
            Message::Audio(crate::frontend::audio_panel::AudioMsg::VolumeStep(step))
        }
    }
}

pub(in crate::app) fn overview_set(app: &App) -> bool {
    if !app.config.flag_default_config(skwd_config::keys::niri::OVERVIEW_BACKDROP)
        || app.config.flag_default_config(skwd_config::keys::niri::BACKDROP_FOLLOW_WALLPAPER)
    {
        return false;
    }
    app.scene.flipped().and_then(|fi| app.library_session.filtered.get(fi)).is_some_and(|&si| {
        let it = &app.library_session.library.catalog().items[si as usize];
        let img = it.backdrop_source();
        !img.is_empty() && app.config.str_path(skwd_config::keys::niri::BACKDROP) == img
    })
}

pub(crate) fn bar_show(
    app: &App,
    config: &crate::infrastructure::config::Config,
) -> crate::frontend::ui::BarShow {
    crate::frontend::ui::BarShow {
        order: config.filter_bar_order(),
        hidden_buttons: config.filter_bar_hidden_buttons(),
        types: crate::frontend::ui::TYPES
            .iter()
            .copied()
            .filter(|ty| {
                config.filter_show(&format!("type.{}", crate::frontend::ui::BarShow::type_key(ty)))
            })
            .collect(),
        sorts: crate::frontend::ui::SORTS
            .iter()
            .map(|(mode, _)| *mode)
            .filter(|mode| config.filter_show(&format!("sort.{mode}")))
            .collect(),
        orient: config.filter_show("orient"),
        resolution: config.filter_show("resolution"),
        resolution_presets: config.resolution_presets(),
        folder: config.filter_show("folder"),
        favourites: config.filter_show("favourites"),
        random: config.filter_show("random"),
        colors: config.filter_show("colors"),
        theme: config.filter_show("theme"),
        tagcloud: config.filter_show("tagcloud"),
        download: config.filter_show("download"),
        playlists: config.filter_show("playlists"),
        colour_studio: config
            .flag_default_config(skwd_config::keys::filter_bar::SHOW_COLOUR_STUDIO),
        colour_studio_enabled: crate::app::update::colour_studio::focused_item(app).is_some(),
        widgets: config.flag_default_config(skwd_config::keys::filter_bar::SHOW_WIDGETS),
        hidden: (app.library_session.library.catalog().has_hidden()
            || app.library_session.filters.reveal)
            .then_some(app.library_session.filters.reveal),
    }
}

fn theme_bar_model(
    app: &App,
    backend_now: &str,
    backend_menu_open: bool,
    backend_count: usize,
) -> crate::frontend::ui::ThemeBar {
    let settings = crate::app::update::theme::selected_wallpaper_settings(app);
    let setting = |key: &str| settings.as_ref().and_then(|settings| settings.get(key));
    let or_default = |key: &str, def: &str| {
        let val = setting(key)
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_else(|| app.config.str_path(key));
        if val.is_empty() { String::from(def) } else { val }
    };
    let mode = app.config.str_path(skwd_config::keys::theme::MODE);
    crate::frontend::ui::ThemeBar {
        backend: backend_now.to_owned(),
        menu_open: backend_menu_open,
        mode: or_default(skwd_config::keys::theme::MODE, &mode),
        static_theme: or_default(skwd_config::keys::theme::STATIC_THEME, "nord"),
        scheme: or_default(skwd_config::keys::matugen::SCHEME_TYPE, "scheme-fidelity"),
        style: or_default(skwd_config::keys::theme::STYLE, "natural"),
        iris_scheme: or_default(skwd_config::keys::theme::SCHEME, "tonal-spot"),
        color_index: setting(skwd_config::keys::matugen::COLOR_INDEX)
            .and_then(serde_json::Value::as_u64)
            .unwrap_or_else(|| app.config.num_path(skwd_config::keys::matugen::COLOR_INDEX) as u64)
            .min(3) as u32,
        wallust_palette: or_default(skwd_config::keys::theme::WALLUST_PALETTE, "dark"),
        wallust_colorspace: or_default(skwd_config::keys::theme::WALLUST_COLORSPACE, "lab"),
        pywal_saturate: app.config.str_path(skwd_config::keys::theme::PYWAL_SATURATE),
        noctalia_scheme: or_default(skwd_config::keys::theme::NOCTALIA_SCHEME, "m3-tonal-spot"),
        noctalia_pure_black: setting(skwd_config::keys::theme::NOCTALIA_PURE_BLACK)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or_else(|| {
                app.config.flag_default_config(skwd_config::keys::theme::NOCTALIA_PURE_BLACK)
            }),
        backend_count,
        wallpaper_settings_pinned: crate::app::update::theme::wallpaper_settings_pinned(app),
    }
}

#[derive(Clone, Copy)]
pub(crate) enum BarExtent {
    Content,
    Expanded,
}

fn menu_side(y: f32, vh: f32, content_h: f32, menu_h: f32, preferred_up: bool) -> (bool, f32) {
    let above = (y * vh).min((vh - content_h).max(0.0));
    let below = (vh - above - content_h).max(0.0);
    let up = if above >= menu_h && below >= menu_h {
        preferred_up
    } else if above >= menu_h {
        true
    } else if below >= menu_h {
        false
    } else {
        above > below
    };
    (up, if up { above } else { below })
}

fn fit_menu_rows(
    model: &mut crate::frontend::ui::BarModel,
    available: f32,
    content_height: f32,
    scale: f32,
) {
    let menu_height = (model.height - content_height).max(0.0);
    if menu_height <= available || model.menu_visible_rows == 0 {
        return;
    }
    let row_height = model.menu_pitch(scale);
    let chrome = menu_height - model.menu_visible_rows as f32 * row_height;
    let rows = ((available - chrome) / row_height).floor().max(1.0) as usize;
    model.fit_menu_rows(rows, scale);
}

fn content_offset(
    model: &crate::frontend::ui::BarModel,
    content: &crate::frontend::ui::BarModel,
) -> (f32, f32) {
    let first = |model: &crate::frontend::ui::BarModel| {
        model.items.first().map_or((0.0, 0.0), |item| (item.x, item.y))
    };
    let ((content_x, content_y), (expanded_x, expanded_y)) = (first(content), first(model));
    (content_x - expanded_x, content_y - expanded_y)
}

fn anchored_bar_origin(
    position: (f32, f32),
    viewport: (f32, f32),
    model: &crate::frontend::ui::BarModel,
) -> (f32, f32) {
    let (vw, vh) = viewport;
    (
        (position.0 * vw).min((vw - model.width.min(vw)).max(0.0)),
        (position.1 * vh).min((vh - model.height).max(0.0)),
    )
}

pub(crate) fn bar_bounds(app: &App, context: &super::layout::LayoutContext<'_>) -> iced::Rectangle {
    bar_geometry(app, context, BarExtent::Content).1
}

#[expect(clippy::too_many_lines, reason = "bar geometry declarative composition")]
fn bar_geometry(
    app: &App,
    context: &super::layout::LayoutContext<'_>,
    extent: BarExtent,
) -> (crate::frontend::ui::BarModel, iced::Rectangle) {
    let (vw, vh) = context.viewport;
    let menu_up = matches!(context.params.mode, Mode::Sandy);
    let (ox, oy) = context.config.filter_bar_offset();
    let scale = context.config.ui_scale();
    let ring =
        (context.params.mode == Mode::Lighthouse).then_some(crate::frontend::ui::RingPlace {
            edge: context.params.extra.lighthouse.edge,
            screen: [vw, vh],
            scale,
        });
    let vertical = context.vertical && !menu_up && ring.is_none();
    let position = context.config.filter_bar_position();
    let downloads_enabled = context.config.wallhaven_enabled() || context.config.steam_enabled();
    let mut show = bar_show(app, context.config);
    if let Some(reorder) = app.chrome.bar.reorder.as_ref() {
        show.order = reorder.order();
    }
    let backend_now = crate::app::update::theme::wallpaper_theme_backend(app);
    let backend_options =
        crate::frontend::ui::backend_menu_options(app.theme.backends.as_deref(), &backend_now);
    let open_menu = app.chrome.bar.menu.filter(|kind| {
        matches!(extent, BarExtent::Expanded) && *kind != crate::frontend::ui::MenuKind::Backends
    });
    let backend_menu_open = matches!(extent, BarExtent::Expanded)
        && app.chrome.bar.menu == Some(crate::frontend::ui::MenuKind::Backends);
    let theme_bar = app
        .theme
        .bar_open
        .then(|| theme_bar_model(app, &backend_now, backend_menu_open, backend_options.len()));
    let tasks = crate::app::helpers::upgrade::bar_tasks(app);
    let filters = shown_filters(app);
    let style =
        crate::frontend::ui::BarVisualStyle::from_key(&context.config.filter_bar_visual_style());
    let sentence = style == crate::frontend::ui::BarVisualStyle::Sentence;
    let faceted = (sentence || style == crate::frontend::ui::BarVisualStyle::Facets)
        && !vertical
        && ring.is_none();
    let folders: &[String] = if sentence { &app.library_session.folder_options } else { &[] };
    let axes = faceted.then(|| crate::frontend::ui::facet_axes(&show, folders));
    let counts = axes.as_ref().map(|axes| app.facet_counts(filters, axes.clone()));
    let facets = axes
        .as_ref()
        .zip(counts.as_deref())
        .map(|(axes, counts)| crate::frontend::ui::BarFacets { axes, counts, style });
    let input = crate::frontend::ui::BarInput {
        filters,
        folders: &app.library_session.folder_options,
        show: &show,
        theme: theme_bar.as_ref(),
        tasks: &tasks,
        menu: open_menu,
        audio: crate::frontend::ui::BarAudio::new(
            app.panels.audio_active,
            app.panels.audio_playing,
        ),
        downloads: downloads_enabled,
        random_on: context.config.flag_default_config(skwd_config::keys::general::RANDOM_ROTATE),
        menu_up,
        scale,
        max_width: if vertical || ring.is_some() { f32::MAX } else { (vw - 24.0).max(1.0) },
        facets,
    };
    let build_model = |menu_up| {
        let mut model =
            crate::frontend::ui::build_bar(crate::frontend::ui::BarInput { menu_up, ..input });
        if vertical {
            let reserve = if position.is_some() {
                crate::frontend::ui::MENU_CHROME_H + crate::frontend::ui::MENU_ROW_H * scale
            } else {
                0.0
            };
            crate::frontend::ui::verticalize_bar(
                &mut model,
                (vh - VERTICAL_MARGIN - reserve).max(1.0),
                scale,
            );
        }
        model
    };
    let mut model = build_model(menu_up);
    if let Some(place) = ring.as_ref() {
        let origin = crate::frontend::ui::ringify_bar(&mut model, place);
        let rect = iced::Rectangle::new(origin, iced::Size::new(model.width, model.height));
        return (model, rect);
    }
    let menu_open = open_menu.is_some() || backend_menu_open;
    if matches!(extent, BarExtent::Expanded) && menu_open && !vertical {
        let (content, closed) = bar_geometry(app, context, BarExtent::Content);
        let closed = crate::app::update::arrange::placement::resolve(
            app,
            crate::frontend::arrange::Target::Bar,
            closed,
        );
        let menu_height = (model.height - content.height).max(0.0);
        let (up, available) = menu_side(closed.y / vh, vh, content.height, menu_height, menu_up);
        if up != menu_up {
            model = build_model(up);
        }
        fit_menu_rows(&mut model, available, content.height, scale);
        let (offset_x, offset_y) = content_offset(&model, &content);
        let rect = iced::Rectangle {
            x: closed.x + offset_x,
            y: closed.y + offset_y,
            width: model.width.min(vw),
            height: model.height,
        };
        return (model, rect);
    }
    let (bar_w, bar_h) = (model.width.min(vw), model.height);
    let gap = crate::app::scene::WALL_BAR_GAP * scale;
    let (left, top) = if let Some(position) = position {
        anchored_bar_origin(position, (vw, vh), &model)
    } else if menu_up {
        (
            (((vw - bar_w) * 0.5) + ox).max(0.0),
            (vh - crate::frontend::scene::sandy::BAR_GAP - bar_h + oy).max(0.0),
        )
    } else if vertical && context.params.mode == Mode::Grid {
        let rail_w = if matches!(extent, BarExtent::Expanded) {
            bar_geometry(app, context, BarExtent::Content).1.width
        } else {
            bar_w
        };
        let span = context.params.grid.span_w(app.scene.grid_capacity().0);
        let fade = app.chrome.filter_bar_fade();
        let group = crate::frontend::scene::layout::wall_group(vw, rail_w, gap, span, fade);
        let left = group.bar_x + ox;
        (
            if fade < 1.0 { left } else { left.max(0.0) },
            (((vh - context.params.grid.total_h().max(bar_h)) * 0.5) + oy).max(0.0),
        )
    } else if vertical {
        ((16.0 + ox).max(0.0), (((vh - bar_h) * 0.5) + oy).max(0.0))
    } else if context.params.mode == Mode::Grid {
        let group_h = bar_h + gap + context.params.grid.total_h();
        ((((vw - bar_w) * 0.5) + ox).max(0.0), (((vh - group_h) * 0.5) + oy).max(0.0))
    } else {
        (
            (((vw - bar_w) * 0.5) + ox).max(0.0),
            (((vh - context.card_height()) * 0.5) + 13.0 + oy).max(0.0),
        )
    };
    let rect = iced::Rectangle { x: left, y: top, width: bar_w, height: bar_h };
    (model, rect)
}

pub(crate) fn filter_bar_target(
    app: &App,
    vw: f32,
    vh: f32,
) -> (crate::frontend::ui::BarModel, iced::Rectangle) {
    let context = super::layout::LayoutContext::current(app, (vw, vh));
    let (mut model, mut rect) = bar_geometry(app, &context, BarExtent::Expanded);
    if model.ring.is_some() {
        return (model, rect);
    }
    let rail = context.vertical && context.params.mode != Mode::Sandy;
    if rail || app.chrome.bar.menu.is_none() {
        rect = crate::app::update::arrange::placement::resolve(
            app,
            crate::frontend::arrange::Target::Bar,
            rect,
        );
    }
    if rail {
        hang_menu(app, (vw, vh), &mut model, &mut rect);
    } else {
        widen_for_list(app, (vw, vh), &mut model, &mut rect);
    }
    (model, rect)
}

fn hang_menu(
    app: &App,
    (vw, vh): (f32, f32),
    model: &mut crate::frontend::ui::BarModel,
    rect: &mut Rectangle,
) {
    if app.chrome.bar.menu.is_none() {
        return;
    }
    let chrome = crate::frontend::ui::MENU_CHROME_H;
    let fitting = (vh - chrome) / model.menu_pitch(app.config.ui_scale());
    model.menu_visible_rows = model.menu_visible_rows.min(fitting.max(1.0) as usize);
    let (program, _) = filter_bar_program(app, vw, vh, (model.clone(), *rect));
    let (Some(menu), Some(anchor)) = (program.menu_size(), program.menu_anchor()) else { return };
    let gap = RAIL_MENU_GAP * app.config.ui_scale();
    let reach = menu.width + gap;
    let past = vw - rect.x - rect.width;
    let side = if past >= reach || past >= rect.x {
        (rect.x + rect.width + gap).min(vw - menu.width)
    } else {
        rect.x - reach
    }
    .max(0.0);
    let top = (rect.y + anchor.y).min(vh - menu.height).max(0.0);
    let (x, y) = (rect.x.min(side), rect.y.min(top));
    let width = (rect.x + rect.width).max(side + menu.width) - x;
    let height = (rect.y + rect.height).max(top + menu.height) - y;
    model.translate(crate::frontend::ui::mirror_x(rect.x - x, rect.width, width), rect.y - y);
    let left = crate::frontend::ui::mirror_x(side - x, menu.width, width);
    model.menu_slot = Some(Rectangle::new(iced::Point::new(left, top - y), menu));
    (model.width, model.height) = (width, height);
    *rect = Rectangle { x, y, width, height };
}

fn widen_for_list(
    app: &App,
    (vw, vh): (f32, f32),
    model: &mut crate::frontend::ui::BarModel,
    rect: &mut Rectangle,
) {
    if model.sentence().is_none_or(|sentence| sentence.open.is_none()) {
        return;
    }
    let (program, _) = filter_bar_program(app, vw, vh, (model.clone(), *rect));
    let Some(width) = program.popup().map(|popup| popup.rect.width) else { return };
    if width <= model.width {
        return;
    }
    let lead = ((width - model.width) * 0.5).max(rect.x + width - vw).min(rect.x).max(0.0);
    model.translate(lead, 0.0);
    model.width = width;
    rect.x -= lead;
    rect.width = width;
}

pub(crate) fn filter_bar_geometry(
    app: &App,
    vw: f32,
    vh: f32,
    extent: BarExtent,
) -> (crate::frontend::ui::BarModel, iced::Rectangle) {
    if !matches!(extent, BarExtent::Expanded) {
        let context = super::layout::LayoutContext::current(app, (vw, vh));
        return bar_geometry(app, &context, extent);
    }
    let (model, rect) = filter_bar_target(app, vw, vh);
    if model.ring.is_some() {
        return (model, rect);
    }
    let shown = app
        .panels
        .arrange
        .as_ref()
        .and_then(|session| session.editor.shown(crate::frontend::arrange::Target::Bar));
    let rect = shown.map_or(rect, |shown| iced::Rectangle {
        x: shown.x,
        y: shown.y,
        width: shown.w,
        height: shown.h,
    });
    (model, rect)
}

pub(crate) fn dial_layout(
    app: &App,
    context: &super::layout::LayoutContext<'_>,
) -> Option<crate::frontend::ui::RingLayout> {
    if context.params.mode != Mode::Lighthouse {
        return None;
    }
    let (model, rect) = bar_geometry(app, context, BarExtent::Content);
    bar_ring(&model, rect)
}

pub(crate) fn current_dial(
    app: &App,
    viewport: (f32, f32),
) -> Option<crate::frontend::ui::RingLayout> {
    dial_layout(app, &super::layout::LayoutContext::current(app, viewport))
}

pub(crate) fn bar_ring(
    model: &crate::frontend::ui::BarModel,
    rect: iced::Rectangle,
) -> Option<crate::frontend::ui::RingLayout> {
    let mut ring = model.ring.clone()?;
    ring.translate(rect.x, rect.y);
    Some(ring)
}

pub(crate) fn dial_motion(app: &App) -> crate::frontend::scene::lighthouse::Dial {
    app.scene.lighthouse_dial().unwrap_or(crate::frontend::scene::lighthouse::Dial::REST)
}

fn shown_filters(app: &App) -> &crate::domain::library::filter::Filters {
    app.library_session.shown_filters(app.scene.lighthouse_face().is_some())
}

fn dial_face(app: &App) -> crate::frontend::ui::DialFace {
    let session = &app.library_session;
    let listed = session.filtered.len();
    let (rank, total) =
        app.scene.lighthouse_face().unwrap_or(((app.scene.current + 1).min(listed), listed));
    crate::frontend::ui::DialFace {
        dial: dial_motion(app),
        reveal: app.chrome.filter_bar_rings.x,
        rank,
        total,
        folder: crate::frontend::ui::folder_caption(
            &shown_filters(app).folder,
            &session.folder_options,
        ),
        flash: app.chrome.bar.flash.map(|flash| flash.cell),
    }
}

pub(crate) fn filter_bar_program(
    app: &App,
    vw: f32,
    vh: f32,
    geometry: (crate::frontend::ui::BarModel, iced::Rectangle),
) -> (crate::frontend::ui::FilterBar<'_>, iced::Rectangle) {
    let dial = bar_ring(&geometry.0, geometry.1).map(|_| dial_face(app));
    let visual_style = geometry.0.drawn_style(crate::frontend::ui::BarVisualStyle::from_key(
        &app.config.filter_bar_visual_style(),
    ));
    let (mut model, mut bounds) = geometry;
    if dial.is_some() {
        model.translate(bounds.x, bounds.y);
        (model.width, model.height) = (vw, vh);
        bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(vw, vh));
    }
    let pinned = dial.is_some();
    let reveal = if pinned { 1.0 } else { app.chrome.filter_bar_fade() };
    let covered = app.detail_open() && !pinned;
    app.chrome
        .bar
        .cache
        .track_studio(crate::app::update::colour_studio::focused_item(app).is_some());
    let backend_now = crate::app::update::theme::wallpaper_theme_backend(app);
    let backend_options =
        crate::frontend::ui::backend_menu_options(app.theme.backends.as_deref(), &backend_now);
    let folder_menu_open = app.chrome.bar.menu == Some(crate::frontend::ui::MenuKind::Folders);
    let backend_menu_open = app.chrome.bar.menu == Some(crate::frontend::ui::MenuKind::Backends);
    let scale = app.config.ui_scale();
    let filters = shown_filters(app);
    let mut program = crate::frontend::ui::FilterBar {
        model,
        hover: app.chrome.bar.hover,
        menu_open: folder_menu_open,
        backend_menu_open,
        backend: backend_now,
        backend_options,
        menu_hover: app.chrome.bar.menu_hover,
        folder_options: &app.library_session.folder_options,
        folder_hidden: &app.library_session.folder_hidden,
        folder_roots: &app.library_session.folder_roots,
        selected_folder: &filters.folder,
        menu_scroll: 0.0,
        theme_swatch: &app.theme.swatch,
        pal: &app.theme.palette,
        cache: app.chrome.bar.cache.canvas(),
        scale,
        fade: app.scene.chrome_fade() * reveal * if covered { 0.0 } else { 1.0 },
        visual_style,
        dial,
    };
    program.menu_scroll = app.chrome.bar.menu_scroll.x.clamp(0.0, program.menu_max_scroll());
    (program, bounds)
}

pub(super) fn filter_bar_layer(
    app: &App,
    vw: f32,
    vh: f32,
    geometry: (crate::frontend::ui::BarModel, iced::Rectangle),
) -> Element<'_, Message> {
    let (program, bounds) = filter_bar_program(app, vw, vh, geometry);
    let tip = program.tip();
    let bar: Element<'_, crate::frontend::ui::BarIntent> = canvas(Touched::taps(program))
        .width(Length::Fixed(bounds.width))
        .height(Length::Fixed(bounds.height))
        .into();
    let mut bar = stack![layered(bar.map(bar_intent_message))];
    if let Some((anchor, label, face)) = tip {
        let left = crate::frontend::ui::mirror_x(bounds.x, bounds.width, vw);
        let side = crate::frontend::ui::inward(Rectangle { x: left, ..bounds }, Size::new(vw, vh));
        let look = crate::frontend::ui::TipLook {
            palette: &app.theme.palette,
            scale: app.config.ui_scale(),
            face,
        };
        bar = bar.push(crate::frontend::ui::tip_spot(anchor, label, side, look));
    }
    container(bar)
        .width(Length::Fill)
        .align_x(crate::frontend::ui::start())
        .padding(crate::frontend::ui::logical_padding(bounds.y, 0.0, 0.0, bounds.x))
        .into()
}

pub(crate) fn filter_bar_rail(app: &App, vw: f32, vh: f32) -> Option<f32> {
    let context = super::layout::LayoutContext::current(app, (vw, vh));
    let beside = (app.chrome.filter_bar_shown()
        || app.chrome.filter_bar_fade() > crate::app::state::BAR_FADE_FLOOR)
        && app.chrome.filter_bar_vertical
        && app.config.filter_bar_position().is_none()
        && !matches!(context.params.mode, Mode::Sandy | Mode::Lighthouse);
    beside.then(|| bar_geometry(app, &context, BarExtent::Content).1.width)
}

pub(crate) fn filter_bar_footprint(app: &App, vw: f32, vh: f32) -> (bool, f32, f32) {
    let context = super::layout::LayoutContext::current(app, (vw, vh));
    if let Some(ring) = dial_layout(app, &context) {
        let hub = ring.hub_bounds(iced::Size::new(vw, vh));
        return (ring.vertical, hub.width, hub.height);
    }
    let menu_up = matches!(app.scene.mode, Mode::Sandy);
    let vertical = app.chrome.filter_bar_vertical && !menu_up;
    let (_, bounds) = filter_bar_geometry(app, vw, vh, crate::app::view::BarExtent::Content);
    let reveal = app.chrome.filter_bar_fade().clamp(0.0, 1.0);
    if vertical {
        (true, bounds.width * reveal, bounds.height.min(vh))
    } else {
        (false, bounds.width, bounds.height.min(vh) * reveal)
    }
}

mod tests;
