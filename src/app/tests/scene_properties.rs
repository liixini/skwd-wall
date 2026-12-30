use super::*;
use crate::app::overlay::Overlay;

fn scene_wall() -> Value {
    let mut scene = wall("Cool Scene", "we", 5, 1);
    scene["we_id"] = json!("2057951800");
    scene
}

fn rows() -> Value {
    json!({
        "we_id": "2057951800",
        "properties": [
            {"name": "glow", "label": "Glow", "kind": "bool", "value": true, "default": true,
             "order": 1},
            {"name": "zoom", "label": "Zoom", "kind": "slider", "value": 1.0, "default": 1.0,
             "min": 0.5, "max": 3.0, "step": 0.01, "order": 2},
            {"name": "tint", "label": "Tint", "kind": "color", "value": "1 1 1",
             "default": "1 1 1", "order": 3}
        ]
    })
}

fn focus(app: &mut App, name: &str) {
    let index = app
        .library_session
        .filtered
        .iter()
        .position(|&store| app.library_session.library.catalog().items[store as usize].name == name)
        .expect("seeded wallpaper visible");
    app.scene.set_current(index, app.library_session.filtered.len());
}

fn open_on_scene(app: &mut App) -> Vec<(String, Value)> {
    seed(app, &[scene_wall(), wall("a.png", "static", 1, 0)]);
    focus(app, "Cool Scene");
    let _ = update(app, Message::OpenSceneProps);
    drain_calls(app)
}

#[test]
fn scene_opens_static_does_not() {
    let mut app = test_app();
    let calls = open_on_scene(&mut app);
    assert!(app.panels.scene_properties.is_some());
    assert_eq!(
        calls.iter().filter(|(method, _)| method == wall_proto::rpc::WALL_WE_PROPERTIES).count(),
        1
    );
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_WE_PROPERTIES)
        .expect("properties request");
    assert_eq!(params.get("we_id").and_then(Value::as_str), Some("2057951800"));

    app.panels.scene_properties = None;
    focus(&mut app, "a.png");
    let _ = update(&mut app, Message::OpenSceneProps);
    assert!(app.panels.scene_properties.is_none());
    assert!(drain_calls(&app).is_empty());
}

#[test]
fn reply_populates_edits_write_back() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());

    let panel = app.panels.scene_properties.as_ref().expect("panel stays open");
    assert!(!panel.loading);
    assert_eq!(panel.editable_count(), 3);
    assert_eq!(panel.changed_count(), 0);
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Toggle("glow".into())),
    );
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .expect("toggle writes");
    assert_eq!(params.get("name").and_then(Value::as_str), Some("glow"));
    assert_eq!(params.get("value"), Some(&json!(false)));
    assert_eq!(app.panels.scene_properties.as_ref().unwrap().changed_count(), 1);
}

#[test]
fn slider_drag_writes_on_release() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());
    drain_calls(&app);

    for step in [1.5_f64, 2.0, 2.5] {
        let _ = update(
            &mut app,
            Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Slide(
                "zoom".into(),
                step,
            )),
        );
    }
    assert!(drain_calls(&app).is_empty());

    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Commit("zoom".into())),
    );
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .expect("release writes once");
    assert_eq!(params.get("value"), Some(&json!(2.5)));
}

#[test]
fn colour_commits_when_parsed() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());
    drain_calls(&app);

    let colour_input = |text: &str| {
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::ColourInput(
            "tint".into(),
            text.into(),
        ))
    };
    let commit = Message::SceneProps(
        crate::frontend::scene_properties::ScenePropMsg::ColourCommit("tint".into()),
    );

    let _ = update(&mut app, colour_input("0.5 0"));
    let _ = update(&mut app, commit.clone());
    assert!(drain_calls(&app).is_empty());

    let _ = update(&mut app, colour_input("0.25 0.5 0.75"));
    let _ = update(&mut app, commit);
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .expect("colour writes");
    assert_eq!(params.get("value"), Some(&json!("0.250 0.500 0.750")));
}

