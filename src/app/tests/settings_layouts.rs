use skwd_config::keys::selector as sel;

use crate::contracts::settings::DEFAULT_CORNER;

use super::*;
use crate::frontend::arrange::ArrangeMsg;
use crate::frontend::components::modal::Choice;
use crate::frontend::settings::{
    ActionId, LAYOUT_NAME_KEY, PREMADE_KEY, SAVED_KEY, SettingsKey, SettingsMsg,
};

fn opened() -> App {
    let mut app = test_app();
    let _ = update(&mut app, Message::ToggleSettings);
    app
}

fn run(app: &mut App, id: ActionId) {
    let _ = update(app, Message::Settings(SettingsMsg::Run(id)));
}

fn pick(app: &mut App, path: &str, at: usize) {
    let _ = update(app, Message::Settings(SettingsMsg::Pick(path.into(), at.to_string())));
}

fn toast(app: &App) -> Option<&str> {
    app.runtime_state.toast.as_ref().map(|(text, _)| text.as_str())
}

#[test]
fn opening_seeds_layout() {
    let app = opened();
    let view = app.config.saved_layouts_view();
    assert_eq!(view.names.len(), 1);
    assert!(!view.dirty());
}

fn dirtied() -> App {
    let mut app = opened();
    run(&mut app, ActionId::SaveLayoutAs);
    app.config.set_key(sel::VISIBLE_COUNT, json!(9));
    app
}

#[test]
fn dirty_switch_asks() {
    let mut app = dirtied();
    pick(&mut app, SAVED_KEY, 0);
    assert!(asked(&app).is_some());
    assert_eq!(app.config.saved_layouts_view().active, Some(1));
    answer(&mut app, Choice::Dismiss);
    assert_eq!(asked(&app), None);
    assert_eq!(app.config.saved_layouts_view().active, Some(1));
    assert!(app.config.saved_layouts_view().dirty());
}

#[test]
fn discard_drops_changes() {
    let mut app = dirtied();
    pick(&mut app, SAVED_KEY, 0);
    answer(&mut app, Choice::Alternative);
    assert_eq!(app.config.saved_layouts_view().active, Some(0));
    pick(&mut app, SAVED_KEY, 1);
    assert_eq!(asked(&app), None);
    assert_ne!(app.config.num_path(sel::VISIBLE_COUNT), 9.0);
}

#[test]
fn save_first_keeps_changes() {
    let mut app = dirtied();
    pick(&mut app, SAVED_KEY, 0);
    answer(&mut app, Choice::Confirm);
    assert_eq!(app.config.saved_layouts_view().active, Some(0));
    pick(&mut app, SAVED_KEY, 1);
    assert_eq!(app.config.num_path(sel::VISIBLE_COUNT), 9.0);
}

fn escape(app: &mut App) {
    let key = iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape);
    let _ = update(app, Message::KeyPressed(key, iced::keyboard::Modifiers::empty(), None));
    let mut now = app.runtime_state.clock.now();
    tick_frames(app, &mut now, CLOSE_FRAMES);
}

#[test]
fn escape_cancels() {
    let mut app = dirtied();
    pick(&mut app, SAVED_KEY, 0);
    escape(&mut app);
    assert_eq!(asked(&app), None);
    assert!(app.panels.settings.open);
    assert_eq!(app.config.saved_layouts_view().active, Some(1));
}

#[test]
fn keep_modal_copy() {
    crate::i18n::with_language("en-US", || {
        let mut app = dirtied();
        pick(&mut app, SAVED_KEY, 0);
        let ask = crate::app::helpers::modal::shown(&app).expect("modal");
        assert_eq!(ask.title, "Keep your 1 change?");
        assert!(ask.prose().contains("My layout 2"), "{}", ask.prose());
        let labels = [&ask.dismiss.as_ref().expect("dismiss").label, &ask.confirm.label];
        assert_eq!(labels, ["Cancel", "Save first"]);
        assert_eq!(ask.alternative.as_ref().map(|answer| answer.label.as_str()), Some("Discard"));
    });
}

