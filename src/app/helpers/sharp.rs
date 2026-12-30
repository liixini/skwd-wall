use std::ffi::OsStr;
use std::num::NonZero;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use log::debug;
use paper_control::Background;
use paper_geom::FillMode;

use crate::app::App;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::preview::compressed_thumbnails;
use crate::contracts::rendering::{FrameLayout, SharpPicture, Span, placed};
use crate::domain::library::catalog::Still;
use crate::frontend::settings::background::BackgroundControl;
use crate::infrastructure::desktop::physical_size;
use crate::infrastructure::library::still_block_path;
use crate::infrastructure::runtime::Wake;
use crate::infrastructure::sharp::{Budget, Job, Lane, Loader, Source, held, sharpen};
use crate::infrastructure::still_blocks::Baked;

const BLUR_MODE: &str = "blur";
const DROP_NO_LOADER: &str = "loader unavailable";
const DROP_LEFT: &str = "left the dial before it started";
const MS_PER_SECOND: f64 = 1_000.0;
const ORIGIN: (i32, i32) = (0, 0);

pub(crate) fn resized(app: &mut App) {
    if app.scene.sharpening().is_none() {
        return;
    }
    if let Some(target) = target(app)
        && app.scene.sharp_sized(target.size)
    {
        app.runtime_state.shelf.clear();
    }
}

pub(crate) fn poll(app: &mut App, now: Instant) {
    let Some(spec) = app.scene.sharpening() else { return };
    let asks = app.scene.sharp_requests(now);
    let ahead = app.scene.take_sharp_ahead();
    if let Some(loader) = &app.runtime_state.sharp {
        let scene = &app.scene;
        let wanted = |store, lane| match lane {
            Lane::Shown(_) => scene.sharp_wants(store),
            Lane::Ahead => scene.sharp_ahead_wants(store),
        };
        for (store, generation) in loader.keep(wanted) {
            app.scene.sharp_dropped(store, generation, DROP_LEFT);
        }
    }
    if asks.is_empty() && ahead.is_empty() {
        return;
    }
    let Some(target) = target(app) else {
        debug!("scene: picker output unknown, {} sharp slices wait", asks.len());
        app.scene.sharp_starved(&asks);
        return;
    };
    let mut jobs = Vec::new();
    for (store, generation) in asks {
        if let Some(job) = job(app, &target, store, Lane::Shown(generation)) {
            if job.start.is_some() {
                app.scene.footage_asked(store, generation);
            }
            match app.runtime_state.shelf.claim(&job.path, &job.layout) {
                Some(source) => land(app, store, generation, source),
                None => jobs.push(job),
            }
        } else {
            debug!("scene: no sharp slice for store {store}");
            app.scene.sharp_refused(store, generation);
        }
    }
    let shown = jobs.len();
    let fits = app.runtime_state.shelf.fits(spec.shelf);
    jobs.extend(ahead.into_iter().take(fits).filter_map(|store| {
        let job = job(app, &target, store, Lane::Ahead)?;
        (!app.runtime_state.shelf.holds(&job.path, &job.layout)).then_some(job)
    }));
    if jobs.is_empty() {
        return;
    }
    debug!("scene: {shown} sharp slices asked, {} ahead", jobs.len() - shown);
    if app.runtime_state.sharp.is_none() {
        let tx = app.runtime_state.wake_tx.clone();
        let budget = Budget { bytes: spec.budget, measure: held };
        let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
        let loader = Loader::new(threads.min(spec.threads), budget, sharpen, move |loaded| {
            let picture = loaded.picture.map(Arc::new);
            let _ = tx.unbounded_send(Wake::Sharp(loaded.store, loaded.lane, picture));
        });
        match loader {
            Ok(loader) => app.runtime_state.sharp = Some(loader),
            Err(error) => {
                log::warn!("scene: sharp loader unavailable: {error}");
                for job in jobs {
                    if let Lane::Shown(generation) = job.lane {
                        app.scene.sharp_dropped(job.store, generation, DROP_NO_LOADER);
                    }
                }
                return;
            }
        }
    }
    if let Some(loader) = &app.runtime_state.sharp {
        loader.request(jobs);
    }
}

pub(crate) fn delivered(app: &mut App, store: u32, lane: Lane, picture: Option<Arc<Source>>) {
    let landed = match picture.map(Arc::unwrap_or_clone) {
        None => {
            debug!("scene: sharp slice {store} refused, decode failed");
            if let Lane::Shown(generation) = lane {
                app.scene.sharp_refused(store, generation);
            }
            false
        }
        Some(source) => shelve(app, store, lane, source),
    };
    if lane == Lane::Ahead && !landed {
        reask(app, store);
    }
}

