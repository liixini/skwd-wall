use super::*;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::frontend::arrange::{ArrangeMsg, Object, StudioMsg};
use crate::infrastructure::handoff::{self, Handoff};

const SETTLE: usize = 240;

fn playing(shader: &str) -> (App, String, String) {
    let mut app = app_from(json!({"transition": {"shader": shader}}));
    app.scene.viewport = (1366.0, 768.0);
    seed(&mut app, &[static_wall("left.png", 10), static_wall("right.png", 200)]);
    let selected = app.selected_item().expect("selection").clone();
    let applied =
        app.library_session.library.catalog().items.iter().find(|item| item.key != selected.key);
    let applied = applied.expect("other wallpaper").clone();
    app.daemon.output_statuses = vec![OutputStatus {
        name: "DP-1".into(),
        kind: MediaKind::Static,
        path: applied.path.clone(),
        ..Default::default()
    }];
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    for message in [StudioMsg::Object(Object::Transitions), StudioMsg::Play] {
        let _ = update(&mut app, Message::Arrange(ArrangeMsg::Studio(message)));
    }
    drain_calls(&app);
    handoff::take();
    (app, selected.key, applied.key)
}

fn pair_asks(app: &App) -> Vec<Value> {
    let calls = drain_calls(app).into_iter();
    calls
        .filter(|(method, _)| method == wall_proto::rpc::TRANSITION_PAIR)
        .map(|(_, params)| params)
        .collect()
}

fn pair_id(app: &App) -> u64 {
    let mut asked = app.daemon.pending.iter();
    let found = asked.find(|(_, pending)| matches!(pending, Pending::TransitionPair { .. }));
    *found.expect("pair pending").0
}

fn started() -> bool {
    handoff::take().contains(&Handoff::TransitionPreview)
}

#[test]
fn analysed_play_waits() {
    let (mut app, selected, applied) = playing(paper_control::transitions::TOPO_LINES);
    run_frames(&mut app, 3);
    assert_eq!(pair_asks(&app), vec![json!({"from": selected, "to": applied})]);
    assert!(!started(), "waits for answer");
    let unready = json!({"state": "unready", "reason": "not_prepared"});
    let id = pair_id(&app);
    respond(&mut app, id, json!({"from": unready, "to": unready}));
    run_frames(&mut app, 1);
    assert!(started());
    assert!(pair_asks(&app).is_empty());
}

#[test]
fn second_play_ignored() {
    let (mut app, selected, applied) = playing(paper_control::transitions::TOPO_LINES);
    run_frames(&mut app, 1);
    assert_eq!(pair_asks(&app), vec![json!({"from": selected, "to": applied})]);
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Studio(StudioMsg::Play)));
    run_frames(&mut app, 3);
    assert!(pair_asks(&app).is_empty(), "no second ask");
    assert!(app.studio_plays(), "still on");
}

#[test]
fn play_ends_with_preview() {
    let (mut app, ..) = playing(wall_proto::transitions::CROSSFADE);
    assert!(app.studio_plays(), "on after press");
    app.config.set_key(skwd_config::keys::transition::ENABLED, json!(false));
    run_frames(&mut app, 2);
    assert!(!app.studio_plays(), "off after end");
}

#[test]
fn plain_play_asks_nothing() {
    let (mut app, ..) = playing(wall_proto::transitions::CROSSFADE);
    run_frames(&mut app, 1);
    assert!(pair_asks(&app).is_empty());
    assert!(started());
}

#[test]
fn old_daemon_plays_stock() {
    let (mut app, ..) = playing(paper_control::transitions::TOPO_LINES);
    run_frames(&mut app, 1);
    let id = pair_id(&app);
    reject_with_code(&mut app, id, -32601, "method not found");
    run_frames(&mut app, 1);
    assert!(started());
    assert!(app.runtime_state.toast.is_none());
}
