use super::*;
use crate::frontend::playlists::{TransitionChooser, TransitionChooserMsg};
use crate::frontend::scene::{CardPrepare, CardTransition};
use crate::frontend::settings::{ActionId, SettingsMsg};
use crate::infrastructure::runtime::Wake;
use wall_proto::LockScreenTarget;

const KITTY: usize = 0;

fn lost() -> &'static str {
    crate::i18n::tr("status-daemon-lost")
}

fn failed(key: &'static str) -> String {
    crate::i18n::tr_args!(key, error => lost())
}

fn toast(app: &App) -> Option<String> {
    app.runtime_state.toast.as_ref().map(|(text, _)| text.clone())
}

fn cut_off(app: &mut App) {
    app.daemon.client = crate::infrastructure::ipc::DaemonClient::disconnected();
    app.runtime_state.toast = None;
}

fn run(app: &mut App, id: ActionId) {
    app.panels.settings.armed = Some(id.clone());
    let _ = update(app, Message::Settings(SettingsMsg::Run(id)));
}

fn library() -> App {
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1), static_wall("b.png", 2)]);
    app.scene.viewport = (1280.0, 720.0);
    app
}

fn apps() -> Value {
    json!({"apps": [{"id": "kitty", "name": "Kitty", "installed": true,
        "config_found": true, "config_path": "/config/kitty/kitty.conf",
        "output_path": "/config/kitty/skwd-colors.conf", "enabled": false,
        "state": "ready", "detail": "", "can_enable": true, "can_disable": false,
        "can_adopt": false}]})
}

#[test]
fn unsent_apply_stays() {
    let mut app = library();
    let (tx, mut rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    app.config.set_key(skwd_config::keys::general::CLOSE_ON_SELECTION, json!(true));
    cut_off(&mut app);

    let _ = update(&mut app, Message::ApplyCurrent);

    assert_eq!(toast(&app), Some(apply_error_message(crate::app::runtime::APPLY_FAILED, lost())));
    assert!(app.daemon.last_wallpaper.is_none(), "recorded as applied");
    let hides = std::iter::from_fn(|| rx.try_recv().ok()).filter(|wake| matches!(wake, Wake::Hide));
    assert_eq!(hides.count(), 0, "picker hidden");
}

#[test]
fn unsent_theme_frees_app() {
    let mut app = library();
    app.on_result(Pending::AppThemes, &apps());
    cut_off(&mut app);

    run(&mut app, ActionId::SetAppTheme(0, true));

    assert_eq!(toast(&app), Some(failed("settings-app-themes-error")));
    let busy =
        app.daemon.app_themes.as_ref().is_some_and(|result| {
            result.apps[KITTY].state == crate::contracts::daemon::APP_THEME_BUSY
        });
    assert!(!busy, "still busy");
}

#[test]
fn unsent_lock_screen() {
    let mut app = library();
    cut_off(&mut app);
    run(&mut app, ActionId::SetLockScreen(LockScreenTarget::Hyprlock, true));
    assert_eq!(toast(&app), Some(failed("settings-lockscreens-error")));
}

fn turned() -> (App, String) {
    let mut app = test_app();
    let mut item = static_wall("a.png", 1);
    item["path"] = json!("/wall/a.png");
    seed(&mut app, &[item]);
    app.scene.viewport = (1920.0, 1080.0);
    app.scene.set_visible(true);
    let _ = update(&mut app, Message::KeyFlip);
    run_frames(&mut app, 80);
    let key = app.flipped_pin_key().expect("still card").to_string();
    app.adopt_plan(key.clone(), None);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        pack: wall_proto::drawing::PackState::Available,
        ..Default::default()
    });
    run_frames(&mut app, 80);
    (app, key)
}

