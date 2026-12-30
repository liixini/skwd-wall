use super::*;
use crate::app::update::arrange::placement;
use crate::frontend::arrange::{ArrangeMsg, Object, StudioMsg, Target};
use crate::frontend::settings::{SettingsMsg, StudioCard, StudioSetting};
use skwd_config::keys::{filter_bar as bar, motion, selector};

const SETTLE: usize = 240;
const SCREEN: (f32, f32) = (1366.0, 768.0);

fn open(object: Object) -> App {
    let mut app = app_from(json!({ "components": { "wallpaperSelector": {} } }));
    app.scene.viewport = SCREEN;
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    studio(&mut app, StudioMsg::Object(object));
    app
}

fn set(app: &mut App, message: SettingsMsg) {
    let _ = update(app, Message::Settings(message));
}

fn typed(app: &mut App, path: &str, value: &str) {
    set(app, SettingsMsg::Input(path.to_owned(), value.to_owned()));
    set(app, SettingsMsg::Commit);
}

fn studio(app: &mut App, message: StudioMsg) {
    let _ = update(app, Message::Arrange(ArrangeMsg::Studio(message)));
}

fn cards(app: &App) -> &[StudioCard] {
    &app.panels.arrange.as_ref().unwrap().editor.studio.cards
}

fn found<'a>(app: &'a App, path: &str) -> &'a StudioSetting {
    let mut settings = cards(app).iter().flat_map(|card| &card.settings);
    settings.find(|setting| setting.row.control.path() == Some(path)).expect("setting")
}

fn changes(app: &App) -> usize {
    app.panels.arrange.as_ref().unwrap().changes
}

fn opening_speed(app: &App) -> &StudioSetting {
    let card = cards(app).iter().find(|card| card.title == "Opening").expect("opening");
    card.settings.iter().find(|setting| setting.row.title == "Opening speed").expect("speed")
}

#[test]
fn speed_drives_opening() {
    for (pace, tier, ms) in [
        ("fast", motion::FAST_MS, 140.0),
        ("standard", motion::STANDARD_MS, 610.0),
        ("slow", motion::SLOW_MS, 1300.0),
    ] {
        let mut app = open(Object::Picker);
        set(&mut app, SettingsMsg::Pick(motion::LAUNCH_SPEED.to_owned(), pace.to_owned()));
        let path = opening_speed(&app).row.control.path().expect("speed").to_owned();
        assert_eq!(path, tier, "{pace}");
        typed(&mut app, &path, &ms.to_string());
        assert_eq!(app.config.num_path(tier), f64::from(ms), "{pace}");
        assert!((app.scene.open_fade_ms() - ms).abs() < f32::EPSILON, "{pace}");
        assert_eq!(changes(&app), 2, "{pace}");
    }
}

#[test]
fn frame_redraws() {
    let mut app = open(Object::Picker);
    assert!(found(&app, selector::FRAME_WIDTH).reason.is_some());
    set(&mut app, SettingsMsg::Toggle(selector::FRAME_ENABLED.to_owned(), true));
    assert!(found(&app, selector::FRAME_WIDTH).reason.is_none());
    typed(&mut app, selector::FRAME_WIDTH, "40");
    typed(&mut app, selector::FRAME_X, "5");
    let frame = placement::rect(&app, Target::Picker);
    assert!((frame.width - SCREEN.0 * 0.4).abs() < 1.0, "{frame:?}");
    assert!((frame.x - SCREEN.0 * 0.05).abs() < 1.0, "{frame:?}");
    assert_eq!(changes(&app), 3);
}

#[test]
fn panel_spot_redraws() {
    let mut app = open(Object::Search);
    let reason = found(&app, selector::TAG_CLOUD_POSITION_X).reason.clone();
    assert_eq!(reason.as_deref(), Some("turn on Place panel independently"));
    set(&mut app, SettingsMsg::Toggle(selector::TAG_CLOUD_POSITION_ENABLED.to_owned(), true));
    typed(&mut app, selector::TAG_CLOUD_POSITION_X, "10");
    typed(&mut app, selector::TAG_CLOUD_POSITION_Y, "20");
    let panel = placement::rect(&app, Target::Search);
    assert!((panel.x - SCREEN.0 * 0.1).abs() < 1.0, "{panel:?}");
    assert!((panel.y - SCREEN.1 * 0.2).abs() < 1.0, "{panel:?}");
    assert_eq!(changes(&app), 3);
    typed(&mut app, selector::TAG_CLOUD_POSITION_Y, "100");
    let panel = placement::rect(&app, Target::Search);
    assert!(panel.y + panel.height <= SCREEN.1, "{panel:?}");
}

