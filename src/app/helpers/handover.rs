use std::sync::Arc;
use std::time::{Duration, Instant};

use log::info;
use paper_geom::FillMode;
use serde_json::{Value, json};
use wall_proto::{ApplyTransition, TransitionFrom, ev, transitions};

use crate::app::state::Unsent;
use crate::app::{App, Pending};
use crate::contracts::daemon::NO_TRANSITION;
use crate::contracts::picker::Handover;
use crate::domain::library::catalog::{Wallpaper, WallpaperKind};
use crate::infrastructure::portrait::Portrait;
use crate::infrastructure::runtime::Wake;

pub(super) const OUTPUT_FIELD: &str = "output";
const PORTRAIT_WAIT: Duration = Duration::from_millis(500);

pub(crate) fn offer(app: &App, item: &Wallpaper, params: &Value) -> Handover {
    if !transition_plays(app, item) {
        Handover::Cover
    } else if picturable(app, item, params) {
        Handover::Picker
    } else {
        Handover::Home
    }
}

fn transition_plays(app: &App, item: &Wallpaper) -> bool {
    use skwd_config::keys::{paper, transition};
    let known = app.daemon.plan.as_ref().filter(|known| Some(&*known.key) == drawing_key(item));
    match known.and_then(|known| known.plan.as_ref()?.pin.as_deref()) {
        Some(pin) => pin != transitions::NONE,
        None => {
            app.config.flag_default_true(transition::ENABLED)
                && !app.config.flag_default_config(paper::PERFORMANCE_MODE)
                && app.config.str_path(transition::SHADER) != transitions::NONE
        }
    }
}

fn drawing_key(item: &Wallpaper) -> Option<&str> {
    crate::app::scene::SceneCore::drawing_key(item)
}

fn picturable(app: &App, item: &Wallpaper, params: &Value) -> bool {
    let Some(output) = app.runtime_state.picker_output() else { return false };
    let lock = format!("{}.{output}", skwd_config::keys::display::OUTPUT_LOCKS);
    let named = params[OUTPUT_FIELD].as_str() == Some(&*output);
    app.runtime_state.mirror.dir.is_some()
        && (named || !app.config.flag_default_config(&lock))
        && !spanned(app, item, &output)
}

fn spanned(app: &App, item: &Wallpaper, output: &str) -> bool {
    let scaling = app.config.str_path(skwd_config::keys::we_render::SCALING);
    let scene = (item.kind == WallpaperKind::We).then(|| scaling.parse().ok()).flatten();
    let shown = app.daemon.output_statuses.iter().filter(|status| status.is_connected());
    scene.unwrap_or_else(|| app.output_fill(output)) == FillMode::Span && shown.count() != 1
}

pub(crate) fn seek_plan(app: &mut App) {
    if !app.scene.hands_over() || app.scene.exiting() || app.runtime_state.stashed {
        return;
    }
    let asking =
        app.daemon.pending.values().any(|kind| matches!(kind, Pending::TransitionPlan { .. }));
    let Some(key) = app.drawing_selection().filter(|_| !asking) else { return };
    if app.daemon.plan.as_ref().is_none_or(|known| known.key != key) {
        let key = key.to_owned();
        app.request_plan(key);
    }
}

pub(crate) fn begin(app: &mut App, mut params: Value) {
    match app.scene.handover() {
        Handover::Cover => {
            params[NO_TRANSITION] = json!(true);
            track(app, params);
        }
        Handover::Home => send(app, params, None),
        Handover::Picker => {
            let picked = app.runtime_state.clock.now();
            app.runtime_state.mirror.unsent = Some(Unsent { params, picked, due: None });
        }
    }
}

fn track(app: &mut App, params: Value) {
    app.track_apply(params, |token| Pending::LighthouseApply { token });
}

fn send(app: &mut App, mut params: Value, transition_from: Option<TransitionFrom>) {
    let left = app.scene.closing_left(app.runtime_state.clock.now());
    let start = paper_control::monotonic_ms() + left.as_millis() as u64;
    let transition = ApplyTransition { transition_at_ms: Some(start), transition_from };
    let fields = serde_json::to_value(transition).expect("transition fields");
    if let (Some(params), Value::Object(fields)) = (params.as_object_mut(), fields) {
        params.extend(fields);
    }
    track(app, params);
}

pub(crate) fn shoot(app: &mut App) {
    let now = app.runtime_state.clock.now();
    let dir = app.runtime_state.mirror.dir.clone();
    let Some(unsent) = app.runtime_state.mirror.unsent.as_mut() else { return };
    let Some(dir) = dir else {
        leave_home(app);
        return;
    };
    unsent.due = Some(now + PORTRAIT_WAIT);
    let picked = unsent.picked;
    let wake = app.runtime_state.wake_tx.clone();
    app.scene.shutter.press(Box::new(move |frame| {
        let saved = frame.and_then(|frame| {
            Portrait::save(&dir, &frame)
                .inspect_err(|error| log::warn!("handover: no picker picture: {error}"))
                .ok()
        });
        let _ = wake.unbounded_send(Wake::Portrait(picked, saved.map(Arc::new)));
    }));
}

pub(crate) fn delivered(app: &mut App, picked: Instant, portrait: Option<Arc<Portrait>>) {
    let link = &mut app.runtime_state.mirror;
    let Some(unsent) = link.unsent.take_if(|unsent| unsent.picked == picked) else {
        log::debug!("handover: stale picker picture dropped");
        return;
    };
    let from =
        portrait.as_ref().zip(app.runtime_state.picker_output()).map(|(portrait, output)| {
            TransitionFrom { output, path: portrait.path().to_string_lossy().into_owned() }
        });
    let waited = app.runtime_state.clock.now().saturating_duration_since(picked);
    info!("handover: apply sent {} ms after the pick", waited.as_millis());
    if from.is_none() {
        app.scene.leave_home(app.runtime_state.clock.now());
    }
    app.runtime_state.mirror.portrait = portrait;
    send(app, unsent.params, from);
}

pub(crate) fn deadline(app: &App) -> Option<Instant> {
    app.runtime_state.mirror.unsent.as_ref().and_then(|unsent| unsent.due)
}

pub(crate) fn expire(app: &mut App, now: Instant) {
    if deadline(app).is_some_and(|due| now >= due) {
        info!("handover: the picker picture took too long");
        leave_home(app);
    }
}

fn leave_home(app: &mut App) {
    app.scene.leave_home(app.runtime_state.clock.now());
    flush(app);
}

pub(crate) fn flush(app: &mut App) {
    app.scene.shutter.release();
    if let Some(unsent) = app.runtime_state.mirror.unsent.take() {
        send(app, unsent.params, None);
    }
}

pub(crate) fn started(app: &mut App, payload: &ev::TransitionStart) {
    let own = app
        .daemon
        .pending
        .get(&payload.request_id)
        .filter(|pending| matches!(pending, Pending::LighthouseApply { .. }))
        .and_then(Pending::apply_token)
        .is_some_and(|token| payload.apply_token.as_deref() == Some(token));
    if own {
        super::lighthouse::applied(app, super::lighthouse::Signal::Start);
    }
}
