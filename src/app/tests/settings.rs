use super::*;
use crate::frontend::settings::Control;

fn drawing_wall(name: &str, kind: &str, key: &str) -> Value {
    let mut item = wall(name, kind, 1, 0);
    item["key"] = json!(key);
    item["path"] = json!(format!("/wall/{name}"));
    if key.starts_with("we:") {
        item["we_id"] = json!(key.strip_prefix("we:").unwrap());
    }
    item
}

fn open_card(app: &mut App, wallpaper: Value) -> (String, (f32, f32)) {
    seed(app, &[wallpaper]);
    app.scene.viewport = (800.0, 600.0);
    app.scene.set_visible(true);
    let _ = update(app, Message::KeyFlip);
    let now = Instant::now();
    for frame_no in 0..=80 {
        frame(app, now + Duration::from_millis(frame_no * 16), 800.0, 600.0);
    }
    let panel = app.scene.render.back.as_ref().expect("card back");
    let layout = crate::frontend::ui::back_layout(panel);
    let action = layout.actions.transition.expect("transition action");
    let action = crate::frontend::ui::back_bounds(panel, &layout, action);
    let key = app.flipped_pin_key().expect("pinnable card").to_string();
    (key, (action.0 + action.2 * 0.5, action.1 + action.3 * 0.5))
}

fn open_drawing_card(app: &mut App) -> (String, (f32, f32)) {
    open_card(app, static_wall("a.png", 1))
}

fn planned(app: &mut App, key: &str, pin: Option<&str>) {
    let wanted = pin.unwrap_or("crossfade").to_string();
    app.adopt_plan(
        key.to_string(),
        Some(wall_proto::transitions::Plan {
            pin: pin.map(str::to_string),
            played: wall_proto::transitions::Played {
                played: wanted.clone(),
                wanted,
                reason: wall_proto::transitions::Reason::Chosen,
                side: None,
            },
        }),
    );
    app.run_tick(Instant::now() + Duration::from_secs(3));
}

fn choose(transition: Option<&'static str>) -> Message {
    Message::TransitionChooser(crate::frontend::playlists::TransitionChooserMsg::Pin(transition))
}

fn click(app: &mut App, (x, y): (f32, f32)) {
    let _ = update(app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
}

fn pin_calls(app: &App) -> Vec<Value> {
    drain_calls(app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::TRANSITION_PIN)
        .map(|(_, params)| params)
        .collect()
}

fn card_state(app: &App) -> Option<crate::frontend::scene::CardTransition> {
    app.scene.render.back.as_ref().and_then(|panel| panel.transition.clone())
}

#[test]
fn flip_requests_plan() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::TRANSITION_PLAN && params["key"] == key
    }));
    assert_eq!(card_state(&app), Some(crate::frontend::scene::CardTransition::Checking));
}

#[test]
fn card_opens_chooser() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    planned(&mut app, &key, Some("crossfade"));
    click(&mut app, point);
    let chooser = app.panels.transition_chooser.as_ref().expect("chooser");
    assert_eq!(chooser.key, key);
    assert_eq!(chooser.current.as_deref(), Some("crossfade"));
    assert!(app.panels.card_picker.is_none());
}

#[test]
fn chooser_sends_pin() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    planned(&mut app, &key, None);
    click(&mut app, point);
    drain_calls(&app);
    let _ = update(&mut app, choose(Some("crossfade")));
    assert_eq!(pin_calls(&app), [json!({ "key": key, "transition": "crossfade" })]);
    assert!(app.panels.transition_chooser.is_none());
}

#[test]
fn default_sends_null() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    planned(&mut app, &key, Some("crossfade"));
    click(&mut app, point);
    drain_calls(&app);
    let _ = update(&mut app, choose(None));
    assert_eq!(pin_calls(&app), [json!({ "key": key, "transition": null })]);
}

#[test]
fn card_names_pin() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    planned(&mut app, &key, Some("crossfade"));
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    assert_eq!(state["card_back"]["drawing"]["label"], "Crossfade");
    assert_eq!(state["card_back"]["drawing"]["enabled"], true);
    planned(&mut app, &key, None);
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    assert_eq!(state["card_back"]["drawing"]["state"], "default");
}

#[test]
fn card_waits_for_plan() {
    let mut app = test_app();
    let (_, point) = open_drawing_card(&mut app);
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    assert_eq!(state["card_back"]["drawing"]["state"], "checking");
    assert_eq!(state["card_back"]["drawing"]["enabled"], false);
    click(&mut app, point);
    assert!(app.panels.transition_chooser.is_none());
}

pub(super) fn text_plate(app: &App) -> (f32, f32) {
    let panel = app.scene.render.back.as_ref().expect("card back");
    let layout = crate::frontend::ui::back_layout(panel);
    let plate = layout.actions.text.expect("text plate");
    let (x, y, width, height) = crate::frontend::ui::back_bounds(panel, &layout, plate);
    (x + width * 0.5, y + height * 0.5)
}

fn text_calls(app: &App) -> Vec<Value> {
    drain_calls(app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::TRANSITION_TEXT)
        .map(|(_, params)| params)
        .collect()
}

pub(super) fn card_text(app: &App) -> Value {
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(app)).unwrap();
    state["card_back"]["transition_text"].clone()
}

pub(super) fn texted_card(app: &mut App, text: Option<&str>) -> String {
    let (key, _) = open_drawing_card(app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        text: text.map(str::to_string),
        ..Default::default()
    });
    app.run_tick(Instant::now() + Duration::from_secs(3));
    key
}

fn type_text(app: &mut App, text: &str) {
    let plate = text_plate(app);
    click(app, plate);
    drain_calls(app);
    let _ = update(app, Message::CardTextInput(text.to_string()));
}

#[test]
fn card_shows_text() {
    let mut app = test_app();
    texted_card(&mut app, None);
    let field = card_text(&app);
    assert_eq!((field["text"].clone(), field["placeholder"].clone()), (Value::Null, json!("a")));
    assert_eq!(field["label"], "Transition text");
    let mut app = test_app();
    texted_card(&mut app, Some("Harbour"));
    assert_eq!(card_text(&app)["text"], "Harbour");
}

#[test]
fn enter_saves_text() {
    let mut app = test_app();
    let key = texted_card(&mut app, None);
    type_text(&mut app, "Night drive");
    assert_eq!(card_text(&app)["input"], "Night drive");
    assert!(app.input_scopes().fields);
    let _ = update(&mut app, Message::CardTextSubmit);
    assert_eq!(text_calls(&app), [json!({ "key": key, "text": "Night drive" })]);
    assert!(app.panels.card_text.is_none());
}

#[test]
fn text_stops_at_limit() {
    let mut app = test_app();
    texted_card(&mut app, None);
    type_text(&mut app, &"é".repeat(paper_control::MAX_TITLE + 5));
    assert_eq!(card_text(&app)["input"], "é".repeat(paper_control::MAX_TITLE));
}

#[test]
fn empty_enter_clears() {
    let mut app = test_app();
    let key = texted_card(&mut app, Some("Harbour"));
    let plate = text_plate(&app);
    click(&mut app, plate);
    assert_eq!(card_text(&app)["input"], "Harbour");
    let _ = update(&mut app, Message::CardTextInput(String::new()));
    let _ = update(&mut app, Message::CardTextSubmit);
    assert_eq!(text_calls(&app), [json!({ "key": key, "text": "" })]);
}

#[test]
fn escape_restores_text() {
    let mut app = test_app();
    let key = texted_card(&mut app, Some("Harbour"));
    type_text(&mut app, "Dusk");
    let _ = update(&mut app, Message::Exit);
    assert!(text_calls(&app).is_empty());
    assert!(app.panels.card_text.is_none());
    assert_eq!(app.flipped_pin_key(), Some(key.as_str()));
    app.run_tick(Instant::now() + Duration::from_secs(3));
    assert_eq!(card_text(&app)["text"], "Harbour");
}

#[test]
fn closing_saves_text() {
    let mut app = test_app();
    let key = texted_card(&mut app, None);
    type_text(&mut app, "Dusk");
    click(&mut app, (1.0, 1.0));
    assert_eq!(text_calls(&app), [json!({ "key": key, "text": "Dusk" })]);
    assert!(app.flipped_pin_key().is_none());
}

#[test]
fn unchanged_text_skips() {
    let mut app = test_app();
    texted_card(&mut app, Some("Harbour"));
    type_text(&mut app, " Harbour ");
    let _ = update(&mut app, Message::CardTextSubmit);
    assert!(text_calls(&app).is_empty());
}

#[test]
fn plate_click_keeps_input() {
    let mut app = test_app();
    texted_card(&mut app, Some("Harbour"));
    type_text(&mut app, "Harbourev");
    let (x, y) = text_plate(&app);
    let task = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    assert!(focuses(task, &crate::app::card_text_input_id()));
    assert_eq!(card_text(&app)["input"], "Harbourev");
    assert!(text_calls(&app).is_empty());
}

#[test]
fn reopen_reads_saved() {
    let mut app = test_app();
    texted_card(&mut app, Some("Harbour"));
    type_text(&mut app, "Dusk");
    let _ = update(&mut app, Message::CardTextSubmit);
    let plate = text_plate(&app);
    click(&mut app, plate);
    assert_eq!(card_text(&app)["input"], "Dusk");
}

struct Probe(bool);

impl iced::advanced::widget::operation::Focusable for Probe {
    fn is_focused(&self) -> bool {
        self.0
    }

    fn focus(&mut self) {
        self.0 = true;
    }

    fn unfocus(&mut self) {
        self.0 = false;
    }
}

pub(super) fn focuses(task: iced::Task<Message>, id: &iced::widget::Id) -> bool {
    use iced::futures::{FutureExt, StreamExt};
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return false;
    };
    let other = iced::widget::Id::unique();
    let mut focused = false;
    while let Some(Some(action)) = stream.next().now_or_never() {
        let iced_runtime::Action::Widget(mut operation) = action else { continue };
        let (mut field, mut rest) = (Probe(false), Probe(true));
        operation.focusable(Some(id), iced::Rectangle::default(), &mut field);
        operation.focusable(Some(&other), iced::Rectangle::default(), &mut rest);
        focused |= field.0 && !rest.0;
    }
    focused
}

#[test]
fn open_focuses_field() {
    let mut app = test_app();
    texted_card(&mut app, None);
    let (x, y) = text_plate(&app);
    let task = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    assert!(focuses(task, &crate::app::card_text_input_id()));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn typed_keys_land() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = test_app();
    texted_card(&mut app, None);
    let mut live = live_ui();
    let plate = text_plate(&app);
    live.click(&mut app, plate);
    for letter in ["e", "v"] {
        live.key(&mut app, plate, keyboard::Key::Character(letter.into()));
    }
    assert_eq!(card_text(&app)["input"], "ev");
    assert!(app.panels.strand.is_none());
    live.key(&mut app, plate, keyboard::Key::Named(keyboard::key::Named::Escape));
    assert!(app.panels.card_text.is_none());
    assert!(text_calls(&app).is_empty());
    assert!(app.flipped_pin_key().is_some());
}

#[test]
fn drawing_pin_needs_pack() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        pack: wall_proto::drawing::PackState::Missing,
        ..Default::default()
    });
    planned(&mut app, &key, None);
    click(&mut app, point);
    drain_calls(&app);
    let _ = update(&mut app, choose(Some(wall_proto::transitions::DRAWING)));
    assert!(app.panels.settings.open);
    assert!(pin_calls(&app).is_empty());
}

#[test]
fn drawing_pin_prepares() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        pack: wall_proto::drawing::PackState::Available,
        ..Default::default()
    });
    planned(&mut app, &key, None);
    click(&mut app, point);
    drain_calls(&app);
    let _ = update(&mut app, choose(Some(wall_proto::transitions::DRAWING)));
    assert_eq!(pin_calls(&app), [json!({ "key": key, "transition": "drawing" })]);
    app.run_tick(Instant::now() + Duration::from_secs(3));
    assert_eq!(card_state(&app), Some(crate::frontend::scene::CardTransition::Preparing));
}

#[test]
fn pin_error_refreshes() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    app.daemon.pending.clear();
    drain_calls(&app);
    app.rpc_error(Pending::TransitionPin { key: key.clone(), transition: None }, "busy".into());
    assert!(app.runtime_state.toast.as_ref().is_some_and(|toast| toast.0.contains("busy")));
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::TRANSITION_PLAN && params["key"] == key
    }));
}

#[test]
fn finished_preparation_replans() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        active_key: key.clone(),
        phase: wall_proto::drawing::Phase::Preparing,
        ..Default::default()
    });
    frame(&mut app, Instant::now() + Duration::from_secs(2), 800.0, 600.0);
    assert_eq!(card_state(&app), Some(crate::frontend::scene::CardTransition::Preparing));
    app.daemon.pending.clear();
    drain_calls(&app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        active_key: key.clone(),
        phase: wall_proto::drawing::Phase::Ready,
        prepared: true,
        ..Default::default()
    });
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::TRANSITION_PLAN && params["key"] == key
    }));
}

#[test]
fn card_stale_status() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    planned(&mut app, &key, None);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: "static:other.png".into(),
        active_key: "static:other.png".into(),
        phase: wall_proto::drawing::Phase::Preparing,
        ..Default::default()
    });
    frame(&mut app, Instant::now() + Duration::from_secs(2), 800.0, 600.0);
    assert_eq!(card_state(&app), Some(crate::frontend::scene::CardTransition::Default));
}

#[test]
fn card_terminal_error() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    app.daemon.pending.clear();
    drain_calls(&app);
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        pack: wall_proto::drawing::PackState::Available,
        phase: wall_proto::drawing::Phase::Preparing,
        active_key: key.clone(),
        ..Default::default()
    });
    app.handle_ipc(IpcMsg::Event {
        name: wall_proto::ev::DRAWING_STATUS.into(),
        data: json!(wall_proto::drawing::Status {
            key: key.clone(),
            phase: wall_proto::drawing::Phase::Failed,
            error: Some("source unavailable".into()),
            ..Default::default()
        }),
    });
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::DRAWING_STATUS && params["key"] == key
    }));
    assert_eq!(
        app.daemon.drawing.as_ref().unwrap().pack,
        wall_proto::drawing::PackState::Available
    );
    let id = *app
        .daemon
        .pending
        .iter()
        .find_map(|(id, pending)| matches!(pending, Pending::DrawingStatus).then_some(id))
        .expect("terminal status request");
    let authoritative = wall_proto::drawing::Status {
        key: key.clone(),
        active_key: key,
        pack: wall_proto::drawing::PackState::Available,
        phase: wall_proto::drawing::Phase::Failed,
        error: Some("source unavailable".into()),
        ..Default::default()
    };
    respond(&mut app, id, json!(authoritative.clone()));
    let toast = app.runtime_state.toast.clone().expect("drawing failure toast");
    assert!(toast.0.contains("source unavailable"));
    app.adopt_drawing_status(authoritative);
    assert_eq!(app.runtime_state.toast.as_ref().unwrap().1, toast.1);
}

#[test]
fn animated_cards_choose() {
    for (name, kind, key) in [
        ("clip.mp4", "video", "video:clip.mp4"),
        ("scene", "we", "we:42"),
        ("we-video.mp4", "video", "we:43"),
    ] {
        let mut app = test_app();
        let (opened, point) = open_card(&mut app, drawing_wall(name, kind, key));
        assert_eq!(opened, key);
        planned(&mut app, key, None);
        click(&mut app, point);
        assert!(app.panels.transition_chooser.is_some());
    }
}

#[test]
fn drawing_resumes_active_key() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        key: String::from("static:other"),
        active_key: String::from("static:active"),
        phase: wall_proto::drawing::Phase::Paused,
        ..Default::default()
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ResumeDrawing)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| {
        method == wall_proto::rpc::DRAWING_RESUME && params["key"] == "static:active"
    }));
}

#[test]
fn drawing_resumes_library_run() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        phase: wall_proto::drawing::Phase::Paused,
        ..Default::default()
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ResumeDrawing)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_RESUME));
}

#[test]
fn drawing_preview_shows_desktop() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    let key = app.drawing_selection().unwrap().to_string();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        key: key.clone(),
        prepared: true,
        ..Default::default()
    });
    app.runtime_state.overlay = Some(iced::window::Id::unique());
    app.panels.settings.open = true;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PreviewDrawing)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| {
        method == wall_proto::rpc::DRAWING_PREVIEW && params["key"] == key
    }));
    assert!(app.runtime_state.stashed);
    assert!(app.panels.settings.open);
}

#[test]
fn chooser_cancel_keeps_library() {
    use crate::contracts::settings::FolderKind::{Excluded, Source};
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let profile = "temporary";
    for result in [Ok(None), Err(String::from("chooser failed"))] {
        for (action, response) in [
            (
                ActionId::ChooseFolder(Source, None),
                Message::FolderChosen(Source, None, result.clone()),
            ),
            (
                ActionId::ChooseFolder(Excluded, None),
                Message::FolderChosen(Excluded, None, result.clone()),
            ),
            (ActionId::ChooseDrawingPack, Message::DrawingPackChosen(result.clone())),
            (ActionId::ChooseLighterPack, Message::DrawingPackChosen(result)),
        ] {
            let mut app = test_app();
            app.runtime_state.overlay = Some(iced::window::Id::unique());
            app.panels.settings.open = true;
            app.library_session.profile_override = Some(profile.to_owned());
            app.library_session.filters.reveal = true;

            let _ = update(&mut app, Message::Settings(SettingsMsg::Run(action)));
            assert!(app.runtime_state.stashed);
            assert!(app.panels.settings.file_picking);

            let _ = update(&mut app, response);
            assert!(!app.runtime_state.stashed);
            assert!(!app.panels.settings.file_picking);
            assert!(app.panels.settings.open);
            assert_eq!(app.library_session.profile_override.as_deref(), Some(profile));
            assert!(app.library_session.filters.reveal);
        }
    }
}

#[test]
fn drawing_status_is_inspectable() {
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    let key = app.drawing_selection().unwrap().to_string();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        key: key.clone(),
        prepared: true,
        ..Default::default()
    });
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    assert_eq!(state["settings"]["drawing"]["selected"], key);
    assert_eq!(state["settings"]["drawing"]["status"]["prepared"], true);
}

#[test]
fn drawing_view_uses_media() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    seed(
        &mut app,
        &[
            static_wall("a.png", 1),
            drawing_wall("clip.mp4", "video", "video:clip.mp4"),
            drawing_wall("scene", "we", "we:42"),
            static_wall("b.png", 1),
        ],
    );
    let hidden = app
        .library_session
        .library
        .catalog()
        .items
        .iter()
        .position(|item| item.key == "static:b.png")
        .unwrap() as u32;
    app.library_session.filtered.retain(|&index| index != hidden);
    app.config
        .set_key(skwd_config::keys::drawing::SCOPE, json!(skwd_config::keys::drawing::SCOPE_VIEW));
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Available,
        ..Default::default()
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PrepareDrawing)));
    let calls = drain_calls(&app);
    let request =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE).unwrap();
    let keys = request.1["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 3);
    assert!(keys.contains(&json!("static:a.png")));
    assert!(keys.contains(&json!("video:clip.mp4")));
    assert!(keys.contains(&json!("we:42")));
    assert!(!keys.contains(&json!("static:b.png")));
}

