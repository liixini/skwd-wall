use super::*;
use crate::frontend::settings::{ActionId, Control, SettingsFocus, SettingsKey, SettingsMsg};
use crate::infrastructure::runtime::Wake;

const ROUTES: [(&str, &str); 22] = [
    ("home", "home"),
    ("layout", "picker-behaviour"),
    ("bar", "picker-behaviour"),
    ("picker", "picker-behaviour"),
    ("search", "picker-find-by-description"),
    ("filter", "picker-behaviour"),
    ("position", "picker-behaviour"),
    ("motion", "picker-behaviour"),
    ("wallpapers", "wallpapers-displays"),
    ("displays", "wallpapers-displays"),
    ("playback", "wallpapers-playback"),
    ("transitions", "wallpapers-playback"),
    ("colours", "colours-palette-source"),
    ("theme", "colours-palette-source"),
    ("integrations", "colours-shells"),
    ("library", "library-folders-and-profiles"),
    ("sources", "sources-wallhaven"),
    ("automation", "automation-rotation-and-schedule"),
    ("keybinds", "keybinds-all-keys"),
    ("app", "system-general"),
    ("performance", "system-performance"),
    ("language", "system-general"),
];

fn opened() -> (App, Instant) {
    let mut app = test_app();
    app.panels.settings.open = true;
    app.panels.settings.entrance.snap(1.0);
    (app, Instant::now())
}

fn command(app: &mut App, now: &mut Instant, line: &str) {
    let _ = update(app, Message::Daemon(Wake::Command(line.to_string())));
    tick_frames(app, now, 80);
}

fn lit(app: &App) -> Option<Control> {
    let place = app.place_source().place(&app.panels.settings.tab);
    let section = place.sections.get(app.panels.settings.section)?;
    section.rows().nth(app.panels.settings.focused_control).map(|row| row.control.clone())
}

#[test]
fn tab_routes_land() {
    let (mut app, mut now) = opened();
    for (route, page) in ROUTES {
        command(&mut app, &mut now, &format!("tab {route}"));
        assert_eq!(app.panels.settings.tab, page, "{route}");
    }
}

#[test]
fn section_routes_land() {
    let (mut app, mut now) = opened();
    for (section, page) in [
        ("settings-wallpapers-sound", "wallpapers-sound"),
        ("settings-colours-lock", "desktop-lock-screens"),
        ("settings-wallpapers-niri", "desktop-niri-overview"),
        ("settings-performance-power-card", "system-battery"),
        ("settings-section-schedule", "automation-rotation-and-schedule"),
        ("settings-bar-start", "library-folders-and-profiles"),
        ("settings-tab-theme", "colours-palette-source"),
        ("settings-place-home", "home"),
    ] {
        command(&mut app, &mut now, &format!("section {section}"));
        assert_eq!(app.panels.settings.tab, page, "{section}");
    }
}

#[test]
fn result_routes_land() {
    let (mut app, mut now) = opened();
    command(&mut app, &mut now, "settings-search mute wallpaper audio");
    command(&mut app, &mut now, "settings-result 0");
    assert_eq!(app.panels.settings.tab, "wallpapers-sound");
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
    assert_eq!(
        lit(&app).and_then(|control| control.path().map(str::to_string)).as_deref(),
        Some(skwd_config::keys::wallpaper::MUTE)
    );
}

#[test]
fn index_walks_pages() {
    let (mut app, mut now) = opened();
    let _ = update(&mut app, Message::Settings(SettingsMsg::SelectTab("home".into())));
    tick_frames(&mut app, &mut now, 80);
    let mut walked = Vec::new();
    for _ in 0..3 {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
        tick_frames(&mut app, &mut now, 80);
        walked.push(app.panels.settings.tab.clone());
    }
    assert_eq!(walked, ["picker-behaviour", "picker-find-by-description", "wallpapers-displays"]);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Up)));
    tick_frames(&mut app, &mut now, 80);
    assert_eq!(app.panels.settings.tab, "picker-find-by-description");
}

#[test]
fn category_opens_first_page() {
    let (mut app, mut now) = opened();
    let _ = update(&mut app, Message::Settings(SettingsMsg::SelectTab("desktop".into())));
    tick_frames(&mut app, &mut now, 80);
    assert_eq!(app.panels.settings.tab, "desktop-lock-screens");
}