#[test]
fn unsent_prepare_frees_card() {
    let (mut app, _) = turned();
    let panel = app.scene.render.back.clone().expect("card back");
    assert_eq!(panel.prepare, Some(CardPrepare::Unprepared));
    let layout = crate::frontend::ui::back_layout(&panel);
    let button = layout.actions.prepare.expect("prepare action");
    let (x, y, w, h) = crate::frontend::ui::back_bounds(&panel, &layout, button);
    cut_off(&mut app);

    let press = Message::Click(x + w * 0.5, y + h * 0.5, crate::domain::input::MouseButton::Left);
    let _ = update(&mut app, press);

    assert_eq!(toast(&app), Some(failed("settings-drawing-error")));
    run_frames(&mut app, 4);
    let shown = app.scene.render.back.as_ref().and_then(|panel| panel.prepare);
    assert_ne!(shown, Some(CardPrepare::Preparing));
}

#[test]
fn unsent_pin_frees_card() {
    let (mut app, key) = turned();
    app.panels.transition_chooser =
        Some(TransitionChooser { key, name: String::new(), current: None, unscrolled: false });
    cut_off(&mut app);

    let pin = TransitionChooserMsg::Pin(Some(wall_proto::transitions::DRAWING));
    let _ = update(&mut app, Message::TransitionChooser(pin));

    assert_eq!(toast(&app), Some(failed("card-back-transition-failed")));
    run_frames(&mut app, 4);
    let shown = app.scene.render.back.as_ref().and_then(|panel| panel.transition.clone());
    assert_ne!(shown, Some(CardTransition::Preparing));
}

#[test]
fn unsent_card_text() {
    let (mut app, key) = turned();
    app.panels.card_text =
        Some(crate::app::state::CardTextEdit { key, saved: String::new(), input: "HELLO".into() });
    cut_off(&mut app);
    crate::app::save_card_text(&mut app);
    let _ = update(&mut app, Message::Noop);
    assert_eq!(toast(&app), Some(failed("card-back-transition-text-failed")));
}

#[test]
fn unsent_pick_unwinds() {
    let mut app = library();
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    run_frames(&mut app, 120);
    cut_off(&mut app);
    let _ = update(&mut app, Message::ApplyCurrent);
    assert_eq!(toast(&app), Some(apply_error_message(crate::app::runtime::APPLY_FAILED, lost())));
    run_frames(&mut app, 120);
    assert!(!app.scene.exiting());
}

#[test]
fn plain_writes_toast() {
    type Act = fn(&mut App);
    let writes: [(&str, Act); 9] = [
        ("favourite", |app| crate::app::toggle_favourite(app, 0)),
        ("hidden", |app| crate::app::toggle_hidden(app, 0)),
        ("clear data", |app| run(app, ActionId::ClearCache)),
        ("recompute", |app| run(app, ActionId::RecomputeColors)),
        ("optimise", |app| run(app, ActionId::OptimizeImages)),
        ("backdrop", |app| run(app, ActionId::RefreshBackdrop)),
        ("audio", |app| {
            let mute = SettingsMsg::Toggle(skwd_config::keys::wallpaper::MUTE.into(), true);
            let _ = update(app, Message::Settings(mute));
        }),
        ("retheme", |app| {
            use crate::frontend::theme_designer::ThemeMsg;
            let _ = update(
                app,
                Message::Theme(ThemeMsg::Option(skwd_config::keys::theme::MODE, "light")),
            );
        }),
        ("task", |app| {
            let stop = crate::contracts::daemon::TaskControl::Stop;
            let _ =
                update(app, Message::TaskControl { id: String::from("optimize"), action: stop });
        }),
    ];
    for (name, act) in writes {
        let mut app = library();
        cut_off(&mut app);
        act(&mut app);
        let _ = update(&mut app, Message::Noop);
        assert_eq!(toast(&app).as_deref(), Some(lost()), "{name}");
    }
}

#[test]
fn background_reads_silent() {
    let mut app = library();
    cut_off(&mut app);
    for (method, kind) in [
        ("wall.list", Pending::List),
        ("status", Pending::Status),
        ("wall.outputs", Pending::Outputs),
        ("playlist.list", Pending::PlList),
        ("task.list", Pending::TaskList),
        ("theme.apps", Pending::AppThemes),
    ] {
        app.call_tracked(method, json!({}), kind);
    }
    let _ = update(&mut app, Message::Noop);
    assert_eq!(toast(&app), None);
}
