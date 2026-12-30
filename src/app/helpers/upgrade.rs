use std::time::{Duration, Instant};

use serde_json::json;
use wall_proto::drawing::{
    AcknowledgeRequest, BatteryWait, BetterPack, LIGHT_PACK_PEAK_GB, NoticeKind, PackIssue,
    PackState, Phase, Status, UpgradeNotice,
};
use wall_proto::transitions::{Played, Reason};

use crate::app::helpers::modal::{Answer, Ask, Paragraph};
use crate::app::{App, Message, Pending, TOAST_MS};
use crate::contracts::daemon::{TaskState, TaskStatus};
use crate::frontend::settings::{ActionId, SettingsMsg, processor_cost};
use crate::i18n::{tr, tr_args};

const TOPIC: &str = "drawing-upgrade-topic";
const TITLE: &str = "drawing-upgrade-title";
const WHY: &str = "drawing-upgrade-why";
const MODEL: &str = "drawing-upgrade-model";
const CLEARED: &str = "drawing-upgrade-cleared";
const RECIPE: &str = "drawing-upgrade-recipe";
const UNTIL: &str = "drawing-upgrade-until";
const LATER: &str = "drawing-upgrade-later";
const PREPARE: &str = "drawing-upgrade-prepare";
const CHOOSE: &str = "drawing-upgrade-choose-title";
const NO_GPU: &str = "drawing-upgrade-no-gpu";
const PROCESSOR_LEAD: &str = "drawing-upgrade-processor-lead";
const PROCESSOR_TEXT: &str = "drawing-upgrade-processor-text";
const LIGHTER_LEAD: &str = "drawing-upgrade-lighter-lead";
const LIGHTER_TEXT: &str = "drawing-upgrade-lighter-text";
const LIGHTER_INSTALL: &str = "drawing-upgrade-lighter-install";
const OLD: &str = "drawing-upgrade-old";
const LIGHTER: &str = "drawing-upgrade-lighter";
const PROCESSOR: &str = "drawing-upgrade-processor";
const PREPARING: &str = "drawing-upgrade-preparing";
const PREPARING_LEFT: &str = "drawing-upgrade-preparing-left";
const PAUSE: &str = "drawing-upgrade-pause";
const RESUME: &str = "drawing-upgrade-resume";
const BETTER_TITLE: &str = "drawing-upgrade-better-title";
const BETTER_WHY: &str = "drawing-upgrade-better-why";
const BETTER_CARD: &str = "drawing-upgrade-better-card";
const BETTER_AGAIN: &str = "drawing-upgrade-better-again";
const BETTER_INSTALL: &str = "drawing-upgrade-better-install";
const SWITCH: &str = "drawing-upgrade-switch";
const GOT_IT: &str = "drawing-upgrade-got-it";
const LIGHT_TITLE: &str = "drawing-upgrade-light-title";
const LIGHT_WHY: &str = "drawing-upgrade-light-why";
const BATTERY_TITLE: &str = "drawing-upgrade-battery-title";
const BATTERY_WHY: &str = "drawing-upgrade-battery-why";
const BATTERY_THEN: &str = "drawing-upgrade-battery-then";
const BATTERY_WAIT: &str = "drawing-upgrade-battery-wait";
const BATTERY_PREPARE: &str = "drawing-upgrade-battery-prepare";
pub(crate) const FALLBACK: &str = "drawing-upgrade-fallback";
const SECONDS_PER_MINUTE: u64 = 60;
const SHOWN: Duration = Duration::from_millis(TOAST_MS as u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Later,
    Prepare,
    Lighter,
    Processor,
    Keep,
    Switch,
    WaitForPower,
    OnBattery,
    LightSeen,
}

struct Pace {
    since: Instant,
    from: u64,
}

#[derive(Default)]
pub(crate) struct UpgradeWatch {
    notice: Option<UpgradeNotice>,
    issue: Option<PackIssue>,
    phase: Phase,
    asking: bool,
    answered: bool,
    preparing: bool,
    waiting: bool,
    running: bool,
    pace: Option<Pace>,
    banner: Option<Instant>,
    warned: bool,
    better: Option<BetterPack>,
    better_asked: bool,
    asked_this_open: bool,
    switching: Option<String>,
    battery: Option<BatteryWait>,
    battery_asked: bool,
    light: Option<String>,
    light_active: bool,
    light_fallback: bool,
    light_asked: bool,
}

pub(crate) struct Progress {
    pub(crate) text: String,
    pub(crate) action: String,
    pub(crate) done: f32,
    pub(crate) then: ActionId,
}