#[test]
fn drawing_view_rejects_large() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    let walls: Vec<_> = (0..=wall_proto::drawing::MAX_PREPARE_KEYS)
        .map(|index| static_wall(&format!("{index}.png"), 1))
        .collect();
    seed(&mut app, &walls);
    assert!(app.drawing_view_keys().count() > wall_proto::drawing::MAX_PREPARE_KEYS);
    app.config
        .set_key(skwd_config::keys::drawing::SCOPE, json!(skwd_config::keys::drawing::SCOPE_VIEW));
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Available,
        ..Default::default()
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PrepareDrawing)));
    assert!(
        !drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE)
    );
}

#[test]
fn saver_keeps_overrides() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    app.config.set_key(skwd_config::keys::performance::BATTERY_FPS, json!(48));
    for on in [true, false] {
        let _ = update(
            &mut app,
            Message::Settings(SettingsMsg::Toggle(
                skwd_config::keys::performance::BATTERY_SAVER.into(),
                on,
            )),
        );
        assert_eq!(
            app.config.flag_default_config(skwd_config::keys::performance::BATTERY_SAVER),
            on
        );
    }
    assert_eq!(app.config.num_path(skwd_config::keys::performance::BATTERY_FPS), 48.0);
}

#[test]
fn outdoors_policy_persists_separately() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    app.config.save_key(skwd_config::keys::transition::SHADER, json!("glitch"));
    app.config.save_key(skwd_config::keys::theme::POLICY, json!("static"));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick(
            skwd_config::keys::weather::OUTDOORS_TRANSITION_SHADER.into(),
            "sand-helix".into(),
        )),
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(
            skwd_config::keys::weather::OUTDOORS_RETHEME.into(),
            true,
        )),
    );
    assert_eq!(
        app.config.str_path(skwd_config::keys::weather::OUTDOORS_TRANSITION_SHADER),
        "sand-helix"
    );
    assert!(app.config.flag_default_config(skwd_config::keys::weather::OUTDOORS_RETHEME));
    assert_eq!(app.config.str_path(skwd_config::keys::transition::SHADER), "glitch");
    assert_eq!(app.config.str_path(skwd_config::keys::theme::POLICY), "static");
}

#[test]
fn lockscreen_waits_for_daemon() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::lock_screens as keys;

    let mut app = test_app();
    let action = Message::Settings(SettingsMsg::Run(ActionId::SetLockScreen(
        wall_proto::LockScreenTarget::Hyprlock,
        true,
    )));
    let _ = update(&mut app, action.clone());
    let _ = update(&mut app, action);
    let calls = drain_calls(&app);
    let changes: Vec<_> =
        calls.iter().filter(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET).collect();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].1, json!({"target":"hyprlock","enabled":true}));
    assert!(!app.config.flag_default_config(keys::HYPRLOCK));
    std::fs::write(
        &app.config.path,
        serde_json::to_vec(&json!({"lockScreens":{"mode":"follow","hyprlock":true}})).unwrap(),
    )
    .unwrap();
    app.on_result(
        Pending::LockScreenSet {
            target: wall_proto::LockScreenTarget::Hyprlock,
            enabled: true,
            sddm_theme: None,
        },
        &json!({"ok":true,"target":"hyprlock","enabled":true}),
    );
    assert!(app.config.flag_default_config(keys::HYPRLOCK));
}

#[test]
fn lockscreen_error_keeps_state() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::lock_screens as keys;

    let mut app = test_app();
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::SetLockScreen(
            wall_proto::LockScreenTarget::Swaylock,
            true,
        ))),
    );
    app.rpc_error(
        Pending::LockScreenSet {
            target: wall_proto::LockScreenTarget::Swaylock,
            enabled: true,
            sddm_theme: None,
        },
        "config conflict".into(),
    );
    assert!(!app.config.flag_default_config(keys::SWAYLOCK));
}

#[test]
fn source_keeps_targets_disabled() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys::lock_screens as keys;

    for mode in [keys::FOLLOW, keys::STATIC] {
        let mut app = test_app();
        app.config.set_key(keys::MODE, json!(keys::OFF));
        for key in keys::TARGET_FLAGS {
            app.config.set_key(key, json!(true));
        }
        app.config.set_key(keys::SDDM_IMAGE, json!("/var/lib/skwd/lockscreens/1000/wallpaper.png"));
        let _ =
            update(&mut app, Message::Settings(SettingsMsg::Pick(keys::MODE.into(), mode.into())));
        assert_eq!(app.config.str_path(keys::MODE), mode);
        for key in keys::TARGET_FLAGS {
            assert!(!app.config.flag_default_config(key));
        }
        assert!(app.config.str_path(keys::SDDM_IMAGE).is_empty());
        let saved: Value =
            serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
        assert_eq!(saved["lockScreens"]["mode"], mode);
        assert_eq!(saved["lockScreens"]["hyprlock"], false);
        assert!(
            !drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET)
        );
    }
}

#[test]
fn sddm_rollback_deferred() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use crate::infrastructure::runtime::Wake;

    let mut app = test_app();
    let request = Pending::LockScreenSet {
        target: wall_proto::LockScreenTarget::Sddm,
        enabled: true,
        sddm_theme: None,
    };
    app.daemon.pending.insert(42, request);
    let task = update(
        &mut app,
        Message::Daemon(Wake::Ipc(IpcMsg::Response {
            id: 42,
            result: None,
            error: Some(wall_proto::ErrorInfo { code: 1, message: "export failed".into() }),
        })),
    );
    assert!(iced_runtime::task::into_stream(task).is_some());
    assert!(app.panels.settings.sddm_checking);
    assert!(app.panels.settings.sddm_rollback.is_none());
    assert!(
        app.runtime_state.toast.as_ref().is_some_and(|toast| toast.0.contains("export failed"))
    );
    assert!(app.config.str_path(skwd_config::keys::lock_screens::SDDM_IMAGE).is_empty());

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::SetLockScreen(
            wall_proto::LockScreenTarget::Hyprlock,
            true,
        ))),
    );
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET));

    let _ = update(
        &mut app,
        Message::SddmRollback { error: "export failed".into(), result: Ok(String::new()) },
    );
    assert!(!app.panels.settings.sddm_checking);
    assert!(
        app.runtime_state.toast.as_ref().is_some_and(|toast| toast.0.contains("export failed"))
    );
    assert!(app.config.str_path(skwd_config::keys::lock_screens::SDDM_IMAGE).is_empty());
}

#[test]
fn sddm_rollback_failure() {
    let mut app = test_app();
    app.panels.settings.sddm_checking = true;
    let _ = update(
        &mut app,
        Message::SddmRollback {
            error: "export failed".into(),
            result: Err("permission denied".into()),
        },
    );
    assert!(!app.panels.settings.sddm_checking);
    let toast = &app.runtime_state.toast.as_ref().unwrap().0;
    assert!(toast.contains("export failed"));
    assert!(toast.contains("permission denied"));
    assert!(app.config.str_path(skwd_config::keys::lock_screens::SDDM_IMAGE).is_empty());
}

#[test]
fn sddm_disable_omits_image() {
    let mut app = test_app();
    let _ = update(
        &mut app,
        Message::SddmSetup {
            enabled: false,
            result: Ok(crate::infrastructure::lockscreen::SddmSetup {
                path: "/var/lib/skwd/lockscreens/1000/wallpaper.png".into(),
                theme: Some("maldives".into()),
            }),
        },
    );
    let calls = drain_calls(&app);
    let (_, request) =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET).unwrap();
    assert_eq!(request, &json!({"target":"sddm","enabled":false}));
}

#[test]
fn sddm_choice_can_cancel() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.panels.settings.open = true;
    app.panels.settings.sddm_checking = true;
    let _ = update(
        &mut app,
        Message::SddmChoices(Ok(crate::infrastructure::lockscreen::SddmChoices {
            current: String::new(),
            themes: vec!["breeze".into()],
        })),
    );
    assert_eq!(app.panels.settings.sddm_themes, ["breeze"]);
    assert!(!app.panels.settings.sddm_checking);
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ChooseSddmTheme(None))));
    assert!(app.panels.settings.sddm_themes.is_empty());
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::LOCKSCREEN_SET));
}

#[test]
fn sddm_path_reaches_daemon() {
    let mut app = test_app();
    let path = "/var/lib/skwd/lockscreens/1000/wallpaper.png";
    let _ = update(
        &mut app,
        Message::SddmSetup {
            enabled: true,
            result: Ok(crate::infrastructure::lockscreen::SddmSetup {
                path: path.into(),
                theme: None,
            }),
        },
    );
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == wall_proto::rpc::LOCKSCREEN_SET
        && params == &json!({"target":"sddm","enabled":true,"sddm_image":path})));
    assert!(app.config.str_path(skwd_config::keys::lock_screens::SDDM_IMAGE).is_empty());
}

#[test]
fn folder_choices_persist() {
    use crate::app::state::SettingsInputEdit;
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};

    for kind in [FolderKind::Source, FolderKind::Excluded] {
        let mut app = test_app();
        app.config.save_key(kind.key(), json!([]));
        for path in ["/walls/nature", "/walls/nature", "/walls/city"] {
            let _ = update(&mut app, Message::FolderChosen(kind, None, Ok(Some(path.into()))));
        }
        assert_eq!(
            app.config.array_values(kind.key()),
            [json!("/walls/nature"), json!("/walls/city")]
        );
        let _ = update(&mut app, Message::FolderChosen(kind, None, Ok(None)));
        assert_eq!(app.config.array_len(kind.key()), 2);
        let _ = update(
            &mut app,
            Message::FolderChosen(kind, Some(0), Ok(Some("/walls/forest".into()))),
        );
        let indexed = format!("{}.0", kind.key());
        app.panels.settings.input_edit = Some(SettingsInputEdit {
            key: indexed.clone(),
            original: "/walls/forest".into(),
            we_dirty: false,
            playlist_dirty: false,
            schedule_dirty: false,
            weather_refresh: crate::app::state::WeatherRefresh::Clean,
        });
        let _ =
            update(&mut app, Message::Settings(SettingsMsg::Input(indexed.clone(), String::new())));
        let _ = update(
            &mut app,
            Message::Settings(SettingsMsg::Input(indexed, "/walls/edited".into())),
        );
        let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
        assert_eq!(
            app.config.array_values(kind.key()),
            [json!("/walls/edited"), json!("/walls/city")]
        );
        let saved: Value =
            serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
        let setting = kind.key().split('.').next_back().unwrap();
        assert_eq!(saved["library"][setting], json!(["/walls/edited", "/walls/city"]));
        for _ in 0..2 {
            let _ = update(
                &mut app,
                Message::Settings(SettingsMsg::Run(ActionId::RemoveFolder(kind, 0))),
            );
        }
        assert!(app.config.array_values(kind.key()).is_empty());
    }
}

fn edit_source(app: &mut App, raw: &str) -> String {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::SettingsMsg;
    app.config.save_key(FolderKind::Source.key(), json!(["/old"]));
    app.init_settings_inputs();
    let key = format!("{}.0", FolderKind::Source.key());
    let token =
        crate::frontend::settings::token_key(&key, 0, crate::frontend::settings::TokenSide::Body);
    let _ = update(app, Message::Settings(SettingsMsg::EditToken(token, key.clone())));
    assert_eq!(
        app.panels.settings.input_edit.as_ref().map(|edit| edit.key.as_str()),
        Some(key.as_str())
    );
    let _ = update(app, Message::Settings(SettingsMsg::Input(key.clone(), raw.into())));
    key
}

fn add_draft(app: &mut App, kind: crate::contracts::settings::FolderKind, raw: &str) {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let draft = crate::frontend::settings::draft_key(kind);
    let _ = update(app, Message::Settings(SettingsMsg::Input(draft, raw.into())));
    let _ = update(app, Message::Settings(SettingsMsg::Run(ActionId::AddFolder(kind))));
}

#[test]
fn draft_folders_persist() {
    use crate::contracts::settings::FolderKind;
    for kind in [FolderKind::Source, FolderKind::Excluded] {
        let mut app = test_app();
        app.config.set_key(kind.key(), json!(["/existing"]));
        add_draft(&mut app, kind, "  /added ");
        let saved: Value =
            serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
        assert_eq!(skwd_config::get(&saved, kind.key()).unwrap(), &json!(["/existing", "/added"]));
        assert!(!app.panels.settings.folder_drafts.contains_key(kind.key()));
    }
}

fn begin_draft(app: &mut App, kind: crate::contracts::settings::FolderKind) -> String {
    use crate::frontend::settings::{SettingsMsg, TokenSide, draft_key, token_key};
    app.init_settings_inputs();
    let key = draft_key(kind);
    let token = token_key(&key, 0, TokenSide::Body);
    let _ = update(app, Message::Settings(SettingsMsg::EditToken(token, key.clone())));
    key
}

#[test]
fn escape_clears_draft() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{SettingsKey, SettingsMsg};
    for kind in [FolderKind::Source, FolderKind::Excluded] {
        let mut app = test_app();
        app.panels.settings.open = true;
        app.config.save_key(kind.key(), json!(["/existing"]));
        let key = begin_draft(&mut app, kind);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key, "/typed".into())));
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
        assert!(app.panels.settings.folder_drafts.get(kind.key()).is_none_or(String::is_empty));
        app.init_settings_inputs();
        assert_eq!(
            app.panels.settings.inputs.get(&crate::frontend::settings::draft_key(kind)),
            Some(&String::new())
        );
        let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
        assert_eq!(app.config.array_values(kind.key()), [json!("/existing")]);
    }
}

#[test]
fn empty_draft_adds_nothing() {
    use crate::contracts::settings::FolderKind;
    for raw in ["", "   "] {
        let mut app = test_app();
        app.config.save_key(FolderKind::Source.key(), json!(["/existing"]));
        add_draft(&mut app, FolderKind::Source, raw);
        assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/existing")]);
    }
}

#[test]
fn draft_duplicate_flashes() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.panels.settings.open = true;
    app.config.save_key(FolderKind::Source.key(), json!(["/wp"]));
    add_draft(&mut app, FolderKind::Source, "/wp/");
    assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/wp")]);
    let flash = crate::frontend::settings::flash_key("library.folders.0");
    assert!(app.panels.settings.bar_reveals.get(&flash).is_some_and(|tween| tween.x > 0.0));
    assert!(app.panels.settings.open);
}

#[test]
fn removed_folder_undoes() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    let excluded = FolderKind::Excluded;
    app.config.save_key(excluded.key(), json!(["/a", "/b", "/c"]));
    let remove = ActionId::RemoveFolder(excluded, 1);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(remove)));
    assert_eq!(app.config.array_values(excluded.key()), [json!("/a"), json!("/c")]);
    let undo = ActionId::UndoFolderRemove;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(undo)));
    assert_eq!(app.config.array_values(excluded.key()), [json!("/a"), json!("/b"), json!("/c")]);
    assert!(app.panels.settings.folder_undo.is_none());
}

#[test]
fn smb_choice_survives_undo() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.config.save_key(FolderKind::Source.key(), json!(["/share", "/local"]));
    let toggle = ActionId::ToggleSmbFolder(0);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(toggle.clone())));
    assert_eq!(app.config.array_values(key), [json!("/share")]);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(toggle)));
    assert!(app.config.array_values(key).is_empty());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ToggleSmbFolder(0))));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::RemoveFolder(FolderKind::Source, 0))),
    );
    assert!(app.config.array_values(key).is_empty());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::UndoFolderRemove)));
    assert_eq!(app.config.array_values(key), [json!("/share")]);
}

#[test]
fn smb_choice_follows_path() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.config.save_key(FolderKind::Source.key(), json!(["/share"]));
    app.config.save_key(key, json!(["/share"]));
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, Some(0), Ok(Some("/share/".into()))),
    );
    assert_eq!(app.config.array_values(key), [json!("/share")]);
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, Some(0), Ok(Some("/local".into()))),
    );
    assert!(app.config.array_values(key).is_empty());
}

#[test]
fn smb_choice_commits_edit() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.panels.settings.open = true;
    app.config.save_key(key, json!(["/old"]));
    edit_source(&mut app, "/local");
    assert_eq!(app.config.array_values(key), [json!("/old")]);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert!(app.config.array_values(key).is_empty());
}

#[test]
fn smb_toggle_commits_path() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.panels.settings.open = true;
    app.config.save_key(key, json!(["/old"]));
    edit_source(&mut app, "/share");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ToggleSmbFolder(0))));
    assert!(app.panels.settings.open);
    assert!(app.panels.settings.edit.is_none());
    assert!(app.panels.settings.input_edit.is_none());
    assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/share")]);
    assert_eq!(app.config.array_values(key), [json!("/share")]);
}

#[test]
fn smb_keeps_legacy_paths() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.config.set_key(skwd_config::keys::paths::WALLPAPER, json!("/old/images"));
    app.config.set_key(skwd_config::keys::paths::VIDEO_WALLPAPER, json!("/old/videos"));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ToggleSmbFolder(0))));
    assert_eq!(app.config.array_values(key), [json!("/old/images")]);
    assert!(skwd_config::get(app.config.root(), FolderKind::Source.key()).is_none());
}

#[test]
fn smb_keeps_same_path() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    let key = skwd_config::keys::library::SMB_FOLDERS;
    app.panels.settings.open = true;
    app.config.save_key(key, json!(["/old"]));
    edit_source(&mut app, "/old/");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.config.array_values(key), [json!("/old")]);
}

#[test]
fn undo_commits_open_edit() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsKey, SettingsMsg};
    let mut app = test_app();
    app.panels.settings.open = true;
    let excluded = FolderKind::Excluded;
    app.config.save_key(excluded.key(), json!(["/a", "/b", "/c"]));
    app.init_settings_inputs();
    let remove = ActionId::RemoveFolder(excluded, 0);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(remove)));
    let key = format!("{}.1", excluded.key());
    let token =
        crate::frontend::settings::token_key(&key, 0, crate::frontend::settings::TokenSide::Body);
    let _ = update(&mut app, Message::Settings(SettingsMsg::EditToken(token, key.clone())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key, "/c2".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::UndoFolderRemove)));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert_eq!(app.config.array_values(excluded.key()), [json!("/a"), json!("/b"), json!("/c2")]);
}

#[test]
fn folder_inputs_seeded() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.config.save_key(FolderKind::Source.key(), json!(["/wp"]));
    app.config.save_key(FolderKind::Excluded.key(), json!(["raw"]));
    app.init_settings_inputs();
    let inputs = &app.panels.settings.inputs;
    assert_eq!(inputs.get("library.folders.0").map(String::as_str), Some("/wp"));
    assert_eq!(inputs.get("library.excludedFolders.0").map(String::as_str), Some("raw"));
}

#[test]
fn process_list_edits_inline() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    let key = skwd_config::keys::playback::PROCESSES;
    app.config.save_key(key, json!("steam*, mpv"));
    app.panels.settings.tab = "wallpapers".into();
    app.init_settings_inputs();
    assert_eq!(app.panels.settings.inputs.get(key).map(String::as_str), Some("steam*, mpv"));
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Input(key.into(), "steam*, vlc".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.config.str_path(key), "steam*, vlc");
}

#[test]
fn resolved_folder_normalizes() {
    let home = skwd_config::home();
    assert_eq!(crate::app::settings_source::resolved_folder("~/walls/../x/"), format!("{home}/x"));
}