#[test]
fn colour_commit_clamps() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());
    drain_calls(&app);
    let tint = || String::from("tint");
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::ColourInput(
            tint(),
            String::from("1 -2 17"),
        )),
    );
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::ColourCommit(tint())),
    );
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .expect("colour writes");
    assert_eq!(params.get("value"), Some(&json!("1.000 0.000 1.000")));
}

#[test]
fn colour_rejects_nan() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());
    drain_calls(&app);
    let tint = || String::from("tint");
    for text in ["nan 0 0", "0 inf 0"] {
        let input = crate::frontend::scene_properties::ScenePropMsg::ColourInput(
            tint(),
            String::from(text),
        );
        let _ = update(&mut app, Message::SceneProps(input));
        let commit = crate::frontend::scene_properties::ScenePropMsg::ColourCommit(tint());
        let _ = update(&mut app, Message::SceneProps(commit));
    }
    let writes = drain_calls(&app)
        .iter()
        .filter(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .count();
    assert_eq!(writes, 0);
}

#[test]
fn reset_clears_escape_closes() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(&mut app, id, rows());
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Reset),
    );
    let calls = drain_calls(&app);
    let (_, params) = calls
        .iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .expect("reset writes");
    assert_eq!(params.get("reset").and_then(Value::as_bool), Some(true));
    assert!(params.get("name").is_none());

    assert_eq!(app.topmost_overlay(), Some(Overlay::SceneProperties));
    assert!(app.close_topmost_overlay());
    assert!(app.panels.scene_properties.is_none());
}

#[test]
fn failed_request_surfaces_error() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    reject(&mut app, id, "no such item");
    let panel = app.panels.scene_properties.as_ref().expect("panel stays open");
    assert!(!panel.loading);
    assert!(panel.error.as_deref().is_some_and(|error| error.contains("no such item")));
}

#[test]
fn save_reply_preserves_a_later_slider_drag_and_colour_draft() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = *app.daemon.pending.keys().next().unwrap();
    respond(&mut app, id, rows());
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Toggle("glow".into())),
    );
    let save_id = *app.daemon.pending.keys().next().unwrap();
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Slide(
            "zoom".into(),
            2.5,
        )),
    );
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::ColourInput(
            "tint".into(),
            "0.25 0".into(),
        )),
    );
    let mut saved = rows();
    saved["properties"][0]["value"] = json!(false);
    respond(&mut app, save_id, saved);
    let panel = app.panels.scene_properties.as_ref().unwrap();
    assert_eq!(panel.row("zoom").unwrap().value.number(), 2.5);
    assert_eq!(panel.colour_draft("tint"), Some("0.25 0"));
    drain_calls(&app);

    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Commit("zoom".into())),
    );
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| {
        method == wall_proto::rpc::WALL_SET_WE_PROPERTY && params["value"] == json!(2.5)
    }));
}

#[test]
fn colour_slider_writes_the_whole_colour_on_release() {
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = *app.daemon.pending.keys().next().unwrap();
    respond(&mut app, id, rows());
    drain_calls(&app);
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::ColourSlide(
            "tint".into(),
            1,
            0.25,
        )),
    );
    assert!(drain_calls(&app).is_empty());
    assert_eq!(
        app.panels.scene_properties.as_ref().unwrap().colour_draft("tint"),
        Some("1.000 0.250 1.000")
    );
    let _ = update(
        &mut app,
        Message::SceneProps(crate::frontend::scene_properties::ScenePropMsg::Commit("tint".into())),
    );
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| {
        method == wall_proto::rpc::WALL_SET_WE_PROPERTY
            && params["value"] == json!("1.000 0.250 1.000")
    }));
}