pub(crate) fn status(app: &mut App, status: &Status) {
    let watch = &mut app.runtime_state.upgrade;
    if !watch.answered || status.upgrade.is_none_or(|notice| notice.seen) {
        watch.notice = status.upgrade;
    }
    watch.issue = status.policy.issue;
    watch.phase = status.phase;
    watch.better.clone_from(&status.better);
    watch.battery = status.battery;
    watch.light.clone_from(&status.light_path);
    watch.light_active = status.pack == PackState::Available && !status.policy.gpu_first;
    watch.light_fallback = status.policy.light_fallback;
    watch.battery_asked &= status.battery == Some(BatteryWait::Asking);
    let settled = !matches!(status.phase, Phase::Checking | Phase::Preparing | Phase::Paused);
    let target = watch.switching.as_deref().is_none_or(|path| path == status.pack_path);
    if watch.waiting && status.pack == PackState::Available && settled && target {
        watch.waiting = false;
        watch.switching = None;
        app.prepare_library();
    }
    ask_upgrade(app);
    ask_battery(app);
    ask_light(app);
    ask_better(app);
    fallback(app);
}

fn upgrade_pending(watch: &UpgradeWatch) -> bool {
    !watch.answered && watch.notice.is_some_and(|notice| !notice.seen && notice.cleared > 0)
}

fn ask_battery(app: &mut App) {
    let watch = &app.runtime_state.upgrade;
    if watch.battery != Some(BatteryWait::Asking)
        || watch.battery_asked
        || upgrade_pending(watch)
        || app.runtime_state.stashed
    {
        return;
    }
    app.runtime_state.upgrade.battery_asked = true;
    log::info!("drawing: preparing would run on battery, asking");
    crate::app::helpers::modal::ask(app, battery());
}

fn ask_better(app: &mut App) {
    let watch = &app.runtime_state.upgrade;
    let Some(better) = watch.better.as_ref() else {
        return;
    };
    let quiet = watch.battery.is_none() && !watch.asked_this_open && !upgrade_pending(watch);
    if !quiet || watch.better_asked || app.runtime_state.stashed || busy(app) {
        return;
    }
    let installed = better.path.is_some();
    let ask = better_pack(installed);
    app.runtime_state.upgrade.better_asked = true;
    log::info!("drawing: offering the full pack, installed: {installed}");
    crate::app::helpers::modal::ask(app, ask);
}

fn ask_light(app: &mut App) {
    let watch = &app.runtime_state.upgrade;
    if !watch.light_fallback
        || watch.light_asked
        || upgrade_pending(watch)
        || watch.battery == Some(BatteryWait::Asking)
        || app.runtime_state.stashed
    {
        return;
    }
    app.runtime_state.upgrade.light_asked = true;
    app.runtime_state.upgrade.asked_this_open = true;
    log::info!("drawing: the full pack could not run, telling the user the lighter pack is used");
    crate::app::helpers::modal::ask(app, light_fallback());
}

pub(crate) fn reopened(app: &mut App) {
    app.runtime_state.upgrade.asked_this_open = false;
}

fn ask_upgrade(app: &mut App) {
    let watch = &app.runtime_state.upgrade;
    let Some(notice) = watch.notice.filter(|notice| !notice.seen && notice.cleared > 0) else {
        return;
    };
    if app.runtime_state.stashed || watch.asking || watch.answered || watch.phase == Phase::Checking
    {
        return;
    }
    let ask = if watch.issue == Some(PackIssue::GpuRequired) {
        choose(notice.cleared, watch.light.is_some())
    } else {
        prepare(notice.cleared, watch.light_active)
    };
    app.runtime_state.upgrade.asking = true;
    app.runtime_state.upgrade.asked_this_open = true;
    log::info!("drawing: {} drawings cleared by the model upgrade, asking", notice.cleared);
    crate::app::helpers::modal::ask(app, ask);
}

fn reply(key: &'static str, reply: Reply) -> Answer {
    Answer::of(key, Some(Message::DrawingUpgrade(reply)))
}

fn led(lead: &'static str, body: String) -> Paragraph {
    Paragraph { lead: tr(lead).to_owned(), body }
}

fn prepare(cleared: u32, light: bool) -> Ask {
    let text = if light {
        vec![led(WHY, tr_args!(RECIPE, count => cleared)), tr(UNTIL).to_owned().into()]
    } else {
        vec![
            led(WHY, tr(MODEL).to_owned()),
            tr_args!(CLEARED, count => cleared).into(),
            tr(UNTIL).to_owned().into(),
        ]
    };
    Ask {
        topic: tr(TOPIC).to_owned(),
        title: tr(TITLE).to_owned(),
        text,
        dismiss: Some(reply(LATER, Reply::Later)),
        alternative: None,
        confirm: Answer {
            label: tr_args!(PREPARE, count => cleared),
            then: Some(Message::DrawingUpgrade(Reply::Prepare)),
        },
    }
}