#[test]
fn home_folder_shortens() {
    use crate::app::settings_source::home_folder;
    for (file, shown) in [
        ("/home/me/wallpaper/a.jpg", Some("~/wallpaper")),
        ("/home/me/a.jpg", Some("~")),
        ("/home/meadow/a.jpg", Some("/home/meadow")),
        ("/walls/a.jpg", Some("/walls")),
        ("a.jpg", None),
    ] {
        assert_eq!(home_folder(file, "/home/me").as_deref(), shown, "{file}");
    }
}

#[test]
fn section_change_drops_undo() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    app.config.save_key(FolderKind::Source.key(), json!(["/a"]));
    let remove = ActionId::RemoveFolder(FolderKind::Source, 0);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(remove)));
    assert!(app.panels.settings.folder_undo.is_some());
    let _ = update(&mut app, Message::Settings(SettingsMsg::ToggleSection(1)));
    assert!(app.panels.settings.folder_undo.is_none());
}

#[test]
fn chooser_preserves_legacy_paths() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::paths::WALLPAPER, json!("/old/images"));
    app.config.set_key(skwd_config::keys::paths::VIDEO_WALLPAPER, json!("/old/videos"));
    let _ = update(&mut app, Message::FolderChosen(FolderKind::Source, None, Ok(None)));
    assert!(skwd_config::get(app.config.root(), FolderKind::Source.key()).is_none());
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, None, Ok(Some("/extra".into()))),
    );
    assert_eq!(
        app.config.array_values(FolderKind::Source.key()),
        [json!("/old/images"), json!("/old/videos"), json!("/extra")]
    );
    assert_eq!(app.config.str_path(skwd_config::keys::paths::WALLPAPER), "/old/images");
    assert_eq!(app.config.str_path(skwd_config::keys::paths::VIDEO_WALLPAPER), "/old/videos");
}

#[test]
fn chooser_reveals_scanned_folder() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.panels.settings.open = true;
    seed(&mut app, &[wall("/existing/old.png", "static", 1, 0)]);
    app.library_session.filters.sort = "date".into();
    app.library_session.filters.kind = "video".into();
    app.library_session.filters.favourites_only = true;
    app.tags.semantic.search = "mountain".into();
    app.tags.semantic.resolved = true;
    let search_generation = app.tags.semantic.generation;
    let _ =
        update(&mut app, Message::FolderChosen(FolderKind::Source, None, Ok(Some("/new".into()))));
    assert_eq!(app.library_session.filters.folder, "/new");
    assert!(!app.panels.settings.open);
    assert_eq!(app.library_session.filters.sort, "date");
    assert!(app.library_session.filters.kind.is_empty());
    assert!(!app.library_session.filters.favourites_only);
    assert!(app.tags.semantic.search.is_empty());
    assert_ne!(app.tags.semantic.generation, search_generation);
    assert!(app.library_session.folder_options.contains(&"/new".into()));

    app.on_result(
        Pending::List,
        &json!({"wallpapers": [wall("/existing/old.png", "static", 1, 0)]}),
    );
    assert_eq!(app.library_session.filters.folder, "/new");
    app.on_result(Pending::List, &json!({"wallpapers": [
        wall("/existing/old.png", "static", 1, 0),
        wall("/new/photo.png", "static", 2, 0),
        json!({"name": "clip.mp4", "type": "video", "thumb": "/thumbs/clip.png", "video_file": "/new/clip.mp4", "hue": 3})
    ]}));
    assert_eq!(filtered_names(&app), ["/new/photo.png", "clip.mp4"]);
}

#[test]
fn chooser_replaces_source() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.panels.settings.open = true;
    app.config.save_key(FolderKind::Source.key(), json!(["/old"]));
    seed(&mut app, &[wall("/old/a.png", "static", 1, 0)]);
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, Some(0), Ok(Some("/new".into()))),
    );
    assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/new")]);
    assert_eq!(app.library_session.filters.folder, "/new");
    assert!(!app.panels.settings.open);
    app.on_result(Pending::List, &json!({"wallpapers": [wall("/old/a.png", "static", 1, 0)]}));
    assert_eq!(app.library_session.filters.folder, "/new");
    app.on_result(Pending::List, &json!({"wallpapers": [wall("/new/b.png", "static", 1, 0)]}));
    assert_eq!(filtered_names(&app), ["/new/b.png"]);
}

#[test]
fn all_tracks_sources() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    seed(&mut app, &[wall("root.png", "static", 1, 0)]);
    let mut source = wall("/new/a.png", "static", 2, 0);
    source["key"] = json!("static:a");
    let _ =
        update(&mut app, Message::FolderChosen(FolderKind::Source, None, Ok(Some("/new".into()))));
    app.on_result(Pending::List, &json!({"wallpapers": [
        wall("root.png", "static", 1, 0),
        source,
        json!({"key": "video:b", "name": "b.mp4", "type": "video", "thumb": "/thumbs/b.png", "video_file": "/new/b.mp4"}),
    ]}));
    let _ = update(&mut app, Message::SetFolder(String::new()));
    assert_eq!(app.library_session.filters.folder, "*");
    assert_eq!(filtered_names(&app), ["root.png", "/new/a.png", "b.mp4"]);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::RemoveFolder(FolderKind::Source, 2))),
    );
    assert_eq!(filtered_names(&app), ["root.png", "/new/a.png", "b.mp4"]);
    let _ = update(&mut app, Message::SetFolder("*".into()));
    assert_eq!(app.library_session.filtered.len(), 3);
}

#[test]
fn roots_reload_menu() {
    let mut app = test_app();
    let mut root = wall("root.png", "static", 1, 0);
    root["key"] = json!("static:root");
    let mut source = wall("/other/new.png", "static", 2, 0);
    source["key"] = json!("static:new");
    let walls = [root, source];
    seed(&mut app, &walls);
    let _ = update(&mut app, Message::SetFolder(String::new()));
    assert_eq!(filtered_names(&app), ["root.png", "/other/new.png"]);
    std::fs::write(
        &app.config.path,
        json!({"library": {
            "folders": ["/other/../other"]
        }})
        .to_string(),
    )
    .unwrap();
    assert!(app.adopt_external_config());
    assert_eq!(app.library_session.folder_roots, ["/other"]);
    assert_eq!(filtered_names(&app), ["root.png", "/other/new.png"]);
    assert_eq!(app.library_session.folder_options, ["*", "/other"]);
    std::fs::write(
        &app.config.path,
        json!({"library": {
            "folders": ["/wp"]
        }})
        .to_string(),
    )
    .unwrap();
    assert!(app.adopt_external_config());
    assert_eq!(filtered_names(&app), ["root.png", "/other/new.png"]);
}

#[test]
fn empty_roots_reload() {
    let mut app = test_app();
    app.library_session.filters.folder = "/wp/pending".into();
    app.rebuild_folder_options();
    assert_eq!(app.library_session.filters.folder, "/wp/pending");
    std::fs::write(&app.config.path, json!({"library": {"folders": ["/other"]}}).to_string())
        .unwrap();
    assert!(app.adopt_external_config());
    assert_eq!(app.library_session.folder_options, ["*", "/other"]);
    assert_eq!(app.library_session.filters.folder, "*");
}

#[test]
fn empty_default_shows_all() {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::filter_bar::DEFAULT_FOLDER, json!(""));
    let cards = crate::frontend::settings::build_tab(
        "picker",
        &app.config,
        &[],
        &app.library_session.folder_options,
        &[],
    );
    assert!(cards.iter().flat_map(|(_, rows)| rows).any(|row| matches!(
        &row.control,
        crate::frontend::settings::Control::Dropdown { path, current, options, .. }
            if path == skwd_config::keys::filter_bar::DEFAULT_FOLDER
                && current == "*"
                && options.iter().any(|(key, _)| key == current)
    )));
}

#[test]
fn removed_source_clears_sticky() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.config.set_key("filterBar.sticky", json!(true));
    let _ =
        update(&mut app, Message::FolderChosen(FolderKind::Source, None, Ok(Some("/new".into()))));
    assert_eq!(app.config.last_filter_folder(), "/new");
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::RemoveFolder(FolderKind::Source, 2))),
    );
    assert_eq!(app.library_session.filters.folder, "*");
    assert_eq!(app.config.last_filter_folder(), "*");
}

#[test]
fn chooser_ignores_noops() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.panels.settings.open = true;
    app.config.save_key(FolderKind::Source.key(), json!(["/existing"]));
    let _ = update(&mut app, Message::FolderChosen(FolderKind::Source, None, Ok(None)));
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, None, Ok(Some("/existing".into()))),
    );
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Excluded, None, Ok(Some("/excluded".into()))),
    );
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, None, Ok(Some("/other/../existing".into()))),
    );
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, Some(0), Ok(Some("/existing/".into()))),
    );
    assert_eq!(app.library_session.filters.folder, "*");
    assert!(app.panels.settings.open);
    assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/existing")]);
}

#[test]
fn chooser_lists_dot_source() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Source, None, Ok(Some("/walls/.private".into()))),
    );
    assert!(app.library_session.folder_options.contains(&"/walls/.private".into()));
}

#[test]
fn excluded_paths_remain_literal() {
    use crate::contracts::settings::FolderKind;
    let mut app = test_app();
    app.config.save_key(FolderKind::Excluded.key(), json!(["nature"]));
    let absolute = std::env::current_dir().unwrap().join("nature");
    let _ = update(
        &mut app,
        Message::FolderChosen(FolderKind::Excluded, Some(0), Ok(Some(absolute.clone()))),
    );
    assert_eq!(app.config.array_values(FolderKind::Excluded.key()), [json!(absolute)]);
}

#[test]
fn manual_reveals_on_commit() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    app.panels.settings.open = true;
    edit_source(&mut app, "/manual");
    assert_eq!(app.library_session.filters.folder, "*");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.library_session.filters.folder, "/manual");
    assert!(!app.panels.settings.open);
    let _ = update(&mut app, Message::SetFolder("*".into()));
    app.on_result(Pending::List, &json!({"wallpapers": [wall("/manual/a.png", "static", 1, 0)]}));
    assert_eq!(app.library_session.filters.folder, "*");
}

#[test]
fn manual_reveals_on_navigation() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    app.panels.settings.open = true;
    edit_source(&mut app, "~/photos/../walls/");
    let _ = update(&mut app, Message::Settings(SettingsMsg::FocusControl(0)));
    assert_eq!(app.library_session.filters.folder, format!("{}/walls", skwd_config::home()));
    assert!(app.library_session.folder_options.contains(&app.library_session.filters.folder));
}

#[test]
fn manual_cancel_keeps_folder() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{SettingsKey, SettingsMsg};
    let mut app = test_app();
    app.panels.settings.open = true;
    edit_source(&mut app, "/cancelled");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert_eq!(app.library_session.filters.folder, "*");
    assert!(app.panels.settings.open);
    assert_eq!(app.config.array_values(FolderKind::Source.key()), [json!("/old")]);
}

#[test]
fn manual_same_path_stays() {
    use crate::app::state::SettingsInputEdit;
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    app.panels.settings.open = true;
    app.config.save_key(FolderKind::Source.key(), json!(["/existing"]));
    app.init_settings_inputs();
    let key = format!("{}.0", FolderKind::Source.key());
    app.panels.settings.input_edit = Some(SettingsInputEdit {
        key: key.clone(),
        original: "/existing".into(),
        we_dirty: false,
        playlist_dirty: false,
        schedule_dirty: false,
        weather_refresh: crate::app::state::WeatherRefresh::Clean,
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key, "/existing/".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.library_session.filters.folder, "*");
    assert!(app.panels.settings.open);
}

#[test]
fn manual_blank_path_stays() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    app.panels.settings.open = true;
    edit_source(&mut app, "  ");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.library_session.filters.folder, "*");
    assert!(app.panels.settings.open);
}

#[test]
fn removes_high_folder_index() {
    use crate::contracts::settings::FolderKind;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let mut app = test_app();
    let folders = (0..65_538).map(|index| format!("folder-{index}")).collect::<Vec<_>>();
    app.config.set_key(FolderKind::Excluded.key(), json!(folders));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Run(ActionId::RemoveFolder(FolderKind::Excluded, 65_536))),
    );
    let remaining = app.config.array_values(FolderKind::Excluded.key());
    assert_eq!(remaining.len(), 65_537);
    assert_eq!(remaining[0], "folder-0");
    assert_eq!(remaining[65_536], "folder-65537");
}

#[test]
fn matugen_enable_saves_the_generator_before_retheme_and_announces_the_switch() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys;

    for initial in [
        json!({}),
        json!({"features": {"matugen": true}, "theme": {"engine": "wallust"}}),
        json!({"theme": {"policy": "fixed", "staticTheme": "nord"}}),
        json!({"theme": {"policy": "off"}}),
        json!({"theme": {"authority": "dms", "targets": ["noctalia"]}}),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.json");
        let mut config = Config::from_data(initial);
        config.path.clone_from(&path);
        config.set_key(keys::matugen::DEFAULT_CONFIG, json!("/existing/config.toml"));
        config.persist();
        let before = config.root().clone();
        let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&observed);
        let mut app = App::with_config_using(config, move |_| {
            crate::infrastructure::ipc::DaemonClient::recording_with_observer(move |method, _| {
                if method == "wall.retheme" {
                    let saved: Value =
                        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                    seen.lock().unwrap().push(saved);
                }
            })
        });
        assert_eq!(app.config.root(), &before);
        drain_calls(&app);
        app.theme.shell_preview_sent = Some(0);
        let _ = update(
            &mut app,
            Message::Settings(SettingsMsg::Toggle(keys::features::MATUGEN.into(), true)),
        );
        let calls = drain_calls(&app);
        let methods: Vec<_> = calls.iter().map(|(method, _)| method.as_str()).collect();
        assert!(
            methods.iter().position(|method| *method == "wall.shell_preview_end").unwrap()
                < methods.iter().position(|method| *method == "wall.retheme").unwrap()
        );
        let saved = observed.lock().unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0]["features"]["matugen"], true);
        assert_eq!(saved[0]["theme"]["policy"], "wallpaper");
        assert_eq!(saved[0]["theme"]["authority"], "skwd");
        assert_eq!(saved[0]["theme"]["engine"], "matugen");
        assert_eq!(saved[0]["defaultMatugenConfig"], "/existing/config.toml");
        assert_eq!(saved[0]["theme"]["targets"], before["theme"]["targets"]);
        assert!(app.runtime_state.toast.as_ref().is_some_and(|(text, _)| text == crate::i18n::tr("settings-matugen-enabled-notice")));
    }
}

#[test]
fn disabling_matugen_uses_iris_and_preserves_the_external_command() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys;

    let config = Config::from_data(json!({
        "theme": {"policy": "wallpaper", "authority": "skwd", "engine": "matugen"},
        "defaultMatugenConfig": "/existing/config.toml", "externalMatugenCommand": "custom %path%"
    }));
    let mut app =
        App::with_config_using(config, |_| crate::infrastructure::ipc::DaemonClient::recording());
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(keys::features::MATUGEN.into(), false)),
    );
    assert_eq!(app.config.theme_backend(), "skwd-iris");
    assert!(!app.config.flag_default_true(keys::features::MATUGEN));
    assert_eq!(app.config.str_path(keys::matugen::DEFAULT_CONFIG), "/existing/config.toml");
    assert_eq!(app.config.str_path(keys::system::EXTERNAL_MATUGEN_COMMAND), "custom %path%");
    assert!(
        app.runtime_state
            .toast
            .as_ref()
            .is_some_and(|(text, _)| text == crate::i18n::tr("settings-matugen-disabled-notice"))
    );
}

#[test]
fn disabling_inactive_matugen_preserves_the_current_driver() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys;

    let mut app = App::with_config(Config::from_data(json!({"theme": {"authority": "dms"}})));
    drain_calls(&app);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(keys::features::MATUGEN.into(), false)),
    );
    assert_eq!(app.config.theme_backend(), "dms");
    assert!(drain_calls(&app).is_empty());
    assert!(app.runtime_state.toast.is_none());
}

#[test]
fn choosing_matugen_as_colour_source_reenables_its_command() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys;

    for path in [keys::theme::ENGINE, keys::theme::BACKEND] {
        let mut app = App::with_config(Config::from_data(json!({"features": {"matugen": false}})));
        let _ =
            update(&mut app, Message::Settings(SettingsMsg::Pick(path.into(), "matugen".into())));
        assert_eq!(app.config.theme_backend(), "matugen");
        assert!(app.config.flag_default_true(keys::features::MATUGEN));
    }
}

#[test]
fn noctalia_mode_persists_before_retheme() {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let mut config = Config::from_data(json!({"noctalia": {"themeMode": "follow"}}));
    config.path.clone_from(&config_path);
    config.persist();
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let observed_at_call = std::sync::Arc::clone(&observed);
    let mut app = App::with_config_using(config, move |_| {
        crate::infrastructure::ipc::DaemonClient::recording_with_observer(move |method, _| {
            if method == "wall.retheme" {
                let root: Value =
                    serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
                observed_at_call.lock().unwrap().push(root["noctalia"]["themeMode"].clone());
            }
        })
    });
    for mode in ["keep", "dark", "light", "auto", "follow"] {
        let _ = update(
            &mut app,
            Message::Settings(crate::frontend::settings::SettingsMsg::Pick(
                skwd_config::keys::noctalia::THEME_MODE.to_string(),
                mode.to_string(),
            )),
        );
    }
    assert_eq!(*observed.lock().unwrap(), ["keep", "dark", "light", "auto", "follow"]);
}

#[test]
fn settings_reload_sees_persisted() {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let mut config = Config::from_data(json!({
        "schedule": { "enabled": false },
        "paths": {
            "cache": directory.path().join("cache").to_string_lossy(),
            "wallpaper": "/wp",
            "videoWallpaper": "/vids"
        }
    }));
    config.path.clone_from(&config_path);
    config.persist();

    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let observed_at_call = std::sync::Arc::clone(&observed);
    let path_at_call = config_path.clone();
    let mut app = App::with_config_using(config, move |_| {
        crate::infrastructure::ipc::DaemonClient::recording_with_observer(move |method, _| {
            if method == "schedule.reload" {
                let text = std::fs::read_to_string(&path_at_call).unwrap();
                let root: Value = serde_json::from_str(&text).unwrap();
                observed_at_call.lock().unwrap().push(root["schedule"]["enabled"].clone());
            }
        })
    });

    let _ = update(
        &mut app,
        Message::Settings(crate::frontend::settings::SettingsMsg::Toggle(
            skwd_config::keys::schedule::ENABLED.to_string(),
            true,
        )),
    );

    assert_eq!(*observed.lock().unwrap(), [json!(true)]);
}

#[test]
fn imported_pack_registered() {
    let mut app = test_app();
    let pack = crate::infrastructure::semantic_pack::ImportedSemanticPack {
        format: 1,
        id: String::from("example/preferred-model"),
        version: String::from("v2"),
        dimensions: 768,
        manifest: std::path::PathBuf::from("/models/preferred/semantic-pack.json"),
        bytes: 600 * 1_024 * 1_024,
    };

    let _ = update(&mut app, Message::SemanticModelImported(Ok(Some(pack))));

    let models = app.config.array_values(skwd_config::keys::semantic::MODELS);
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["id"], "example/preferred-model");
    assert_eq!(models[0]["version"], "v2");
    assert_eq!(models[0]["dimensions"], 768);
    assert_eq!(models[0]["managed"], true);
    assert_eq!(
        app.config.str_path(skwd_config::keys::semantic::MANIFEST),
        "/models/preferred/semantic-pack.json"
    );
    let crate::contracts::settings::ModelTask::Done(done) = &app.panels.settings.model_task else {
        panic!("done")
    };
    assert!(done.contains("600 MiB"));
}

