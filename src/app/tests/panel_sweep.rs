use super::functions::{Outcome, Sweep, observe, picker};
use super::settings_sweep::{Harness, centre, click, moved, pressed, released};
use super::*;
use crate::app::controls::{self, Function, Proof, Surface};
use crate::domain::scene_properties::ShortcutKind;
use crate::frontend::browser::BrowserMsg;
use crate::frontend::effects::{EffectsMode, EffectsMsg};
use crate::frontend::scene_properties::{PresetView, ScenePropMsg};
use crate::frontend::schedule_editor::SchedMsg;
use crate::frontend::theme_designer::ThemeMsg;
use crate::frontend::ui::probe::{Gesture, Probed};
use iced::{Point, mouse};
use std::collections::HashSet;

const DRAG: (f32, f32) = (40.0, 48.0);
const DRAG_STEPS: usize = 4;
const TRACE: &str = "SKWD_SWEEP_TRACE";
const TYPED: &str = "7";
const AUDITION_QUIET: &[&str] = &["theme-audition.theme-audition-backend.skwd-iris"];
const CLOUD_QUIET: &[&str] =
    &["tag-cloud.match-mode.false", "tag-cloud.sort-az.false", "tag-cloud.search-mode.tags"];
const OUTPUT: &str = "DP-1";
const RULE: u16 = 1;
const BACKDROP_COLOUR: &str = "#336699";
const REVEAL_GUARD: usize = 2000;
const REVEAL_LINES: f32 = 0.5;
const CHOICE_ROW: f32 = 0.5;
const SCHEDULE_QUIET: &[&str] = &[
    "schedule.set-input.0.2",
    "schedule.set-input.1.2",
    "schedule.time-part.1.2.0.sunrise",
    "schedule.time-part.1.2.1.sunset",
    "schedule.time-part.1.3.3.>=",
    "schedule.time-part.1.4.3.<",
    "schedule.text-block.1.6",
];
const CURRENT_THEME_QUIET: &[&str] =
    &["theme-designer.role-select.0", "theme-designer.variant.true"];
const CROP_QUIET: &[&str] = &["effects.select.flip", "effects.select.flip.2"];
const CROP_EDITOR_QUIET: &[&str] = &["effects.crop.aspect"];
const VIDEO_QUIET: &[&str] = &["workshop.select-preview.2"];
const PREVIEW_QUIET: &[&str] = &["workshop.select-preview.0"];
const SECOND_OUTPUT: &str = "HDMI-A-1";
const SHORTCUT_QUIET: &[&str] = &["scene-properties.shortcut-kind.file"];
const DEFAULTS_QUIET: &[&str] = &["scene-properties.default-scope.true"];

fn answer(app: &mut App, wanted: impl Fn(&Pending) -> bool, result: Value) {
    let mut ids: Vec<u64> = app
        .daemon
        .pending
        .iter()
        .filter(|(_, pending)| wanted(pending))
        .map(|(id, _)| *id)
        .collect();
    let last = ids.pop();
    for id in ids {
        respond(app, id, result.clone());
    }
    if let Some(id) = last {
        respond(app, id, result);
    }
}

fn outputs() -> Value {
    json!({"outputs": [
        {"name": OUTPUT, "type": "video", "path": "/vids/c.mp4", "current": "/vids/c.mp4",
         "mute": false, "volume": 60, "width": 1920, "height": 1080},
        {"name": SECOND_OUTPUT, "type": "static", "path": "/wp/a.png", "current": "/wp/a.png",
         "mute": true, "volume": 0, "width": 2560, "height": 1440}
    ]})
}

fn help() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::ToggleHelp);
    app
}

fn audition() -> App {
    let mut app = picker();
    let _ = update(
        &mut app,
        Message::Daemon(crate::infrastructure::runtime::Wake::Command(String::from(
            "open theme-audition",
        ))),
    );
    let swatch = json!({"primary": "#7f67be", "surface": "#101010", "surfaceText": "#eeeeee"});
    answer(
        &mut app,
        |pending| matches!(pending, Pending::ThemePreviews { .. }),
        json!({
            "backend": "skwd-iris",
            "backends": ["skwd-iris", "wallust"],
            "previews": [
                {"backend": "skwd-iris", "key": "theme.scheme", "value": "content",
                 "label": "Content", "palette": swatch},
                {"backend": "skwd-iris", "key": "theme.scheme", "value": "vibrant",
                 "label": "Vibrant", "palette": swatch}
            ]
        }),
    );
    app
}

