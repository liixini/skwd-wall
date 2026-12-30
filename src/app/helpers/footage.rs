use std::path::PathBuf;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use futures_channel::mpsc::UnboundedSender;

use crate::app::App;
use crate::app::scene::Landed;
use crate::contracts::rendering::{Canvas, Feed, SharedFeed};
use crate::domain::library::catalog::Wallpaper;
use crate::infrastructure::footage::{Devices, Job, Player, Polled, Source};
use crate::infrastructure::runtime::Wake;

pub(crate) type Start = fn(SharedFeed, UnboundedSender<Wake>) -> std::io::Result<Player>;

pub(crate) fn start(
    source: impl Source,
    feed: SharedFeed,
    wake: UnboundedSender<Wake>,
) -> std::io::Result<Player> {
    Player::start(source, feed, move |token| {
        let _ = wake.unbounded_send(Wake::Footage(token));
    })
}

pub(crate) fn hardware(feed: SharedFeed, wake: UnboundedSender<Wake>) -> std::io::Result<Player> {
    start(Devices::new(crate::rendering::video::shared()), feed, wake)
}

pub(crate) fn poll(app: &mut App) {
    let streams = if app.scene.sharpening().is_some() {
        if let Some(target) = super::sharp::target(app) {
            let layout = super::sharp::layout(app, &target);
            app.scene.footage_layout(layout);
        }
        app.scene.plan_streams()
    } else {
        app.scene.plan_card()
    };
    prune(app);
    if let Some(token) = app.scene.outgoing_token() {
        app.preview_resources
            .feed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .route(token, Canvas::Outgoing);
    }
    reroute(app);
    for stream in streams {
        let catalog = app.library_session.library.catalog();
        let Some(footage) = catalog.items.get(stream.store as usize).and_then(Wallpaper::footage)
        else {
            ended(app, stream.token);
            continue;
        };
        let desktop = app.applied_start(stream.store);
        let job = Job {
            token: stream.token,
            path: PathBuf::from(footage.path),
            start: desktop.map_or(footage.start, |desktop| desktop.at),
            anchor: desktop.map(|_| Instant::now()),
        };
        let Some(player) = player(app) else {
            ended(app, stream.token);
            continue;
        };
        if desktop.is_some_and(|desktop| desktop.held) {
            player.show(job);
        } else {
            player.play(job);
        }
    }
}

fn reroute(app: &App) {
    let routes = app.scene.live_routes();
    if routes.is_empty() {
        return;
    }
    let mut feed = app.preview_resources.feed.lock().unwrap_or_else(PoisonError::into_inner);
    for (token, canvas) in routes {
        if feed.lane(token).is_some_and(|lane| lane.canvas != canvas) {
            feed.route(token, canvas);
        }
    }
}

fn player(app: &mut App) -> Option<&mut Player> {
    let (_, _, fps) = app.scene.preview_config();
    if app.runtime_state.footage.is_none() {
        let tx = app.runtime_state.wake_tx.clone();
        let feed = app.preview_resources.feed.clone();
        match (app.runtime_state.footage_start)(feed, tx) {
            Ok(player) => app.runtime_state.footage = Some(player),
            Err(error) => log::warn!("footage: no decode thread: {error}"),
        }
    }
    let player = app.runtime_state.footage.as_mut()?;
    player.limit(fps);
    Some(player)
}

pub(crate) fn prune(app: &mut App) {
    let tokens = app.scene.footage_tokens();
    let stopped = app
        .preview_resources
        .feed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .stop(|token| tokens.contains(&token));
    if stopped {
        app.scene.touch();
    }
    if let Some(player) = app.runtime_state.footage.as_mut() {
        player.retain(&tokens);
    }
}

pub(crate) fn release(app: &mut App) {
    app.runtime_state.footage = None;
    *app.preview_resources.feed.lock().unwrap_or_else(PoisonError::into_inner) = Feed::default();
}

pub(crate) fn delivered(app: &mut App, token: u64) -> bool {
    let Some(polled) = app.runtime_state.footage.as_mut().and_then(|player| player.take(token))
    else {
        return false;
    };
    if app.scene.sharpening().is_none() {
        return card(app, token, polled);
    }
    let Polled { frame, ended } = polled;
    let at = frame.as_ref().map(|frame| frame.at);
    let landed = frame.as_ref().map_or(Landed::Dropped, |frame| {
        app.scene.footage_frame(token, Arc::clone(&frame.planes), frame.blend)
    });
    if landed != Landed::Dropped
        && let Some(canvas) = app.scene.live_canvas(token)
    {
        let mut feed = app.preview_resources.feed.lock().unwrap_or_else(PoisonError::into_inner);
        let lane = feed.route(token, canvas);
        if landed == Landed::Live {
            lane.frame = frame;
        }
        if let Some(at) = at {
            feed.showed(token, at, paper_control::monotonic_ms());
        }
    }
    if ended {
        app.scene.footage_ended(token);
    }
    landed != Landed::Dropped
}

fn ended(app: &mut App, token: u64) {
    if app.scene.sharpening().is_some() {
        app.scene.footage_ended(token);
    } else {
        app.scene.card_ended(token);
    }
}

fn card(app: &mut App, token: u64, polled: Polled) -> bool {
    if polled.ended {
        app.scene.card_ended(token);
    }
    let outgoing = app.scene.outgoing_token() == Some(token);
    let Some(frame) = polled.frame.filter(|_| outgoing || app.scene.card_open(token)) else {
        return false;
    };
    let canvas = if outgoing { Canvas::Outgoing } else { Canvas::Card };
    app.preview_resources
        .feed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .route(token, canvas)
        .frame = Some(frame);
    true
}