#[test]
fn reimported_pack_not_duplicated() {
    let mut app = test_app();
    let pack = crate::infrastructure::semantic_pack::ImportedSemanticPack {
        format: 1,
        id: String::from("example/model"),
        version: String::from("v1"),
        dimensions: 512,
        manifest: std::path::PathBuf::from("/models/example/semantic-pack.json"),
        bytes: 42,
    };

    let _ = update(&mut app, Message::SemanticModelImported(Ok(Some(pack.clone()))));
    let _ = update(&mut app, Message::SemanticModelImported(Ok(Some(pack))));

    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 1);
}

#[test]
fn schedule_toggle_persists() {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::schedule::ENABLED, json!(false));
    crate::app::helpers::sched_open(&mut app);
    assert!(!app.panels.schedule.as_ref().unwrap().enabled);
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::Sched(crate::frontend::schedule_editor::SchedMsg::SetEnabled(true)),
    );

    assert!(app.panels.schedule.as_ref().unwrap().enabled);
    assert!(app.config.flag_default_config(skwd_config::keys::schedule::ENABLED));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "schedule.reload"));
}

#[test]
fn process_picker_edits_targets() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.config.set_key(skwd_config::keys::playback::PROCESSES, json!("mpv, gamescope"));
    app.daemon.playback.available_processes = vec![String::from("steam"), String::from("mpv")];

    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ChooseRunningProcess)));
    assert!(app.panels.settings.process_picker_open);

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::ProcessPickerSearch(String::from("steam"))),
    );
    assert_eq!(app.panels.settings.process_picker_query, "steam");

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::ProcessPickerManualInput(String::from("steam*"))),
    );
    let _ = update(&mut app, Message::Settings(SettingsMsg::ProcessPickerManualAdd));
    assert!(app.config.str_path(skwd_config::keys::playback::PROCESSES).contains("steam*"));
    assert!(app.panels.settings.process_picker_manual.is_empty());

    let _ =
        update(&mut app, Message::Settings(SettingsMsg::ProcessPickerAdd(String::from("steam"))));
    assert_eq!(
        app.config.str_path(skwd_config::keys::playback::PROCESSES),
        "mpv, gamescope, steam*, steam"
    );

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::ProcessPickerRemove(String::from("gamescope"))),
    );
    assert_eq!(app.config.str_path(skwd_config::keys::playback::PROCESSES), "mpv, steam*, steam");

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::ProcessPickerRemove(String::from("steam*"))),
    );
    assert_eq!(app.config.str_path(skwd_config::keys::playback::PROCESSES), "mpv, steam");

    let _ = update(&mut app, Message::Settings(SettingsMsg::ProcessPickerClose));
    assert!(!app.panels.settings.process_picker_open);
    assert!(app.panels.settings.process_picker_query.is_empty());
}

#[test]
fn schedule_rule_toggle_keeps_rule() {
    let mut app = test_app();
    crate::app::helpers::sched_open(&mut app);
    app.panels.schedule.as_mut().unwrap().add_rule();
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::Sched(crate::frontend::schedule_editor::SchedMsg::SetRuleEnabled(0, false)),
    );

    let editor = app.panels.schedule.as_ref().unwrap();
    assert_eq!(editor.rows.len(), 1);
    assert!(!editor.rows[0].enabled);
    assert_eq!(app.config.array_values(skwd_config::keys::schedule::RULES)[0]["enabled"], false);
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "schedule.reload"));
}

#[test]
fn settings_toggle_persists() {
    let mut app = test_app();
    let cfg_path = app.config.path.clone();
    let _ = update(&mut app, Message::ToggleSettings);
    assert!(app.panels.settings.open);
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, _)| method == "theme.backends"));
    assert_eq!(app.panels.settings.entrance.x, 0.0);
    assert!(!app.panels.settings.entrance.settled());
    assert!(!app.panels.settings.inputs.is_empty());
    let _ = update(&mut app, Message::ToggleSettings);
    assert!(!app.panels.settings.open);
    let text = std::fs::read_to_string(&cfg_path).expect("closing settings persists config");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert!(v.is_object());
    assert!(!cfg_path.with_extension("json.tmp").exists());
}

#[test]
fn workshop_settings_reload_boundary() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(
            skwd_config::keys::we_render::DISABLE_PARTICLES.into(),
            true,
        )),
    );
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.reload_we"));

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick(
            skwd_config::keys::we_render::SCALING.into(),
            String::from("fit"),
        )),
    );
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.reload_we"));

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Input(
            skwd_config::keys::we_render::FPS.into(),
            String::from("48"),
        )),
    );
    assert!(!drain_calls(&app).iter().any(|(method, _)| method == "wall.reload_we"));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == "wall.reload_we"));

    for key in
        [skwd_config::keys::we_render::SCENE_CLIPS, skwd_config::keys::we_render::CLIP_THUMBNAILS]
    {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Toggle(key.into(), true)));
        assert!(!drain_calls(&app).iter().any(|(method, _)| method == "wall.reload_we"), "{key}");
    }
}

#[test]
fn weather_settings_refresh_status() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    drain_calls(&app);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick(skwd_config::keys::weather::RAINY.into(), "42".into())),
    );
    assert_eq!(app.config.str_path(skwd_config::keys::weather::RAINY), "42");
    assert!(drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_WEATHER));
}

#[test]
fn outdoors_actions_call_service() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    drain_calls(&app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::FollowOutdoors(true))));
    assert_eq!(
        drain_calls(&app),
        [(wall_proto::rpc::WALL_WEATHER_FOLLOW.into(), json!({"enabled": true}))]
    );
    assert_eq!(app.config.str_path(skwd_config::keys::weather::SOURCE), "playlists");
    assert!(!app.config.flag_default_config(skwd_config::keys::weather::ENABLED));
    assert!(app.daemon.pending.values().any(|pending| *pending == Pending::WeatherAction));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::FollowOutdoors(true))));
    assert!(drain_calls(&app).is_empty());

    app.daemon.pending.clear();
    app.config.set_key(skwd_config::keys::weather::SOURCE, json!("outdoors"));
    app.config.set_key(skwd_config::keys::weather::ENABLED, json!(true));
    app.daemon.weather = Some(crate::contracts::daemon::WeatherStatus {
        source: crate::contracts::daemon::WeatherSource::Outdoors,
        enabled: true,
        outdoors: Some(crate::contracts::daemon::OutdoorStatus {
            outputs: vec![crate::contracts::daemon::OutdoorOutput {
                output: "DP-1".into(),
                key: "woods.png".into(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    });
    for (action, method, params) in [
        (
            ActionId::OutdoorNext("DP-1".into()),
            wall_proto::rpc::WALL_WEATHER_NEXT,
            json!({"output": "DP-1"}),
        ),
        (
            ActionId::OutdoorExclude { output: "DP-1".into(), key: "woods.png".into() },
            wall_proto::rpc::WALL_WEATHER_EXCLUDE,
            json!({"key": "woods.png"}),
        ),
        (
            ActionId::OutdoorPin("DP-1".into()),
            wall_proto::rpc::WALL_WEATHER_PIN,
            json!({"output": "DP-1"}),
        ),
        (
            ActionId::OutdoorResume("DP-1".into()),
            wall_proto::rpc::WALL_WEATHER_RESUME,
            json!({"output": "DP-1"}),
        ),
        (
            ActionId::FollowOutdoors(false),
            wall_proto::rpc::WALL_WEATHER_FOLLOW,
            json!({"enabled": false}),
        ),
    ] {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(action)));
        assert_eq!(drain_calls(&app), [(method.into(), params)]);
        app.daemon.pending.clear();
    }
}

#[test]
fn weather_mode_menu() {
    use crate::frontend::settings::{SettingsMsg, WEATHER_MODE_KEY};
    use skwd_config::keys::weather;

    let pick = |app: &mut App, mode: &str| {
        let _ =
            update(app, Message::Settings(SettingsMsg::Pick(WEATHER_MODE_KEY.into(), mode.into())));
    };
    let mut app = test_app();
    drain_calls(&app);
    pick(&mut app, weather::SOURCE_SEMANTIC);
    assert_eq!(app.config.str_path(weather::SOURCE), weather::SOURCE_SEMANTIC);
    assert!(app.config.flag_default_config(weather::ENABLED));
    pick(&mut app, crate::frontend::settings::WEATHER_OFF);
    assert!(!app.config.flag_default_config(weather::ENABLED));
    assert_eq!(app.config.str_path(weather::SOURCE), weather::SOURCE_SEMANTIC);
    drain_calls(&app);
    pick(&mut app, weather::SOURCE_OUTDOORS);
    assert_eq!(
        drain_calls(&app),
        [(wall_proto::rpc::WALL_WEATHER_FOLLOW.into(), json!({"enabled": true}))]
    );
}

fn following_app() -> App {
    use skwd_config::keys::weather;
    let mut app = test_app();
    app.config.set_key(weather::SOURCE, json!(weather::SOURCE_OUTDOORS));
    app.config.set_key(weather::ENABLED, json!(true));
    drain_calls(&app);
    app
}

fn pick_mode(app: &mut App, mode: &str) {
    use crate::frontend::settings::{SettingsMsg, WEATHER_MODE_KEY};
    let _ = update(app, Message::Settings(SettingsMsg::Pick(WEATHER_MODE_KEY.into(), mode.into())));
}

fn answer_weather(app: &mut App, error: Option<&str>) {
    use crate::infrastructure::ipc::IpcMsg;
    use crate::infrastructure::runtime::Wake;
    let id = app
        .daemon
        .pending
        .iter()
        .find_map(|(id, pending)| (*pending == Pending::WeatherAction).then_some(*id))
        .expect("pending stop");
    let status = json!(crate::contracts::daemon::WeatherStatus::default());
    let (result, error) = match error {
        Some(message) => (None, Some(wall_proto::ErrorInfo { code: 1, message: message.into() })),
        None => (Some(status), None),
    };
    let _ = update(app, Message::Daemon(Wake::Ipc(IpcMsg::Response { id, result, error })));
}

#[test]
fn weather_stop_then_switch() {
    use crate::app::state::WeatherQueue;
    use skwd_config::keys::weather;

    let mut app = following_app();
    pick_mode(&mut app, weather::SOURCE_PLAYLISTS);
    assert_eq!(
        drain_calls(&app),
        [(wall_proto::rpc::WALL_WEATHER_FOLLOW.into(), json!({"enabled": false}))]
    );
    pick_mode(&mut app, weather::SOURCE_SEMANTIC);
    assert!(drain_calls(&app).is_empty());
    let queued = WeatherQueue { mode: weather::SOURCE_SEMANTIC.into(), stopped: true };
    assert_eq!(app.panels.settings.weather_after_follow, Some(queued));
    app.config.set_key(weather::SOURCE, json!(weather::SOURCE_PLAYLISTS));
    app.config.set_key(weather::ENABLED, json!(false));
    app.config.persist();
    answer_weather(&mut app, None);
    assert_eq!(app.config.str_path(weather::SOURCE), weather::SOURCE_SEMANTIC);
    assert!(app.config.flag_default_config(weather::ENABLED));
    assert!(app.panels.settings.weather_after_follow.is_none());
}

#[test]
fn weather_stop_error_clears() {
    use skwd_config::keys::weather;

    let mut app = following_app();
    pick_mode(&mut app, weather::SOURCE_PLAYLISTS);
    answer_weather(&mut app, Some("stop failed"));
    assert!(app.panels.settings.weather_after_follow.is_none());
    assert_eq!(app.config.str_path(weather::SOURCE), weather::SOURCE_OUTDOORS);
}

#[test]
fn weather_stop_stuck() {
    use skwd_config::keys::weather;

    let mut app = following_app();
    pick_mode(&mut app, weather::SOURCE_PLAYLISTS);
    drain_calls(&app);
    answer_weather(&mut app, None);
    assert!(
        !drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_WEATHER_FOLLOW)
    );
    assert!(app.panels.settings.weather_after_follow.is_none());
}

#[test]
fn weather_review_menu_opens() {
    use crate::frontend::settings::{SettingsMsg, WEATHER_REVIEW_KEY};

    let mut app = test_app();
    app.config.save_key(skwd_config::keys::weather::SOURCE, json!("semantic"));
    drain_calls(&app);
    let review = SettingsMsg::Pick(WEATHER_REVIEW_KEY.into(), "rainy".into());
    let _ = update(&mut app, Message::Settings(review));
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::WALL_WEATHER_CANDIDATES && params["category"] == "rainy"
    }));
}

#[test]
fn source_flip_loads_catalog() {
    let mut app = test_app();
    app.config.persist();
    let path = app.config.path.clone();
    drain_calls(&app);

    let mut saved: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    saved["weather"]["source"] = json!("outdoors");
    saved["weather"]["enabled"] = json!(true);
    std::fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
    assert!(app.adopt_external_config());
    assert!(drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_LIST));

    saved["weather"]["source"] = json!("playlists");
    saved["weather"]["enabled"] = json!(false);
    std::fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
    assert!(app.adopt_external_config());
    assert!(drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_LIST));
}

#[test]
fn weather_review_saves_members() {
    use crate::frontend::settings::{ActionId, SettingsMsg, WeatherReviewTab};
    use skwd_config::keys::weather;

    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1), static_wall("b.png", 2)]);
    app.config.save_key(weather::SOURCE, json!(weather::SOURCE_SEMANTIC));
    app.config.save_key(weather::SEMANTIC_RAINY, json!(""));
    app.config.save_key(weather::APPROVED_RAINY, json!(["static:missing.png"]));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ReviewWeather("rainy"))));
    assert!(drain_calls(&app).iter().any(|(method, params)| {
        method == wall_proto::rpc::WALL_WEATHER_CANDIDATES && params["category"] == "rainy"
    }));
    assert!(app.panels.settings.weather_review_loading);
    let request = app
        .daemon
        .pending
        .iter()
        .find_map(|(id, pending)| {
            matches!(pending, Pending::WeatherCandidates { .. }).then_some(*id)
        })
        .unwrap();
    respond(
        &mut app,
        request,
        json!({
            "category": "rainy", "query": null,
            "member_keys": ["static:a.png"], "error": null
        }),
    );
    assert_eq!(app.panels.settings.weather_review_candidates, ["static:a.png"]);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewToggle("static:a.png".into())),
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewTab(WeatherReviewTab::Approved)),
    );
    assert_eq!(
        crate::app::update::weather_review::visible_keys(&app),
        ["static:missing.png", "static:a.png"]
    );
    let saved: Value = serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
    assert_eq!(
        skwd_config::get(&saved, weather::APPROVED_RAINY).unwrap(),
        &json!(["static:missing.png", "static:a.png"])
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewToggle("static:missing.png".into())),
    );
    assert_eq!(app.config.array_values(weather::APPROVED_RAINY), [json!("static:a.png")]);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewTab(WeatherReviewTab::Library)),
    );
    assert!(
        crate::app::update::weather_review::visible_keys(&app).contains(&"static:b.png".into())
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewToggle("static:b.png".into())),
    );
    assert_eq!(
        app.config.array_values(weather::APPROVED_RAINY),
        [json!("static:a.png"), json!("static:b.png")]
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(crate::frontend::settings::SettingsKey::Cancel)),
    );
    assert!(app.panels.settings.weather_review_category.is_none());
    assert_eq!(app.config.array_len(weather::APPROVED_RAINY), 2);
}

#[test]
fn weather_review_rejects_stale() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::weather;

    let mut app = test_app();
    app.config.save_key(weather::SEMANTIC_RAINY, json!("rain"));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ReviewWeather("rainy"))));
    let stale = app
        .daemon
        .pending
        .iter()
        .find_map(|(id, pending)| {
            matches!(pending, Pending::WeatherCandidates { .. }).then_some(*id)
        })
        .unwrap();
    app.config.save_key(weather::SEMANTIC_RAINY, json!("storm"));
    respond(
        &mut app,
        stale,
        json!({"category": "rainy", "query": "rain", "member_keys": ["static:a.png"], "error": null}),
    );
    assert!(app.panels.settings.weather_review_candidates.is_empty());
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ReviewWeather("rainy"))));
    let fresh = app
        .daemon
        .pending
        .iter()
        .find_map(|(id, pending)| {
            matches!(pending, Pending::WeatherCandidates { query, .. } if query == "storm")
                .then_some(*id)
        })
        .unwrap();
    respond(
        &mut app,
        fresh,
        json!({"category": "rainy", "query": "storm", "member_keys": [], "error": "model unavailable"}),
    );
    assert_eq!(app.panels.settings.weather_review_error.as_deref(), Some("model unavailable"));
    assert!(!app.panels.settings.weather_review_loading);
}

#[test]
fn approved_without_search() {
    use crate::contracts::daemon::{WeatherSelection, WeatherSource, WeatherState, WeatherStatus};
    use skwd_config::keys::{semantic, weather};

    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    app.config.save_key(weather::SOURCE, json!(weather::SOURCE_SEMANTIC));
    app.config.save_key(weather::ENABLED, json!(true));
    app.config.save_key(weather::SEMANTIC_SELECTION, json!(weather::SELECTION_APPROVED));
    app.config.save_key(weather::APPROVED_RAINY, json!(["static:a.png"]));
    app.config.save_key(semantic::ENABLED, json!(false));
    let approved = WeatherStatus {
        enabled: true,
        source: WeatherSource::Semantic,
        selection: WeatherSelection::Approved,
        status: WeatherState::Active,
        category: Some("rainy".into()),
        member_keys: vec!["static:a.png".into()],
        ..Default::default()
    };
    app.on_weather(approved.clone());
    assert_eq!(app.daemon.weather.as_ref().unwrap().member_keys, ["static:a.png"]);
    app.on_weather(WeatherStatus {
        selection: WeatherSelection::Automatic,
        member_keys: vec![],
        ..approved
    });
    assert_eq!(app.daemon.weather.as_ref().unwrap().member_keys, ["static:a.png"]);
}

#[test]
fn rejects_removed_approval() {
    use crate::contracts::daemon::{WeatherSelection, WeatherSource, WeatherState, WeatherStatus};
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::weather;

    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1), static_wall("b.png", 2)]);
    app.config.save_key(weather::ENABLED, json!(true));
    app.config.save_key(weather::SOURCE, json!(weather::SOURCE_SEMANTIC));
    app.config.save_key(weather::SEMANTIC_SELECTION, json!(weather::SELECTION_APPROVED));
    app.config.save_key(weather::APPROVED_RAINY, json!(["static:a.png", "static:b.png"]));
    let old = WeatherStatus {
        enabled: true,
        source: WeatherSource::Semantic,
        selection: WeatherSelection::Approved,
        status: WeatherState::Active,
        category: Some("rainy".into()),
        member_keys: vec!["static:a.png".into(), "static:b.png".into()],
        ..Default::default()
    };
    app.on_weather(old.clone());
    assert_eq!(app.daemon.weather.as_ref().unwrap().member_keys.len(), 2);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ReviewWeather("rainy"))));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::WeatherReviewToggle("static:b.png".into())),
    );
    assert!(app.daemon.weather.is_none());
    app.on_weather(old);
    assert!(app.daemon.weather.is_none());
}

