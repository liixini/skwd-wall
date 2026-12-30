use super::*;
use crate::frontend::arrange::{ArrangeMsg, Pointer};
use skwd_config::keys::selector;
use skwd_config::picker_layout::Size;

fn begin() -> App {
    let mut app = test_app();
    app.scene.viewport = (1280.0, 720.0);
    app.config.set_screen_width(1280.0);
    app.runtime_state.picker_output = Some(String::from("DP-1"));
    app.config
        .select_layout_output(Some(String::from("DP-1")), Size { width: 1280.0, height: 720.0 });
    app.config
        .set_keys(&[
            (selector::FRAME_ENABLED, json!(true)),
            (selector::FRAME_X, json!(10)),
            (selector::FRAME_Y, json!(20)),
            (selector::FRAME_WIDTH, json!(80)),
            (selector::FRAME_HEIGHT, json!(60)),
        ])
        .unwrap();
    app.daemon.output_statuses = ["DP-1", "DP-2"]
        .into_iter()
        .map(|name| crate::contracts::daemon::OutputStatus {
            name: name.to_owned(),
            target: name.to_owned(),
            connected: true,
            width: 1280,
            height: 720,
            logical_width: 1280,
            logical_height: 720,
            ..crate::contracts::daemon::OutputStatus::default()
        })
        .collect();
    app.apply_layout();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    settle(&mut app);
    app
}

fn settle(app: &mut App) {
    for _ in 0..240 {
        crate::app::update::arrange::tick(app, 1.0 / 60.0);
        if app.panels.arrange.is_none() {
            return;
        }
    }
}

fn edit(app: &mut App, message: ArrangeMsg) {
    let _ = update(app, Message::Arrange(message));
    refresh_arrange_outputs(app);
    settle(app);
}

#[test]
fn done_refreshes_inventory() {
    let mut app = begin();
    app.config.set_key(selector::FRAME_X, json!(15));
    app.daemon.output_statuses[0].logical_width = 640;
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    assert_ne!(request, 0);
    assert!(app.config.is_transient());
    let mut fresh = app.daemon.output_statuses.clone();
    fresh[0].logical_width = 1280;
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
}

#[test]
fn editing_cancels_pending_save() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    let _ = update(&mut app, Message::KeyPressed(Key::Named(Named::Tab), Modifiers::empty(), None));
    app.config.set_key(selector::FRAME_X, json!(15));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    let _ = update(
        &mut app,
        Message::KeyPressed(Key::Named(Named::ArrowRight), Modifiers::SHIFT, None),
    );
    let fresh = app.daemon.output_statuses.clone();
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    assert!(app.panels.arrange.is_some());
    assert!(app.config.is_transient());
    edit(&mut app, ArrangeMsg::Done);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
}

#[test]
fn release_keeps_pending_save() {
    let mut app = begin();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    let _ = crate::app::update::update_inner(&mut app, Message::PointerUp);
    let release = ArrangeMsg::Pointer(Pointer::Release([1.0, 1.0]));
    let _ = update(&mut app, Message::Arrange(release));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Pointer(Pointer::Move([0.0, 0.0]))));
    assert_eq!(app.panels.arrange.as_ref().unwrap().outputs.request, request);
    let fresh = app.daemon.output_statuses.clone();
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
}

#[test]
fn navigation_keeps_pending_save() {
    let mut app = begin();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    for pointer in [Pointer::Move([20.0, 20.0]), Pointer::Move([400.0, 300.0]), Pointer::Leave] {
        let _ = update(&mut app, Message::Arrange(ArrangeMsg::Pointer(pointer)));
        assert_eq!(app.panels.arrange.as_ref().unwrap().outputs.request, request);
    }
    let fresh = app.daemon.output_statuses.clone();
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
}

#[test]
fn canceled_reply_stays_canceled() {
    let mut app = begin();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    edit(&mut app, ArrangeMsg::Cancel);
    edit(&mut app, ArrangeMsg::Begin);
    let fresh = app.daemon.output_statuses.clone();
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    assert!(app.panels.arrange.is_some());
    assert!(app.config.is_transient());
}

#[test]
fn failed_inventory_is_retryable() {
    let mut app = begin();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    reject(&mut app, request, "offline");
    assert_eq!(app.panels.arrange.as_ref().unwrap().outputs.request, 0);
    assert!(app.config.is_transient());
    edit(&mut app, ArrangeMsg::Done);
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
}

#[test]
fn changed_draft_cancels_save() {
    let mut app = begin();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    let request = app.panels.arrange.as_ref().unwrap().outputs.request;
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    assert_eq!(app.panels.arrange.as_ref().unwrap().outputs.request, request);
    app.config.set_key(selector::FRAME_X, json!(15));
    let fresh = app.daemon.output_statuses.clone();
    respond(&mut app, request, output_inventory(&fresh));
    let _ = crate::app::update::arrange::inventory::resume(&mut app);
    assert!(app.config.is_transient());
    assert!(app.panels.arrange.is_some());
}

#[test]
fn unknown_inventory_blocks_save() {
    let mut app = begin();
    app.config.set_key(selector::FRAME_X, json!(15));
    app.daemon.output_statuses.clear();
    edit(&mut app, ArrangeMsg::Done);
    assert!(app.panels.arrange.is_some());
}

#[test]
fn resized_source_blocks_save() {
    let mut app = begin();
    app.config.set_key(selector::FRAME_X, json!(15));
    app.daemon.output_statuses[0].logical_width = 1000;
    app.scene.viewport.0 = 1000.0;
    edit(&mut app, ArrangeMsg::Done);
    assert!(app.panels.arrange.is_some());
    let toast = &app.runtime_state.toast.as_ref().unwrap().0;
    assert!(toast.contains(crate::i18n::tr("arrange-source-resized")));
}