#[test]
fn studio_answers_modal() {
    let mut app = dirtied();
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    assert!(app.panels.arrange.is_some());
    pick(&mut app, SAVED_KEY, 0);
    escape(&mut app);
    assert!(app.panels.arrange.is_some());
    assert_eq!(app.config.saved_layouts_view().active, Some(1));
    pick(&mut app, SAVED_KEY, 0);
    answer(&mut app, Choice::Confirm);
    assert!(app.panels.arrange.is_some());
    assert_eq!(app.config.saved_layouts_view().active, Some(0));
}

#[test]
fn save_keeps_changes() {
    let mut app = opened();
    run(&mut app, ActionId::SaveLayoutAs);
    app.config.set_key(sel::VISIBLE_COUNT, json!(9));
    run(&mut app, ActionId::SaveLayout);
    assert!(!app.config.saved_layouts_view().dirty());
    pick(&mut app, SAVED_KEY, 0);
    pick(&mut app, SAVED_KEY, 1);
    assert_eq!(app.config.num_path(sel::VISIBLE_COUNT), 9.0);
}

#[test]
fn premade_stays_unsaved() {
    let mut app = opened();
    pick(&mut app, PREMADE_KEY, 1);
    assert_eq!(app.config.str_path(sel::DISPLAY_MODE), "hex");
    assert_eq!(app.panels.settings.premade, Some(1));
    assert!(app.config.saved_layouts_view().dirty());
    run(&mut app, ActionId::SaveLayoutAs);
    let view = app.config.saved_layouts_view();
    assert_eq!(view.current(), Some(crate::i18n::tr("settings-layout-premade-compact")));
    assert!(!view.dirty());
}

#[test]
fn premade_asks_when_dirty() {
    let mut app = opened();
    app.config.set_key(sel::VISIBLE_COUNT, json!(9));
    pick(&mut app, PREMADE_KEY, 1);
    assert!(asked(&app).is_some());
    answer(&mut app, Choice::Dismiss);
    assert_ne!(app.config.str_path(sel::DISPLAY_MODE), "hex");
    pick(&mut app, PREMADE_KEY, 1);
    answer(&mut app, Choice::Alternative);
    assert_eq!(app.config.str_path(sel::DISPLAY_MODE), "hex");
}

#[test]
fn dirty_delete_asks() {
    let mut app = dirtied();
    run(&mut app, ActionId::DeleteLayout);
    run(&mut app, ActionId::DeleteLayout);
    assert!(asked(&app).is_some());
    answer(&mut app, Choice::Alternative);
    assert_eq!(app.config.saved_layouts_view().names.len(), 1);
}

#[test]
fn delete_needs_arming() {
    let mut app = opened();
    run(&mut app, ActionId::SaveLayoutAs);
    run(&mut app, ActionId::DeleteLayout);
    assert_eq!(app.panels.settings.armed, Some(ActionId::DeleteLayout));
    assert_eq!(app.config.saved_layouts_view().names.len(), 2);
    run(&mut app, ActionId::DeleteLayout);
    assert_eq!(app.config.saved_layouts_view().names.len(), 1);
    run(&mut app, ActionId::DeleteLayout);
    run(&mut app, ActionId::DeleteLayout);
    assert_eq!(app.config.saved_layouts_view().names.len(), 1);
}

#[test]
fn rename_commits_cancels() {
    let mut app = opened();
    let edit = |app: &mut App, name: &str| {
        let _ =
            update(app, Message::Settings(SettingsMsg::Input(LAYOUT_NAME_KEY.into(), name.into())));
    };
    edit(&mut app, "Desk");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.config.saved_layouts_view().current(), Some("Desk"));
    edit(&mut app, "Other");
    let _ = update(&mut app, Message::Settings(SettingsMsg::Key(SettingsKey::Cancel)));
    assert_eq!(app.config.saved_layouts_view().current(), Some("Desk"));
    assert_eq!(app.config.str_path(LAYOUT_NAME_KEY), "");
}

#[test]
fn many_layouts_switch() {
    let mut app = opened();
    for number in 0..300 {
        app.config.add_layout(&format!("Layout {number}"));
    }
    pick(&mut app, SAVED_KEY, 260);
    assert_eq!(app.config.saved_layouts_view().active, Some(260));
    pick(&mut app, PREMADE_KEY, 0);
    assert_eq!(app.panels.settings.premade, Some(0));
}

