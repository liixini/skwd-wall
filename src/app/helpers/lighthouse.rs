use std::sync::Arc;
use std::time::Duration;

use log::info;
use paper_control::MirrorTarget;
use paper_geom::FillMode;
use wall_proto::ev;

use crate::app::scene::{Exit, Shot};
use crate::contracts::picker::Handover;
use crate::infrastructure::mirror::{Feed, Miss, Picture, compare};
use crate::infrastructure::runtime::Wake;

use crate::app::runtime::{APPLY_FAILED, apply_error_message};
use crate::app::{App, Pending};

const MIRROR_WAIT: Duration = Duration::from_secs(1);
const EVENT_NAME: &str = "event";
const REPLY_NAME: &str = "reply";
const START_NAME: &str = "transition start";

pub(crate) fn applied(app: &mut App, signal: Signal) {
    app.runtime_state.mirror.portrait = None;
    if !matches!(app.scene.exit_state(), Exit::Windup | Exit::Hold) {
        return;
    }
    if !app.scene.exit_applied(app.runtime_state.clock.now()) {
        return;
    }
    info!("scene: applied ({})", signal.name());
    if app.scene.handover() != Handover::Cover || !mirror(app) {
        app.scene.exit_shot(Shot::Missed, app.runtime_state.clock.now());
    }
    if !crate::app::warm::hide_when_due(app) {
        app.retick();
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Signal {
    Event,
    Reply,
    Start,
}

impl Signal {
    fn name(self) -> &'static str {
        match self {
            Self::Event => EVENT_NAME,
            Self::Reply => REPLY_NAME,
            Self::Start => START_NAME,
        }
    }
}

pub(crate) fn event(app: &mut App, payload: &ev::Applied) {
    let Some(pick) = &app.runtime_state.mirror.picked else {
        return;
    };
    let named = |value: &str| !value.is_empty() && (value == pick.key || value == pick.applied_key);
    let same = named(&payload.key)
        || payload.we_id.as_deref().is_some_and(named)
        || payload.path.as_deref().is_some_and(|path| !path.is_empty() && path == pick.path);
    if same {
        applied(app, Signal::Event);
    }
}

pub(crate) fn delivered(app: &mut App, id: u64, result: Result<Arc<Picture>, Miss>) {
    if app.runtime_state.mirror.feed.as_ref().map(Feed::id) != Some(id) {
        log::debug!("scene: stale mirror result {id} dropped");
        return;
    }
    stop(app);
    let shot = match result {
        Ok(picture) => {
            let Picture { size, fourcc, .. } = picture.as_ref();
            log::debug!(
                "scene: mirror picture {}x{} {}",
                size[0],
                size[1],
                String::from_utf8_lossy(&fourcc.to_le_bytes())
            );
            Shot::Ready
        }
        Err(miss) => {
            info!("scene: mirror missed ({miss:?})");
            Shot::Missed
        }
    };
    app.scene.exit_shot(shot, app.runtime_state.clock.now());
}

pub(crate) fn refused(app: &mut App) {
    let live =
        app.runtime_state.mirror.feed.is_some() || app.runtime_state.mirror.requested.is_some();
    stop(app);
    if live {
        app.scene.exit_shot(Shot::Missed, app.runtime_state.clock.now());
    }
}

pub(crate) fn failed(app: &mut App, error: &str) {
    log::debug!("scene: apply reply error: {error}");
    if app.scene.exiting() {
        app.show_toast(apply_error_message(APPLY_FAILED, error));
    }
    unwind(app);
}

pub(crate) fn unwind(app: &mut App) {
    stop(app);
    forget(app);
    app.scene.exit_failed(app.runtime_state.clock.now());
    app.retick();
}

pub(crate) fn unanswered(app: &mut App) {
    stop(app);
    forget(app);
    app.daemon.pending.retain(|_, kind| !matches!(kind, Pending::LighthouseApply { .. }));
    app.show_toast(apply_error_message(APPLY_FAILED, crate::i18n::tr("status-daemon-lost")));
}

fn forget(app: &mut App) {
    app.scene.shutter.release();
    app.runtime_state.mirror.unsent = None;
    app.runtime_state.mirror.portrait = None;
}

pub(crate) fn stop(app: &mut App) {
    if let Some(output) = app.runtime_state.mirror.requested.take() {
        app.daemon.client.call(wall_proto::rpc::WALL_MIRROR, target(output, String::new()));
    }
    app.runtime_state.mirror.feed = None;
}

fn target(output: String, socket: String) -> serde_json::Value {
    let shm = !socket.is_empty();
    serde_json::to_value(MirrorTarget { output, socket, shm }).expect("mirror target")
}

fn mirror(app: &mut App) -> bool {
    let Some((output, dir)) =
        app.runtime_state.picker_output().zip(app.runtime_state.mirror.dir.clone())
    else {
        return false;
    };
    if app.output_fill(&output) == FillMode::Span {
        return false;
    }
    let tx = app.runtime_state.wake_tx.clone();
    let shown = super::sharp::target(app).map(|target| target.size);
    let reference = log::log_enabled!(log::Level::Debug)
        .then(|| app.scene.sharp_loaded())
        .flatten()
        .filter(|picture| Some(picture.size) == shown);
    let feed = match Feed::open(&dir, MIRROR_WAIT, move |id, result| {
        if let (Ok(picture), Some(reference)) = (&result, &reference)
            && let Some(rgba) = reference.rgba()
        {
            let gap = compare(picture, reference.size, &rgba);
            log::debug!(
                "scene: mirror {:?} vs sharp {:?}: {} pixels differ, largest channel gap {}",
                picture.size,
                reference.size,
                gap.pixels,
                gap.largest
            );
        }
        let _ = tx.unbounded_send(Wake::Mirror(id, result.map(Arc::new)));
    }) {
        Ok(feed) => feed,
        Err(error) => {
            info!("scene: no mirror socket in {}: {error}", dir.display());
            return false;
        }
    };
    let socket = feed.path().to_string_lossy().into_owned();
    app.runtime_state.mirror.feed = Some(feed);
    let id = app.call_tracked(
        wall_proto::rpc::WALL_MIRROR,
        target(output.clone(), socket),
        Pending::LighthouseMirror,
    );
    if id == 0 {
        app.runtime_state.mirror.feed = None;
        return false;
    }
    log::debug!("scene: mirror requested for {output}");
    app.runtime_state.mirror.requested = Some(output);
    true
}
