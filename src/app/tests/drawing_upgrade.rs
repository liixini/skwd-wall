use std::time::Duration;

use serde_json::{Value, json};
use wall_proto::drawing::{
    BatteryWait, BetterPack, ClearReason, PackIssue, PackState, Phase, Status, UpgradeNotice,
};
use wall_proto::transitions::{Played, Reason};

use super::{App, Message, answer, asked, drain_calls, test_app, update};
use crate::app::helpers::upgrade;
use crate::contracts::daemon::{TaskState, TaskStatus};
use crate::frontend::components::banner;
use crate::frontend::components::modal::Choice;
use crate::frontend::components::tag::Tag;
use crate::frontend::theme::Palette;

const CLEARED: u32 = 412;
const PREPARE_TITLE: &str = "Your drawings need preparing again";
const CHOOSE_TITLE: &str = "Choose how to prepare drawings";
const BETTER_TITLE: &str = "A better drawing model is available";
const BATTERY_TITLE: &str = "Preparing on battery";
const LIGHT_TITLE: &str = "Using the lighter drawing pack";
const FULL: &str = "/usr/share/skwd-deck/models/drawing/pack.json";
const LIGHT: &str = "/usr/share/skwd-deck/models/drawing-light/pack.json";
const SMALLEST: f32 = 1366.0;
const EDGE: f32 = 18.0;

fn notice() -> UpgradeNotice {
    UpgradeNotice {
        cleared: CLEARED,
        reason: ClearReason::Recipe,
        seen: false,
        fell_back: false,
        fallback_seen: false,
    }
}

fn status(notice: UpgradeNotice) -> Status {
    Status { upgrade: Some(notice), ..Status::default() }
}

fn upgraded() -> App {
    let mut app = test_app();
    app.adopt_drawing_status(status(notice()));
    drain_calls(&app);
    app
}

fn acks(app: &App) -> Vec<Value> {
    drain_calls(app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::DRAWING_ACKNOWLEDGE)
        .map(|(_, params)| params["notice"].clone())
        .collect()
}

fn preparing(app: &mut App, state: TaskState, progress: u64) {
    let task = TaskStatus {
        state,
        progress,
        total: u64::from(CLEARED),
        ..TaskStatus::running(wall_proto::drawing::TASK, wall_proto::drawing::TASK, "Drawing")
    };
    app.daemon.tasks.update(task);
    upgrade::task(app);
}

#[test]
fn asks_once() {
    let mut app = upgraded();
    assert_eq!(asked(&app), Some(PREPARE_TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: Drawing now finds"), "{}", ask.prose());
    assert_eq!(ask.confirm.label, "Prepare all 412");
    answer(&mut app, Choice::Dismiss);
    assert_eq!(acks(&app), [json!("upgrade")]);
    app.adopt_drawing_status(status(notice()));
    app.adopt_drawing_status(status(UpgradeNotice { seen: true, ..notice() }));
    assert_eq!(asked(&app), None);
}

#[test]
fn prepare_all_runs() {
    let mut app = upgraded();
    answer(&mut app, Choice::Confirm);
    let calls = drain_calls(&app);
    let ack = calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_ACKNOWLEDGE);
    assert_eq!(ack.map(|(_, params)| &params["notice"]), Some(&json!("upgrade")));
    let prepare = calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE);
    assert_eq!(prepare.map(|(_, params)| &params["library"]), Some(&json!(true)));
}

#[test]
fn checking_waits() {
    let mut app = test_app();
    app.adopt_drawing_status(Status { phase: Phase::Checking, ..status(notice()) });
    assert_eq!(asked(&app), None);
    app.adopt_drawing_status(status(notice()));
    assert_eq!(asked(&app), Some(PREPARE_TITLE));
}