#[test]
fn rejected_batch_toasts() {
    let mut app = opened();
    run(&mut app, ActionId::SaveLayoutAs);
    let mut entries = app.config.array_values(crate::contracts::settings::SAVED_LAYOUTS);
    entries[0]["values"][sel::FRAME_X] = json!(25);
    app.config.set_key(crate::contracts::settings::SAVED_LAYOUTS, json!(entries));
    app.config.set_key(skwd_config::picker_layout::ROOT, json!({"version": 2, "outputs": {}}));
    app.config.select_layout_output(
        Some(String::from("DP-1")),
        skwd_config::picker_layout::Size { width: 1280.0, height: 720.0 },
    );
    let before = app.config.document().clone();
    pick(&mut app, SAVED_KEY, 0);
    assert_eq!(toast(&app), Some(crate::i18n::tr("settings-layout-rejected")));
    assert_eq!(app.config.document(), &before);
    assert_eq!(app.config.saved_layouts_view().active, Some(1));
}

#[test]
fn corrupt_name_save_new() {
    let mut app = opened();
    app.config.set_key(crate::contracts::settings::ACTIVE_LAYOUT, json!("Gone"));
    let before = app.config.document().clone();
    for id in [ActionId::RevertLayout, ActionId::DeleteLayout, ActionId::DeleteLayout] {
        run(&mut app, id);
    }
    assert_eq!(app.config.document(), &before);
    run(&mut app, ActionId::SaveLayout);
    assert_eq!(app.config.saved_layouts_view().names.len(), 2);
    assert!(app.config.saved_layouts_view().current().is_some());
}

fn setting(app: &mut App, msg: SettingsMsg) {
    drop(update(app, Message::Settings(msg)));
}

#[test]
fn shared_edits_only_all() {
    for keys in skwd_config::corners::ALL {
        let mut app = opened();
        setting(&mut app, SettingsMsg::Pick(keys.style.into(), "chamfered".into()));
        let before = app.config.corners(&keys).values;
        setting(&mut app, SettingsMsg::Input(keys.all.into(), "21".into()));
        let now = app.config.corners(&keys);
        assert_eq!((now.all, now.values), (21.0, before), "{}", keys.style);
        assert_eq!(now.sizes(), [21.0; 4], "{}", keys.style);
    }
}

#[test]
fn same_toggle_keeps_values() {
    for keys in skwd_config::corners::ALL {
        let mut app = opened();
        setting(&mut app, SettingsMsg::Pick(keys.style.into(), "chamfered".into()));
        setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
        setting(&mut app, SettingsMsg::Input(keys.values[0].into(), "5".into()));
        setting(&mut app, SettingsMsg::Input(keys.values[2].into(), "9".into()));
        let each = app.config.corners(&keys);
        setting(&mut app, SettingsMsg::Toggle(keys.same.into(), true));
        assert_eq!(app.config.corners(&keys).sizes(), [each.all; 4], "{}", keys.style);
        setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
        assert_eq!(app.config.corners(&keys).sizes(), each.values, "{}", keys.style);
    }
}

#[test]
fn same_keeps_stored_all() {
    for keys in skwd_config::corners::ALL {
        let mut app = opened();
        setting(&mut app, SettingsMsg::Pick(keys.style.into(), "chamfered".into()));
        setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
        setting(&mut app, SettingsMsg::Input(keys.all.into(), "21".into()));
        setting(&mut app, SettingsMsg::Input(keys.values[0].into(), "5".into()));
        setting(&mut app, SettingsMsg::Toggle(keys.same.into(), true));
        assert_eq!(app.config.corners(&keys).sizes(), [21.0; 4], "{}", keys.style);
    }
}

#[test]
fn same_off_seeds_values() {
    let keys = &skwd_config::corners::HAND;
    let mut app = opened();
    setting(&mut app, SettingsMsg::Pick(keys.style.into(), "round".into()));
    setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
    assert_eq!(app.config.corners(keys).sizes(), [DEFAULT_CORNER; 4]);
}

