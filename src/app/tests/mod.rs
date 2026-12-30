#![cfg(test)]

mod activity;
mod app_themes;
mod apply_reply;
mod arrange;
mod arrange_controls;
mod arrange_floats;
mod arrange_live;
mod arrange_objects;
mod arrange_profiles;
mod arrange_reach;
mod arrange_save;
mod arrange_studio;
mod arrange_visuals;
mod atlas_tiles;
mod audio;
mod bias;
mod bias_film;
mod bias_render;
mod bias_takes;
mod browser_demo;
mod clipboard;
mod colour_studio;
mod colours_keys;
mod crescents;
mod crescents_search;
mod daemon_outcomes;
mod drawing_upgrade;
mod effects;
mod facets;
mod filters;
mod flip_reopen;
mod folder_keys;
mod frame_clock;
mod functions;
mod handover;
mod handover_poses;
mod handover_render;
mod hidden;
mod input;
mod keybind_slots;
mod layer_notice;
mod layout_rows;
mod layout_use;
mod library_demo;
mod library_events;
mod lighthouse_back;
mod lighthouse_exit;
mod lighthouse_footage;
mod lighthouse_glide;
mod lighthouse_identity;
mod lighthouse_open;
mod lighthouse_probe;
mod lighthouse_sharp;
mod lighthouse_wheel;
mod loop_around;
mod nest_back;
mod open_lift;
mod overview;
mod panel_sweep;
mod picker_gpu;
mod picker_keys;
mod playlists;
mod prepare;
mod profiles;
mod runtime;
mod scene;
mod scene_presets;
mod scene_properties;
mod scene_properties_render;
mod search;
mod selection_restore;
mod sentence;
mod settings;
mod settings_backdrop;
mod settings_displays;
mod settings_home;
mod settings_layouts;
mod settings_navigation;
mod settings_pages;
mod settings_search;
mod settings_studio;
mod settings_sweep;
mod stash;
mod strand;
mod studio_pair;
mod tag_editor;
mod theme;
mod touch;
mod ui_commands;
mod unsent;
mod wall_fade;
mod workshop_preview;

use super::helpers::{apply_params, collect_neighbors};
use super::input::{key_message, on_event, settings_key_message};
use super::runtime::{apply_error_message, download_update};
use super::{
    App, EFFECT_NAMES, LibraryLoad, Message, Pending, begin_card_tag_edit, empty_library_hint,
    layout_params, mass_tag_suggestions, needs_list_refresh, startup_filters, sync_library_search,
    theme_bar, update, version_mismatch, view,
};
use crate::app::SearchMode;
use crate::contracts::browser::DownloadUpdate;
use crate::domain::library::catalog::{Catalog, WallpaperKind};
use crate::frontend::browser::{Browser, BrowserItem, Source};
use crate::frontend::scene::layout::{CardCorners, MIN_HEX_R, Mode};
use crate::frontend::tagcloud::TagMsg;
use crate::infrastructure::config::Config;
use crate::infrastructure::ipc::IpcMsg;
use iced::keyboard;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const FRAME_STEP: Duration = Duration::from_millis(16);
const CLOSE_FRAMES: usize = 60;

pub(crate) fn test_app() -> App {
    app_from(json!({}))
}

pub(crate) fn app_from(extra: Value) -> App {
    let dir = crate::infrastructure::config::test_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let mut data = json!({
        "paths": {
            "cache": dir.join("cache").to_string_lossy(),
            "wallpaper": "/wp",
            "videoWallpaper": "/vids"
        }
    });
    if let (Some(base), Value::Object(extra)) = (data.as_object_mut(), extra) {
        base.extend(extra);
    }
    let mut config = Config::from_data(data);
    config.path = dir.join("config.json");
    let mut app =
        App::with_config_using(config, |_| crate::infrastructure::ipc::DaemonClient::recording());
    app.runtime_state.footage_start = |feed, wake| {
        crate::app::helpers::footage::start(crate::infrastructure::footage::StandIn, feed, wake)
    };
    app.runtime_state.home = dir.join("home").to_string_lossy().into_owned();
    app.runtime_state.we_assets_env = None;
    app.runtime_state.clock.pin(Instant::now());
    app.scene.begin_open_fade();
    app
}

fn finish_layout(
    app: &mut App,
    original: &Value,
) -> Result<(), crate::infrastructure::config::LayoutSaveError> {
    app.config.finish_layout(original);
    app.config.layout_finished().expect("saved in place")
}

