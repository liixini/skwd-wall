use super::*;
use wall_proto::drawing::{PackState, Status};
use wall_proto::transitions::Family;

use crate::frontend::scene::CardPrepare;

const OUT: &str = "SKWD_PREPARE_OUT";
const SCREENS: [(&str, (f32, f32)); 3] = [
    ("1366x768", (1366.0, 768.0)),
    ("1920x1080", (1920.0, 1080.0)),
    ("1080x1920", (1080.0, 1920.0)),
];

fn still() -> Value {
    let mut item = static_wall("a.png", 1);
    item["path"] = json!("/wall/a.png");
    item
}

fn settle_at(app: &mut App, from: Instant) {
    let (width, height) = app.scene.viewport;
    for step in 0..=80 {
        frame(app, from + Duration::from_millis(step * 16), width, height);
    }
}

fn clip() -> Value {
    let mut item = static_wall("clip.mp4", 1);
    item["type"] = json!("video");
    item["key"] = json!("video:clip.mp4");
    item["path"] = json!("/vids/clip.mp4");
    item
}

fn flipped_still(viewport: (f32, f32)) -> (App, String) {
    flipped(still(), viewport)
}

fn flipped(item: Value, viewport: (f32, f32)) -> (App, String) {
    let mut app = test_app();
    seed(&mut app, &[item]);
    app.scene.viewport = viewport;
    app.scene.set_visible(true);
    let _ = update(&mut app, Message::KeyFlip);
    settle_at(&mut app, Instant::now());
    let key = app.flipped_pin_key().expect("still card").to_string();
    app.adopt_plan(key.clone(), None);
    app.adopt_drawing_status(Status {
        key: key.clone(),
        pack: PackState::Available,
        ..Default::default()
    });
    settle_at(&mut app, Instant::now() + Duration::from_secs(2));
    (app, key)
}

fn fell_back(app: &mut App, side: Option<&str>) {
    fell_back_as(app, side, wall_proto::transitions::CROSSFADE, "not_prepared");
}

fn fell_back_as(app: &mut App, side: Option<&str>, played: &str, reason: &str) {
    let mut transition = json!({
        "wanted": wall_proto::transitions::keys_in_family(Family::SubjectFirst).next().expect("subject first"),
        "played": played,
        "reason": reason,
    });
    if let Some(side) = side {
        transition["side"] = json!(side);
    }
    app.handle_ipc(IpcMsg::Event {
        name: wall_proto::ev::APPLIED.into(),
        data: json!({
            "key": "static:a.png", "path": "/wall/a.png", "type": "static", "random": false,
            "transition": transition,
        }),
    });
}

fn prepare_point(app: &App) -> (f32, f32) {
    let panel = app.scene.render.back.as_ref().expect("card back");
    let layout = crate::frontend::ui::back_layout(panel);
    let action = layout.actions.prepare.expect("prepare action");
    let (x, y, w, h) = crate::frontend::ui::back_bounds(panel, &layout, action);
    (x + w * 0.5, y + h * 0.5)
}

fn press_prepare(app: &mut App) -> Vec<Value> {
    let (x, y) = prepare_point(app);
    drain_calls(app);
    let _ = update(app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    drain_calls(app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE)
        .map(|(_, params)| params)
        .collect()
}

fn card_prepare(app: &App) -> Option<CardPrepare> {
    app.scene.render.back.as_ref().and_then(|panel| panel.prepare)
}

#[test]
fn prepare_sends_key() {
    for item in [still(), clip()] {
        let (mut app, key) = flipped(item, SCREENS[0].1);
        assert_eq!(card_prepare(&app), Some(CardPrepare::Unprepared));
        let calls = press_prepare(&mut app);
        assert_eq!(calls, [json!({ "key": key, "keys": [], "library": false, "analysis": false })]);
        settle_at(&mut app, Instant::now() + Duration::from_secs(3));
        assert_eq!(card_prepare(&app), Some(CardPrepare::Preparing));
    }
}

fn prepare_state(app: &App) -> Value {
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(app)).unwrap();
    state["card_back"]["prepare"].clone()
}

#[test]
fn prepared_per_side() {
    let drawing_ready =
        crate::i18n::with_language("en-US", || crate::i18n::tr("card-back-drawing-ready"));
    let subject_ready =
        crate::i18n::with_language("en-US", || crate::i18n::tr("card-back-subject-first-ready"));
    let prepared = crate::i18n::with_language("en-US", || crate::i18n::tr("card-back-prepared"));
    for (prepared_side, analysed, exclude, label, enabled) in [
        (true, false, None, drawing_ready, true),
        (false, true, None, subject_ready, true),
        (true, true, None, prepared, false),
        (false, true, Some(wall_proto::drawing::CacheSide::Drawing), subject_ready, false),
        (true, false, Some(wall_proto::drawing::CacheSide::SubjectFirst), drawing_ready, false),
    ] {
        let (mut app, key) = flipped(clip(), SCREENS[0].1);
        app.adopt_drawing_status(Status {
            key,
            pack: PackState::Available,
            phase: wall_proto::drawing::Phase::Ready,
            prepared: prepared_side,
            analysed,
            exclude,
            ..Default::default()
        });
        settle_at(&mut app, Instant::now() + Duration::from_secs(3));
        let state = crate::i18n::with_language("en-US", || prepare_state(&app));
        let case = format!("{prepared_side} {analysed} {exclude:?}");
        assert_eq!(state["label"], json!(label), "{case}");
        assert_eq!(state["enabled"], json!(enabled), "{case}");
        assert_eq!(press_prepare(&mut app).len(), usize::from(enabled), "{case}");
    }
}