fn lists() -> Value {
    json!({"playlists": [
        {"id": 17, "name": "Calm", "kind": "curated"},
        {"id": 42, "name": "Tall", "kind": "smart", "source": "ratio:portrait"}
    ], "assign": [{"output": OUTPUT, "id": 17}]})
}

fn card_picker() -> App {
    let mut app = picker();
    app.open_card_picker(String::from("static:a"), String::from("a"));
    answer(&mut app, |pending| matches!(pending, Pending::CardPickerList), lists());
    answer(&mut app, |pending| matches!(pending, Pending::CardPickerMembers), json!({"ids": [17]}));
    app
}

fn chooser() -> App {
    let mut app = picker();
    app.panels.transition_chooser = Some(crate::frontend::playlists::TransitionChooser {
        key: String::from("static:a"),
        name: String::from("a"),
        current: None,
        unscrolled: false,
    });
    app
}

fn members(app: &mut App) {
    answer(
        app,
        |pending| matches!(pending, Pending::PlMembers),
        json!({"id": 17, "members": [
            {"key": "static:a", "name": "a", "type": "static", "path": "/wp/a.png"},
            {"key": "static:b", "name": "b", "type": "static", "path": "/wp/b.png"}
        ]}),
    );
}

fn playlists() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::OpenPlaylists);
    answer(&mut app, |pending| matches!(pending, Pending::PlList), lists());
    answer(&mut app, |pending| matches!(pending, Pending::PlOutputs), outputs());
    let _ = update(&mut app, Message::Pl(crate::frontend::playlists::PlMsg::Select(17)));
    members(&mut app);
    app
}

fn smart_playlist() -> App {
    let mut app = playlists();
    let _ = update(&mut app, Message::Pl(crate::frontend::playlists::PlMsg::Select(42)));
    members(&mut app);
    app
}

fn playlist_picker() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::Pl(crate::frontend::playlists::PlMsg::OpenPicker));
    answer(&mut app, |pending| matches!(pending, Pending::PlList), lists());
    app
}

fn filter_help() -> App {
    let mut app = smart_playlist();
    let _ = update(&mut app, Message::Pl(crate::frontend::playlists::PlMsg::FilterHelp(true)));
    app
}

fn named_playlist() -> App {
    let mut app = playlists();
    let _ = update(
        &mut app,
        Message::Pl(crate::frontend::playlists::PlMsg::NewInput(String::from("Fresh"))),
    );
    app
}

fn scene_sheet(reply: Value) -> App {
    let mut app = picker();
    let index = app
        .library_session
        .filtered
        .iter()
        .position(|&store| {
            app.library_session.library.catalog().items[store as usize].name == "scene"
        })
        .expect("scene wallpaper");
    app.scene.set_current(index, app.library_session.filtered.len());
    let _ = update(&mut app, Message::OpenSceneProps);
    answer(&mut app, |_| true, reply);
    app
}

fn scene_properties() -> App {
    scene_sheet(json!({
        "we_id": "2057951800",
        "fps": 30,
        "global_fps": 60,
        "properties": [
            {"name": "look", "label": "Look", "kind": "group", "open": true, "order": 0},
            {"name": "glow", "label": "Glow", "kind": "bool", "value": true, "default": true,
             "order": 1},
            {"name": "zoom", "label": "Zoom", "kind": "slider", "value": 1.0, "default": 1.0,
             "min": 0.5, "max": 3.0, "step": 0.01, "order": 2},
            {"name": "tint", "label": "Tint", "kind": "color", "value": "1 1 1",
             "default": "0 0 0", "order": 3},
            {"name": "mode", "label": "Mode", "kind": "combo", "value": 1, "default": 1,
             "order": 4, "options": [{"label": "One", "value": 1}, {"label": "Two", "value": 2}]},
            {"name": "note", "label": "Read me", "kind": "text", "alert": "info", "order": 5},
            {"name": "style", "label": "Style", "kind": "combo", "value": "dark",
             "default": "dark", "order": 6, "options": [
                {"label": "Dark", "value": 0, "authored": "dark"},
                {"label": "Light", "value": 0, "authored": "light"}]},
            {"name": "caption", "label": "Caption", "kind": "textinput", "value": "hi",
             "order": 7}
        ]
    }))
}