#[test]
fn gpu_required_chooses() {
    let mut app = test_app();
    let mut needs = status(notice());
    needs.policy.issue = Some(PackIssue::GpuRequired);
    app.adopt_drawing_status(needs);
    assert_eq!(asked(&app), Some(CHOOSE_TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    let leads: Vec<&str> = ask.text.iter().map(|paragraph| paragraph.lead.as_str()).collect();
    assert_eq!(leads, ["Why:", "Use the processor:", "Lighter pack:", ""]);
    assert!(ask.prose().contains("Up to 30 seconds and 7 GB"), "{}", ask.prose());
    assert!(ask.prose().contains("Up to 3.5 GB"), "{}", ask.prose());
    assert!(ask.alternative.is_some());
}

#[test]
fn processor_prepares_later() {
    let mut app = test_app();
    let mut needs = status(notice());
    needs.policy.issue = Some(PackIssue::GpuRequired);
    app.adopt_drawing_status(needs);
    answer(&mut app, Choice::Confirm);
    assert!(app.config.flag_default_config(skwd_config::keys::drawing::CPU_CONFIRMED));
    let methods: Vec<String> = drain_calls(&app).into_iter().map(|(method, _)| method).collect();
    assert!(!methods.iter().any(|method| method == wall_proto::rpc::DRAWING_PREPARE));
    let ready = Status {
        pack: wall_proto::drawing::PackState::Available,
        ..status(UpgradeNotice { seen: true, ..notice() })
    };
    app.adopt_drawing_status(ready);
    let methods: Vec<String> = drain_calls(&app).into_iter().map(|(method, _)| method).collect();
    assert!(methods.iter().any(|method| method == wall_proto::rpc::DRAWING_PREPARE));
}

fn needs_gpu() -> App {
    let mut app = test_app();
    let mut needs = status(notice());
    needs.policy.issue = Some(PackIssue::GpuRequired);
    app.adopt_drawing_status(needs);
    drain_calls(&app);
    app
}

fn pack_ready(app: &mut App) {
    let ready = Status {
        pack: wall_proto::drawing::PackState::Available,
        ..status(UpgradeNotice { seen: true, ..notice() })
    };
    app.adopt_drawing_status(ready);
}

fn prepared(app: &App) -> bool {
    drain_calls(app).iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_PREPARE)
}

#[test]
fn lighter_prepares_later() {
    let mut app = needs_gpu();
    answer(&mut app, Choice::Alternative);
    assert!(!prepared(&app));
    pack_ready(&mut app);
    assert!(prepared(&app));
}

#[test]
fn lighter_left_unpicked() {
    let mut app = needs_gpu();
    answer(&mut app, Choice::Alternative);
    let _ = update(&mut app, Message::DrawingPackChosen(Ok(None)));
    pack_ready(&mut app);
    assert!(!prepared(&app));
    preparing(&mut app, TaskState::Running, 0);
    assert!(upgrade::progress(&app).is_none());
}

#[test]
fn lighter_shows_tag() {
    let mut app = needs_gpu();
    answer(&mut app, Choice::Alternative);
    pack_ready(&mut app);
    preparing(&mut app, TaskState::Running, 0);
    assert!(upgrade::progress(&app).is_some());
}

#[test]
fn tag_hides_drawing_row() {
    let mut app = upgraded();
    preparing(&mut app, TaskState::Running, 0);
    let rows = |app: &App| -> Vec<String> {
        upgrade::bar_tasks(app).iter().map(|task| task.id.clone()).collect()
    };
    assert_eq!(rows(&app), [wall_proto::drawing::TASK]);
    answer(&mut app, Choice::Confirm);
    preparing(&mut app, TaskState::Running, 0);
    assert!(rows(&app).is_empty());
    let other = TaskStatus::running("import", "import", "Import");
    app.daemon.tasks.update(other);
    assert_eq!(rows(&app), ["import"]);
}

#[test]
fn fallback_once() {
    let mut app = upgraded();
    answer(&mut app, Choice::Dismiss);
    drain_calls(&app);
    let fell = UpgradeNotice { seen: true, fell_back: true, ..notice() };
    app.adopt_drawing_status(status(fell));
    assert_eq!(upgrade::banner(&app), Some(crate::i18n::tr(upgrade::FALLBACK)));
    assert_eq!(acks(&app), [json!("fallback")]);
    let later = app.runtime_state.clock.now() + Duration::from_secs(6);
    app.runtime_state.clock.pin(later);
    upgrade::expire(&mut app, later);
    assert_eq!(upgrade::banner(&app), None);
    app.adopt_drawing_status(status(fell));
    assert_eq!(upgrade::banner(&app), None);
    assert!(acks(&app).is_empty());
}

#[test]
fn fallback_on_apply() {
    let mut app = upgraded();
    answer(&mut app, Choice::Dismiss);
    let played = Played {
        wanted: "drawing".into(),
        played: "crossfade".into(),
        reason: Reason::NotPrepared,
        side: None,
    };
    let applied = json!({"key": "static:a.png", "kind": "static", "transition": played});
    app.on_event(wall_proto::ev::APPLIED, &applied);
    assert!(upgrade::banner(&app).is_some());
    assert_eq!(app.runtime_state.toast, None);
}

#[test]
fn fallback_waits_preparing() {
    let mut app = test_app();
    let fell = UpgradeNotice { seen: true, fell_back: true, ..notice() };
    app.adopt_drawing_status(Status { phase: Phase::Preparing, ..status(fell) });
    assert_eq!(upgrade::banner(&app), None);
    assert!(acks(&app).is_empty());
}

#[test]
fn tag_follows_run() {
    let mut app = upgraded();
    answer(&mut app, Choice::Confirm);
    assert!(upgrade::progress(&app).is_none());
    preparing(&mut app, TaskState::Running, 0);
    let now = app.runtime_state.clock.now();
    app.runtime_state.clock.pin(now + Duration::from_secs(60));
    preparing(&mut app, TaskState::Running, 4);
    let tag = upgrade::progress(&app).expect("tag");
    assert_eq!(tag.text, "Preparing drawings · 4 of 412 · about 102 min left");
    assert_eq!(tag.action, "Pause");
    preparing(&mut app, TaskState::Completed, u64::from(CLEARED));
    assert!(upgrade::progress(&app).is_none());
    preparing(&mut app, TaskState::Running, 0);
    assert!(upgrade::progress(&app).is_none());
}

#[test]
fn notices_fit_locales() {
    let palette = Palette::default();
    for language in crate::i18n::LANGUAGES {
        let catalog = crate::i18n::Catalog::for_locale(language.tag);
        let mut args = fluent::FluentArgs::new();
        for (name, value) in [("done", 99_999), ("total", 99_999), ("minutes", 9_999)] {
            args.set(name, value);
        }
        let fallback = catalog.format(upgrade::FALLBACK, None);
        assert!(banner::width(&fallback) <= SMALLEST - 2.0 * EDGE, "{} banner", language.tag);
        for action in ["drawing-upgrade-pause", "drawing-upgrade-resume"] {
            let tag = Tag {
                text: catalog.format("drawing-upgrade-preparing-left", Some(&args)),
                action: catalog.format(action, None),
                done: 0.0,
                on_press: Message::Noop,
                palette: &palette,
            };
            let width = tag.size().width;
            assert!(width <= SMALLEST - 2.0 * EDGE, "{} tag {width}", language.tag);
        }
    }
}

fn better(path: Option<&str>) -> Status {
    let better = BetterPack { path: path.map(str::to_owned) };
    Status { better: Some(better), pack: PackState::Available, ..Status::default() }
}

fn on_battery() -> Status {
    Status { battery: Some(BatteryWait::Asking), phase: Phase::Paused, ..Status::default() }
}

#[test]
fn better_asks_once() {
    let mut app = test_app();
    app.adopt_drawing_status(better(Some(FULL)));
    assert_eq!(asked(&app), Some(BETTER_TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: You are using the lighter"), "{}", ask.prose());
    assert!(ask.prose().contains("Your graphics card can run the full pack"), "{}", ask.prose());
    assert!(ask.prose().contains("prepared again"), "{}", ask.prose());
    assert_eq!(ask.dismiss.as_ref().map(|answer| answer.label.as_str()), Some("Later"));
    assert_eq!(ask.confirm.label, "Switch");
    answer(&mut app, Choice::Dismiss);
    assert_eq!(acks(&app), [json!("better")]);
    app.adopt_drawing_status(better(Some(FULL)));
    assert_eq!(asked(&app), None);
}

#[test]
fn switch_prepares() {
    let mut app = test_app();
    app.adopt_drawing_status(better(Some(FULL)));
    drain_calls(&app);
    answer(&mut app, Choice::Confirm);
    let calls = drain_calls(&app);
    let register = calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_REGISTER);
    assert_eq!(register.map(|(_, params)| &params["path"]), Some(&json!(FULL)));
    assert!(calls.iter().any(|(_, params)| params["notice"] == "better"));
    let light = Status { pack_path: "/usr/share/light/pack.json".into(), ..better(None) };
    app.adopt_drawing_status(light);
    assert!(!prepared(&app));
    app.adopt_drawing_status(Status { pack_path: FULL.into(), ..Status::default() });
    assert!(!prepared(&app));
    let ready = Status { pack_path: FULL.into(), pack: PackState::Available, ..Status::default() };
    app.adopt_drawing_status(ready);
    assert!(prepared(&app));
    preparing(&mut app, TaskState::Running, 0);
    assert!(upgrade::progress(&app).is_some());
}

#[test]
fn better_install_text() {
    let mut app = test_app();
    app.adopt_drawing_status(better(None));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().contains("install the skwd-drawing-model package"), "{}", ask.prose());
    assert!(ask.prose().contains("Your computer has a graphics card, which"), "{}", ask.prose());
    assert!(!ask.prose().contains("can run"), "{}", ask.prose());
    assert!(ask.dismiss.is_none() && ask.alternative.is_none());
    assert_eq!(ask.confirm.label, "Got it");
    answer(&mut app, Choice::Dismiss);
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(_, params)| params["notice"] == "better"));
    assert!(!calls.iter().any(|(method, _)| method == wall_proto::rpc::DRAWING_REGISTER));
}

