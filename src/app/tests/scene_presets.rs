use super::*;
use crate::domain::scene_properties::{Pasted, ScenePresets};
use crate::frontend::scene_properties::{PresetPanel, PresetView, ScenePropMsg};

fn scene_wall() -> Value {
    let mut scene = wall("Cool Scene", "we", 5, 1);
    scene["we_id"] = json!("2057951800");
    scene
}

fn opened(app: &mut App) {
    seed(app, &[scene_wall()]);
    let index = app.library_session.filtered.iter().position(|_| true).expect("seeded");
    app.scene.set_current(index, app.library_session.filtered.len());
    let _ = update(app, Message::OpenSceneProps);
    let id = app.daemon.pending.keys().copied().next().expect("properties request");
    respond(
        app,
        id,
        json!({"we_id": "2057951800", "properties": [
            {"name": "rate", "kind": "slider", "value": 40, "default": 100, "origin": "builtin"},
            {"name": "alignment", "kind": "combo", "value": 1, "default": 0, "origin": "builtin"}
        ]}),
    );
    drain_calls(app);
}

fn scene(app: &mut App, message: ScenePropMsg) {
    let _ = update(app, Message::SceneProps(message));
}

fn sent(app: &App, method: &str) -> Option<Value> {
    drain_calls(app).into_iter().find(|(name, _)| name == method).map(|(_, params)| params)
}

#[test]
fn same_name_asks() {
    let mut app = test_app();
    opened(&mut app);
    let panel = app.panels.scene_properties.as_mut().unwrap();
    panel.presets = ScenePresets { local: vec!["Night".into()], ..ScenePresets::default() };
    scene(&mut app, ScenePropMsg::PresetOpen(PresetView::Save));
    scene(&mut app, ScenePropMsg::PresetName(" Night ".into()));
    scene(&mut app, ScenePropMsg::PresetSave);
    assert!(crate::app::helpers::modal::shown(&app).is_some());
    assert!(sent(&app, wall_proto::rpc::WALL_SAVE_WE_PRESET).is_none());
    scene(&mut app, ScenePropMsg::PresetOverwrite);
    let params = sent(&app, wall_proto::rpc::WALL_SAVE_WE_PRESET).expect("save sent");
    assert_eq!(params["name"], "Night");
}

#[test]
fn pasted_settings_apply() {
    let mut app = test_app();
    opened(&mut app);
    scene(&mut app, ScenePropMsg::PresetOpen(PresetView::Share));
    scene(&mut app, ScenePropMsg::SharePasted(Some("{\"rate\": 70}".into())));
    let panel = app.panels.scene_properties.as_ref().unwrap();
    assert!(matches!(
        panel.preset,
        Some(PresetPanel::Share { pasted: Some(Pasted::Ready { count: 1, .. }), .. })
    ));
    scene(&mut app, ScenePropMsg::ShareApply);
    let params = sent(&app, wall_proto::rpc::WALL_LOAD_WE_PRESET).expect("load sent");
    assert_eq!(params["values"], json!({"rate": 70}));
}

#[test]
fn apply_all_sends_shared() {
    let mut app = test_app();
    opened(&mut app);
    scene(&mut app, ScenePropMsg::PresetOpen(PresetView::Defaults));
    scene(&mut app, ScenePropMsg::DefaultToggle(1));
    scene(&mut app, ScenePropMsg::DefaultApply);
    let params = sent(&app, wall_proto::rpc::WALL_SET_WE_DEFAULTS).expect("defaults sent");
    assert_eq!(params["values"], json!({"alignment": 1.0, "rate": 40.0}));
    assert_eq!(params["everywhere"], true);
}