#[test]
fn prepared_card_rests() {
    let (mut app, key) = flipped_still(SCREENS[0].1);
    app.adopt_drawing_status(Status {
        key,
        pack: PackState::Available,
        phase: wall_proto::drawing::Phase::Ready,
        prepared: true,
        analysed: true,
        ..Default::default()
    });
    settle_at(&mut app, Instant::now() + Duration::from_secs(3));
    assert_eq!(card_prepare(&app), Some(CardPrepare::Prepared));
    assert!(press_prepare(&mut app).is_empty());
    let state: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    assert_eq!(state["card_back"]["prepare"]["state"], "prepared");
    assert_eq!(state["card_back"]["prepare"]["enabled"], false);
}

#[test]
fn prepare_needs_pack() {
    let (mut app, key) = flipped_still(SCREENS[0].1);
    app.adopt_drawing_status(Status { key, pack: PackState::Missing, ..Default::default() });
    settle_at(&mut app, Instant::now() + Duration::from_secs(3));
    assert!(press_prepare(&mut app).is_empty());
    assert!(app.panels.settings.open);
}

#[test]
fn media_cards_prepare() {
    let mut app = test_app();
    seed(&mut app, &[clip()]);
    app.scene.viewport = SCREENS[0].1;
    app.scene.set_visible(true);
    let _ = update(&mut app, Message::KeyFlip);
    settle_at(&mut app, Instant::now());
    let panel = app.scene.render.back.as_ref().expect("card back");
    assert!(panel.transition.is_some());
    assert!(panel.prepare.is_some());
}

#[test]
fn fallback_toasts_side() {
    let mut app = test_app();
    seed(&mut app, &[still()]);
    for (side, text) in [
        (None, "Incoming wallpaper is not prepared, falling back to Crossfade"),
        (Some("outgoing"), "Current wallpaper is not prepared, falling back to Crossfade"),
    ] {
        crate::i18n::with_language("en-US", || fell_back(&mut app, side));
        assert_eq!(app.runtime_state.toast.as_ref().map(|toast| toast.0.as_str()), Some(text));
    }
}

fn applied_notice(close: bool) -> (App, Option<Value>) {
    let mut app = test_app();
    seed(&mut app, &[still()]);
    app.config.save_key(skwd_config::keys::general::CLOSE_ON_SELECTION, json!(close));
    app.scene.viewport = SCREENS[0].1;
    app.scene.set_visible(true);
    settle_at(&mut app, Instant::now());
    let _ = update(&mut app, Message::ApplyCurrent);
    let notice = drain_calls(&app)
        .into_iter()
        .find(|(method, _)| method == wall_proto::rpc::WALL_APPLY)
        .expect("apply call")
        .1
        .get(wall_proto::apply_fields::NOTICE)
        .cloned();
    (app, notice)
}

#[test]
fn closing_hands_notice() {
    let (mut app, notice) = crate::i18n::with_language("en-US", || applied_notice(true));
    let notice: wall_proto::transitions::Notice =
        serde_json::from_value(notice.expect("notice")).unwrap();
    assert!(notice.incoming.stale.ends_with(wall_proto::transitions::EFFECT_SLOT));
    fell_back(&mut app, Some("incoming"));
    assert!(app.runtime_state.toast.is_none());
}

#[test]
fn open_picker_keeps_toast() {
    let (mut app, notice) = applied_notice(false);
    assert!(notice.is_none());
    fell_back(&mut app, Some("incoming"));
    assert!(app.runtime_state.toast.is_some());
}

fn shoot(app: &mut App, out: &str, name: &str) {
    std::sync::Arc::make_mut(&mut app.scene.render).vis = 1.0;
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let path = format!("{out}/{name}.png");
    let app = &*app;
    crate::frontend::headless::capture(size, crate::frontend::ui::UI_FONT, &path, || {
        crate::app::view::view_single(app)
    });
}

#[test]
#[ignore = "manual offscreen render of the card back and the fallback toast"]
fn render_prepare() {
    let [out] = crate::infrastructure::tool_env::tool_env([OUT]);
    for (name, screen) in SCREENS {
        let (mut app, _) = flipped_still(screen);
        shoot(&mut app, &out, &format!("card-back-{name}"));
    }
    let none = wall_proto::transitions::NONE;
    let crossfade = wall_proto::transitions::CROSSFADE;
    for (name, side, played, reason) in [
        ("incoming", "incoming", crossfade, "not_prepared"),
        ("outgoing", "outgoing", crossfade, "not_prepared"),
        ("incoming-none", "incoming", none, "not_prepared"),
        ("outgoing-none", "outgoing", none, "not_prepared"),
        ("stale-incoming", "incoming", crossfade, "stale"),
        ("stale-outgoing", "outgoing", crossfade, "stale"),
        ("stale-outgoing-none", "outgoing", none, "stale"),
    ] {
        let mut app = test_app();
        seed(&mut app, &[still()]);
        app.scene.viewport = SCREENS[0].1;
        app.scene.set_visible(true);
        settle_at(&mut app, Instant::now());
        fell_back_as(&mut app, Some(side), played, reason);
        settle_at(&mut app, Instant::now());
        shoot(&mut app, &out, &format!("toast-{name}"));
    }
}