#[test]
fn settings_invalidation_no_reentry() {
    let mut app = test_app();
    app.scene.viewport = (1280.0, 720.0);
    app.theme.fade_t.run(0.0, 1.0);

    assert!(app.runtime_state.last_tick.is_none());
}

#[test]
fn overlay_flushes_pending_edits() {
    let mut app = test_app();
    let cfg_path = app.config.path.clone();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(
        &mut app,
        Message::Settings(crate::frontend::settings::SettingsMsg::Input(
            skwd_config::keys::general::MAX_FPS.into(),
            String::from("144"),
        )),
    );

    let _ = update(&mut app, Message::OpenBrowser(String::from("wallhaven")));

    assert!(!app.panels.settings.open);
    let text = std::fs::read_to_string(&cfg_path).expect("opening browser persists settings edits");
    let value: Value = serde_json::from_str(&text).expect("valid persisted config");
    assert_eq!(value["general"]["maxFps"], 144.0);
}

#[test]
fn settings_preview_tracks_latest_selection() {
    let mut app = test_app();
    seed(&mut app, &[wall("first.png", "static", 1, 0), wall("second.png", "static", 2, 0)]);

    let first = app.settings_preview_path().to_string();
    assert_eq!(first, "/thumbs/first.png.png");
    let _ = app.sync_settings_preview();
    assert!(app.panels.settings.preview_in_flight_path.is_empty());

    let _ = update(&mut app, Message::ToggleSettings);
    assert_eq!(app.panels.settings.preview_in_flight_path, first);

    app.scene.set_current(1, app.library_session.filtered.len());
    let second = app.settings_preview_path().to_string();
    let _ = app.sync_settings_preview();
    assert_eq!(app.panels.settings.preview_desired_path, second);
    assert_eq!(app.panels.settings.preview_in_flight_path, first);

    app.finish_settings_preview(&first, None);
    assert!(app.panels.settings.preview_in_flight_path.is_empty());
    assert!(app.panels.settings.preview_allocated_path.is_empty());
    let _ = app.sync_settings_preview();
    assert_eq!(app.panels.settings.preview_in_flight_path, second);

    let _ = update(&mut app, Message::ToggleSettings);
    assert!(app.panels.settings.preview_desired_path.is_empty());
    assert!(app.panels.settings.preview_in_flight_path.is_empty());
    assert!(app.panels.settings.preview_allocated_path.is_empty());
    assert!(app.panels.settings.preview_allocation.is_none());
}

#[test]
fn settings_preview_uses_bounded_thumbnail() {
    let mut app = test_app();
    seed(&mut app, &[wall("large.png", "static", 1, 0)]);
    let original = app.config.path.parent().unwrap().join("large-original.png");
    std::fs::write(&original, b"full-resolution-placeholder").unwrap();
    edit_catalog(&mut app, |catalog| {
        catalog.items[0].path = original.to_string_lossy().into_owned();
    });

    assert_eq!(app.settings_preview_path(), "/thumbs/large.png.png");
}

#[test]
fn settings_preview_missing_video_fallback() {
    let mut app = test_app();
    let mut video = wall("clip.mp4", "video", 1, 0);
    video["preview"] = json!("/definitely/missing/skwd-preview.webp");
    seed(&mut app, &[video]);

    assert_eq!(app.settings_preview_path(), "/thumbs/clip.mp4.png");
}

#[test]
fn settings_pick_live() {
    let mut app = test_app();
    app.scene.viewport = (1280.0, 720.0);
    assert_eq!(app.scene.xp.sandy.swap_style, 1.0);
    let _ = update(
        &mut app,
        Message::Settings(crate::frontend::settings::SettingsMsg::Pick(
            "components.wallpaperSelector.sandySwapStyle".into(),
            "castle".into(),
        )),
    );
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 8);
    assert_eq!(app.scene.xp.sandy.swap_style, 3.0);
}

#[test]
fn placement_reapplies_one_output() {
    let mut app = test_app();
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: String::from("DP-2"),
        kind: crate::contracts::media::MediaKind::Static,
        path: String::from("/walls/current.png"),
        mute: true,
        volume: 42,
        ..Default::default()
    }];
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::Settings(crate::frontend::settings::SettingsMsg::Pick(
            String::from("display.fillModes.DP-2"),
            String::from("fit"),
        )),
    );

    assert_eq!(app.config.str_path("display.fillModes.DP-2"), "fit");
    let calls = drain_calls(&app);
    let (_, params) =
        calls.iter().find(|(method, _)| method == "wall.apply").expect("reapply sent");
    assert_eq!(params["output"], "DP-2");
    assert_eq!(params["path"], "/walls/current.png");
    assert_eq!(params["no_transition"], true);
    assert_eq!(params["notify"], false);
}

#[test]
fn placement_can_return_to_the_visible_global_value() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    app.config.set_key(skwd_config::keys::display::FILL_MODE, json!("fit"));
    app.config.set_key("display.fillModes.DP-1", json!("fill"));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick("display.fillModes.DP-1".into(), String::new())),
    );
    assert_eq!(app.config.str_path("display.fillModes.DP-1"), "");
    assert_eq!(app.panels.settings.bar_reveals["background:display.fillModes.DP-1"].target, 1.0);
}

#[test]
fn stack_bars_toggle_only_reveal() {
    use crate::frontend::settings::SettingsMsg;

    let mut app = test_app();
    let key = skwd_config::keys::keybind::PLAYLISTS;
    let before = app.config.str_path(key);
    let id = String::from("setting-group:motion.fast");

    let _ = update(&mut app, Message::Settings(SettingsMsg::ToggleBar(id.clone(), 0)));
    let reveal = app.panels.settings.bar_reveals.get(&id).expect("open bar reveal");
    assert_eq!(reveal.target, 1.0);
    assert_eq!(reveal.x, 0.0);
    assert_eq!(app.config.str_path(key), before);

    let _ = update(&mut app, Message::Settings(SettingsMsg::ToggleBar(id.clone(), 0)));
    let reveal = app.panels.settings.bar_reveals.get(&id).expect("closing bar reveal");
    assert_eq!(reveal.target, 0.0);
    assert_eq!(app.config.str_path(key), before);
}

#[test]
fn workbench_keyboard_navigation() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let mut now = Instant::now();
    app.scene.viewport = (1536.0, 960.0);
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from("picker")));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    assert_eq!(app.panels.settings.section, 0);

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    assert_eq!(app.panels.settings.section, 1);

    tick_frames(&mut app, &mut now, 60);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Up)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    assert_eq!(app.panels.settings.section, 0);

    tick_frames(&mut app, &mut now, 60);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Previous)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Next)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);

    let _ = update(&mut app, Message::SetSettingsTab(String::from("sources")));
    tick_frames(&mut app, &mut now, 60);

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Next)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
    assert_eq!(app.panels.settings.focused_control, 0);

    let before = app.config.flag_default_true(skwd_config::keys::features::WALLHAVEN);
    for expected in [!before, before] {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
        assert_eq!(app.config.flag_default_true(skwd_config::keys::features::WALLHAVEN), expected);
        assert_eq!(app.panels.settings.focused_control, 0);
    }

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
    assert_eq!(app.panels.settings.focused_control, 1);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Up)));
    assert_eq!(app.panels.settings.focused_control, 0);

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Previous)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Next)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );
    assert_eq!(app.panels.settings.focused_control, 1);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: true })),
    );
    assert_eq!(app.panels.settings.focused_control, 0);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: true })),
    );
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: true })),
    );
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);
    let tab_before = app.panels.settings.tab.clone();
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);
    assert_ne!(app.panels.settings.tab, tab_before);

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
}

#[test]
fn workbench_mouse_tab_owns_focus() {
    use crate::frontend::settings::{SettingsFocus, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    app.panels.settings.focus = SettingsFocus::Controls;

    let _ =
        update(&mut app, Message::Settings(SettingsMsg::SelectTab(String::from("performance"))));

    assert_eq!(app.panels.settings.tab, "system-performance");
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);
}

#[test]
fn workbench_tab_leaves_search() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::Settings(SettingsMsg::SearchOpen));
    assert!(app.panels.settings.search_open);

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );

    assert!(!app.panels.settings.search_open);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
}

#[test]
fn workbench_tab_cycles_focus() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::Settings(SettingsMsg::ToggleSection(1)));
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);

    let tab = |app: &mut App, backwards| {
        let _ =
            update(app, Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards })));
    };
    tab(&mut app, false);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
    assert_eq!(app.panels.settings.focused_control, 0);
    tab(&mut app, false);
    assert_ne!((app.panels.settings.control_page, app.panels.settings.focused_control), (0, 0));
    tab(&mut app, true);
    assert_eq!(app.panels.settings.control_page, 0);
    assert_eq!(app.panels.settings.focused_control, 0);
    tab(&mut app, true);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
    tab(&mut app, true);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);
    tab(&mut app, false);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Sections);
}

#[test]
fn workbench_ctrl_tab_cycles_pages() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let mut now = Instant::now();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from("picker")));
    tick_frames(&mut app, &mut now, 60);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::CategoryNext { backwards: false })),
    );
    assert_eq!(app.panels.settings.tab, "picker-find-by-description");
    assert_eq!(app.panels.settings.focus, SettingsFocus::Index);

    tick_frames(&mut app, &mut now, 60);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::CategoryNext { backwards: true })),
    );
    assert_eq!(app.panels.settings.tab, "picker-behaviour");
}

#[test]
fn tab_walks_speed_rows() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let mut now = Instant::now();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from("performance")));
    tick_frames(&mut app, &mut now, 60);
    let section = open_section(&mut app, "Picker");
    tick_frames(&mut app, &mut now, 60);
    let fast = skwd_config::keys::general::MAX_FPS;
    let row = section.rows().position(|row| row.control.path() == Some(fast)).expect("fast");
    app.panels.settings.focus = SettingsFocus::Controls;
    app.panels.settings.focused_control = row;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert_eq!(app.panels.settings.input_edit.as_ref().map(|edit| edit.key.as_str()), Some(fast));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );
    assert!(app.panels.settings.input_edit.is_none());
    assert_eq!(app.panels.settings.focused_control, row + 1);
}

#[test]
fn settings_search_opens_canonical_control() {
    use crate::frontend::settings::{SettingsFocus, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::Settings(SettingsMsg::SearchOpen));
    assert!(app.panels.settings.search_open);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::SearchInput(String::from("battery saver"))),
    );
    let result = app
        .panels
        .settings
        .search_results
        .iter()
        .find(|result| result.tab.starts_with("system-"))
        .cloned()
        .expect("app search result");
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::OpenSearchResult(result.tab, result.section, result.row)),
    );
    assert!(app.panels.settings.tab.starts_with("system-"));
    assert_eq!(app.panels.settings.section, result.section);
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
    assert!(!app.panels.settings.search_open);
    assert!(app.panels.settings.search_query.is_empty());
}

#[test]
fn settings_search_inline_keybind() {
    use crate::frontend::settings::{SettingsFocus, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::Settings(SettingsMsg::SearchOpen));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::SearchInput(String::from("toggle playlists"))),
    );
    let result = app
        .panels
        .settings
        .search_results
        .iter()
        .find(|result| result.tab == "keybinds-all-keys" && result.title == "Toggle playlists")
        .cloned()
        .expect("shortcut search result");

    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::OpenSearchResult(result.tab, result.section, result.row)),
    );

    assert_eq!(app.panels.settings.tab, "keybinds-all-keys");
    assert_eq!(app.panels.settings.section, result.section);
    assert!(app.panels.settings.bar_reveals.is_empty());
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);
}

#[test]
fn workbench_keyboard_skips_control_segments() {
    use crate::frontend::settings::{SettingsFocus, SettingsKey, SettingsMsg};

    let mut app = test_app();
    let mut now = Instant::now();
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from("keybinds")));
    tick_frames(&mut app, &mut now, 60);
    let section = open_section(&mut app, "Every action");
    tick_frames(&mut app, &mut now, 60);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );
    assert_eq!(app.panels.settings.focus, SettingsFocus::Controls);

    let rows: Vec<_> = section.rows().collect();
    assert!(
        rows.iter().any(|row| matches!(row.control, crate::frontend::settings::Control::Segment))
    );
    for _ in 0..rows.len() {
        assert!(rows[app.panels.settings.focused_control].control.is_focusable());
        let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Down)));
    }
}

#[test]
fn workbench_enter_commits_escape_restores() {
    use crate::frontend::settings::{SettingsKey, SettingsMsg};

    let mut app = test_app();
    app.scene.viewport = (1536.0, 960.0);
    let _ = update(&mut app, Message::ToggleSettings);
    let mut now = Instant::now();
    let _ = update(&mut app, Message::SetSettingsTab(String::from("performance")));
    tick_frames(&mut app, &mut now, 60);
    let section = open_section(&mut app, "Picker");
    tick_frames(&mut app, &mut now, 60);
    let key = skwd_config::keys::general::MAX_FPS;
    let row = section.rows().position(|row| row.control.path() == Some(key)).expect("fps");
    app.panels.settings.focus = crate::frontend::settings::SettingsFocus::Controls;
    app.panels.settings.focused_control = row;
    let original = app.config.num_path(key);
    let original_input = app.panels.settings.inputs.get(key).cloned().unwrap();

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert!(app.panels.settings.input_edit.is_some());
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Input(key.to_string(), String::from("75"))),
    );
    assert_eq!(app.config.num_path(key), 75.0);

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert!(app.panels.settings.input_edit.is_none());
    assert_eq!(app.config.num_path(key), original);
    assert_eq!(app.panels.settings.inputs.get(key), Some(&original_input));

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Input(key.to_string(), String::from("65"))),
    );
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert!(app.panels.settings.input_edit.is_none());
    assert_eq!(app.config.num_path(key), 65.0);
}

#[test]
fn workbench_escape_leaves_choice() {
    use crate::frontend::settings::{SettingsKey, SettingsMsg};

    let mut app = test_app();
    app.scene.viewport = (1536.0, 960.0);
    let _ = update(&mut app, Message::ToggleSettings);
    let mut now = Instant::now();
    let _ = update(&mut app, Message::SetSettingsTab(String::from("picker")));
    tick_frames(&mut app, &mut now, 60);
    let _ = open_section(&mut app, "Opening");
    tick_frames(&mut app, &mut now, 60);
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Key(SettingsKey::FocusNext { backwards: false })),
    );
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert!(app.panels.settings.focused_choice.is_some());

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert!(app.panels.settings.open);
    assert!(app.panels.settings.focused_choice.is_none());

    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert!(!app.panels.settings.open);
}

#[test]
fn sync_library_search_join() {
    let numeric = crate::domain::library::search::FieldQuery::default();
    assert_eq!(super::sync_library_search(&[], &numeric), "");
    assert_eq!(super::sync_library_search(&[String::from("sunset")], &numeric), "sunset ");
    assert_eq!(
        super::sync_library_search(&[String::from("sunset"), String::from("-city")], &numeric,),
        "sunset -city "
    );
}

#[test]
fn sync_library_search_keeps_numeric_predicates() {
    let numeric = crate::domain::library::search::parse_field_query("width:>=1920 duration:<30s");
    assert_eq!(
        super::sync_library_search(&[String::from("sunset")], &numeric),
        "sunset width:>=1920 duration:<30s "
    );
}

#[test]
fn shell_follow_switches_preserve_driver_and_persist_before_retheme() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    for authority in ["skwd", "noctalia", "dms"] {
        let directory = tempfile::tempdir().unwrap();
        let config_path = directory.path().join("config.json");
        let mut config = Config::from_data(json!({"theme": {
            "authority": authority, "targets": ["caelestia"], "policy": "wallpaper"
        }}));
        config.path.clone_from(&config_path);
        config.persist();
        let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let observed_at_call = std::sync::Arc::clone(&observed);
        let mut app = App::with_config_using(config, move |_| {
            crate::infrastructure::ipc::DaemonClient::recording_with_observer(move |method, _| {
                if method == "wall.retheme" {
                    let root: Value =
                        serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap())
                            .unwrap();
                    observed_at_call.lock().unwrap().push(root["theme"].clone());
                }
            })
        });
        for (provider, enabled) in [
            ("noctalia", true),
            ("noctalia", true),
            ("dms", true),
            ("noctalia", false),
            ("noctalia", false),
            ("dms", false),
            ("unknown", true),
        ] {
            let _ = update(
                &mut app,
                Message::Settings(SettingsMsg::Run(ActionId::SetThemeTarget(provider, enabled))),
            );
        }
        let observed = observed.lock().unwrap();
        assert_eq!(observed.len(), 4);
        for (theme, targets) in observed.iter().zip([
            json!(["caelestia", "noctalia"]),
            json!(["caelestia", "noctalia", "dms"]),
            json!(["caelestia", "dms"]),
            json!(["caelestia"]),
        ]) {
            assert_eq!(theme["targets"], targets);
            assert_eq!(theme["authority"], authority);
            assert_eq!(theme["policy"], "wallpaper");
        }
    }
}

#[test]
fn theme_variant_control_displays_the_effective_mode() {
    use crate::contracts::settings::SettingsSource;
    for (root, expected) in [
        (json!({}), "dark"),
        (json!({"matugen":{"mode":"light"}}), "light"),
        (json!({"theme":{"mode":""},"matugen":{"mode":"light"}}), "light"),
        (json!({"theme":{"mode":"dark"},"matugen":{"mode":"light"}}), "dark"),
        (json!({"theme":{"mode":"auto"},"matugen":{"mode":"light"}}), "auto"),
    ] {
        let config = Config::from_data(root);
        assert_eq!(SettingsSource::text(&config, skwd_config::keys::theme::MODE), expected);
    }
}

#[test]
fn transition_rate_input_and_auto_leave_playback_and_preview_unchanged() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    let key = skwd_config::keys::transition::FPS;
    let playback = app.config.num_path(skwd_config::keys::we_render::FPS);
    let preview = app.config.num_path(skwd_config::keys::transition::PREVIEW_FPS);
    for (raw, expected) in [("120", 120.0), ("30", 30.0), ("", 0.0), ("0", 0.0)] {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key.into(), raw.into())));
        let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
        assert_eq!(app.config.num_path(key), expected);
        assert_eq!(app.config.num_path(skwd_config::keys::we_render::FPS), playback);
        assert_eq!(app.config.num_path(skwd_config::keys::transition::PREVIEW_FPS), preview);
    }
}

#[test]
fn disabling_semantic_search_preserves_tags_and_rejects_shortcuts_and_late_results() {
    use crate::frontend::settings::SettingsMsg;
    use crate::frontend::tagcloud::TagMsg;
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    app.tags.semantic.search = String::from("green forest");
    app.tags.semantic.pending = true;
    app.tags.semantic.ranked = vec![String::from("old-result")];
    app.library_session.filters.tags = vec![String::from("nature")];
    let generation = app.tags.semantic.generation;
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(skwd_config::keys::semantic::ENABLED.into(), false)),
    );
    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    assert!(!app.tags.semantic.pending);
    assert!(app.tags.semantic.ranked.is_empty());
    assert_eq!(app.library_session.filters.tags, ["nature"]);
    assert!(app.tags.tag_search.contains("nature"));
    let _ = update(&mut app, Message::Tag(TagMsg::CycleSearchMode));
    let _ = update(&mut app, Message::Tag(TagMsg::SearchMode(SearchMode::Describe)));
    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    app.prewarm_semantic_search();
    assert!(app.runtime_state.semantic.is_none());
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation,
        keys: vec![String::from("late-result")],
        exclusions: Vec::new(),
        query_ms: 1.0,
        search_ms: 1.0,
        error: None,
    });
    assert!(app.tags.semantic.ranked.is_empty());
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Toggle(skwd_config::keys::semantic::ENABLED.into(), true)),
    );
    let _ = update(&mut app, Message::Tag(TagMsg::CycleSearchMode));
    assert_eq!(app.tags.search_mode, SearchMode::Describe);
    assert_eq!(app.library_session.filters.tags, ["nature"]);
}