#[test]
fn better_waits_upgrade() {
    let mut app = test_app();
    let both = Status { upgrade: Some(notice()), ..better(Some(FULL)) };
    app.adopt_drawing_status(both);
    assert_eq!(asked(&app), Some(PREPARE_TITLE));
    answer(&mut app, Choice::Dismiss);
    let seen =
        Status { upgrade: Some(UpgradeNotice { seen: true, ..notice() }), ..better(Some(FULL)) };
    app.adopt_drawing_status(seen.clone());
    assert_eq!(asked(&app), None);
    upgrade::reopened(&mut app);
    app.adopt_drawing_status(seen);
    assert_eq!(asked(&app), Some(BETTER_TITLE));
}

#[test]
fn better_waits_preparing() {
    let mut app = test_app();
    app.adopt_drawing_status(Status { phase: Phase::Preparing, ..better(Some(FULL)) });
    assert_eq!(asked(&app), None);
    app.adopt_drawing_status(Status { battery: Some(BatteryWait::Power), ..better(Some(FULL)) });
    assert_eq!(asked(&app), None);
    app.adopt_drawing_status(better(Some(FULL)));
    assert_eq!(asked(&app), Some(BETTER_TITLE));
}

#[test]
fn battery_asks_once() {
    let mut app = test_app();
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: Preparing drawings works"), "{}", ask.prose());
    assert_eq!(ask.dismiss.as_ref().map(|answer| answer.label.as_str()), Some("Wait for power"));
    assert_eq!(ask.confirm.label, "Prepare on battery");
    answer(&mut app, Choice::Dismiss);
    assert_eq!(acks(&app), [json!("power")]);
    app.adopt_drawing_status(Status { battery: Some(BatteryWait::Power), ..on_battery() });
    assert_eq!(asked(&app), None);
    app.adopt_drawing_status(Status::default());
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
    assert!(!app.config.flag_default_config(skwd_config::keys::drawing::BATTERY_CONFIRMED));
}