fn scene_sent(app: &mut App, messages: impl IntoIterator<Item = ScenePropMsg>) {
    for message in messages {
        let _ = update(app, Message::SceneProps(message));
    }
}

fn scene_files() -> App {
    let mut app = scene_sheet(json!({"we_id": "2057951800", "properties": [
        {"name": "photo", "label": "Photo", "kind": "scenetexture", "value": "/wp/a.png",
         "default": ""},
        {"name": "launch", "label": "Launch", "kind": "usershortcut", "value": "",
         "default": ""},
        {"name": "guide", "label": "Guide", "kind": "text",
         "links": [{"label": "Read", "url": "https://example.com/"}]}
    ]}));
    scene_sent(
        &mut app,
        [
            ScenePropMsg::EditShortcut(String::from("launch")),
            ScenePropMsg::ShortcutKind(ShortcutKind::File),
            ScenePropMsg::ShortcutPath(String::from("/usr/bin/tool")),
        ],
    );
    app
}

fn scene_presets(messages: impl IntoIterator<Item = ScenePropMsg>) -> App {
    let mut app = scene_sheet(json!({"we_id": "2057951800", "properties": [
        {"name": "rate", "kind": "slider", "value": 40, "default": 100, "origin": "builtin"},
        {"name": "alignment", "kind": "combo", "value": 1, "default": 0, "origin": "builtin"}
    ]}));
    answer(
        &mut app,
        |pending| matches!(pending, Pending::ScenePresets { .. }),
        json!({"local": [{"name": "Night"}], "workshop": [{"id": "123", "title": "Neon"}]}),
    );
    scene_sent(&mut app, messages);
    app
}

fn scene_load() -> App {
    scene_presets([ScenePropMsg::PresetOpen(PresetView::Load)])
}

fn scene_save() -> App {
    scene_presets([
        ScenePropMsg::PresetOpen(PresetView::Save),
        ScenePropMsg::PresetName(String::from("Dusk")),
    ])
}

fn scene_share() -> App {
    scene_presets([
        ScenePropMsg::PresetOpen(PresetView::Share),
        ScenePropMsg::SharePasted(Some(String::from(r#"{"rate": 70}"#))),
    ])
}

fn scene_defaults() -> App {
    scene_presets([ScenePropMsg::PresetOpen(PresetView::Defaults)])
}

fn mixer() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::ToggleAudioPanel);
    answer(&mut app, |_| true, outputs());
    app
}

fn tag_cloud() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::OpenTagCloud);
    let _ = update(&mut app, Message::Tag(TagMsg::ToggleMatchingTags));
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("nature"), false)));
    app
}

fn flipped_card() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::KeyFlip);
    super::functions::settle(&mut app);
    app
}

fn tag_editor() -> App {
    let mut app = flipped_card();
    let add = controls::published(&app)
        .into_iter()
        .find(|control| control.function == Surface::Card.id("add-tag"))
        .expect("add tag published");
    let [x, y, w, h] = add.bounds;
    let _ = update(
        &mut app,
        Message::Click(x + w * 0.5, y + h * 0.5, crate::domain::input::MouseButton::Left),
    );
    super::functions::settle(&mut app);
    app
}

fn crowded_card() -> App {
    let mut app = picker();
    edit_catalog(&mut app, |catalog| {
        let tags = (0..24).map(|idx| format!("tag{idx}")).collect();
        catalog.tags.insert(String::from("static:a"), tags);
    });
    let index = app
        .library_session
        .filtered
        .iter()
        .position(|&store| app.library_session.library.catalog().items[store as usize].name == "a")
        .expect("crowded wallpaper");
    app.scene.set_current(index, app.library_session.filtered.len());
    let _ = update(&mut app, Message::KeyFlip);
    super::functions::settle(&mut app);
    app
}