#[test]
fn disabled_semantic_search_overrides_describe_default_on_startup_and_open() {
    let mut app = App::with_config(Config::from_data(json!({
        "semantic": {"enabled": false}, "tagging": {"defaultSearchMode": "describe"}
    })));
    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    let _ = update(&mut app, Message::OpenTagCloud);
    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    assert!(app.runtime_state.semantic.is_none());
}

#[test]
fn deleted_model_clears_only_matching_entries_and_disables_selected_search() {
    let mut app = test_app();
    app.config.set_key(
        skwd_config::keys::semantic::MODELS,
        json!([
            {"manifest": "/models/first/semantic-pack.json", "managed": true},
            {"manifest": "/models/second/semantic-pack.json", "managed": true}
        ]),
    );
    app.config
        .set_key(skwd_config::keys::semantic::MANIFEST, json!("/models/first/semantic-pack.json"));
    let _ = update(
        &mut app,
        Message::SemanticModelDeleted("/models/first/semantic-pack.json".into(), None, Ok(())),
    );
    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 1);
    assert_eq!(
        app.config.array_values(skwd_config::keys::semantic::MODELS)[0]["manifest"],
        "/models/second/semantic-pack.json"
    );
    assert_eq!(app.config.str_path(skwd_config::keys::semantic::MANIFEST), "");
    assert!(!app.config.flag_default_true(skwd_config::keys::semantic::ENABLED));
}

#[test]
fn failed_model_deletion_keeps_registration_and_reports_the_error() {
    let mut app = test_app();
    app.config.set_key(
        skwd_config::keys::semantic::MODELS,
        json!([{"manifest": "/model/semantic-pack.json", "managed": true}]),
    );
    let _ = update(
        &mut app,
        Message::SemanticModelDeleted(
            "/model/semantic-pack.json".into(),
            None,
            Err("permission denied".into()),
        ),
    );
    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 1);
    assert_eq!(
        app.panels.settings.model_task,
        crate::contracts::settings::ModelTask::Failed(
            crate::contracts::settings::ModelWork::Delete,
            "permission denied".into()
        )
    );
}

#[test]
fn default_model_deletion_disables_search_without_removing_tags_or_other_models() {
    let mut app = test_app();
    app.config.set_key(
        skwd_config::keys::semantic::MODELS,
        json!([
            {"manifest": "/manual/model.json", "name": "Manual model"}
        ]),
    );
    app.library_session.filters.tags = vec!["nature".into()];
    let _ = update(&mut app, Message::SemanticModelDeleted(String::new(), None, Ok(())));
    assert!(!app.config.flag_default_true(skwd_config::keys::semantic::ENABLED));
    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 1);
    assert_eq!(app.library_session.filters.tags, ["nature"]);
    assert!(app.runtime_state.semantic.is_none());
}

#[test]
fn manual_model_deletion_keeps_another_selected_model_enabled() {
    let mut app = test_app();
    app.config.set_key(
        skwd_config::keys::semantic::MODELS,
        json!([
            {"manifest": "/manual/model.json"}, {"manifest": "/active/model.json"}
        ]),
    );
    app.config.set_key(skwd_config::keys::semantic::MANIFEST, json!("/active/model.json"));
    let _ =
        update(&mut app, Message::SemanticModelDeleted("/manual/model.json".into(), None, Ok(())));
    assert!(app.config.flag_default_true(skwd_config::keys::semantic::ENABLED));
    assert_eq!(app.config.str_path(skwd_config::keys::semantic::MANIFEST), "/active/model.json");
    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 1);
}

#[cfg(unix)]
#[test]
fn deleting_a_reference_to_the_active_model_stops_search_before_removal() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("semantic-pack.json");
    let alias = dir.path().join("alias.json");
    std::fs::write(&manifest, "{}").unwrap();
    std::os::unix::fs::symlink(&manifest, &alias).unwrap();
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::semantic::MANIFEST, json!(manifest));
    app.config.set_key(skwd_config::keys::semantic::MODELS, json!([{"manifest":alias}]));
    let action = ActionId::DeleteSemanticModel(0);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(action.clone())));
    assert!(app.config.flag_default_true(skwd_config::keys::semantic::ENABLED));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(action)));
    assert!(!app.config.flag_default_true(skwd_config::keys::semantic::ENABLED));
    assert!(manifest.is_file());
    let _ = update(
        &mut app,
        Message::SemanticModelDeleted(
            alias.to_string_lossy().into(),
            Some(manifest.to_string_lossy().into()),
            Ok(()),
        ),
    );
    assert_eq!(app.config.str_path(skwd_config::keys::semantic::MANIFEST), "");
    assert_eq!(app.config.array_len(skwd_config::keys::semantic::MODELS), 0);
}

#[test]
fn drawing_colour_commits() {
    use crate::frontend::settings::SettingsMsg;
    let path = skwd_config::keys::drawing::INK_COLOR;
    let mut app = test_app();
    let saved = |app: &App| {
        std::fs::read(&app.config.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .unwrap_or_default()
    };
    let _ = update(&mut app, Message::Settings(SettingsMsg::Colour(path.into(), "#fafaf5".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Colour(path.into(), "chalk".into())));
    assert_eq!(app.config.str_path(path), "#fafaf5");
    assert!(saved(&app)["drawing"]["inkColor"].is_null());
    let _ = update(&mut app, Message::Settings(SettingsMsg::ColourCommit(path.into())));
    assert_eq!(saved(&app)["drawing"]["inkColor"], "#fafaf5");
}

#[test]
fn wallpaper_background_retains_color_and_monitor_inheritance() {
    use crate::frontend::settings::{SettingsMsg, background::BackgroundControl};
    let mut app = test_app();
    app.config.set_key("display.fillColor", json!("#112233"));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::BackgroundMode("DP-1".into(), "blur".into())),
    );
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::BackgroundColor("DP-1".into(), "#cc8844".into())),
    );
    let _ = update(&mut app, Message::Settings(SettingsMsg::BackgroundCommit("DP-1".into())));
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::BackgroundMode("DP-1".into(), "blur".into())),
    );
    assert_eq!(BackgroundControl::new(&app.config, "DP-1").color, "#cc8844");
    assert_eq!(BackgroundControl::new(&app.config, "DP-2").color, "#112233");
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::BackgroundMode("DP-1".into(), "inherit".into())),
    );
    assert!(BackgroundControl::new(&app.config, "DP-1").inherited);
    assert_eq!(BackgroundControl::new(&app.config, "DP-1").color, "#112233");
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::BackgroundMode("DP-1".into(), "color".into())),
    );
    assert_eq!(BackgroundControl::new(&app.config, "DP-1").color, "#cc8844");
    let saved: Value = serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap();
    assert_eq!(saved["display"]["backgroundColors"]["DP-1"], "#cc8844");
}

#[test]
fn wallpaper_background_reveal_animates_and_tracks_inherited_placement() {
    use crate::frontend::settings::SettingsMsg;
    let mut app = test_app();
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick("display.fillMode".into(), "center".into())),
    );
    app.panels.settings.tick_bars(0.05);
    let reveal = app.panels.settings.bar_reveals["background:display.fillMode"].x;
    assert!(reveal > 0.0 && reveal < 1.0);
    for _ in 0..20 {
        app.panels.settings.tick_bars(0.05);
    }
    assert_eq!(app.panels.settings.bar_reveals["background:display.fillMode"].x, 1.0);
    let motion = app.motion_profile();
    app.panels.settings.open_bar("background:display.fillModes.DP-1".into(), motion);
    for _ in 0..20 {
        app.panels.settings.tick_bars(0.05);
    }
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Pick("display.fillMode".into(), "fill".into())),
    );
    assert_eq!(app.panels.settings.bar_reveals["background:display.fillModes.DP-1"].target, 0.0);
    app.panels.settings.tick_bars(0.05);
    let reveal = app.panels.settings.bar_reveals["background:display.fillMode"].x;
    assert!(reveal > 0.0 && reveal < 1.0);
    for _ in 0..20 {
        app.panels.settings.tick_bars(0.05);
    }
    assert!(!app.panels.settings.bars_animating());
    assert!(!app.panels.settings.bar_reveals.contains_key("background:display.fillMode"));
}

#[test]
fn wallpaper_background_survives_output_refresh_with_inherited_placement() {
    use crate::contracts::daemon::{OutputStatus, OutputsResult};
    let mut app = test_app();
    app.config.set_key("display.fillMode", json!("center"));
    app.config.set_key("display.fillColor", json!("#234567"));
    app.panels.effects = Some(crate::frontend::effects::Effects::new(
        Vec::new(),
        String::from("/still.png"),
        None,
        0,
        WallpaperKind::Static,
        false,
        100,
        String::from("static:/still.png"),
    ));
    let outputs = OutputsResult {
        outputs: vec![OutputStatus {
            name: String::from("DP-1"),
            path: String::from("/still.png"),
            ..OutputStatus::default()
        }],
    };
    app.on_outputs(outputs.clone());
    let monitor = &app.panels.effects.as_ref().unwrap().monitors()[0];
    assert!(monitor.background.inherited);
    assert_eq!(monitor.background.color, "#234567");
    assert_eq!(monitor.background_reveal, 1.0);
    let motion = app.motion_profile();
    app.panels.settings.open_bar("background-picker:DP-1".into(), motion);
    for _ in 0..20 {
        app.panels.settings.tick_bars(0.05);
    }
    app.on_outputs(outputs);
    let monitor = &app.panels.effects.as_ref().unwrap().monitors()[0];
    assert_eq!(monitor.background_reveal, 1.0);
    assert_eq!(monitor.background_picker, 1.0);
    assert_eq!(monitor.background.color, "#234567");
}

#[test]
fn exclusion_scopes_resolve() {
    use crate::contracts::settings::{ExclusionScope, SettingsSource};
    let mut app = test_app();
    let home = skwd_config::home();
    app.config.set_key("library.folders", json!(["~/walls"]));
    app.config.set_key(
        "library.excludedFolders",
        json!([format!("{home}/walls/x"), "rel", "/elsewhere", " ", "~/walls/y/", "~/walls"]),
    );
    let inside = ExclusionScope::Inside(format!("{home}/walls"));
    assert_eq!(
        app.config.exclusion_scopes(),
        [
            inside.clone(),
            ExclusionScope::Everywhere,
            ExclusionScope::Outside,
            ExclusionScope::Empty,
            inside.clone(),
            inside
        ]
    );
}

#[test]
fn app_profile_persists() {
    use crate::frontend::settings::SettingsMsg;
    for (path, enabled, method) in [
        ("theme.appProfiles.kitty", true, Some("theme.app.set")),
        ("theme.appProfiles.kitty", false, None),
        ("integrations.0.profile", true, Some("theme.apps.refresh")),
        ("integrations.0.profile", false, None),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut app = test_app();
        app.config.path = directory.path().join("config.json");
        app.config.set_key("integrations", json!([{"name": "custom", "enabled": enabled}]));
        app.daemon.app_themes = Some(crate::contracts::daemon::AppThemesResult {
            apps: vec![crate::contracts::daemon::AppThemeStatus {
                id: "kitty".into(),
                name: "Kitty".into(),
                installed: true,
                config_found: true,
                config_path: String::new(),
                output_path: String::new(),
                enabled,
                state: "applied".into(),
                detail: String::new(),
                can_enable: !enabled,
                can_disable: enabled,
                can_adopt: false,
                confirmation: None,
                conflicting_output: None,
                review_matches: Vec::new(),
                review_scheme: None,
                template_path: String::new(),
                customized: false,
                can_disconnect: enabled,
                can_reconnect: false,
            }],
        });
        drain_calls(&app);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(path.into(), "nord".into())));
        let saved = Config::from_data(
            serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap(),
        );
        assert_eq!(saved.str_path(path), "nord");
        let calls = drain_calls(&app);
        assert_eq!(
            calls
                .iter()
                .filter(|(name, _)| name == "theme.app.set"
                    || name == "wall.retheme"
                    || name == "theme.apps.refresh")
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            method.into_iter().collect::<Vec<_>>()
        );
        if let Some((_, params)) = calls.iter().find(|(name, _)| name == "theme.app.set") {
            assert_eq!(params, &json!({"id": "kitty", "enabled": true, "adopt": false}));
        }
        if let Some((_, params)) = calls.iter().find(|(name, _)| name == "theme.apps.refresh") {
            assert_eq!(params, &json!({"integration": 0}));
        }
    }
}

#[test]
fn profile_choices_show_preview() {
    use crate::contracts::settings::SettingsSource;
    use crate::domain::theme::Candidate;

    let saved = Candidate::from_preset("nord").unwrap();
    for (mode, dark) in [("dark", true), ("light", false)] {
        let mut config = Config::from_data(json!({}));
        config.set_key(skwd_config::keys::theme::MODE, json!(mode));
        config.set_key(
            skwd_config::keys::theme::SAVED_THEMES,
            json!(crate::infrastructure::theme::upsert_saved(&[], "Mine", &saved)),
        );
        let palettes = config.palette_colors();
        let preset = &palettes.iter().find(|(name, _)| name == "nord").unwrap().1;
        assert_eq!(preset, &saved.preview_colors());
        let mut expected = saved.clone();
        expected.set_dark(dark);
        let saved_colors = &palettes.iter().find(|(name, _)| name == "Mine").unwrap().1;
        assert_eq!(saved_colors, &expected.preview_colors());
        assert_eq!(saved_colors.len(), 6);
    }
}

#[test]
fn profile_previews_reuse_cache() {
    use crate::contracts::settings::SettingsSource;
    use crate::domain::theme::Candidate;

    let saved = Candidate::from_preset("nord").unwrap();
    let mut config = Config::from_data(json!({
        "theme": {"mode": "dark", "savedThemes":
            crate::infrastructure::theme::upsert_saved(&[], "Mine", &saved)}
    }));
    let first = config.palette_colors();
    let cached = config.palette_previews.get().unwrap().as_ptr();
    for _ in 0..10 {
        assert_eq!(config.palette_colors(), first);
        assert_eq!(config.palette_previews.get().unwrap().as_ptr(), cached);
    }
    config.set_key(skwd_config::keys::theme::MODE, json!("light"));
    assert!(config.palette_previews.get().is_none());
    let light = config.palette_colors();
    assert_ne!(light.last(), first.last());
    config.set_key(skwd_config::keys::theme::SAVED_THEMES, json!([]));
    assert!(config.palette_previews.get().is_none());
    assert_eq!(config.palette_colors().len(), skwd_palette::PRESETS.len());
    let snapshot = config.begin_transient();
    let theme = crate::infrastructure::theme::upsert_saved(&[], "Mine", &saved).remove(0);
    config.array_push(skwd_config::keys::theme::SAVED_THEMES, theme);
    assert!(config.palette_previews.get().is_none());
    assert_eq!(config.palette_colors().len(), skwd_palette::PRESETS.len() + 1);
    config.array_remove(skwd_config::keys::theme::SAVED_THEMES, 0);
    assert!(config.palette_previews.get().is_none());
    assert_eq!(config.palette_colors().len(), skwd_palette::PRESETS.len());
    config.restore_transient(snapshot);
}

#[test]
fn theme_view_reuses_previews() {
    use crate::contracts::daemon::{AppThemeStatus, AppThemesResult};
    use crate::domain::theme::Candidate;
    use crate::frontend::settings::{Control, RuntimeStatus, build_tab_with_runtime_status};

    let saved = Candidate::from_preset("nord").unwrap();
    let config = Config::from_data(json!({
        "theme": {"savedThemes":
            crate::infrastructure::theme::upsert_saved(&[], "Mine", &saved)}
    }));
    let apps = AppThemesResult {
        apps: (0..10)
            .map(|idx| AppThemeStatus {
                id: format!("app{idx}"),
                name: format!("App {idx}"),
                installed: true,
                config_found: true,
                config_path: String::new(),
                output_path: String::new(),
                enabled: true,
                state: "applied".into(),
                detail: String::new(),
                can_enable: false,
                can_disable: true,
                can_adopt: false,
                confirmation: None,
                conflicting_output: None,
                review_matches: Vec::new(),
                review_scheme: None,
                template_path: String::new(),
                customized: false,
                can_disconnect: true,
                can_reconnect: false,
            })
            .collect(),
    };
    for _ in 0..3 {
        let cards = build_tab_with_runtime_status(
            "theme",
            &config,
            &[],
            &[],
            &crate::contracts::settings::ModelTask::Idle,
            &[],
            RuntimeStatus { app_themes: Some(&apps), ..RuntimeStatus::default() },
        );
        let profiles: Vec<_> = cards
            .iter()
            .flat_map(|(_, rows)| rows)
            .filter_map(|row| match &row.control {
                Control::Details { rows, .. } => rows.first(),
                _ => None,
            })
            .filter_map(|row| match &row.control {
                Control::Dropdown { options, palettes, .. } => Some((options, palettes)),
                _ => None,
            })
            .collect();
        assert_eq!(profiles.len(), apps.apps.len());
        for (options, palettes) in profiles {
            assert!(options.iter().any(|(name, _)| name == "Mine"));
            assert_eq!(palettes.last().unwrap().1, saved.preview_colors());
        }
        assert!(config.palette_previews.get().is_some());
    }
}

#[test]
fn profile_previews_refresh_reload() {
    use crate::contracts::settings::SettingsSource;
    use crate::domain::theme::Candidate;

    let saved = Candidate::from_preset("nord").unwrap();
    let mut config = Config::from_data(json!({}));
    let dir = tempfile::tempdir().unwrap();
    config.path = dir.path().join("config.json");
    let baseline = config.palette_colors();
    let themes = crate::infrastructure::theme::upsert_saved(&[], "Reloaded", &saved);
    std::fs::write(&config.path, json!({"theme": {"savedThemes": themes}}).to_string()).unwrap();
    assert!(config.reload());
    assert!(config.palette_previews.get().is_none());
    assert_eq!(config.palette_colors().len(), baseline.len() + 1);
    let snapshot = config.begin_transient();
    config.remove_key(skwd_config::keys::theme::SAVED_THEMES);
    assert_eq!(config.palette_colors(), baseline);
    config.restore_transient(snapshot);
    assert!(config.palette_previews.get().is_none());
    assert_eq!(config.palette_colors().len(), baseline.len() + 1);
}

#[test]
fn legacy_profile_keeps_swatches() {
    use crate::contracts::settings::SettingsSource;

    let legacy = json!({
        "name": "Legacy",
        "background": "#161616",
        "surface": "#252525",
        "surfaceText": "#eeeeee",
        "primary": "#ff9933"
    });
    let mut config = Config::from_data(json!({}));
    config.set_key(skwd_config::keys::theme::MODE, json!("light"));
    config.set_key(skwd_config::keys::theme::SAVED_THEMES, json!([legacy.clone()]));
    let colors = config.palette_colors().into_iter().find(|(name, _)| name == "Legacy").unwrap().1;
    assert_eq!(
        colors,
        crate::infrastructure::theme::saved_palettes(&[legacy], None)[0].1.preview_colors()
    );
    assert_eq!(colors[0], "#161616");
    assert_eq!(colors[1], "#252525");
    assert!(colors.contains(&"#ff9933".to_string()));
}