#[test]
fn mode_bar_style_shown() {
    let mut app = open(Object::Bar);
    let own = found(&app, bar::STYLE_SLICES);
    assert_eq!(own.row.title, "Style in Slices");
    assert!(found(&app, bar::VISUAL_STYLE).hint.is_none());
    set(&mut app, SettingsMsg::Pick(bar::STYLE_SLICES.to_owned(), String::from("hex")));
    assert_eq!(app.config.filter_bar_visual_style(), "hex");
    let hint = found(&app, bar::VISUAL_STYLE).hint.clone();
    assert_eq!(hint.as_deref(), Some("Slices uses its own bar style, Geometric. Change it below."));
    assert_eq!(changes(&app), 1);
}

#[test]
fn hand_move_counts() {
    let mut app = open(Object::Picker);
    set(&mut app, SettingsMsg::Pick(selector::DISPLAY_MODE.to_owned(), String::from("hand")));
    set(&mut app, SettingsMsg::Toggle(selector::HAND_MOVE_SPIRAL.to_owned(), false));
    assert!(!app.config.flag_default_true(selector::HAND_MOVE_SPIRAL));
    assert_eq!(found(&app, selector::HAND_MOVE_SPIRAL).row.control.switched_on(), Some(false));
    assert_eq!(changes(&app), 2);
}

#[test]
fn sandy_centre_counts() {
    let mut app = open(Object::Picker);
    set(&mut app, SettingsMsg::Pick(selector::DISPLAY_MODE.to_owned(), String::from("sandy")));
    typed(&mut app, selector::SANDY_CENTER, "500");
    assert!((app.config.sandy_center() - 500.0).abs() < f32::EPSILON);
    assert_eq!(changes(&app), 2);
}

fn order(app: &App) -> Vec<(String, Vec<crate::frontend::settings::ActionId>)> {
    use crate::frontend::settings::{ActionId, Control};
    let settings = cards(app).iter().flat_map(|card| &card.settings);
    settings
        .filter_map(|setting| match &setting.row.control {
            Control::ActionChips { items }
                if items.iter().any(|(id, _)| matches!(id, ActionId::MoveBarButton(..))) =>
            {
                Some((setting.row.title.clone(), items.iter().map(|(id, _)| id.clone()).collect()))
            }
            _ => None,
        })
        .collect()
}

fn bar_ids(app: &App) -> Vec<String> {
    let (model, _) = crate::app::view::filter_bar_target(app, SCREEN.0, SCREEN.1);
    model.items.iter().filter_map(crate::frontend::ui::BarItem::edit_id).collect()
}

#[test]
fn order_moves_button() {
    use crate::frontend::settings::{ActionId, Shift};
    let mut app = open(Object::Bar);
    let listed = order(&app);
    assert!(listed.len() > 2);
    let first = listed[0].1.clone();
    assert!(matches!(first.as_slice(), [ActionId::MoveBarButton(_, Shift::Later)]));
    let last = &listed[listed.len() - 1].1;
    assert!(matches!(last.as_slice(), [ActionId::MoveBarButton(_, Shift::Earlier)]));
    let before = bar_ids(&app);
    set(&mut app, SettingsMsg::Run(first[0].clone()));
    let after = bar_ids(&app);
    assert_eq!((&after[0], &after[1]), (&before[1], &before[0]));
    assert_eq!(order(&app)[1].0, listed[0].0);
    assert_eq!(changes(&app), 1);
    let back = ActionId::MoveBarButton(before[0].clone(), Shift::Earlier);
    set(&mut app, SettingsMsg::Run(back));
    assert_eq!(bar_ids(&app)[..2], before[..2]);
}

#[test]
fn every_colour_counts() {
    use paper_control::transitions::SUNLIT_ARCADE;
    let mut app = open(Object::Transitions);
    let source =
        skwd_config::colour_key(SUNLIT_ARCADE, skwd_config::keys::transition::COLOR_SOURCE);
    assert_eq!(found(&app, &source).row.title, "Sunlit arcade");
    set(&mut app, SettingsMsg::Pick(source.clone(), String::from("custom")));
    let slot =
        paper_control::transitions::colourable(SUNLIT_ARCADE).expect("colourable").slots[0].key;
    let path = skwd_config::colour_key(SUNLIT_ARCADE, slot);
    assert!(found(&app, &path).reason.is_none());
    assert_eq!(changes(&app), 1);
}

#[test]
fn drawing_time_counts() {
    use skwd_config::keys::drawing;
    let mut app = open(Object::Transitions);
    typed(&mut app, drawing::DURATION_MS, "9000");
    assert_eq!(app.config.num_path(drawing::DURATION_MS), 9000.0);
    assert!(found(&app, drawing::DURATION_MS).hint.is_some());
    assert_eq!(changes(&app), 1);
}
