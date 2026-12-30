use super::*;
use crate::frontend::arrange::Object;
use crate::frontend::settings::{ActionId, Control, SettingsMsg, place};
use skwd_config::keys::{filter_bar, selector, transition};

fn pointer(app: &App, key: &str) -> String {
    let place = app.place_source().place(key);
    let mut rows = place.sections.iter().flat_map(crate::frontend::settings::Section::rows);
    rows.find_map(|row| match &row.control {
        Control::ActionBtn { id: ActionId::OpenStudio(path), .. } => Some(path.clone()),
        _ => None,
    })
    .expect("pointer")
}

fn object(app: &App) -> Object {
    app.panels.arrange.as_ref().expect("studio open").editor.studio.object
}

fn query(app: &App) -> String {
    app.panels.arrange.as_ref().expect("studio open").editor.studio.query.clone()
}

fn topic(app: &App) -> crate::frontend::settings::StudioCard {
    let studio = &app.panels.arrange.as_ref().expect("studio open").editor.studio;
    studio.cards[studio.topic()].clone()
}

#[test]
fn pointers_open_cards() {
    for (key, wanted, card, path) in [
        (place::LAYOUT, Object::Picker, "Style", selector::DISPLAY_MODE),
        (place::BAR, Object::Bar, "Look", filter_bar::VISUAL_STYLE),
        (
            place::WALLPAPERS,
            Object::Transitions,
            "Change effect",
            crate::frontend::settings::SHADER_FAMILY_KEY,
        ),
        (place::SYSTEM, Object::Picker, "Previews", selector::LIVE_PREVIEW),
    ] {
        let mut app = test_app();
        let _ = update(&mut app, Message::ToggleSettings);
        assert_eq!(pointer(&app, key), path, "{key}");
        let run = SettingsMsg::Run(ActionId::OpenStudio(path.to_owned()));
        let _ = update(&mut app, Message::Settings(run));
        assert!(!app.panels.settings.open, "{key}");
        assert_eq!(object(&app), wanted, "{key}");
        assert_eq!(topic(&app).title, card, "{key}");
    }
}

#[test]
fn old_curve_shows_flat() {
    let mut app = test_app();
    app.config.set_key(selector::HEX_ARC, json!(false));
    assert_eq!(app.place_source().cfg.text(selector::HEX_CURVE), app.config.hex_curve());
}

#[test]
fn pointers_land_everywhere() {
    for mode in crate::contracts::picker::Mode::ALL {
        for (key, card) in [(place::LAYOUT, "Style"), (place::SYSTEM, "Previews")] {
            let mut app = test_app();
            app.config.set_key(selector::DISPLAY_MODE, json!(mode.as_key()));
            app.apply_layout();
            let run = SettingsMsg::Run(ActionId::OpenStudio(pointer(&app, key)));
            let _ = update(&mut app, Message::Settings(run));
            assert_eq!(topic(&app).title, card, "{mode:?}");
        }
    }
}

#[test]
fn search_opens_studio_row() {
    for (typed, path, title) in [
        ("frames per second", transition::FPS, "Frames per second"),
        ("family", crate::frontend::settings::SHADER_FAMILY_KEY, "Effect"),
    ] {
        let mut app = test_app();
        let _ = update(&mut app, Message::ToggleSettings);
        let _ = update(&mut app, Message::Settings(SettingsMsg::SearchOpen));
        let _ = update(&mut app, Message::Settings(SettingsMsg::SearchInput(typed.into())));
        let at = app
            .panels
            .settings
            .search_results
            .iter()
            .position(|hit| hit.studio.as_deref() == Some(path));
        app.panels.settings.search_at = Some(at.expect("studio hit"));
        let activate = SettingsMsg::Key(crate::frontend::settings::SettingsKey::Activate);
        let _ = update(&mut app, Message::Settings(activate));
        assert!(!app.panels.settings.open);
        assert_eq!(object(&app), Object::Transitions, "{typed}");
        assert!(query(&app).is_empty(), "{typed}");
        let shown = topic(&app);
        let mut rows = shown.settings.iter().filter(|setting| setting.row.title == title);
        assert!(rows.any(|setting| setting.row.control.path() == Some(path)), "{typed}");
    }
}

#[test]
fn folded_rows_open_buttons() {
    for (path, title) in
        [(filter_bar::BUTTON_ORDER, "Order on the bar"), (filter_bar::HIDDEN_BUTTONS, "Buttons")]
    {
        let mut app = test_app();
        let _ = update(&mut app, Message::ToggleSettings);
        let find = SettingsMsg::FindInStudio(path.to_owned());
        let _ = update(&mut app, Message::Settings(find));
        assert_eq!(object(&app), Object::Bar, "{path}");
        assert_eq!(topic(&app).title, title, "{path}");
    }
}

#[test]
fn moved_rows_absent() {
    for mode in ["slices", "hand", "sandy", "lighthouse"] {
        let mut app = test_app();
        app.config.set_key(selector::DISPLAY_MODE, json!(mode));
        for found in app.place_source().places() {
            for row in found.sections.iter().flat_map(crate::frontend::settings::Section::rows) {
                let moved = row
                    .control
                    .path()
                    .is_some_and(|path| crate::frontend::settings::studio_owns(&app.config, path));
                assert!(!moved, "{mode} {} {:?}", found.key, row.control.path());
            }
        }
    }
}

#[test]
fn studio_answers_controls() {
    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let open = SettingsMsg::FindInStudio(crate::frontend::settings::SHADER_FAMILY_KEY.to_owned());
    let _ = update(&mut app, Message::Settings(open));
    assert_eq!(object(&app), Object::Transitions);
    let replies = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = replies.clone();
    let reply = crate::infrastructure::runtime::Reply::new(Box::new(move |text: &str| {
        sink.lock().unwrap().push(text.to_owned());
    }));
    let _ = update(&mut app, Message::ControlsProbed(Vec::new(), reply));
    let replies = replies.lock().unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&replies[0]).unwrap();
    assert!(parsed["controls"].is_array());
}