fn tag_drawer() -> App {
    let mut app = crowded_card();
    let _ = update(&mut app, Message::Tag(TagMsg::ToggleCardDrawer));
    super::functions::settle(&mut app);
    app
}

fn schedule() -> App {
    let mut app = picker();
    crate::app::helpers::sched_open(&mut app);
    for _ in 0..2 {
        let _ = update(&mut app, Message::Sched(SchedMsg::AddRule));
    }
    app
}

fn rule_options() -> App {
    let mut app = schedule();
    let _ = update(&mut app, Message::Sched(SchedMsg::ToggleRuleOptions(0)));
    app
}

fn conditions() -> App {
    let mut app = schedule();
    let _ = update(&mut app, Message::Sched(SchedMsg::AddGroup(RULE, Vec::new(), true)));
    for kind in 0..crate::frontend::schedule_editor::BLOCK_KINDS.len() {
        let _ = update(&mut app, Message::Sched(SchedMsg::AddBlock(RULE, Vec::new(), kind as u8)));
    }
    app
}

fn adding() -> App {
    let mut app = conditions();
    let _ = update(&mut app, Message::Sched(SchedMsg::EditAdd(RULE, Vec::new())));
    app
}

fn editing(path: Vec<u16>) -> App {
    let mut app = conditions();
    if app.panels.schedule.as_ref().is_some_and(|editor| editor.editing.is_some()) {
        let _ = update(&mut app, Message::Sched(SchedMsg::EditAdd(RULE, Vec::new())));
        let _ = update(&mut app, Message::Sched(SchedMsg::EditAdd(RULE, Vec::new())));
    }
    let _ = update(&mut app, Message::Sched(SchedMsg::EditNode(RULE, path)));
    app
}

fn designer() -> App {
    let mut app = picker();
    app.config.set_key(
        skwd_config::keys::theme::SAVED_THEMES,
        json!([{"name": "Mine", "colors": ["#101010", "#202020", "#303030", "#404040",
            "#505050", "#606060", "#707070", "#808080", "#909090", "#a0a0a0", "#b0b0b0",
            "#c0c0c0", "#d0d0d0", "#e0e0e0", "#f0f0f0", "#ffffff"]}]),
    );
    crate::app::helpers::theme_designer_open(&mut app);
    for hex in ["#123456", "#abcdef", "#654321"] {
        let _ = update(&mut app, Message::Theme(ThemeMsg::HexInput(String::from(hex))));
        if hex != "#654321" {
            let _ = update(&mut app, Message::Theme(ThemeMsg::HexSubmit));
        }
    }
    let _ = update(&mut app, Message::Theme(ThemeMsg::NameInput(String::from("Fresh"))));
    app
}

fn designer_wallpaper() -> App {
    let mut app = designer();
    answer(
        &mut app,
        |pending| matches!(pending, Pending::CurrentTheme { .. }),
        json!({"key": "static:a", "name": "a", "thumb": "/thumbs/a.png", "dark": true,
               "palette": {"primary": "#7f67be"}}),
    );
    app
}

fn filter_chip() -> App {
    let mut app = picker();
    app.library_session.set_playlist_filter(Some((17, String::from("Calm"), HashSet::new())));
    app
}

fn invalid_rule() -> App {
    let mut app = picker();
    app.config.set_key(
        skwd_config::keys::schedule::RULES,
        json!([{"name": "Odd", "set": "random", "when": "nonsense ((", "enabled": true}]),
    );
    app.config.set_key(skwd_config::keys::schedule::MIGRATED, json!(true));
    crate::app::helpers::sched_open(&mut app);
    app
}

fn effects_definitions(app: &mut App) {
    app.daemon.effect_definitions = crate::infrastructure::effects::decode_definitions(&[
        json!({
            "id": "theme", "label": "Theme", "category": "Colour",
            "params": [{ "id": "theme", "type": "dropdown", "default": "Catppuccin",
                         "options": [{"mode": "Catppuccin", "label": "Catppuccin"},
                                     {"mode": "Nord", "label": "Nord"}] }]
        }),
        json!({
            "id": "blur", "label": "Blur", "category": "Filter",
            "params": [{ "id": "radius", "type": "number", "default": 4, "min": 0, "max": 20,
                         "step": 1 },
                       { "id": "tint", "type": "color", "default": "#336699" }]
        }),
    ]);
}