fn shelve(app: &mut App, store: u32, lane: Lane, source: Source) -> bool {
    debug!(
        "scene: sharp still {store} {} {} in {:.1}ms, {:?}, {} bytes, {}",
        source.path.file_name().and_then(OsStr::to_str).unwrap_or_default(),
        source.picture.texels.name(),
        source.decode.as_secs_f64() * MS_PER_SECOND,
        source.picture.size,
        source.picture.pixels.len(),
        kind(app, store)
    );
    let Some(spec) = app.scene.sharpening() else { return false };
    if app.runtime_state.sharp.is_none() {
        return false;
    }
    let waiting = app.scene.sharp_waiting(store).filter(|_| {
        target(app)
            .and_then(|target| job(app, &target, store, lane))
            .is_some_and(|job| job.path == source.path && job.layout == source.layout)
    });
    if waiting.is_none() || !source.picture.texels.baked() {
        app.runtime_state.shelf.put(source.clone(), spec.shelf);
    }
    if let Some(generation) = waiting {
        land(app, store, generation, source);
    }
    waiting.is_some()
}

fn reask(app: &App, store: u32) {
    let Some(generation) = app.scene.sharp_waiting(store) else { return };
    let Some(target) = target(app) else { return };
    let Some(job) = job(app, &target, store, Lane::Shown(generation)) else { return };
    if let Some(loader) = &app.runtime_state.sharp {
        loader.request(vec![job]);
    }
}

pub(crate) fn release(app: &mut App) {
    app.runtime_state.sharp = None;
    app.runtime_state.shelf.clear();
}

fn land(app: &mut App, store: u32, generation: u64, source: Source) {
    let keep = log::log_enabled!(log::Level::Debug);
    let picture = SharpPicture::new(generation, source.picture, keep);
    app.scene.sharp_ready(store, generation, picture);
}

pub(crate) struct Target {
    pub(crate) output: String,
    pub(crate) fill: FillMode,
    pub(crate) size: [u32; 2],
    pub(crate) span: Option<Span>,
}

impl Target {
    pub(crate) fn placed(&self) -> bool {
        placed(self.fill, self.span)
    }
}

pub(crate) fn layout(app: &App, target: &Target) -> FrameLayout {
    let background = background(app, &target.output);
    FrameLayout { size: target.size, fill: target.fill, background, span: target.span }
}

pub(crate) fn target(app: &App) -> Option<Target> {
    let output = app.runtime_state.picker_output()?;
    let statuses = &app.daemon.output_statuses;
    let status = statuses.iter().find(|status| status.name == output)?;
    let (wide, high) = status.logical_size();
    let size = physical_size([wide, high], [status.width, status.height])?;
    let fill = app.output_fill(&output);
    let span = (fill == FillMode::Span).then(|| span(statuses, &output)).flatten();
    Some(Target { output, fill, size, span })
}

fn span(statuses: &[OutputStatus], output: &str) -> Option<Span> {
    let shown: Vec<&OutputStatus> =
        statuses.iter().filter(|status| status.is_connected()).collect();
    let alone = shown.len() == 1;
    let rect = |status: &OutputStatus| {
        let (x, y) = status.position.or(alone.then_some(ORIGIN))?;
        let (wide, high) = status.logical_size();
        Some((x, y, wide as u32, high as u32))
    };
    let rects = shown.iter().map(|status| rect(status)).collect::<Option<Vec<_>>>()?;
    let own = shown.iter().find(|status| status.name == output)?;
    Some(Span { bounds: paper_geom::desktop_bounds(&rects)?, output: rect(own)? })
}

fn job(app: &App, target: &Target, store: u32, lane: Lane) -> Option<Job> {
    let item = app.library_session.library.catalog().items.get(store as usize)?;
    let still = item.still().filter(|_| target.placed())?;
    let (path, start) = source(still);
    let baked = (app.config.still_blocks() && compressed_thumbnails()).then(|| Baked {
        path: still_block_path(&item.thumb).into(),
        thumb: (!item.plays_scene_clip()).then(|| PathBuf::from(&item.thumb)),
    });
    let layout = layout(app, target);
    Some(Job { store, lane, path: PathBuf::from(path), start, layout, baked })
}

pub(crate) fn source(still: Still<'_>) -> (&str, Option<Duration>) {
    match still {
        Still::Picture(path) => (path, None),
        Still::Frame(footage) => (footage.path, Some(footage.start)),
    }
}

fn kind(app: &App, store: u32) -> &'static str {
    let item = app.library_session.library.catalog().items.get(store as usize);
    item.map_or("", |item| item.kind.as_str())
}

pub(crate) fn background(app: &App, output: &str) -> Background {
    let control = BackgroundControl::new(&app.config, output);
    Background {
        color: crate::contracts::settings::parse_rgb(&control.color).unwrap_or_default(),
        blur: control.mode == BLUR_MODE,
    }
}