#[test]
fn battery_asks_again() {
    let mut app = test_app();
    app.adopt_drawing_status(on_battery());
    answer(&mut app, Choice::Dismiss);
    app.adopt_drawing_status(Status { battery: Some(BatteryWait::Power), ..on_battery() });
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
}

#[test]
fn battery_asks_in_settings() {
    let mut app = test_app();
    app.panels.settings.open = true;
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
    answer(&mut app, Choice::Dismiss);
    app.adopt_drawing_status(Status { battery: Some(BatteryWait::Power), ..on_battery() });
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
}

#[test]
fn battery_waits_for_show() {
    let mut app = test_app();
    app.runtime_state.stashed = true;
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), None);
    app.runtime_state.stashed = false;
    app.adopt_drawing_status(on_battery());
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
}

#[test]
fn battery_accept_persists() {
    let mut app = test_app();
    app.adopt_drawing_status(on_battery());
    answer(&mut app, Choice::Confirm);
    assert_eq!(acks(&app), [json!("battery")]);
    assert!(app.config.flag_default_config(skwd_config::keys::drawing::BATTERY_CONFIRMED));
}

#[test]
fn battery_after_upgrade() {
    let mut app = test_app();
    let both = Status { upgrade: Some(notice()), ..on_battery() };
    app.adopt_drawing_status(both);
    assert_eq!(asked(&app), Some(PREPARE_TITLE));
    answer(&mut app, Choice::Confirm);
    let waiting =
        Status { upgrade: Some(UpgradeNotice { seen: true, ..notice() }), ..on_battery() };
    app.adopt_drawing_status(Status { better: better(Some(FULL)).better, ..waiting });
    assert_eq!(asked(&app), Some(BATTERY_TITLE));
    answer(&mut app, Choice::Confirm);
    assert_eq!(asked(&app), None);
}