fn open_section(app: &mut App, title: &str) -> crate::frontend::settings::Section {
    let here = app.place_source().place(&app.panels.settings.tab);
    let found = |place: &crate::frontend::settings::Place| {
        place.sections.iter().position(|section| section.title == title)
    };
    let (place, index) = if let Some(index) = found(&here) {
        (here, index)
    } else {
        let places = app.place_source().places();
        let (place, index) = places
            .into_iter()
            .find_map(|place| found(&place).map(|index| (place, index)))
            .expect("section");
        let _ = update(app, Message::SetSettingsTab(place.key.to_string()));
        let mut now = Instant::now();
        tick_frames(app, &mut now, 80);
        (place, index)
    };
    let _ = update(
        app,
        Message::Settings(crate::frontend::settings::SettingsMsg::ToggleSection(index)),
    );
    place.sections[index].clone()
}

pub(crate) fn tick_frames(app: &mut App, now: &mut Instant, frames: usize) {
    for _ in 0..frames {
        *now = (*now).max(app.runtime_state.clock.now()) + FRAME_STEP;
        frame(app, *now, 1280.0, 720.0);
    }
}

pub(crate) fn answer(app: &mut App, choice: crate::frontend::components::modal::Choice) {
    let _ = update(app, Message::Modal(choice));
    let mut now = app.runtime_state.clock.now();
    tick_frames(app, &mut now, CLOSE_FRAMES);
}

pub(crate) fn asked(app: &App) -> Option<&str> {
    crate::app::helpers::modal::shown(app).map(|ask| ask.title.as_str())
}

pub(crate) fn run_frames(app: &mut App, frames: usize) {
    let (width, height) = app.scene.viewport;
    for _ in 0..frames {
        let now = app.runtime_state.clock.now() + FRAME_STEP;
        frame(app, now, width, height);
    }
}

fn frame(app: &mut App, now: Instant, width: f32, height: f32) {
    app.scene.viewport = (width, height);
    let _ = update(app, Message::Daemon(crate::infrastructure::runtime::Wake::Frame(now)));
}

const SHARP_WAIT: Duration = Duration::from_secs(60);