#[test]
fn fps_override_and_default_write_without_author_properties() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    open_on_scene(&mut app);
    let id = *app.daemon.pending.keys().next().unwrap();
    respond(
        &mut app,
        id,
        json!({"we_id":"2057951800", "properties":[], "fps":null, "global_fps":30}),
    );
    assert_eq!(app.panels.scene_properties.as_ref().unwrap().editable_count(), 1);
    drain_calls(&app);
    let _ = update(&mut app, Message::SceneProps(ScenePropMsg::FpsSlide(15)));
    assert!(drain_calls(&app).is_empty());
    let _ = update(&mut app, Message::SceneProps(ScenePropMsg::FpsCommit));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY
        && params
            == &json!({"we_id":"2057951800", "fps":15, "locale": crate::i18n::active_tag()})));
    let _ = update(&mut app, Message::SceneProps(ScenePropMsg::Fps(None)));
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, params)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY
        && params
            == &json!({"we_id":"2057951800", "fps":null, "locale": crate::i18n::active_tag()})));
    assert_eq!(app.panels.scene_properties.as_ref().unwrap().fps, None);
}

pub(super) fn load_rows(app: &mut App, mut rows: Value) {
    rows["we_id"] = rows_we_id();
    loaded(app, rows);
}

fn rows_we_id() -> Value {
    rows()["we_id"].clone()
}

fn loaded(app: &mut App, rows: Value) {
    open_on_scene(app);
    let id = app.daemon.pending.keys().copied().next().expect("tracked request");
    respond(app, id, rows);
    drain_calls(app);
}

fn scene(app: &mut App, message: crate::frontend::scene_properties::ScenePropMsg) {
    let _ = update(app, Message::SceneProps(message));
}

fn written(app: &App) -> Option<Value> {
    drain_calls(app)
        .into_iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .and_then(|(_, params)| params.get("value").cloned())
}

#[test]
fn text_choice_writes_text() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(
        &mut app,
        json!({"we_id": "2057951800", "properties": [
            {"name": "hours", "label": "Hours", "kind": "combo", "value": "12h", "default": "12h",
             "options": [{"label": "12", "value": 12.0, "authored": "12h"},
                         {"label": "24", "value": 24.0, "authored": "24h"}]},
            {"name": "late", "label": "Late", "kind": "text", "condition": "hours.value == '24h'"}
        ]}),
    );
    assert_eq!(app.panels.scene_properties.as_ref().unwrap().shown_rows().len(), 1);
    scene(&mut app, ScenePropMsg::Choose("hours".into(), 1));
    assert_eq!(written(&app), Some(json!("24h")));
    let panel = app.panels.scene_properties.as_ref().unwrap();
    assert_eq!(panel.shown_rows().len(), 2);
    assert_eq!(panel.changed_count(), 1);
}

#[test]
fn typed_number_clamps() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, rows());
    for (typed, value) in [("2.75", json!(2.75)), ("9", json!(3.0)), ("-1", json!(0.5))] {
        scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
        assert!(app.panels.scene_properties.as_ref().unwrap().draft("zoom").is_some());
        scene(&mut app, ScenePropMsg::FieldInput("zoom".into(), typed.into()));
        scene(&mut app, ScenePropMsg::FieldCommit);
        assert_eq!(written(&app), Some(value), "{typed}");
        assert!(app.panels.scene_properties.as_ref().unwrap().draft.is_none());
    }
    scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
    scene(&mut app, ScenePropMsg::FieldInput("zoom".into(), "abc".into()));
    scene(&mut app, ScenePropMsg::FieldCommit);
    assert_eq!(written(&app), None);
}

#[test]
fn escape_cancels_number() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, rows());
    scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
    let _ = update(&mut app, Message::Exit);
    let panel = app.panels.scene_properties.as_ref().expect("sheet stays open");
    assert!(panel.draft.is_none());
    assert_eq!(written(&app), None);
    let _ = update(&mut app, Message::Exit);
    assert!(app.panels.scene_properties.is_none());
}

