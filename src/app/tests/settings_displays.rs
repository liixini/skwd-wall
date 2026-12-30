use super::functions::{press_instance, settle};
use super::*;
use crate::frontend::display_control::DisplayControl;
use crate::frontend::settings::{
    ActionId, Control, GroupKind, Section, SettingsFocus, SettingsKey, SettingsMsg, control_id,
    page,
};

const SCENE: &str = "3339375188";
const SCENE_THUMB: &str = "/thumbs/Kazemi Flowers | Black.png";
const IMAGE_THUMB: &str = "/thumbs/k8d2x6.jpg.png";
const RECORD: &str = "AOC 2590G4 @ DP-3";
const REMEMBERED: &str = "/wall/72pqze.webp";

fn owner() -> App {
    let mut app = test_app();
    let mut scene = wall("Kazemi Flowers | Black", "we", 1, 0);
    scene["we_id"] = json!(SCENE);
    let mut image = static_wall("k8d2x6.jpg", 2);
    image["path"] = json!("/wall/k8d2x6.jpg");
    seed(&mut app, &[scene, image]);
    let outputs = json!({"outputs": [
        {"name": "DP-3", "type": "we", "we_id": SCENE, "current": SCENE},
        {"name": "DP-2", "type": "static", "path": "/wall/k8d2x6.jpg"},
        {"name": "DP-3", "monitor": RECORD, "target": format!("@monitor:{RECORD}"),
         "connected": false, "type": "static", "path": REMEMBERED},
    ]});
    app.on_result(Pending::Outputs, &outputs);
    app
}

fn displays(app: &App) -> Section {
    let place = app.place_source().place(crate::frontend::settings::place::WALLPAPERS);
    place.sections.into_iter().find(|section| section.id.key == "settings-tab-displays").unwrap()
}

#[test]
fn displays_show_previews() {
    let mut app = owner();
    on_page(&mut app);
    for thumb in [SCENE_THUMB, IMAGE_THUMB] {
        assert!(app.panels.settings.pictures.contains_key(thumb), "{thumb}");
    }
}