fn cropping() -> App {
    let mut app = picker();
    app.daemon.effect_definitions = crate::infrastructure::effects::decode_definitions(&[json!({
        "id": "flip", "label": "Flip", "category": "Transform",
        "params": [{ "id": "axis", "type": "dropdown", "default": "x",
                     "options": [{"mode": "x", "label": "X"}, {"mode": "y", "label": "Y"}] }]
    })]);
    crate::app::helpers::open_effects_without_preview(&mut app, 0, EffectsMode::Studio);
    if let Some(effects) = app.panels.effects.as_mut() {
        effects.set_source_texture(vec![0; 4], 1, 1);
        effects.set_crop_size([1920, 1080]);
    }
    app
}

fn crop_editor() -> App {
    let mut app = cropping();
    let _ = update(&mut app, crate::frontend::effects::CropAction::Open.into());
    let _ = update(&mut app, crate::frontend::effects::CropAction::Zoom(2.0).into());
    app
}

fn effects() -> App {
    let mut app = picker();
    effects_definitions(&mut app);
    crate::app::helpers::open_effects(&mut app, 0, EffectsMode::Studio);
    app
}

fn settle_preview(app: &mut App) {
    answer(
        app,
        |pending| matches!(pending, Pending::EffectsPreview { .. }),
        json!({"output": "/cache/preview.png"}),
    );
}

fn settled_effects() -> App {
    let mut app = effects();
    settle_preview(&mut app);
    app
}

fn blur() -> App {
    let mut app = effects();
    let _ = update(&mut app, Message::Effects(EffectsMsg::Select(String::from("blur"))));
    let _ = update(&mut app, Message::Effects(EffectsMsg::ToggleSaved));
    settle_preview(&mut app);
    app
}

fn activities() -> Value {
    json!({
        "supported": true,
        "current": "work",
        "activities": [
            {"id": "work", "name": "Work", "current": true},
            {"id": "rest", "name": "Rest", "current": false}
        ]
    })
}

fn displays() -> App {
    let mut app = picker();
    let count = app.library_session.filtered.len();
    let video = app
        .library_session
        .filtered
        .iter()
        .position(|&store| app.library_session.library.catalog().items[store as usize].name == "c")
        .expect("video wallpaper");
    app.scene.set_current(video, count);
    crate::app::helpers::open_effects(&mut app, video, EffectsMode::Displays);
    answer(&mut app, |pending| matches!(pending, Pending::Activities), activities());
    answer(
        &mut app,
        |pending| matches!(pending, Pending::Outputs | Pending::ActivityOutputs { .. }),
        outputs(),
    );
    app
}

fn targeted() -> App {
    let mut app = displays();
    let _ =
        update(&mut app, Message::Effects(EffectsMsg::MonitorToggle(String::from(SECOND_OUTPUT))));
    app
}

fn centred() -> App {
    let mut app = displays();
    app.config.set_key(
        skwd_config::keys::display::BACKGROUND_COLORS,
        json!({ (OUTPUT): BACKDROP_COLOUR }),
    );
    let _ = update(&mut app, Message::MonFill(String::from(OUTPUT), String::from("center")));
    app
}

fn backdrop() -> App {
    let mut app = centred();
    let _ = update(
        &mut app,
        Message::Settings(crate::frontend::settings::SettingsMsg::BackgroundPicker(String::from(
            OUTPUT,
        ))),
    );
    super::functions::settle(&mut app);
    app
}

fn browsing(source: &str) -> App {
    let mut app = picker();
    app.daemon.steam_helper_available = Some(true);
    let _ = update(&mut app, Message::OpenBrowser(source.to_owned()));
    if let Some(browser) = app.source_browser.browser.as_mut() {
        for id in ["3819668918", "3798696286"] {
            let mut item = browser_item(id);
            item.duration_secs = 90;
            item.workshop = Some(crate::contracts::browser::WorkshopDetails {
                description: String::from("A scene"),
                creator_id: String::from("7656"),
                creator_name: String::from("Maker"),
                previews: vec![
                    crate::contracts::browser::WorkshopPreview::Image {
                        url: format!("https://x/{id}/a"),
                    },
                    crate::contracts::browser::WorkshopPreview::Youtube {
                        id: String::from("PEZIDtt1ceA"),
                    },
                ],
                ..Default::default()
            });
            item.details_ready = true;
            browser.session.items.push(item);
        }
        browser.session.loading = false;
    }
    super::functions::settle(&mut app);
    app
}