#[test]
fn shortcuts_light_rows() {
    for (page, setting) in [
        ("wallpapers-sound", skwd_config::keys::wallpaper::MUTE),
        ("system-battery", skwd_config::keys::performance::BATTERY_SAVER),
        ("automation-rotation-and-schedule", skwd_config::keys::general::RANDOM_ROTATE),
        ("desktop-lock-screens", skwd_config::keys::plasma::LOCK_SCREEN_MODE),
        ("system-general", skwd_config::keys::general::LANGUAGE),
    ] {
        let (mut app, mut now) = opened();
        let id = ActionId::OpenPlace { place: page, setting: Some(setting) };
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(id)));
        tick_frames(&mut app, &mut now, 80);
        assert_eq!(app.panels.settings.tab, page);
        assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
        let path = lit(&app).and_then(|control| control.path().map(str::to_string));
        assert_eq!(path.as_deref(), Some(setting), "{page}");
    }
}

#[test]
fn keys_cross_groups() {
    let (mut app, mut now) = opened();
    let _ = update(&mut app, Message::Settings(SettingsMsg::SelectTab("wallpapers-sound".into())));
    tick_frames(&mut app, &mut now, 80);
    app.panels.settings.focus = SettingsFocus::Sections;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
    assert_eq!(app.panels.settings.section, 1);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Next)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
    let path = lit(&app).and_then(|control| control.path().map(str::to_string));
    assert_eq!(path.as_deref(), Some(skwd_config::keys::playback::MUTE_ON_OTHER_AUDIO));
}

#[test]
fn undo_last_resets() {
    let (mut app, mut now) = opened();
    let path = skwd_config::keys::general::RANDOM_ROTATE;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Toggle(path.into(), true)));
    assert!(app.place_source().cfg.flag(path));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::UndoLast)));
    tick_frames(&mut app, &mut now, 20);
    assert!(!app.place_source().cfg.flag(path));
}

#[test]
fn search_names_pages() {
    let (mut app, mut now) = opened();
    command(&mut app, &mut now, "settings-search wallpaper audio");
    let crumbs: Vec<_> = app
        .panels
        .settings
        .search_results
        .iter()
        .filter(|result| result.studio.is_none())
        .map(|result| result.tab_label.clone())
        .collect();
    assert!(!crumbs.is_empty());
    assert!(
        crumbs.iter().all(|crumb| crumb.contains(crate::frontend::settings::CRUMB)),
        "{crumbs:?}"
    );
    assert!(crumbs.contains(&String::from("Wallpapers › Sound")), "{crumbs:?}");
}

#[test]
fn drawer_closes_on_pick() {
    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let send = |app: &mut App, msg: SettingsMsg| drop(update(app, Message::Settings(msg)));
    send(&mut app, SettingsMsg::Drawer);
    assert!(app.panels.settings.drawer);
    send(&mut app, SettingsMsg::SelectTab(String::from("wallpapers-sound")));
    assert!(!app.panels.settings.drawer);
    assert_eq!(app.panels.settings.tab, "wallpapers-sound");
    send(&mut app, SettingsMsg::Drawer);
    send(&mut app, SettingsMsg::SearchOpen);
    assert!(!app.panels.settings.drawer);
}

#[test]
fn empty_pages_hide() {
    let backdrop = crate::frontend::settings::page::DESKTOP_NIRI_BACKDROP_LOOK;
    for (niri, landed, after) in [
        (false, "desktop-lock-screens", "library-folders-and-profiles"),
        (true, backdrop, backdrop),
    ] {
        crate::infrastructure::runtime::set_niri(niri);
        let (mut app, mut now) = opened();
        command(&mut app, &mut now, &format!("tab {backdrop}"));
        assert_eq!(app.panels.settings.tab, landed, "niri {niri}");
        let hidden = app.panels.settings.empty_pages.clone().unwrap_or_default();
        assert_eq!(hidden.contains(&backdrop), !niri, "niri {niri}");
        let overview = SettingsMsg::SelectTab("desktop-niri-overview".into());
        let _ = update(&mut app, Message::Settings(overview));
        tick_frames(&mut app, &mut now, 80);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
        tick_frames(&mut app, &mut now, 80);
        assert_eq!(app.panels.settings.tab, after, "niri {niri}");
    }
    crate::infrastructure::runtime::set_niri(false);
}