#[test]
fn rows_keep_own_art() {
    let mut app = owner();
    on_page(&mut app);
    crop(&mut app, SCENE_THUMB, 1);
    crop(&mut app, IMAGE_THUMB, 2);
    let section = displays(&app);
    let screens: Vec<_> = section
        .rows()
        .filter_map(|row| match &row.control {
            Control::Screen(screen) => Some((side(screen.picture.as_ref()), screen.title.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        screens,
        [(Some(1), "Kazemi Flowers | Black"), (Some(2), "k8d2x6.jpg"), (None, "72pqze.webp")]
    );
}

#[test]
fn forget_refreshes_outputs() {
    let mut app = owner();
    drain_calls(&app);
    let forget = ActionId::ForgetMonitor(RECORD.into());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(forget)));
    assert_eq!(drain_calls(&app), [(String::from("wall.forget_monitor"), json!({"id": RECORD}))]);
    let id =
        *app.daemon.pending.iter().find(|(_, kind)| **kind == Pending::ForgetMonitor).unwrap().0;
    respond(&mut app, id, json!({"forgotten": true}));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.outputs"));
}

fn forget_pending(app: &mut App) -> u64 {
    drain_calls(app);
    let forget = ActionId::ForgetMonitor(RECORD.into());
    let _ = update(app, Message::Settings(SettingsMsg::Run(forget)));
    drain_calls(app);
    *app.daemon.pending.iter().find(|(_, kind)| **kind == Pending::ForgetMonitor).unwrap().0
}

fn toast(app: &App) -> Option<&str> {
    app.runtime_state.toast.as_ref().map(|(text, _)| text.as_str())
}

#[test]
fn forget_error_toasts() {
    let mut app = owner();
    let id = forget_pending(&mut app);
    reject(&mut app, id, "daemon gone");
    assert!(toast(&app).is_some_and(|text| text.contains("daemon gone")));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.outputs"));
}

#[test]
fn forget_missing_toasts() {
    let mut app = owner();
    let id = forget_pending(&mut app);
    respond(&mut app, id, json!({"forgotten": false}));
    assert_eq!(toast(&app), Some(crate::i18n::tr("settings-displays-forget-missing")));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.outputs"));
}

fn on_page(app: &mut App) {
    let tab = crate::frontend::settings::page::WALLPAPERS_DISPLAYS.to_string();
    let _ = update(app, Message::ToggleSettings);
    let _ = update(app, Message::Settings(SettingsMsg::SelectTab(tab)));
}

fn crop(app: &mut App, source: &str, side: u32) {
    let shown = crate::infrastructure::runtime::Wake::Display {
        source: source.into(),
        rgba: vec![0; (side * side * 4) as usize],
        size: [side, side],
    };
    let _ = update(app, Message::Daemon(shown));
}

fn side(picture: Option<&iced::advanced::image::Handle>) -> Option<u32> {
    match picture? {
        iced::advanced::image::Handle::Rgba { width, .. } => Some(*width),
        _ => None,
    }
}

fn pictures(app: &App) -> Vec<iced::advanced::image::Handle> {
    let place = app.place_source().place(crate::frontend::settings::page::WALLPAPERS_DISPLAYS);
    let rows: Vec<_> = place.sections.iter().flat_map(Section::rows).cloned().collect();
    rows.into_iter()
        .filter_map(|row| match row.control {
            Control::Screen(screen) => screen.picture,
            _ => None,
        })
        .collect()
}

#[test]
fn frames_show_crops() {
    let mut app = owner();
    on_page(&mut app);
    crop(&mut app, IMAGE_THUMB, 2);
    let shown: Vec<_> = pictures(&app).iter().map(|picture| side(Some(picture))).collect();
    assert_eq!(shown, [Some(2)]);
}

#[test]
fn close_drops_crops() {
    let mut app = owner();
    on_page(&mut app);
    crop(&mut app, IMAGE_THUMB, 2);
    let _ = update(&mut app, Message::ToggleSettings);
    assert!(app.panels.settings.pictures.is_empty());
}

fn on_palette() -> App {
    let mut app = owner();
    app.scene.viewport = (1920.0, 1080.0);
    let _ = update(&mut app, Message::ToggleSettings);
    let tab = page::COLOURS_PALETTE_SOURCE.to_string();
    let _ = update(&mut app, Message::Settings(SettingsMsg::SelectTab(tab)));
    app.panels.settings.previous = None;
    app.panels.settings.section_anim.snap(1.0);
    app
}

fn colour_row(app: &App, display: &str) -> (usize, usize, Control) {
    let place = app.place_source().place(page::COLOURS_PALETTE_SOURCE);
    let shown = |control: &Control| matches!(control, Control::Display(DisplayControl::Colours { target, .. }) if target == display);
    place
        .sections
        .iter()
        .enumerate()
        .find_map(|(section, rows)| {
            let (at, row) = rows.rows().enumerate().find(|(_, row)| shown(&row.control))?;
            Some((section, at, row.control.clone()))
        })
        .expect("colour row")
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn colour_source_clicks() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = on_palette();
    for expected in ["DP-2", ""] {
        settle(&mut app);
        let (.., row) = colour_row(&app, "DP-2");
        press_instance(&mut app, &control_id::tag(&row).expect("tag").instance);
        assert_eq!(app.config.str_path(skwd_config::keys::display::THEME_OUTPUT), expected);
    }
}

#[test]
fn colour_source_keys() {
    let mut app = on_palette();
    for expected in ["DP-3", ""] {
        app.panels.settings.focus = SettingsFocus::Controls;
        let (section, at, _) = colour_row(&app, "DP-3");
        app.panels.settings.section = section;
        app.panels.settings.focused_control = at;
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
        assert_eq!(app.config.str_path(skwd_config::keys::display::THEME_OUTPUT), expected);
    }
}

#[test]
fn colour_rows_named() {
    let app = owner();
    let place = app.place_source().place(page::COLOURS_PALETTE_SOURCE);
    let named: Vec<_> = place
        .sections
        .iter()
        .flat_map(Section::rows)
        .filter(|row| matches!(row.control, Control::Display(DisplayControl::Colours { .. })))
        .map(|row| {
            assert_eq!(row.desc, crate::i18n::tr("effects-colours-from-desc"));
            row.title.replace(['\u{2068}', '\u{2069}'], "")
        })
        .collect();
    assert_eq!(named, ["Colours from DP-3", "Colours from DP-2"]);
}

#[test]
fn pictures_hold_screens() {
    let app = owner();
    for key in crate::frontend::settings::page_keys() {
        let place = app.place_source().place(key);
        let groups = place.sections.iter().flat_map(|section| &section.groups);
        let mut drawn = groups.filter(|group| group.kind == GroupKind::Displays);
        assert!(
            drawn.all(|group| group.rows.iter().all(|row| matches!(
                row.control,
                Control::Screen(_) | Control::ActionBtn { .. } | Control::Static
            ))),
            "{key}"
        );
    }
}