fn previewing(source: &str) -> App {
    let mut app = browsing(source);
    let _ = update(&mut app, Message::Browser(BrowserMsg::OpenPreview(0)));
    super::functions::settle(&mut app);
    app
}

fn collections() -> App {
    let mut app = browsing("wallhaven");
    if let Some(browser) = app.source_browser.browser.as_mut() {
        browser.request.wallhaven.collections = vec![(String::from("7"), String::from("Mine"))];
    }
    app
}

fn troubled() -> App {
    let mut app = previewing("steam");
    if let Some(browser) = app.source_browser.browser.as_mut() {
        browser.view.details_error = Some(String::from("offline"));
        browser.session.items[0].details_ready = false;
        browser.view.media.error = Some(String::from("offline"));
        if let Some(details) = browser.session.items[0].workshop.as_mut() {
            details.description = "A long scene description. ".repeat(40);
            details.previews.clear();
        }
    }
    app
}

fn video_preview() -> App {
    let mut app = previewing("steam");
    let _ = update(&mut app, Message::Browser(BrowserMsg::SelectPreview(2)));
    super::functions::settle(&mut app);
    app
}

struct Panel {
    name: &'static str,
    surface: Surface,
    build: Box<dyn Fn() -> App>,
    quiet: &'static [&'static str],
}

fn panel(
    name: &'static str,
    surface: Surface,
    build: impl Fn() -> App + 'static,
    quiet: &'static [&'static str],
) -> Panel {
    Panel { name, surface, build: Box::new(build), quiet }
}

fn built(panel: &Panel) -> App {
    let mut app = (panel.build)();
    super::settings_sweep::settle(&mut app);
    app
}

fn surfaced(found: Vec<Probed>, surface: Surface) -> Vec<(String, Probed)> {
    let mut taken = Vec::new();
    let mut out = Vec::new();
    for probe in found.into_iter().filter(|probe| probe.surface == surface.key()) {
        let name = format!("{}.{}", probe.surface, probe.instance);
        let Some(id) = controls::probed_id(&taken, name, &probe.surface) else {
            continue;
        };
        taken.push(id.clone());
        out.push((id, probe));
    }
    out
}

fn revealed(harness: &mut Harness, surface: Surface, id: &str) -> Option<Probed> {
    let mut last = None;
    for _ in 0..REVEAL_GUARD {
        let (_, probe) =
            surfaced(harness.probe(), surface).into_iter().find(|(again, _)| again == id)?;
        if probe.visible {
            return Some(probe);
        }
        if last == Some(probe.bounds) {
            return None;
        }
        last = Some(probe.bounds);
        let viewport = probe.viewport.filter(|area| area.width > 0.0 && area.height > 0.0)?;
        let at = viewport.center();
        let lines = if probe.bounds.center().y > at.y { -REVEAL_LINES } else { REVEAL_LINES };
        harness.wheel(at, lines);
    }
    None
}

fn drag(harness: &mut Harness, at: Point) -> usize {
    let mut steps = vec![(at, moved(at)), (at, pressed())];
    for step in 1..=DRAG_STEPS {
        let share = step as f32 / DRAG_STEPS as f32;
        let to = Point::new(at.x + DRAG.0 * share, at.y + DRAG.1 * share);
        steps.push((to, moved(to)));
    }
    let end = Point::new(at.x + DRAG.0, at.y + DRAG.1);
    steps.push((end, released()));
    harness.feed(&steps)
}

fn typed(harness: &mut Harness, at: Point) -> usize {
    let key = keyboard::Key::Character(TYPED.into());
    let stroke = iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: Some(TYPED.into()),
        repeat: false,
    });
    harness.feed(&[(at, moved(at)), (at, pressed()), (at, released()), (at, stroke)])
}