#[test]
fn busy_profile_unchanged() {
    use crate::frontend::settings::SettingsMsg;
    for enabled in [true, false] {
        let mut app = test_app();
        let path = "theme.appProfiles.kitty";
        app.config.set_key(path, json!("dracula"));
        app.daemon.app_themes = Some(crate::contracts::daemon::AppThemesResult {
            apps: vec![crate::contracts::daemon::AppThemeStatus {
                id: "kitty".into(),
                name: "Kitty".into(),
                installed: true,
                config_found: true,
                config_path: String::new(),
                output_path: String::new(),
                enabled,
                state: "busy".into(),
                detail: String::new(),
                can_enable: false,
                can_disable: false,
                can_adopt: false,
                confirmation: None,
                conflicting_output: None,
                review_matches: Vec::new(),
                review_scheme: None,
                template_path: String::new(),
                customized: false,
                can_disconnect: false,
                can_reconnect: false,
            }],
        });
        drain_calls(&app);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(path.into(), "nord".into())));
        assert_eq!(app.config.str_path(path), "dracula");
        assert!(drain_calls(&app).is_empty());
    }
}

#[test]
fn drawing_library_toggles() {
    use crate::contracts::daemon::{TaskCapabilities, TaskState, TaskStatus};
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PrepareAllDrawings)));
    let calls = drain_calls(&app);
    let request =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE).unwrap();
    assert_eq!(request.1["library"], json!(true));

    app.daemon.tasks.update(TaskStatus {
        id: wall_proto::drawing::TASK.into(),
        kind: String::new(),
        label: String::new(),
        state: TaskState::Running,
        progress: 3,
        total: 9,
        detail: String::new(),
        eta: String::new(),
        capabilities: TaskCapabilities::default(),
        counts: None,
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PrepareAllDrawings)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == wall_proto::rpc::TASK_CONTROL
        && params["id"] == json!(wall_proto::drawing::TASK)));
    assert!(!calls.iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE));
}

#[test]
fn drawing_library_row() {
    use crate::contracts::daemon::{TaskCapabilities, TaskState, TaskStatus};
    use crate::frontend::settings::{ActionId, Control};

    let mut app = test_app();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Available,
        failed: 2,
        ..Default::default()
    });
    app.daemon.tasks.update(TaskStatus {
        id: wall_proto::drawing::TASK.into(),
        kind: String::new(),
        label: String::new(),
        state: TaskState::Running,
        progress: 3,
        total: 9,
        detail: String::new(),
        eta: String::new(),
        capabilities: TaskCapabilities::default(),
        counts: None,
    });
    let ctx = app.settings_source_ctx();
    let row = ctx
        .place("library")
        .sections
        .into_iter()
        .flat_map(crate::frontend::settings::Section::into_rows)
        .find(|row| {
            matches!(&row.control, Control::ActionBtn { id: ActionId::PrepareAllDrawings, .. })
        })
        .unwrap();
    let Control::ActionBtn { label, .. } = &row.control else { unreachable!() };
    assert_eq!(label, crate::i18n::tr("settings-drawing-library-stop"));
    assert!(row.desc.contains("3 / 9"));
    assert!(
        row.desc.contains(&crate::i18n::tr_args!("settings-drawing-library-skipped", count => 2))
    );
}

fn clip_task(app: &mut App) {
    use crate::contracts::daemon::{TaskCapabilities, TaskState, TaskStatus};

    app.daemon.tasks.update(TaskStatus {
        id: wall_proto::scene_clip::TASK.into(),
        kind: String::new(),
        label: String::new(),
        state: TaskState::Running,
        progress: 2,
        total: 5,
        detail: String::new(),
        eta: String::new(),
        capabilities: TaskCapabilities::default(),
        counts: None,
    });
}

#[test]
fn live_previews_toggle() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::GenerateLivePreviews)));
    let calls = drain_calls(&app);
    let request =
        calls.iter().find(|(method, _)| method == wall_proto::rpc::SCENE_CLIP_PREPARE).unwrap();
    assert_eq!(request.1["library"], json!(true));

    clip_task(&mut app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::GenerateLivePreviews)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == wall_proto::rpc::TASK_CONTROL
        && params["id"] == json!(wall_proto::scene_clip::TASK)
        && params["action"] == json!("stop")));
    assert!(!calls.iter().any(|(method, _)| method == wall_proto::rpc::SCENE_CLIP_PREPARE));
}

#[test]
fn live_previews_row() {
    use crate::frontend::settings::{ActionId, Control};

    let mut app = test_app();
    clip_task(&mut app);
    let ctx = app.settings_source_ctx();
    let row = ctx
        .place("library")
        .sections
        .into_iter()
        .flat_map(crate::frontend::settings::Section::into_rows)
        .find(|row| {
            matches!(&row.control, Control::ActionBtn { id: ActionId::GenerateLivePreviews, .. })
        })
        .unwrap();
    let Control::ActionBtn { label, .. } = &row.control else { unreachable!() };
    assert_eq!(label, crate::i18n::tr("settings-performance-capture-we-stop"));
    assert!(row.desc.contains("2 / 5"));
}

#[test]
fn bulk_keeps_scope() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::drawing::{SCOPE, SCOPE_VIEW};

    let mut app = test_app();
    app.panels.settings.open = true;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(SCOPE.into(), SCOPE_VIEW.into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::PrepareAllDrawings)));
    assert_eq!(app.config.str_path(SCOPE), SCOPE_VIEW);
}

fn focus_wallpaper_row(app: &mut App, section: &str, wanted: impl Fn(&Control) -> bool) {
    use crate::frontend::settings::{SettingsFocus, place};
    app.panels.settings.open = true;
    app.panels.settings.tab = place::WALLPAPERS.to_string();
    let sections = app.place_source().place(place::WALLPAPERS).sections;
    let index = sections.iter().position(|item| item.id.key == section).expect("section");
    let at = sections[index].rows().position(|row| wanted(&row.control)).expect("row");
    app.panels.settings.open_section = Some(sections[index].id);
    app.panels.settings.section = index;
    app.panels.settings.focus = SettingsFocus::Controls;
    app.panels.settings.focused_control = at;
}

#[test]
fn display_enter_opens_more() {
    use crate::frontend::settings::{SettingsKey, SettingsMsg, live_key};
    let mut app = test_app();
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: String::from("DP-1"),
        ..Default::default()
    }];
    drain_calls(&app);
    focus_wallpaper_row(&mut app, "settings-tab-displays", |control| {
        matches!(control, Control::Display(_))
    });
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert_eq!(app.panels.settings.pop, Some(live_key("DP-1")));
    assert!(app.config.str_path(skwd_config::keys::display::THEME_OUTPUT).is_empty());
    assert!(drain_calls(&app).is_empty());
}

#[test]
fn second_display_more() {
    use crate::frontend::settings::{SettingsKey, SettingsMsg, live_key};
    let mut app = test_app();
    app.daemon.output_statuses = ["DP-1", "DP-2"]
        .map(|name| crate::contracts::daemon::OutputStatus {
            name: String::from(name),
            ..Default::default()
        })
        .to_vec();
    drain_calls(&app);
    focus_wallpaper_row(&mut app, "settings-tab-displays", |control| {
        matches!(control, Control::Display(_))
    });
    let sections = app.place_source().place(crate::frontend::settings::place::WALLPAPERS).sections;
    let displays = sections.iter().find(|item| item.id.key == "settings-tab-displays").unwrap();
    let rows: Vec<_> = displays.rows().collect();
    let last = rows.iter().rposition(|row| matches!(row.control, Control::Display(_))).unwrap();
    app.panels.settings.focused_control = last;
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Activate)));
    assert_eq!(app.panels.settings.pop, Some(live_key("DP-2")));
    assert!(drain_calls(&app).is_empty());
}

#[test]
fn transfer_dialog_restores() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let mut app = test_app();
    app.runtime_state.overlay = Some(iced::window::Id::unique());
    app.panels.settings.open = true;
    let profile = String::from("temporary");
    app.library_session.profile_override = Some(profile.clone());
    app.library_session.filters.reveal = true;
    for (action, done) in [
        (ActionId::ExportConfiguration, Message::ConfigurationExportChosen(Ok(None), None)),
        (ActionId::ImportConfiguration, Message::ConfigurationChosen(Ok(None))),
    ] {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(action.clone())));
        assert!(app.runtime_state.stashed);
        assert!(app.panels.settings.file_picking);

        crate::infrastructure::handoff::take();
        super::functions::send(&mut app, Message::Settings(SettingsMsg::Run(action)));
        assert!(crate::infrastructure::handoff::take().is_empty());

        let _ = update(&mut app, done);
        assert!(!app.runtime_state.stashed);
        assert!(!app.panels.settings.file_picking);
        assert!(app.panels.settings.open);
        assert_eq!(app.library_session.profile_override.as_ref(), Some(&profile));
        assert!(app.library_session.filters.reveal);
    }
}

fn imported_mode() -> Value {
    json!({"components": {"wallpaperSelector": {"displayMode": "hex"}}})
}

fn on_disk(app: &App) -> Value {
    serde_json::from_slice(&std::fs::read(&app.config.path).unwrap()).unwrap()
}

#[test]
fn import_beats_stale_persist() {
    let mut app = test_app();
    let mode = skwd_config::keys::selector::DISPLAY_MODE;
    let pack = std::path::PathBuf::from("look.skwdpack");
    let _ = update(&mut app, Message::ConfigurationChosen(Ok(Some(pack.clone()))));
    let hold = app.config.hold_writes();
    std::fs::write(&app.config.path, imported_mode().to_string()).unwrap();
    app.config.save_key(mode, json!("slices"));
    let _ = update(&mut app, Message::ConfigurationImported(Ok(pack), hold));
    assert_eq!(app.config.str_path(mode), "hex");
    assert_eq!(skwd_config::get(&on_disk(&app), mode), Some(&json!("hex")));
}

#[test]
fn chooser_edits_survive() {
    let mut app = test_app();
    let volume = skwd_config::keys::wallpaper::VOLUME;
    app.config.save_key(volume, json!(33));
    let pack = std::path::PathBuf::from("look.skwdpack");
    let _ = update(&mut app, Message::ConfigurationChosen(Ok(Some(pack))));
    assert_eq!(skwd_config::get(&on_disk(&app), volume), Some(&json!(33)));
}

#[test]
fn import_hold_covers_helm() {
    let mut app = test_app();
    let volume = skwd_config::keys::wallpaper::VOLUME;
    let pack = std::path::PathBuf::from("look.skwdpack");
    crate::infrastructure::handoff::take();
    let _pending = update(&mut app, Message::ConfigurationChosen(Ok(Some(pack))));
    let handed = crate::infrastructure::handoff::take();
    assert_eq!(handed, [crate::infrastructure::handoff::Handoff::HelmImport]);
    let before = crate::infrastructure::config::persisted();
    app.config.save_key(volume, json!(44));
    assert_eq!(crate::infrastructure::config::persisted(), before);
}

#[test]
fn import_cancel_holds_nothing() {
    let mut app = test_app();
    let volume = skwd_config::keys::wallpaper::VOLUME;
    for result in [Ok(None), Err(String::from("picker"))] {
        let _ = update(&mut app, Message::ConfigurationChosen(result));
        let before = crate::infrastructure::config::persisted();
        app.config.save_key(volume, json!(44));
        assert_eq!(crate::infrastructure::config::persisted() - before, 1);
        app.config.save_key(volume, json!(45));
    }
}

#[test]
fn import_error_releases() {
    let mut app = test_app();
    let volume = skwd_config::keys::wallpaper::VOLUME;
    let hold = app.config.hold_writes();
    app.config.save_key(volume, json!(44));
    let _ = update(&mut app, Message::ConfigurationImported(Err(String::from("helm")), hold));
    assert_eq!(skwd_config::get(&on_disk(&app), volume), Some(&json!(44)));
    let before = crate::infrastructure::config::persisted();
    app.config.save_key(volume, json!(45));
    assert_eq!(crate::infrastructure::config::persisted() - before, 1);
}

fn open_wallpapers(app: &mut App, section: &str) {
    use crate::frontend::settings::place;
    app.panels.settings.open = true;
    app.panels.settings.tab = crate::frontend::settings::page::WALLPAPERS_PREPARATION.to_string();
    let sections = app.place_source().place(place::WALLPAPERS).sections;
    assert!(sections.iter().any(|item| item.id.key == section), "section");
    app.init_settings_inputs();
}

fn input_for(app: &App, path: &str) -> Option<String> {
    let place = app.place_source().place(crate::frontend::settings::place::WALLPAPERS);
    place.sections.iter().flat_map(crate::frontend::settings::Section::rows).find_map(|row| {
        match &row.control {
            Control::Number { key, path: found, .. } if found == path => Some(key.clone()),
            _ => None,
        }
    })
}

#[test]
fn typed_input_survives_pins() {
    let mut app = test_app();
    open_wallpapers(&mut app, crate::frontend::settings::TRANSITIONS_SECTION);
    let typed = input_for(&app, skwd_config::keys::transition::PREVIEW_FPS).expect("preview rate");
    app.panels.settings.inputs.insert(typed.clone(), String::from("12"));
    let pinned = |pinned| wall_proto::drawing::Status { pinned, ..Default::default() };
    app.adopt_drawing_status(pinned(2));
    assert_eq!(app.panels.settings.inputs.get(&typed).map(String::as_str), Some("12"));
    app.daemon.drawing = None;
    app.adopt_drawing_status(pinned(0));
    assert_eq!(app.panels.settings.inputs.get(&typed).map(String::as_str), Some("12"));
}

#[test]
fn plan_failure_unlocks_card() {
    let mut app = test_app();
    let (key, _) = open_drawing_card(&mut app);
    app.rpc_error(Pending::TransitionPlan { key }, String::from("unknown transition reason"));
    app.run_tick(Instant::now() + Duration::from_secs(3));
    assert_eq!(card_state(&app), Some(crate::frontend::scene::CardTransition::Default));
}

#[test]
fn coverage_failure_settles() {
    let mut app = test_app();
    open_wallpapers(&mut app, crate::frontend::settings::PREPARING_SECTION);
    app.request_coverage();
    app.daemon.pending.clear();
    app.rpc_error(Pending::DrawingCoverage, String::from("busy"));
    assert_eq!(app.daemon.coverage, Some(crate::frontend::settings::Counted::Unavailable));
    assert!(!app.daemon.again.coverage);
}

fn count_calls(app: &App, wanted: &str) -> usize {
    drain_calls(app).iter().filter(|(method, _)| method == wanted).count()
}

#[test]
fn completed_skips_coverage() {
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    open_wallpapers(&mut app, crate::frontend::settings::PREPARING_SECTION);
    let running = |completed| wall_proto::drawing::Status {
        phase: wall_proto::drawing::Phase::Preparing,
        completed,
        ..Default::default()
    };
    app.adopt_drawing_status(running(0));
    drain_calls(&app);
    let mut plans = 0;
    for completed in 1..20 {
        app.handle_ipc(IpcMsg::Event {
            name: wall_proto::ev::DRAWING_STATUS.into(),
            data: json!(running(completed)),
        });
        app.adopt_drawing_status(running(completed));
        let calls = drain_calls(&app);
        assert!(!calls.iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_COVERAGE));
        plans +=
            calls.iter().filter(|(method, _)| method == wall_proto::rpc::TRANSITION_PLAN).count();
    }
    assert!(plans <= 1, "{plans} plan requests");
}

fn coverage_asks(app: &mut App, tab: &str) -> usize {
    app.panels.settings.open = true;
    let _ = update(app, Message::SetSettingsTab(tab.to_string()));
    count_calls(app, wall_proto::rpc::DRAWING_COVERAGE)
}

fn crossfade_app() -> App {
    let mut app = test_app();
    app.config.save_key(skwd_config::keys::transition::SHADER, json!("crossfade"));
    app
}

#[test]
fn plain_transition_counts() {
    let mut app = crossfade_app();
    open_wallpapers(&mut app, crate::frontend::settings::TRANSITIONS_SECTION);
    app.panels.settings.tab = crate::frontend::settings::place::LAYOUT.to_string();
    drain_calls(&app);
    let wallpapers = crate::frontend::settings::page::WALLPAPERS_PREPARATION;
    assert_eq!(coverage_asks(&mut app, wallpapers), 1);
}

#[test]
fn closed_sections_count() {
    let mut app = crossfade_app();
    drain_calls(&app);
    let wallpapers = crate::frontend::settings::page::WALLPAPERS_PREPARATION;
    assert_eq!(coverage_asks(&mut app, wallpapers), 1);
}

#[test]
fn other_places_skip_count() {
    use crate::frontend::settings::place;
    let mut app = crossfade_app();
    assert_eq!(coverage_asks(&mut app, crate::frontend::settings::page::WALLPAPERS_PREPARATION), 1);
    assert_eq!(coverage_asks(&mut app, place::LAYOUT), 0);
}

#[test]
fn queued_place_counts() {
    use crate::frontend::settings::place;
    let mut app = crossfade_app();
    assert_eq!(coverage_asks(&mut app, place::COLOURS), 0);
    let preparation = crate::frontend::settings::page::WALLPAPERS_PREPARATION;
    let _ = update(&mut app, Message::SetSettingsTab(preparation.to_string()));
    assert!(app.panels.settings.pending.is_some());
    assert_eq!(count_calls(&app, wall_proto::rpc::DRAWING_COVERAGE), 0);
    app.panels.settings.section_anim.snap(1.0);
    let _ = update(&mut app, Message::Noop);
    assert!(app.panels.settings.pending.is_none());
    assert_eq!(count_calls(&app, wall_proto::rpc::DRAWING_COVERAGE), 1);
}

#[test]
fn phase_change_counts() {
    let mut app = test_app();
    open_wallpapers(&mut app, crate::frontend::settings::PREPARING_SECTION);
    let phase = |phase| wall_proto::drawing::Status { phase, ..Default::default() };
    app.adopt_drawing_status(phase(wall_proto::drawing::Phase::Preparing));
    app.daemon.pending.clear();
    drain_calls(&app);
    app.adopt_drawing_status(phase(wall_proto::drawing::Phase::Ready));
    assert_eq!(count_calls(&app, wall_proto::rpc::DRAWING_COVERAGE), 1);
}

fn wanted_app() -> App {
    let mut app = test_app();
    open_wallpapers(&mut app, crate::frontend::settings::PREPARING_SECTION);
    app.daemon.pending.clear();
    drain_calls(&app);
    app
}

#[test]
fn list_recounts() {
    let mut app = wanted_app();
    app.on_list(crate::domain::library::catalog::Catalog::default());
    assert_eq!(count_calls(&app, wall_proto::rpc::DRAWING_COVERAGE), 1);
    let mut closed = test_app();
    drain_calls(&closed);
    closed.on_list(crate::domain::library::catalog::Catalog::default());
    assert_eq!(count_calls(&closed, wall_proto::rpc::DRAWING_COVERAGE), 0);
}