#[test]
fn slider_snaps_to_step() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(
        &mut app,
        json!({"we_id": "2057951800", "properties": [
            {"name": "count", "label": "Count", "kind": "slider", "value": 2, "default": 2,
             "min": 0, "max": 10}
        ]}),
    );
    scene(&mut app, ScenePropMsg::Slide("count".into(), 4.4));
    scene(&mut app, ScenePropMsg::Commit("count".into()));
    assert_eq!(written(&app), Some(json!(4.0)));
}

#[test]
fn groups_fold() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(
        &mut app,
        json!({"we_id": "2057951800", "properties": [
            {"name": "look", "label": "Look", "kind": "group", "order": 1},
            {"name": "glow", "label": "Glow", "kind": "bool", "value": true, "order": 2},
            {"name": "end", "kind": "groupend", "order": 3},
            {"name": "open", "label": "Open", "kind": "group", "open": true, "order": 4},
            {"name": "zoom", "label": "Zoom", "kind": "slider", "value": 1, "order": 5}
        ]}),
    );
    let names = |app: &App| -> Vec<String> {
        let panel = app.panels.scene_properties.as_ref().unwrap();
        panel.shown_rows().iter().map(|row| row.name.clone()).collect()
    };
    assert_eq!(names(&app), ["look", "open", "zoom"]);
    scene(&mut app, ScenePropMsg::ToggleGroup("look".into()));
    assert_eq!(names(&app), ["look", "glow", "open", "zoom"]);
    assert_eq!(app.panels.scene_properties.as_ref().unwrap().editable_count(), 2);
}

fn input_rows() -> Value {
    json!({"we_id": "2057951800", "properties": [
        {"name": "glow", "label": "Glow", "kind": "bool", "value": true, "default": true, "order": 1},
        {"name": "caption", "label": "Caption", "kind": "textinput", "value": "Hi", "default": "Hi", "order": 2},
        {"name": "photo", "label": "Photo", "kind": "scenetexture", "value": "", "default": "", "order": 3},
        {"name": "launch", "label": "Launch", "kind": "usershortcut", "value": "", "default": "", "order": 4},
        {"name": "zoom", "label": "Zoom", "kind": "slider", "value": 1.0, "default": 1.0,
         "min": 0.5, "max": 3.0, "step": 0.01, "order": 5}
    ]})
}

fn writes(app: &App) -> Vec<(String, Value)> {
    drain_calls(app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::WALL_SET_WE_PROPERTY)
        .map(|(_, params)| {
            (params["name"].as_str().unwrap_or_default().to_owned(), params["value"].clone())
        })
        .collect()
}

#[test]
fn text_commits_on_blur() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), " Hello 1.50 ".into()));
    assert_eq!(writes(&app), []);
    scene(&mut app, ScenePropMsg::Toggle("glow".into()));
    let written = writes(&app);
    assert_eq!(written[0], ("caption".into(), json!(" Hello 1.50 ")));
    assert_eq!(written[1].0, "glow");
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), "Bye".into()));
    scene(&mut app, ScenePropMsg::FieldCommit);
    assert_eq!(writes(&app), [("caption".into(), json!("Bye"))]);
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), "Dropped".into()));
    let _ = update(&mut app, Message::Exit);
    assert_eq!(writes(&app), []);
    assert!(app.panels.scene_properties.is_some());
}

#[test]
fn next_field_commits() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), "First".into()));
    scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
    scene(&mut app, ScenePropMsg::FieldInput("zoom".into(), "2".into()));
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), "Second".into()));
    assert_eq!(writes(&app), [("caption".into(), json!("First")), ("zoom".into(), json!(2.0))]);
}

#[test]
fn number_blur_commits() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
    scene(&mut app, ScenePropMsg::FieldInput("zoom".into(), "2.5".into()));
    scene(&mut app, ScenePropMsg::EditNumber("zoom".into()));
    assert_eq!(writes(&app), [("zoom".into(), json!(2.5))]);
}