fn secondary(harness: &mut Harness, at: Point) -> usize {
    harness.feed(&[
        (at, moved(at)),
        (at, iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))),
        (at, iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right))),
    ])
}

fn choose(harness: &mut Harness, probe: &Probed) -> usize {
    let at = centre(probe);
    let reach = probe.bounds.height * CHOICE_ROW;
    let mut steps = Vec::new();
    for pick in [
        Point::new(at.x, probe.bounds.y - reach),
        Point::new(at.x, probe.bounds.y + probe.bounds.height + reach),
    ] {
        for spot in [at, pick] {
            steps.extend([(spot, moved(spot)), (spot, pressed()), (spot, released())]);
        }
    }
    harness.feed(&steps)
}

fn press(harness: &mut Harness, probe: &Probed) -> usize {
    let at = centre(probe);
    match probe.gesture {
        Gesture::Press => click(harness, at),
        Gesture::Secondary => secondary(harness, at),
        Gesture::Type => typed(harness, at),
        Gesture::Drag => drag(harness, at),
        Gesture::Choose => choose(harness, probe),
    }
}

fn pressed_in(harness: &mut Harness, probe: &Probed) -> Outcome {
    let mut app = std::mem::replace(&mut harness.app, test_app());
    let outcome = observe(&mut app, |app| {
        harness.app = std::mem::replace(app, test_app());
        let units = press(harness, probe);
        *app = std::mem::replace(&mut harness.app, test_app());
        units
    });
    harness.app = app;
    outcome
}

fn sweep_panel(sweep: &mut Sweep, rows: &[Function], panel: &Panel) {
    let mut base = Harness::over(built(panel));
    let found = surfaced(base.probe(), panel.surface);
    if found.is_empty() {
        sweep.fail(panel.name, "published no controls");
    }
    for (id, probe) in found {
        let label = format!("{}/{id}", panel.name);
        if id.split('.').any(str::is_empty) {
            sweep.fail(&label, "id has an empty part");
        }
        let function = format!("{}.{}", probe.surface, probe.function);
        let Some(row) = rows.iter().find(|row| row.id == function) else {
            sweep.fail(&label, "published without a catalogue row");
            continue;
        };
        if row.proof != Proof::SweptGpu || probe.covered {
            continue;
        }
        let mut harness = Harness::over(built(panel));
        let Some(fresh) = revealed(&mut harness, panel.surface, &id) else {
            sweep.fail(&label, "could not scroll into view");
            continue;
        };
        let outcome = pressed_in(&mut harness, &fresh);
        if std::env::var_os(TRACE).is_some() {
            println!("{label} {:?}", probe.gesture);
        }
        if probe.reason.is_some() {
            if !outcome.silent() {
                sweep.fail(&label, "disabled, but pressing it acted");
            }
            continue;
        }
        if panel.quiet.contains(&id.as_str()) {
            if outcome.shows(&row.effect) {
                sweep.fail(&label, "declared without effect here, but it acted");
            }
            continue;
        }
        sweep.judge(row, &label, &outcome);
    }
}