fn awaited(
    rx: &mut futures_channel::mpsc::UnboundedReceiver<crate::infrastructure::runtime::Wake>,
    wanted: fn(&crate::infrastructure::runtime::Wake) -> bool,
) -> crate::infrastructure::runtime::Wake {
    let start = Instant::now();
    loop {
        if let Ok(wake) = rx.try_recv() {
            if wanted(&wake) {
                return wake;
            }
            continue;
        }
        assert!(start.elapsed() < SHARP_WAIT, "wake never came");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn sharp_wake(
    rx: &mut futures_channel::mpsc::UnboundedReceiver<crate::infrastructure::runtime::Wake>,
) -> crate::infrastructure::runtime::Wake {
    awaited(rx, |wake| matches!(wake, crate::infrastructure::runtime::Wake::Sharp(..)))
}

fn sharp_wedges(app: &App) -> Vec<(u32, bool, bool)> {
    use crate::contracts::rendering::{INSTANCE_FLAGS, SECTOR, SHARP};
    let scene = &app.scene;
    scene
        .render
        .hits
        .iter()
        .filter_map(|hit| {
            let store = scene.lighthouse_store(hit.index)?;
            let sharp = scene.render.instances.iter().any(|inst| {
                inst.misc[INSTANCE_FLAGS] & SECTOR != 0
                    && inst.rect == [hit.cx, hit.cy, hit.hw, hit.hh]
                    && inst.misc[INSTANCE_FLAGS] & SHARP != 0
            });
            Some((store, sharp, hit.index == scene.current))
        })
        .collect()
}

fn wall(name: &str, kind: &str, hue: i64, mtime: i64) -> Value {
    json!({
        "name": name,
        "type": kind,
        "thumb": format!("/thumbs/{name}.png"),
        "hue": hue,
        "mtime": mtime
    })
}

pub(crate) fn static_wall(name: &str, hue: i64) -> Value {
    let mut item = wall(name, "static", hue, 0);
    item["key"] = json!(format!("static:{name}"));
    item
}

fn respond(app: &mut App, id: u64, result: Value) {
    app.handle_ipc(IpcMsg::Response { id, result: Some(result), error: None });
}

fn apply_token(app: &App, id: u64) -> String {
    app.daemon.pending[&id].apply_token().expect("apply token").to_owned()
}

fn reject(app: &mut App, id: u64, error: &str) {
    reject_with_code(app, id, -32000, error);
}

fn reject_with_code(app: &mut App, id: u64, code: i32, message: &str) {
    app.handle_ipc(IpcMsg::Response {
        id,
        result: None,
        error: Some(wall_proto::ErrorInfo { code, message: message.into() }),
    });
}

fn ghost_shown(app: &App) -> String {
    let (partial, excluding) = app.typed_entry().unwrap_or_default();
    crate::frontend::tagcloud::ghost_text(
        &app.tags.tag_search,
        &app.tag_cloud_entries(),
        partial,
        excluding,
    )
}

pub(crate) fn seed(app: &mut App, walls: &[Value]) {
    let _ = app.daemon.client.call("subscribe", json!({"events": ["skwd."]}));
    let list_id = app.daemon.client.call("wall.list", json!({"favourites": false}));
    app.handle_ipc(IpcMsg::Connected { list_id });
    respond(app, list_id, json!({"wallpapers": walls}));
    app.daemon.pending.clear();
    drain_calls(app);
}

fn edit_catalog(app: &mut App, edit: impl FnOnce(&mut Catalog)) {
    let mut catalog = app.library_session.library.catalog().clone();
    edit(&mut catalog);
    app.library_session.library.replace(catalog);
}

fn drain_calls(app: &App) -> Vec<(String, Value)> {
    app.daemon.client.drain_calls()
}

fn filtered_names(app: &App) -> Vec<String> {
    app.library_session
        .filtered
        .iter()
        .map(|&idx| app.library_session.library.catalog().items[idx as usize].name.clone())
        .collect()
}

pub(crate) fn browser_item(id: &str) -> BrowserItem {
    BrowserItem {
        id: id.to_string(),
        full_url: format!("https://x/{id}"),
        thumb_path: String::new(),
        title: id.to_string(),
        resolution: String::new(),
        purity: String::new(),
        file_size: 0,
        category: String::new(),
        thumb_ready: false,
        downloaded: false,
        downloading: false,
        queued: false,
        progress: 0.0,
        phase: String::new(),
        duration_secs: 0,
        downloaded_path: None,
        preview_path: None,
        thumb_failed: false,
        attribution: String::new(),
        attribution_url: String::new(),
        track_url: String::new(),
        workshop: None,
        preview_paths: std::collections::HashMap::new(),
        preview_handles: std::collections::HashMap::new(),
        preview_error: None,
        details_ready: false,
    }
}

fn dl_ev(status: &str, mut extra: serde_json::Value) -> DownloadUpdate {
    extra["id"] = json!("x");
    extra["status"] = json!(status);
    crate::infrastructure::browser::decode_download_event(&extra).unwrap()
}

fn status_request_id(app: &App) -> u64 {
    app.daemon
        .pending
        .iter()
        .find(|(_, pending)| matches!(pending, Pending::Status))
        .map(|(id, _)| *id)
        .expect("status pending")
}

fn preview_reply() -> serde_json::Value {
    serde_json::json!({
        "backend": "native",
        "colors": ["#f06e44", "#7a5b3a", "#c6b8ad", "#bdaea2", "#cfc4bb", "#8f8279"],
        "palette": {
            "primary": "#f06e44",
            "tertiary": "#7a5b3a",
            "surfaceVariant": "#c6b8ad",
            "surfaceContainer": "#bdaea2",
            "surface": "#cfc4bb",
            "background": "#b5a99f",
            "outline": "#8f8279",
            "surfaceText": "#1a1a1a",
            "primaryText": "#1a1a1a",
        },
    })
}

fn deliver_preview(app: &mut App, card: usize) {
    let backend = app.config.theme_backend();
    app.daemon.pending.insert(9, Pending::ThemePreview { card, backend });
    respond(app, 9, preview_reply());
}

fn key_press(key: keyboard::Key, shift: bool) -> iced::Event {
    iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: if shift { keyboard::Modifiers::SHIFT } else { keyboard::Modifiers::empty() },
        text: None,
        repeat: false,
    })
}

fn settle_preview(app: &mut App) {
    std::sync::Arc::make_mut(&mut app.scene.render).placeholders = false;
    app.input.last_activity = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
    app.schedule_frame();
}

fn settled_preview_app() -> App {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::general::MAX_FPS, json!(120.0));
    app.scene.viewport = (1280.0, 720.0);
    let mut now = Instant::now();
    app.panels.settings.open = true;
    app.panels.settings.tab = String::from("wallpapers");
    let _ = open_section(&mut app, crate::i18n::tr("settings-transitions-transitions-card"));
    tick_frames(&mut app, &mut now, 600);
    app
}

mod source_defaults;

fn view_clicks(view: iced::Element<'_, Message>, size: (f32, f32), at: [f32; 2]) -> Vec<Message> {
    use iced::advanced::clipboard::Null;
    use iced::mouse::{Button, Cursor, Event as Mouse};
    use iced_runtime::user_interface::{Cache, UserInterface};
    let mut renderer = crate::frontend::headless::renderer(crate::frontend::ui::UI_FONT);
    let screen = iced::Size::new(size.0, size.1);
    let mut ui = UserInterface::build(view, screen, Cache::default(), &mut renderer);
    let press = [
        iced::Event::Mouse(Mouse::ButtonPressed(Button::Left)),
        iced::Event::Mouse(Mouse::ButtonReleased(Button::Left)),
    ];
    let mut messages = Vec::new();
    let cursor = Cursor::Available(iced::Point::new(at[0], at[1]));
    let _ = ui.update(&press, cursor, &mut renderer, &mut Null, &mut messages);
    messages
}