#[test]
fn synced_scan_recounts() {
    let mut app = wanted_app();
    app.on_event(wall_proto::ev::SCAN_DONE, &json!({"count": 0}));
    assert_eq!(count_calls(&app, wall_proto::rpc::DRAWING_COVERAGE), 1);
}

#[test]
fn scan_waits_for_list() {
    let mut app = wanted_app();
    app.on_event(wall_proto::ev::SCAN_DONE, &json!({"count": 5}));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, _)| method == wall_proto::rpc::WALL_LIST));
    assert!(calls.iter().all(|(method, _)| method != wall_proto::rpc::DRAWING_COVERAGE));
}

#[test]
fn chooser_scrolls_to_pin() {
    let mut app = test_app();
    let (key, point) = open_drawing_card(&mut app);
    planned(&mut app, &key, Some(wall_proto::transitions::NONE));
    click(&mut app, point);
    let chooser = app.panels.transition_chooser.as_ref().expect("chooser");
    assert!(chooser.pinned_fraction().is_some_and(|fraction| fraction > 0.5));
    assert!(chooser.unscrolled);
    frame(&mut app, Instant::now() + Duration::from_secs(4), 800.0, 600.0);
    assert!(app.panels.transition_chooser.as_ref().is_some_and(|chooser| !chooser.unscrolled));
}

fn nine_keys() -> Value {
    json!({
        "primary": "#070809", "primaryText": "#101112", "tertiary": "#131415",
        "surface": "#010203", "surfaceText": "#161718", "surfaceVariant": "#040506",
        "surfaceContainer": "#191a1b", "background": "#1c1d1e", "outline": "#1f2021"
    })
}

fn write_palette(app: &App, palette: &Value) {
    let cache = app.config.cache_dir();
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(format!("{cache}/colors.json"), palette.to_string()).unwrap();
}

#[test]
fn theme_done_reads_colours() {
    let mut app = test_app();
    write_palette(&app, &nine_keys());
    app.on_event(wall_proto::ev::THEME_DONE, &json!({"ok": true}));
    assert_eq!(app.theme.colors, Some(nine_keys()));
}

#[test]
fn applied_reads_colours() {
    let mut app = test_app();
    write_palette(&app, &nine_keys());
    app.on_event(wall_proto::ev::APPLIED, &json!({}));
    assert_eq!(app.theme.colors, Some(nine_keys()));
}

#[test]
fn palette_resolves() {
    use paper_control::transitions::SUNLIT_ARCADE;

    let mut app = test_app();
    write_palette(&app, &nine_keys());
    app.on_event(wall_proto::ev::THEME_DONE, &json!({"ok": true}));
    let colours = skwd_config::transition_colours(app.config.root(), app.theme.colors.as_ref());
    let container = paper_control::palette::container_mix([7, 8, 9], [1, 2, 3]);
    assert_eq!(colours.0[SUNLIT_ARCADE], [[1, 2, 3], [4, 5, 6], container]);
}

#[test]
fn picker_ends_drag() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};

    let mut app = test_app();
    let source = skwd_config::colour_key(PHOTO_CUTOUT, skwd_config::keys::transition::COLOR_SOURCE);
    let slot =
        skwd_config::colour_key(PHOTO_CUTOUT, colourable(PHOTO_CUTOUT).unwrap().slots[0].key);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(source, "custom".into())));
    let before = crate::app::update::preview_colours(&mut app);
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Colour(slot.clone(), "#102030".into())));
    app.panels.transition_preview.stop();
    assert_ne!(crate::app::update::preview_colours(&mut app), before);
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Colour(slot.clone(), "#304050".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::ColourPicker(slot)));
    assert!(!app.panels.transition_preview.dragging);
}

#[test]
fn drag_holds_preview() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};

    let mut app = test_app();
    let source = skwd_config::colour_key(PHOTO_CUTOUT, skwd_config::keys::transition::COLOR_SOURCE);
    let slot =
        skwd_config::colour_key(PHOTO_CUTOUT, colourable(PHOTO_CUTOUT).unwrap().slots[0].key);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(source, "custom".into())));
    let before = crate::app::update::preview_colours(&mut app);
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Colour(slot.clone(), "#102030".into())));
    assert_eq!(crate::app::update::preview_colours(&mut app), before);
    let _ = update(&mut app, Message::Settings(SettingsMsg::ColourCommit(slot)));
    assert_ne!(crate::app::update::preview_colours(&mut app), before);
}

#[test]
fn colour_slot_saved() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};

    let mut app = test_app();
    let slot =
        skwd_config::colour_key(PHOTO_CUTOUT, colourable(PHOTO_CUTOUT).unwrap().slots[0].key);
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Colour(slot.clone(), "#102030".into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::ColourCommit(slot.clone())));
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&app.config.path).unwrap()).unwrap();
    assert_eq!(skwd_config::get(&saved, &slot), Some(&json!("#102030")));
}

#[test]
fn colour_source_saved() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::PHOTO_CUTOUT;

    let mut app = test_app();
    let path = skwd_config::colour_key(PHOTO_CUTOUT, skwd_config::keys::transition::COLOR_SOURCE);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(path.clone(), "custom".into())));
    assert_eq!(app.config.str_path(&path), "custom");
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&app.config.path).unwrap()).unwrap();
    assert_eq!(skwd_config::get(&saved, &path), Some(&json!("custom")));
}

#[test]
fn drag_ends_on_switch() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};

    let mut app = test_app();
    let source = skwd_config::colour_key(PHOTO_CUTOUT, skwd_config::keys::transition::COLOR_SOURCE);
    let slot =
        skwd_config::colour_key(PHOTO_CUTOUT, colourable(PHOTO_CUTOUT).unwrap().slots[0].key);
    let shader = skwd_config::keys::transition::SHADER;
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Pick(shader.into(), PHOTO_CUTOUT.into())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(source, "custom".into())));
    let before = crate::app::update::preview_colours(&mut app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Colour(slot, "#102030".into())));
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Pick(shader.into(), "crossfade".into())));
    let expected = skwd_config::transition_colours(app.config.root(), app.theme.colors.as_ref());
    assert_ne!(expected, before);
    assert_eq!(crate::app::update::preview_colours(&mut app), expected);
}

#[test]
fn invalid_otherwise_defaults() {
    use crate::contracts::settings::SettingsSource;

    let mut app = test_app();
    app.config
        .set_key(skwd_config::keys::transition::SHADER, json!(wall_proto::transitions::DRAWING));
    app.config
        .set_key(skwd_config::keys::transition::OTHERWISE, json!(wall_proto::transitions::DRAWING));
    let played = crate::frontend::settings::played_transition(&app.config);
    assert_eq!(played, wall_proto::transitions::CROSSFADE);
    assert_eq!(app.config.text(skwd_config::keys::transition::OTHERWISE), played);
}

#[test]
fn drag_ends_on_fallback() {
    use crate::frontend::settings::SettingsMsg;
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};

    let mut app = test_app();
    let keys = (skwd_config::keys::transition::SHADER, skwd_config::keys::transition::OTHERWISE);
    let source = skwd_config::colour_key(PHOTO_CUTOUT, skwd_config::keys::transition::COLOR_SOURCE);
    let slot =
        skwd_config::colour_key(PHOTO_CUTOUT, colourable(PHOTO_CUTOUT).unwrap().slots[0].key);
    let pick =
        |path: &str, value: &str| Message::Settings(SettingsMsg::Pick(path.into(), value.into()));
    let _ = update(&mut app, pick(keys.0, wall_proto::transitions::DRAWING));
    let _ = update(&mut app, pick(keys.1, PHOTO_CUTOUT));
    let _ = update(&mut app, pick(&source, "custom"));
    let before = crate::app::update::preview_colours(&mut app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Colour(slot, "#102030".into())));
    let _ = update(&mut app, pick(keys.1, "crossfade"));
    let expected = skwd_config::transition_colours(app.config.root(), app.theme.colors.as_ref());
    assert_ne!(expected, before);
    assert_eq!(crate::app::update::preview_colours(&mut app), expected);
}

#[test]
fn processor_confirm_flow() {
    use crate::frontend::components::modal::Choice;
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::drawing;

    let mut app = test_app();
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Invalid,
        pack_path: String::from("/packs/drawing.json"),
        policy: wall_proto::drawing::PackPolicy {
            issue: Some(wall_proto::drawing::PackIssue::GpuRequired),
            ..Default::default()
        },
        ..Default::default()
    });
    let use_processor = Message::Settings(SettingsMsg::Run(ActionId::UseProcessor));
    let _ = update(&mut app, use_processor.clone());
    assert!(asked(&app).is_some());
    answer(&mut app, Choice::Dismiss);
    assert_eq!(asked(&app), None);
    assert!(!app.config.flag_default_config(drawing::CPU_CONFIRMED));
    let _ = update(&mut app, use_processor);
    let _ = drain_calls(&app);
    answer(&mut app, Choice::Confirm);
    assert_eq!(asked(&app), None);
    assert!(app.config.flag_default_config(drawing::CPU_CONFIRMED));
    assert_eq!(app.config.str_path(drawing::DEVICE), "cpu");
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| {
        method == wall_proto::rpc::DRAWING_REGISTER
            && params["path"] == json!("/packs/drawing.json")
    }));
}

#[test]
fn automatic_clears_confirmation() {
    use crate::frontend::settings::SettingsMsg;
    use skwd_config::keys::drawing;

    let mut app = test_app();
    app.config.set_key(drawing::CPU_CONFIRMED, json!(true));
    app.config.set_key(drawing::DEVICE, json!("cpu"));
    let pick = |app: &mut App, device: &str| {
        let _ = update(
            app,
            Message::Settings(SettingsMsg::Pick(drawing::DEVICE.into(), device.into())),
        );
        app.config.flag_default_config(drawing::CPU_CONFIRMED)
    };
    assert!(pick(&mut app, "cpu"));
    assert!(!pick(&mut app, "auto"));
}

fn cached_drawing(app: &mut App) {
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Available,
        cache_bytes: 1 << 20,
        ..Default::default()
    });
}

fn library_action(app: &App, title: &'static str) -> crate::frontend::settings::ActionId {
    let title = crate::i18n::with_language("en-US", || crate::i18n::tr(title));
    let row = crate::i18n::with_language("en-US", || {
        app.settings_source_ctx()
            .place(crate::frontend::settings::place::LIBRARY)
            .sections
            .into_iter()
            .flat_map(crate::frontend::settings::Section::into_rows)
            .find(|row| row.title == title)
    });
    let Some(Control::ActionBtn { id, .. }) = row.map(|row| row.control) else {
        panic!("no {title} action");
    };
    id
}

fn sent(app: &App, method: &str) -> Vec<Value> {
    drain_calls(app)
        .into_iter()
        .filter(|(name, _)| name == method)
        .map(|(_, params)| params)
        .collect()
}

fn run_setting(app: &mut App, id: crate::frontend::settings::ActionId) {
    let _ = update(app, Message::Settings(crate::frontend::settings::SettingsMsg::Run(id)));
}

#[test]
fn library_sends_exclude() {
    use crate::frontend::settings::ActionId;
    for (saved, wanted) in
        [("", None), ("drawing", Some("drawing")), ("subject_first", Some("subject_first"))]
    {
        let mut app = test_app();
        app.config.set_key(skwd_config::keys::drawing::LIBRARY_EXCLUDE, json!(saved));
        drain_calls(&app);
        run_setting(&mut app, ActionId::PrepareAllDrawings);
        let params = sent(&app, wall_proto::rpc::DRAWING_PREPARE).pop().expect("prepare call");
        assert_eq!(params["library"], json!(true));
        assert_eq!(params.get("exclude").and_then(Value::as_str), wanted, "{saved}");
    }
}

#[test]
fn exclude_round_trip() {
    use crate::frontend::settings::{ActionId, SettingsMsg};
    use skwd_config::keys::drawing::LIBRARY_EXCLUDE;
    let mut app = test_app();
    cached_drawing(&mut app);
    app.panels.settings.open = true;
    let pick = SettingsMsg::Pick(LIBRARY_EXCLUDE.into(), "subject_first".into());
    let _ = update(&mut app, Message::Settings(pick));
    assert_eq!(app.config.str_path(LIBRARY_EXCLUDE), "subject_first");
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&app.config.path).unwrap()).unwrap();
    assert_eq!(saved["drawing"]["libraryExclude"], json!("subject_first"));
    let title = crate::i18n::with_language("en-US", || {
        crate::i18n::tr("settings-drawing-library-exclude-label")
    });
    let row = app
        .settings_source_ctx()
        .place(crate::frontend::settings::place::LIBRARY)
        .sections
        .into_iter()
        .flat_map(crate::frontend::settings::Section::into_rows)
        .find(|row| row.title == title)
        .expect("exclude row");
    let Control::Dropdown { current, .. } = row.control else { panic!("not a menu") };
    assert_eq!(current, "subject_first");
    drain_calls(&app);
    run_setting(&mut app, ActionId::PrepareAllDrawings);
    let params = sent(&app, wall_proto::rpc::DRAWING_PREPARE).pop().expect("prepare call");
    assert_eq!(params["exclude"], json!("subject_first"));
}

#[test]
fn remove_asks_first() {
    for (title, side) in [
        ("settings-drawing-remove-drawing-label", "drawing"),
        ("settings-drawing-remove-subject-label", "subject_first"),
    ] {
        let mut app = test_app();
        cached_drawing(&mut app);
        let id = library_action(&app, title);
        drain_calls(&app);
        run_setting(&mut app, id.clone());
        assert!(sent(&app, wall_proto::rpc::DRAWING_REMOVE_CACHE).is_empty(), "{side} armed");
        assert_eq!(app.panels.settings.armed.as_ref(), Some(&id));
        run_setting(&mut app, id);
        let calls = sent(&app, wall_proto::rpc::DRAWING_REMOVE_CACHE);
        assert_eq!(calls, [json!({ "side": side })]);
        assert!(app.panels.settings.armed.is_none());
    }
}

#[test]
fn remove_cancel_sends_nothing() {
    use crate::frontend::settings::ActionId;
    let mut app = test_app();
    cached_drawing(&mut app);
    let id = library_action(&app, "settings-drawing-remove-drawing-label");
    drain_calls(&app);
    run_setting(&mut app, id.clone());
    run_setting(&mut app, ActionId::OpenSection(0));
    assert!(app.panels.settings.armed.is_none());
    run_setting(&mut app, id);
    assert!(sent(&app, wall_proto::rpc::DRAWING_REMOVE_CACHE).is_empty());
}

#[test]
fn stale_status_yields() {
    let mut app = test_app();
    let key = texted_card(&mut app, Some("Harbour"));
    type_text(&mut app, "Dusk");
    let _ = update(&mut app, Message::CardTextSubmit);
    assert_eq!(app.scene.card_text(&key), Some("Dusk"));
    let status = |text: &str| wall_proto::drawing::Status {
        key: key.clone(),
        text: Some(text.to_string()),
        ..Default::default()
    };
    app.adopt_drawing_status(status("Harbour"));
    app.run_tick(Instant::now() + Duration::from_secs(3));
    assert_eq!(app.scene.card_text(&key), Some("Harbour"));
    app.adopt_drawing_status(status("Dusk"));
    app.run_tick(Instant::now() + Duration::from_secs(3));
    assert_eq!(app.scene.card_text(&key), Some("Dusk"));
    assert_eq!(card_text(&app)["text"], "Dusk");
}

#[test]
fn steam_dir_rechecks() {
    use crate::frontend::settings::SettingsMsg;
    let steam = tempfile::tempdir().unwrap();
    let assets = steam.path().join("steamapps/common/wallpaper_engine/assets/shaders");
    std::fs::create_dir_all(assets).unwrap();
    let mut app = test_app();
    let mut woken = assets_channel(&mut app);
    let _ = update(&mut app, Message::ToggleSettings);
    settle_assets(&mut app, &mut woken);
    assert!(app.panels.settings.we_assets_missing);
    let key = skwd_config::keys::paths::STEAM.to_string();
    let raw = steam.path().display().to_string();
    let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key, raw)));
    settle_assets(&mut app, &mut woken);
    assert!(!app.panels.settings.we_assets_missing);
}

#[test]
fn assets_note_refreshes() {
    use crate::frontend::settings::SettingsMsg;
    let assets = tempfile::tempdir().unwrap();
    let shaders = assets.path().join("shaders");
    std::fs::create_dir(&shaders).unwrap();
    let mut app = test_app();
    let mut woken = assets_channel(&mut app);
    app.config.set_key(skwd_config::keys::paths::STEAM_WE_ASSETS, json!(assets.path()));
    let _ = update(&mut app, Message::ToggleSettings);
    settle_assets(&mut app, &mut woken);
    assert!(!app.panels.settings.we_assets_missing);
    std::fs::remove_dir(&shaders).unwrap();
    let key = skwd_config::keys::paths::STEAM_WE_ASSETS.to_string();
    let raw = assets.path().display().to_string();
    let _ = update(&mut app, Message::Settings(SettingsMsg::Input(key, raw)));
    crate::app::update::settings_policy::flush_staged(&mut app);
    settle_assets(&mut app, &mut woken);
    assert!(app.panels.settings.we_assets_missing);
}

#[test]
fn lighter_row_switches() {
    use crate::frontend::settings::{ActionId, SettingsMsg};

    let light = "/usr/share/skwd-deck/models/drawing-light/pack.json";
    let mut app = test_app();
    app.daemon.drawing =
        Some(wall_proto::drawing::Status { light_path: Some(light.into()), ..Default::default() });
    drain_calls(&app);
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::ChooseLighterPack)));
    assert!(!app.panels.settings.file_picking);
    let calls = drain_calls(&app);
    let register = calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_REGISTER);
    assert_eq!(register.map(|(_, params)| &params["path"]), Some(&json!(light)));
}

#[test]
fn added_commands_listed() {
    use crate::frontend::settings::{ActionId, COMMANDS_LIST, Section, SettingsMsg};
    let mut app = test_app();
    let page = crate::frontend::settings::page_key::AUTOMATION_AFTER_EACH_CHANGE;
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from(page)));
    for _ in 0..2 {
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::AddPostCommand)));
    }
    assert_eq!(app.panels.settings.open_section, Some(COMMANDS_LIST));
    let place = app.place_source().place(page);
    let list = place.sections.iter().find(|section| section.id == COMMANDS_LIST).expect("list");
    let commands: Vec<_> = list
        .rows()
        .filter_map(|row| match &row.control {
            Control::TextField { path, .. } => Some(path.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(commands, ["postProcessing.0.command", "postProcessing.1.command"]);
    let removes = list.rows().filter(|row| {
        matches!(row.control, Control::ActionBtn { id: ActionId::RemovePostCommand(_), .. })
    });
    assert_eq!(removes.count(), 2);
    let rest: Vec<_> = place
        .sections
        .iter()
        .filter(|section| section.id != COMMANDS_LIST)
        .flat_map(Section::rows)
        .collect();
    assert!(!rest.iter().any(|row| matches!(row.control, Control::TextField { .. })));
}

#[test]
fn added_output_listed() {
    use crate::frontend::settings::{ActionId, OUTPUTS_LIST, SettingsMsg};
    let mut app = test_app();
    let page = crate::frontend::settings::page_key::COLOURS_APP_THEMES;
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(String::from(page)));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::AddIntegration)));
    assert_eq!(app.panels.settings.open_section, Some(OUTPUTS_LIST));
}