fn widget_panels() -> Vec<Panel> {
    vec![
        panel("help", Surface::Help, help, &[]),
        panel("audition", Surface::ThemeAudition, audition, AUDITION_QUIET),
        panel("card-picker", Surface::CardPicker, card_picker, &[]),
        panel("chooser", Surface::TransitionChooser, chooser, &[]),
        panel("playlists", Surface::Playlists, playlists, &[]),
        panel("smart-playlist", Surface::Playlists, smart_playlist, &[]),
        panel("playlist-picker", Surface::Playlists, playlist_picker, &[]),
        panel("named-playlist", Surface::Playlists, named_playlist, &[]),
        panel("filter-help", Surface::Playlists, filter_help, &[]),
        panel("filter-chip", Surface::Playlists, filter_chip, &[]),
        panel("scene", Surface::SceneProperties, scene_properties, &[]),
        panel("scene-files", Surface::SceneProperties, scene_files, SHORTCUT_QUIET),
        panel("scene-load", Surface::SceneProperties, scene_load, &[]),
        panel("scene-save", Surface::SceneProperties, scene_save, &[]),
        panel("scene-share", Surface::SceneProperties, scene_share, &[]),
        panel("scene-defaults", Surface::SceneProperties, scene_defaults, DEFAULTS_QUIET),
        panel("mixer", Surface::Mixer, mixer, &[]),
        panel("tag-cloud", Surface::TagCloud, tag_cloud, CLOUD_QUIET),
        panel("tag-editor", Surface::TagEditor, tag_editor, &[]),
        panel("crowded-card", Surface::TagEditor, crowded_card, &[]),
        panel("tag-drawer", Surface::TagEditor, tag_drawer, &[]),
        panel("designer", Surface::ThemeDesigner, designer, &[]),
        panel(
            "designer-wallpaper",
            Surface::ThemeDesigner,
            designer_wallpaper,
            CURRENT_THEME_QUIET,
        ),
        panel("cropping", Surface::Effects, cropping, CROP_QUIET),
        panel("crop-editor", Surface::Effects, crop_editor, CROP_EDITOR_QUIET),
        panel("centred", Surface::Displays, centred, &[]),
        panel("effects", Surface::Effects, settled_effects, &[]),
        panel("blur", Surface::Effects, blur, &[]),
        panel("displays", Surface::Displays, displays, &[]),
        panel("targeted", Surface::Displays, targeted, &[]),
        panel("backdrop", Surface::Displays, backdrop, &[]),
    ]
}

fn schedule_panels() -> Vec<Panel> {
    let mut panels = vec![
        panel("schedule", Surface::Schedule, schedule, SCHEDULE_QUIET),
        panel("rule-options", Surface::Schedule, rule_options, SCHEDULE_QUIET),
        panel("adding", Surface::Schedule, adding, SCHEDULE_QUIET),
        panel("invalid-rule", Surface::Schedule, invalid_rule, SCHEDULE_QUIET),
    ];
    panels.extend((0..=crate::frontend::schedule_editor::BLOCK_KINDS.len()).map(|index| {
        let path = if index == 0 { Vec::new() } else { vec![index as u16 - 1] };
        panel("condition", Surface::Schedule, move || editing(path.clone()), SCHEDULE_QUIET)
    }));
    panels
}

fn workshop_panels() -> Vec<Panel> {
    vec![
        panel("collections", Surface::Workshop, collections, &[]),
        panel("troubled", Surface::Workshop, troubled, PREVIEW_QUIET),
        panel("video-preview", Surface::Workshop, video_preview, VIDEO_QUIET),
        panel("wallhaven", Surface::Workshop, || browsing("wallhaven"), &[]),
        panel("steam", Surface::Workshop, || browsing("steam"), &[]),
        panel("youtube", Surface::Workshop, || browsing("youtube"), &[]),
        panel("unsplash", Surface::Workshop, || browsing("unsplash"), &[]),
        panel("steam-preview", Surface::Workshop, || previewing("steam"), PREVIEW_QUIET),
        panel("youtube-preview", Surface::Workshop, || previewing("youtube"), &[]),
        panel("wallhaven-preview", Surface::Workshop, || previewing("wallhaven"), &[]),
    ]
}

#[test]
#[ignore = "offscreen GPU sweep of every panel control"]
fn every_panel_presses() {
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    crate::infrastructure::runtime::set_niri(true);
    let rows = controls::catalogue(&picker());
    let panels: Vec<Panel> =
        widget_panels().into_iter().chain(schedule_panels()).chain(workshop_panels()).collect();
    let mut sweep = Sweep::default();
    for panel in &panels {
        sweep_panel(&mut sweep, &rows, panel);
    }
    let surfaces: Vec<&str> = panels.iter().map(|panel| panel.surface.key()).collect();
    let missed: Vec<_> = rows
        .iter()
        .filter(|row| surfaces.contains(&row.surface.key()) && row.proof == Proof::SweptGpu)
        .filter(|row| !sweep.pressed.contains(&row.id))
        .map(|row| row.id.as_str())
        .collect();
    let failures = sweep.report();
    assert!(
        failures.is_empty() && missed.is_empty(),
        "{failures:#?}\nnever pressed ({}): {missed:#?}",
        missed.len()
    );
}