fn choose(cleared: u32, light: bool) -> Ask {
    let lighter = if light { LIGHTER_TEXT } else { LIGHTER_INSTALL };
    Ask {
        topic: tr(TOPIC).to_owned(),
        title: tr(CHOOSE).to_owned(),
        text: vec![
            led(WHY, tr(NO_GPU).to_owned()),
            led(PROCESSOR_LEAD, processor_cost(PROCESSOR_TEXT)),
            led(LIGHTER_LEAD, tr_args!(lighter, memory => LIGHT_PACK_PEAK_GB)),
            tr_args!(OLD, count => cleared).into(),
        ],
        dismiss: Some(reply(LATER, Reply::Later)),
        alternative: Some(reply(LIGHTER, Reply::Lighter)),
        confirm: reply(PROCESSOR, Reply::Processor),
    }
}

fn better_pack(installed: bool) -> Ask {
    let (why, then, dismiss, confirm) = if installed {
        (BETTER_WHY, BETTER_AGAIN, Some(reply(LATER, Reply::Keep)), reply(SWITCH, Reply::Switch))
    } else {
        (BETTER_CARD, BETTER_INSTALL, None, reply(GOT_IT, Reply::Keep))
    };
    Ask {
        topic: tr(TOPIC).to_owned(),
        title: tr(BETTER_TITLE).to_owned(),
        text: vec![led(WHY, tr(why).to_owned()), tr(then).to_owned().into()],
        dismiss,
        alternative: None,
        confirm,
    }
}

fn light_fallback() -> Ask {
    Ask {
        topic: tr(TOPIC).to_owned(),
        title: tr(LIGHT_TITLE).to_owned(),
        text: vec![led(WHY, tr(LIGHT_WHY).to_owned())],
        dismiss: None,
        alternative: None,
        confirm: reply(GOT_IT, Reply::LightSeen),
    }
}

fn battery() -> Ask {
    Ask {
        topic: tr(TOPIC).to_owned(),
        title: tr(BATTERY_TITLE).to_owned(),
        text: vec![led(WHY, tr(BATTERY_WHY).to_owned()), tr(BATTERY_THEN).to_owned().into()],
        dismiss: Some(reply(BATTERY_WAIT, Reply::WaitForPower)),
        alternative: None,
        confirm: reply(BATTERY_PREPARE, Reply::OnBattery),
    }
}

fn run(id: ActionId) -> Message {
    Message::Settings(SettingsMsg::Run(id))
}

pub(crate) fn answered(app: &mut App, reply: Reply) -> Option<Message> {
    match reply {
        Reply::Keep | Reply::Switch => return better_answered(app, reply),
        Reply::WaitForPower => {
            acknowledge(app, NoticeKind::Power);
            return None;
        }
        Reply::LightSeen => {
            acknowledge(app, NoticeKind::Light);
            return None;
        }
        Reply::OnBattery => {
            app.config.set_key(skwd_config::keys::drawing::BATTERY_CONFIRMED, json!(true));
            app.config.persist();
            acknowledge(app, NoticeKind::Battery);
            return None;
        }
        Reply::Later | Reply::Prepare | Reply::Lighter | Reply::Processor => {}
    }
    let watch = &mut app.runtime_state.upgrade;
    watch.asking = false;
    watch.answered = true;
    if let Some(notice) = watch.notice.as_mut() {
        notice.seen = true;
    }
    acknowledge(app, NoticeKind::Upgrade);
    let running = active(app);
    let watch = &mut app.runtime_state.upgrade;
    match reply {
        Reply::Lighter => {
            watch.preparing = true;
            let Some(light) = watch.light.clone() else {
                watch.waiting = !running;
                return Some(run(ActionId::ChooseLighterPack));
            };
            watch.waiting = true;
            watch.switching = Some(light.clone());
            Some(Message::DrawingPackChosen(Ok(Some(light.into()))))
        }
        Reply::Prepare => {
            watch.preparing = true;
            if !running {
                app.prepare_library();
            }
            None
        }
        Reply::Processor => {
            watch.preparing = true;
            watch.waiting = !running;
            Some(run(ActionId::ConfirmProcessor))
        }
        Reply::Later
        | Reply::Keep
        | Reply::Switch
        | Reply::WaitForPower
        | Reply::OnBattery
        | Reply::LightSeen => None,
    }
}

fn better_answered(app: &mut App, reply: Reply) -> Option<Message> {
    acknowledge(app, NoticeKind::Better);
    let watch = &mut app.runtime_state.upgrade;
    let path = watch.better.take().and_then(|better| better.path)?;
    if reply != Reply::Switch {
        return None;
    }
    watch.preparing = true;
    watch.waiting = true;
    watch.switching = Some(path.clone());
    Some(Message::DrawingPackChosen(Ok(Some(path.into()))))
}