#[test]
fn texture_path_written() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, input_rows());
    let picked = std::path::PathBuf::from("/home/me/Pictures/sky.png");
    scene(&mut app, ScenePropMsg::TextureChosen("photo".into(), Ok(Some(picked))));
    assert_eq!(writes(&app), [("photo".into(), json!("/home/me/Pictures/sky.png"))]);
    let row = app.panels.scene_properties.as_ref().unwrap().row("photo").unwrap().clone();
    assert!(row.file_set());
    scene(&mut app, ScenePropMsg::ClearFile("photo".into()));
    assert_eq!(writes(&app), [("photo".into(), Value::Null)]);
}

#[test]
fn shortcut_needs_confirmation() {
    use crate::domain::scene_properties::ShortcutKind;
    use crate::frontend::scene_properties::{ScenePropMsg, ShortcutStep};
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::EditShortcut("launch".into()));
    scene(&mut app, ScenePropMsg::ShortcutKind(ShortcutKind::Web));
    scene(&mut app, ScenePropMsg::ShortcutPath("example.com".into()));
    scene(&mut app, ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply));
    assert_eq!(writes(&app), []);
    let ask = crate::app::helpers::modal::shown(&app).expect("confirmation");
    assert_eq!(ask.title, "Allow Skwd-wall to run this shortcut?");
    assert!(ask.prose().contains("example.com"), "{}", ask.prose());
    assert!(ask.prose().contains("Security notice:"), "{}", ask.prose());
    scene(&mut app, ScenePropMsg::ShortcutAllowed(ShortcutStep::Test));
    let tested: Vec<_> = drain_calls(&app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::WALL_TEST_WE_SHORTCUT)
        .collect();
    assert_eq!(
        tested[0].1["value"],
        json!({"kind": "web", "path": "example.com", "arguments": ""})
    );
    scene(&mut app, ScenePropMsg::ShortcutAllowed(ShortcutStep::Apply));
    assert_eq!(
        writes(&app),
        [("launch".into(), json!({"kind": "web", "path": "example.com", "arguments": ""}))]
    );
    assert!(app.panels.scene_properties.as_ref().unwrap().shortcut.is_none());
}

#[test]
fn shortcut_kind_resets() {
    use crate::domain::scene_properties::ShortcutKind;
    use crate::frontend::scene_properties::{ScenePropMsg, ShortcutStep};
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::EditShortcut("launch".into()));
    scene(&mut app, ScenePropMsg::ShortcutKind(ShortcutKind::File));
    scene(&mut app, ScenePropMsg::ShortcutPath("/usr/bin/tool".into()));
    scene(&mut app, ScenePropMsg::ShortcutArguments("--x".into()));
    scene(&mut app, ScenePropMsg::ShortcutKind(ShortcutKind::Command));
    let draft = app.panels.scene_properties.as_ref().unwrap().shortcut.clone().unwrap();
    assert_eq!((draft.path.as_str(), draft.arguments.as_str()), ("", ""));
    scene(&mut app, ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply));
    assert!(crate::app::helpers::modal::shown(&app).is_none());
    assert_eq!(writes(&app), [("launch".into(), Value::Null)]);
}

#[test]
fn link_asks_first() {
    use crate::frontend::scene_properties::ScenePropMsg;
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::OpenLink("https://example.com/".into()));
    let ask = crate::app::helpers::modal::shown(&app).expect("link warning");
    assert!(ask.prose().contains("https://example.com/"));
    assert!(crate::infrastructure::handoff::take().is_empty());
    scene(&mut app, ScenePropMsg::LinkAllowed("https://example.com/".into()));
    assert_eq!(
        crate::infrastructure::handoff::take(),
        [crate::infrastructure::handoff::Handoff::OpenLink]
    );
}

fn typed_probe(harness: &mut super::settings_sweep::Harness, name: &str) -> iced::Point {
    let suffix = format!(".{name}");
    let found = harness.probe().into_iter().find(|item| {
        item.gesture == crate::frontend::ui::probe::Gesture::Type
            && item.instance.ends_with(&suffix)
    });
    super::settings_sweep::centre(&found.expect("typed field"))
}