#[test]
fn light_notice_recipe() {
    let mut app = test_app();
    app.adopt_drawing_status(Status { pack: PackState::Available, ..status(notice()) });
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: Drawing now makes drawings"), "{}", ask.prose());
    assert!(!ask.prose().contains("new model"), "{}", ask.prose());
    assert!(ask.prose().contains("the 412 you prepared before"), "{}", ask.prose());
}

#[test]
fn lighter_install_text() {
    let app = needs_gpu();
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(
        ask.prose().contains("Install the skwd-drawing-model-light package"),
        "{}",
        ask.prose()
    );
}

#[test]
fn lighter_switches_installed() {
    let mut app = test_app();
    let mut needs = Status { light_path: Some(LIGHT.into()), ..status(notice()) };
    needs.policy.issue = Some(PackIssue::GpuRequired);
    app.adopt_drawing_status(needs);
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().contains("switches to the installed"), "{}", ask.prose());
    drain_calls(&app);
    answer(&mut app, Choice::Alternative);
    let calls = drain_calls(&app);
    let register = calls.iter().find(|(method, _)| method == wall_proto::rpc::DRAWING_REGISTER);
    assert_eq!(register.map(|(_, params)| &params["path"]), Some(&json!(LIGHT)));
    let ready = Status { pack_path: LIGHT.into(), pack: PackState::Available, ..Status::default() };
    app.adopt_drawing_status(ready);
    assert!(prepared(&app));
}

fn fell_back(upgrade: Option<UpgradeNotice>) -> Status {
    let policy = wall_proto::drawing::PackPolicy { light_fallback: true, ..Default::default() };
    Status { policy, pack: PackState::Available, upgrade, ..Status::default() }
}

#[test]
fn light_fallback_once() {
    let mut app = test_app();
    app.adopt_drawing_status(fell_back(None));
    assert_eq!(asked(&app), Some(LIGHT_TITLE));
    let ask = crate::app::helpers::modal::shown(&app).expect("modal");
    assert!(ask.prose().starts_with("Why: The full drawing pack could not run"), "{}", ask.prose());
    drain_calls(&app);
    answer(&mut app, Choice::Confirm);
    assert_eq!(acks(&app), [json!("light")]);
    app.adopt_drawing_status(fell_back(None));
    assert_eq!(asked(&app), None);
}

#[test]
fn light_after_upgrade() {
    let mut app = test_app();
    app.adopt_drawing_status(fell_back(Some(notice())));
    assert_eq!(asked(&app), Some(PREPARE_TITLE));
    answer(&mut app, Choice::Dismiss);
    app.adopt_drawing_status(fell_back(Some(UpgradeNotice { seen: true, ..notice() })));
    assert_eq!(asked(&app), Some(LIGHT_TITLE));
}