pub(crate) fn declined(app: &mut App) {
    let watch = &mut app.runtime_state.upgrade;
    watch.waiting = false;
    watch.switching = None;
    if !watch.running {
        watch.preparing = false;
    }
}

fn acknowledge(app: &mut App, notice: NoticeKind) {
    app.call_tracked(
        wall_proto::rpc::DRAWING_ACKNOWLEDGE,
        json!(AcknowledgeRequest { notice }),
        Pending::DrawingAction,
    );
}

fn active(app: &App) -> bool {
    app.drawing_task().is_some_and(|task| task.state.is_active())
}

fn busy(app: &App) -> bool {
    active(app) || matches!(app.runtime_state.upgrade.phase, Phase::Preparing | Phase::Paused)
}

fn fallback(app: &mut App) {
    let due = app.runtime_state.upgrade.notice.is_some_and(|notice| notice.fell_back);
    if due {
        show_fallback(app);
    }
}

pub(crate) fn fell_back(app: &mut App, played: &Played) -> bool {
    matches!(played.reason, Reason::NotPrepared | Reason::Stale)
        && app.runtime_state.upgrade.notice.is_some()
        && show_fallback(app)
}

fn show_fallback(app: &mut App) -> bool {
    let watch = &app.runtime_state.upgrade;
    let seen = watch.notice.is_none_or(|notice| notice.fallback_seen);
    if seen || watch.warned || watch.asking || app.runtime_state.stashed || busy(app) {
        return false;
    }
    let now = app.runtime_state.clock.now();
    let watch = &mut app.runtime_state.upgrade;
    watch.warned = true;
    watch.banner = Some(now);
    if let Some(notice) = watch.notice.as_mut() {
        notice.fallback_seen = true;
    }
    log::info!("drawing: unprepared after the model upgrade, normal transition played");
    acknowledge(app, NoticeKind::Fallback);
    app.retick();
    true
}

pub(crate) fn banner(app: &App) -> Option<&'static str> {
    let since = app.runtime_state.upgrade.banner?;
    let shown = app.runtime_state.clock.now().saturating_duration_since(since) < SHOWN;
    shown.then(|| tr(FALLBACK))
}

pub(crate) fn deadline(app: &App) -> Option<Instant> {
    app.runtime_state.upgrade.banner.map(|since| since + SHOWN)
}

pub(crate) fn expire(app: &mut App, now: Instant) {
    let watch = &mut app.runtime_state.upgrade;
    if watch.banner.is_some_and(|since| now.saturating_duration_since(since) >= SHOWN) {
        watch.banner = None;
    }
}

pub(crate) fn task(app: &mut App) {
    let now = app.runtime_state.clock.now();
    let state = app.drawing_task().map(|task| (task.state.clone(), task.progress));
    let watch = &mut app.runtime_state.upgrade;
    match state {
        Some((TaskState::Running, done)) => {
            watch.running = true;
            watch.pace.get_or_insert(Pace { since: now, from: done });
        }
        Some((state, _)) if state.is_active() => watch.pace = None,
        _ if watch.running => {
            watch.running = false;
            watch.preparing = false;
            watch.pace = None;
        }
        _ => {}
    }
}

fn minutes_left(pace: &Pace, done: u64, total: u64, now: Instant) -> Option<u64> {
    let gained = done.checked_sub(pace.from).filter(|gained| *gained > 0)?;
    let spent = now.saturating_duration_since(pace.since).as_secs();
    let left = spent * total.saturating_sub(done) / gained;
    Some(left.div_ceil(SECONDS_PER_MINUTE).max(1))
}

pub(crate) fn bar_tasks(app: &App) -> Vec<&TaskStatus> {
    let hide = progress(app).is_some();
    let mut tasks = app.daemon.tasks.bar_tasks();
    tasks.retain(|task| !(hide && task.id == wall_proto::drawing::TASK));
    tasks
}

pub(crate) fn progress(app: &App) -> Option<Progress> {
    let watch = &app.runtime_state.upgrade;
    if !watch.preparing {
        return None;
    }
    let task = app.drawing_task().filter(|task| task.state.is_active())?;
    let (done, total) = (task.progress, task.total);
    let paused = task.state == TaskState::Paused;
    let now = app.runtime_state.clock.now();
    let left = watch.pace.as_ref().and_then(|pace| minutes_left(pace, done, total, now));
    let text = if let Some(minutes) = left.filter(|_| !paused) {
        tr_args!(PREPARING_LEFT, done => done, total => total, minutes => minutes)
    } else {
        tr_args!(PREPARING, done => done, total => total)
    };
    let (action, then) =
        if paused { (RESUME, ActionId::ResumeDrawing) } else { (PAUSE, ActionId::PauseDrawing) };
    let share = if total == 0 { 0.0 } else { done as f32 / total as f32 };
    Some(Progress { text, action: tr(action).to_owned(), done: share, then })
}