#[test]
fn same_off_keeps_stored() {
    let keys = &skwd_config::corners::HAND;
    let mut app = opened();
    setting(&mut app, SettingsMsg::Pick(keys.style.into(), "round".into()));
    app.config.set_key(keys.values[1], json!(7));
    setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
    let now = app.config.corners(keys);
    assert_eq!(now.values[1], 7.0);
    assert_eq!(app.config.stored(keys.values[0]), None);
}

#[test]
fn leaving_straight_shows() {
    for keys in [&skwd_config::corners::HAND, &skwd_config::corners::DEPTH] {
        let mut app = opened();
        setting(&mut app, SettingsMsg::Pick(keys.style.into(), "chamfered".into()));
        let now = app.config.corners(keys);
        assert!(now.same, "{}", keys.style);
        assert_eq!(now.sizes(), [DEFAULT_CORNER; 4], "{}", keys.style);
    }
    let mut app = opened();
    let keys = &skwd_config::corners::SLICES;
    setting(&mut app, SettingsMsg::Pick(keys.style.into(), "round".into()));
    assert_eq!(app.config.corners(keys).sizes(), [16.0; 4]);
    assert!(!app.config.corners_all_stored(keys));
}

#[test]
fn leaving_straight_waits() {
    let keys = &skwd_config::corners::HAND;
    let mut app = opened();
    app.config.set_key(keys.values[0], json!(4));
    setting(&mut app, SettingsMsg::Pick(keys.style.into(), "round".into()));
    assert!(!app.config.corners_all_stored(keys));
    let mut app = opened();
    setting(&mut app, SettingsMsg::Toggle(keys.same.into(), false));
    app.config.set_key(keys.values[2], json!(9));
    setting(&mut app, SettingsMsg::Pick(keys.style.into(), "round".into()));
    assert!(!app.config.corners_all_stored(keys));
    assert_eq!(app.config.corners(keys).values[2], 9.0);
}

#[test]
fn lighthouse_edge_applies() {
    use crate::contracts::picker::LighthouseEdge;
    let mut app =
        app_from(json!({"components":{"wallpaperSelector":{"displayMode":"lighthouse"}}}));
    app.scene.viewport = (1280.0, 720.0);
    app.apply_layout();
    let _ = update(&mut app, Message::ToggleSettings);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 120);
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_EDGE.into(), String::from("left"));
    setting(&mut app, pick);
    assert_eq!(app.config.lighthouse_edge(), LighthouseEdge::Left);
    tick_frames(&mut app, &mut now, 2);
    assert_eq!(app.scene.xp.lighthouse.edge, LighthouseEdge::Left);
    let context = crate::app::view::layout::LayoutContext::current(&app, app.scene.viewport);
    assert!(crate::app::view::dial_layout(&app, &context).unwrap().vertical);
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_SLICES.into(), String::from("even"));
    setting(&mut app, pick);
    assert_eq!(app.config.str_path(sel::LIGHTHOUSE_SLICES), "even");
    tick_frames(&mut app, &mut now, 2);
    assert_eq!(app.scene.xp.lighthouse.slices, crate::contracts::picker::LighthouseSlices::Even);
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_SCROLL.into(), String::from("steps"));
    setting(&mut app, pick);
    assert_eq!(app.config.str_path(sel::LIGHTHOUSE_SCROLL), "steps");
    tick_frames(&mut app, &mut now, 2);
    assert_eq!(app.scene.xp.lighthouse.scroll, crate::contracts::picker::LighthouseScroll::Steps);
    assert!(!app.scene.lighthouse_glides());
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_LOOK.into(), String::from("whip-cascade"));
    setting(&mut app, pick);
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_SWAP.into(), String::from("grow"));
    setting(&mut app, pick);
    let pick = SettingsMsg::Pick(sel::LIGHTHOUSE_PREVIEW.into(), String::from("everything"));
    setting(&mut app, pick);
    tick_frames(&mut app, &mut now, 2);
    let lighthouse = app.scene.xp.lighthouse;
    assert_eq!(lighthouse.look, crate::contracts::picker::LighthouseLook::WhipCascade);
    assert_eq!(lighthouse.swap, crate::contracts::picker::LighthouseSwap::Grow);
    assert_eq!(lighthouse.preview, crate::contracts::picker::LighthousePreview::Everything);
}