fn sidebar(harness: &mut super::settings_sweep::Harness) -> iced::Point {
    let reset = harness.probe().into_iter().find(|item| item.function.contains("reset"));
    let bounds = reset.expect("restore defaults").bounds;
    iced::Point::new(bounds.center().x, bounds.y + bounds.height * 4.0)
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn sidebar_press_commits() {
    use super::settings_sweep::{Harness, click, settle};
    use crate::frontend::scene_properties::ScenePropMsg;
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = test_app();
    loaded(&mut app, input_rows());
    scene(&mut app, ScenePropMsg::FieldInput("caption".into(), "Oslo".into()));
    settle(&mut app);
    let mut harness = Harness::over(app);
    let field = typed_probe(&mut harness, "caption");
    click(&mut harness, field);
    assert_eq!(writes(&harness.app), []);
    let away = sidebar(&mut harness);
    click(&mut harness, away);
    assert_eq!(writes(&harness.app), [("caption".into(), json!("Oslo"))]);
    let _ = update(&mut harness.app, Message::SceneProps(ScenePropMsg::EditNumber("zoom".into())));
    let typed = ScenePropMsg::FieldInput("zoom".into(), "2.5".into());
    let _ = update(&mut harness.app, Message::SceneProps(typed));
    let mut harness = Harness::over(harness.app);
    let field = typed_probe(&mut harness, "zoom");
    click(&mut harness, field);
    assert_eq!(writes(&harness.app), []);
    let away = sidebar(&mut harness);
    click(&mut harness, away);
    assert_eq!(writes(&harness.app), [("zoom".into(), json!(2.5))]);
}

const FILLER_ROWS: usize = 14;

fn long_rows() -> Value {
    let mut rows = input_rows();
    let filler = (0..FILLER_ROWS).map(|index| {
        let name = format!("filler{index}");
        json!({"name": name, "label": name, "kind": "bool", "value": true, "default": true,
               "order": 10 + index})
    });
    rows["properties"].as_array_mut().unwrap().extend(filler);
    rows
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn modal_keeps_sheet_scroll() {
    use super::settings_sweep::{Harness, settle};
    use crate::domain::scene_properties::ShortcutKind;
    use crate::frontend::scene_properties::{ScenePropMsg, ShortcutStep};
    const MARK: &str = "toggle.glow";
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = test_app();
    loaded(&mut app, long_rows());
    settle(&mut app);
    let mut harness = Harness::over(app);
    let top = harness.probe().into_iter().find(|item| item.instance == MARK).unwrap().bounds.y;
    let row = harness.reveal(&format!("toggle.filler{}", FILLER_ROWS - 1));
    assert!(row.is_some(), "last row reachable");
    let scrolled = |harness: &mut Harness| {
        harness.probe().into_iter().find(|item| item.instance == MARK).unwrap().bounds.y
    };
    let before = scrolled(&mut harness);
    assert!(before < top, "sheet scrolled: {before} against {top}");
    let send = |harness: &mut Harness, message: ScenePropMsg| {
        let _ = update(&mut harness.app, Message::SceneProps(message));
    };
    send(&mut harness, ScenePropMsg::EditShortcut("launch".into()));
    send(&mut harness, ScenePropMsg::ShortcutKind(ShortcutKind::Web));
    send(&mut harness, ScenePropMsg::ShortcutPath("example.com".into()));
    send(&mut harness, ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply));
    assert!(crate::app::helpers::modal::shown(&harness.app).is_some());
    harness.feed(&[]);
    assert_eq!(scrolled(&mut harness), before, "scroll survives the modal");
    send(&mut harness, ScenePropMsg::ShortcutAllowed(ShortcutStep::Apply));
    harness.feed(&[]);
    assert_eq!(scrolled(&mut harness), before, "scroll survives Allow");
}