fn refresh_arrange_outputs(app: &mut App) {
    let request = app.panels.arrange.as_ref().map_or(0, |session| session.outputs.request);
    if request != 0 {
        respond(app, request, output_inventory(&app.daemon.output_statuses));
        let _ = crate::app::update::arrange::inventory::resume(app);
    }
}

fn output_inventory(outputs: &[crate::contracts::daemon::OutputStatus]) -> Value {
    json!({"outputs": outputs.iter().map(|output| json!({
        "name": output.name,
        "monitor": output.monitor,
        "target": output.target(),
        "connected": output.is_connected(),
        "width": output.width,
        "height": output.height,
        "logical_width": output.logical_width,
        "logical_height": output.logical_height,
    })).collect::<Vec<_>>()})
}

fn live_ui() -> Live {
    Live {
        session: crate::frontend::headless::Session::default(),
        window: iced::window::Id::unique(),
        now: Instant::now(),
    }
}

struct Live {
    session: crate::frontend::headless::Session,
    window: iced::window::Id,
    now: Instant,
}

impl Live {
    fn screen(app: &App) -> iced::Size {
        iced::Size::new(app.scene.viewport.0, app.scene.viewport.1)
    }

    fn run(&mut self, app: &mut App, task: iced::Task<Message>) {
        use iced::futures::{FutureExt, StreamExt};
        let Some(mut stream) = iced_runtime::task::into_stream(task) else {
            return;
        };
        while let Some(Some(action)) = stream.next().now_or_never() {
            match action {
                iced_runtime::Action::Output(message) => self.send(app, message),
                iced_runtime::Action::Widget(mut operation) => {
                    let view = crate::app::view::view_single(app);
                    self.session.operate(Self::screen(app), view, operation.as_mut());
                }
                _ => {}
            }
        }
    }

    fn send(&mut self, app: &mut App, message: Message) {
        let task = update(app, message);
        self.run(app, task);
    }

    fn frames(&mut self, app: &mut App) {
        for _ in 0..4 {
            self.now += FRAME_STEP;
            self.send(app, Message::Daemon(crate::infrastructure::runtime::Wake::Frame(self.now)));
        }
    }

    fn event(&mut self, app: &mut App, (x, y): (f32, f32), event: iced::Event) {
        let view = crate::app::view::view_single(app);
        let step = [(iced::Point::new(x, y), event.clone())];
        let (messages, statuses) = self.session.gesture(Self::screen(app), view, &step);
        let routed = on_event(event, statuses[0], self.window);
        for message in messages.into_iter().chain(routed) {
            self.send(app, message);
        }
        self.frames(app);
    }

    fn click(&mut self, app: &mut App, at: (f32, f32)) {
        use iced::mouse::{Button, Event};
        self.event(app, at, iced::Event::Mouse(Event::CursorMoved { position: at.into() }));
        self.event(app, at, iced::Event::Mouse(Event::ButtonPressed(Button::Left)));
        self.event(app, at, iced::Event::Mouse(Event::ButtonReleased(Button::Left)));
    }

    fn key(&mut self, app: &mut App, at: (f32, f32), key: keyboard::Key) {
        let text = match &key {
            keyboard::Key::Character(letter) => Some(letter.clone()),
            _ => None,
        };
        let press = keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text,
            repeat: false,
        };
        self.event(app, at, iced::Event::Keyboard(press));
    }
}

pub(super) fn assets_channel(
    app: &mut App,
) -> futures_channel::mpsc::UnboundedReceiver<crate::infrastructure::runtime::Wake> {
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    app.runtime_state.we_assets = crate::infrastructure::capabilities::AssetsCache::default();
    rx
}

pub(super) fn settle_assets(
    app: &mut App,
    woken: &mut futures_channel::mpsc::UnboundedReceiver<crate::infrastructure::runtime::Wake>,
) {
    while app.runtime_state.we_assets.waiting() {
        let wake = iced::futures::executor::block_on(iced::futures::StreamExt::next(woken));
        let _ = update(app, Message::Daemon(wake.expect("assets answer")));
    }
}

pub(super) fn warm_assets(app: &mut App) {
    let mut woken = assets_channel(app);
    app.warm_we_assets();
    app.check_we_assets();
    settle_assets(app, &mut woken);
}
