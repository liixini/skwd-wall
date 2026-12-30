use std::collections::{HashMap, HashSet};

use futures_channel::mpsc::UnboundedReceiver;

use super::*;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::contracts::rendering::{INSTANCE_FLAGS, InstanceRaw, SECTOR_LINE, SHARP};
use crate::infrastructure::runtime::Wake;

const FILES_VAR: &str = "SKWD_SHARP_PROBE_FILES";
const SIZE_VAR: &str = "SKWD_SHARP_PROBE_SIZE";
const CACHE_VAR: &str = "SKWD_SHARP_PROBE_CACHE";
const MODE_VAR: &str = "SKWD_SHARP_PROBE_MODE";
const SPEEDS_VAR: &str = "SKWD_SHARP_PROBE_SPEEDS";
const DEFAULT_SIZE: &str = "1920x1080";
const GENERATED: u32 = 24;
const GENERATED_SIDE: (u32, u32) = (1920, 1080);
const LIGHTHOUSE: &str = "lighthouse";
const SPEEDS: &str = "10,20,40";
const SCROLL: Duration = Duration::from_secs(4);
const SETTLE: Duration = Duration::from_secs(1);
const STATUS: &str = "/proc/self/status";
const CLEAR_REFS: &str = "/proc/self/clear_refs";
const RESET_PEAK: &str = "5";
const PEAK_RSS: &str = "VmHWM:";
const KIB: u64 = 1024;
const PERCENTILES: [usize; 3] = [50, 90, 99];
const OUTPUT: &str = "DP-1";
const FORWARD: usize = 10;
const BACK: usize = 5;
const DWELL: Duration = Duration::from_millis(250);
const GIVE_UP: Duration = Duration::from_secs(5);
const BURSTS: usize = 12;
const NOTCHES: usize = 12;
const NOTCH_GAP: Duration = Duration::from_millis(25);
const KINDS: [WallpaperKind; 3] = [WallpaperKind::Static, WallpaperKind::Video, WallpaperKind::We];

#[derive(Default)]
struct Step {
    picked: Option<Duration>,
    first: Option<Duration>,
    all: Option<Duration>,
    shown: usize,
    gliding: usize,
    evicted: usize,
    copies: usize,
    relanded: usize,
    layers: u32,
    stills: Vec<(WallpaperKind, Duration)>,
    picks: HashMap<u32, Duration>,
    landed: Option<Duration>,
}

struct Probe {
    app: App,
    rx: UnboundedReceiver<Wake>,
    decodes: Vec<(WallpaperKind, Duration)>,
    delivered: HashSet<u32>,
    decoded: Vec<u32>,
    _dir: Option<tempfile::TempDir>,
}

#[derive(Default)]
struct Scroll {
    ticks: Vec<Duration>,
    landings: Vec<(usize, u64)>,
    pieces: usize,
    stand_ins: usize,
    pulling: usize,
    seen: HashSet<u32>,
    entered: HashMap<u32, Duration>,
    still: HashMap<u32, Duration>,
    sharp: HashMap<u32, Duration>,
    decoded: usize,
    repeats: usize,
    wasted: usize,
    shelf: u64,
    rss: u64,
}

impl Scroll {
    fn waits(&self, landed: &HashMap<u32, Duration>) -> (Vec<Duration>, usize) {
        let mut waits: Vec<Duration> = self
            .entered
            .iter()
            .filter_map(|(store, at)| landed.get(store).map(|done| done.saturating_sub(*at)))
            .collect();
        waits.sort_unstable();
        (waits, self.entered.len() - landed.len())
    }
}

fn baked_thumb(cache: &str, item: &crate::domain::library::catalog::Wallpaper) -> String {
    let stem = |path: &str| {
        let stem = std::path::Path::new(path).file_stem().expect("probe file");
        stem.to_string_lossy().into_owned()
    };
    match item.kind {
        WallpaperKind::Static => format!("{cache}/thumbs/{}.webp", stem(&item.path)),
        WallpaperKind::Video => format!("{cache}/video-thumbs/{}.webp", stem(&item.path)),
        WallpaperKind::We => format!("{cache}/we-thumbs/{}.webp", stem(&item.scene_clip)),
    }
}

impl Probe {
    fn new() -> Self {
        let (dir, files) = inputs();
        let size = std::env::var(SIZE_VAR).unwrap_or_else(|_| DEFAULT_SIZE.into());
        let (width, height) = size.split_once('x').expect("WxH");
        let [width, height]: [i32; 2] = [width, height].map(|side| side.parse().expect("side"));
        let mode = std::env::var(MODE_VAR).unwrap_or_else(|_| LIGHTHOUSE.into());
        let mut app = test_app();
        let walls: Vec<Value> = files
            .iter()
            .enumerate()
            .map(|(idx, (kind, _))| {
                let mut item = wall(&format!("p{idx:03}"), kind.as_str(), idx as i64, idx as i64);
                item["key"] = json!(format!("probe-{idx}"));
                item
            })
            .collect();
        seed(&mut app, &walls);
        edit_catalog(&mut app, |catalog| {
            for (item, (kind, path)) in catalog.items.iter_mut().zip(&files) {
                if *kind == WallpaperKind::We {
                    item.we_id.clone_from(&item.name);
                    item.scene_clip.clone_from(path);
                } else {
                    item.path.clone_from(path);
                }
            }
        });
        if let Ok(cache) = std::env::var(CACHE_VAR) {
            app.config.save_key(skwd_config::keys::performance::STILL_BLOCKS, json!(true));
            edit_catalog(&mut app, |catalog| {
                for item in &mut catalog.items {
                    item.thumb = baked_thumb(&cache, item);
                }
            });
        }
        app.refilter();
        app.scene.viewport = (width as f32, height as f32);
        let _ = update(&mut app, Message::SetViewMode(mode));
        app.runtime_state.picker_output = Some(OUTPUT.into());
        app.daemon.output_statuses = vec![OutputStatus {
            name: OUTPUT.into(),
            kind: MediaKind::Static,
            path: files[0].1.clone(),
            width,
            height,
            logical_width: width,
            logical_height: height,
            ..Default::default()
        }];
        let (tx, rx) = futures_channel::mpsc::unbounded();
        app.runtime_state.wake_tx = tx;
        eprintln!("probe: {} files at {size}, fill {:?}", files.len(), app.output_fill(OUTPUT));
        Self {
            app,
            rx,
            decodes: Vec::new(),
            delivered: HashSet::new(),
            decoded: Vec::new(),
            _dir: dir,
        }
    }

    fn frame(&mut self) {
        while let Ok(wake) = self.rx.try_recv() {
            if let Wake::Sharp(store, ..) = &wake {
                self.delivered.insert(*store);
            }
            if let Wake::Sharp(store, _, Some(source)) = &wake {
                self.decodes.push((self.kind(*store), source.decode));
                self.decoded.push(*store);
            }
            if matches!(wake, Wake::Sharp(..) | Wake::Footage(_)) {
                let _ = update(&mut self.app, Message::Daemon(wake));
            }
        }
        let (width, height) = self.app.scene.viewport;
        frame(&mut self.app, Instant::now(), width, height);
    }

    fn held(&self) -> HashSet<u32> {
        self.app.scene.render.renderer.sharp.iter().map(|(store, _)| *store).collect()
    }

    fn watch(&mut self, started: Instant) -> Step {
        let mut step = Step::default();
        let mut waiting = HashSet::new();
        let mut held = self.held();
        let mut layers = self.app.scene.render.renderer.sharp_layers;
        let mut evicted = HashSet::new();
        let mut landed = HashSet::new();
        let mut next = Instant::now();
        while started.elapsed() < GIVE_UP {
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
            next = Instant::now() + FRAME_STEP;
            self.frame();
            let at = started.elapsed();
            let gliding = !self.app.scene.glide_resting();
            let now_held = self.held();
            let gone: Vec<u32> = held.difference(&now_held).copied().collect();
            let grown = self.app.scene.render.renderer.sharp_layers;
            if gliding {
                step.gliding += 1;
                step.evicted += gone.len();
                step.copies += usize::from(grown != layers);
            }
            evicted.extend(gone);
            held = now_held;
            layers = grown;
            let wedges = sharp_wedges(&self.app);
            for &(store, sharp, picked) in &wedges {
                if !sharp {
                    waiting.insert(store);
                } else if waiting.contains(&store) {
                    step.first.get_or_insert(at);
                    if landed.insert(store) {
                        step.stills.push((self.kind(store), at));
                    }
                }
                if sharp && picked {
                    step.picked.get_or_insert(at);
                    step.picks.entry(store).or_insert(at);
                }
            }
            step.shown = wedges.len();
            step.layers = grown;
            step.relanded = wedges.iter().filter(|wedge| evicted.contains(&wedge.0)).count();
            let sharp = !wedges.is_empty() && wedges.iter().all(|wedge| wedge.1);
            if !sharp {
                step.all = None;
            } else if step.all.is_none() {
                step.all = Some(at);
            }
            if sharp && !self.app.scene.is_animating() {
                if waiting.is_empty() {
                    step.first = Some(Duration::ZERO);
                }
                return step;
            }
        }
        step.all = None;
        step
    }

    fn slices(&self) -> Vec<(u32, f32)> {
        let (scene, filtered) = (&self.app.scene, &self.app.library_session.filtered);
        let shows = |hit: &crate::frontend::scene::layout::Hit| {
            let rect = [hit.cx, hit.cy, hit.hw, hit.hh];
            let bodies =
                scene.render.instances.iter().filter(|inst| {
                    inst.rect == rect && inst.misc[INSTANCE_FLAGS] & SECTOR_LINE == 0
                });
            let blend =
                |inst: &InstanceRaw| f32::from(u8::from(inst.misc[INSTANCE_FLAGS] & SHARP != 0));
            bodies.map(blend).fold(0.0, f32::max)
        };
        scene.render.hits.iter().map(|hit| (filtered[hit.index], shows(hit))).collect()
    }

    fn scroll(&mut self, speed: f32) -> Scroll {
        let mut run = Scroll::default();
        let started = Instant::now();
        let gap = Duration::from_secs_f32(speed.recip());
        let mut notch = started;
        let before: HashSet<u32> = self.slices().iter().map(|slice| slice.0).collect();
        let pictures = &self.app.scene.render.renderer.sharp;
        let mut held: HashSet<u64> = pictures.iter().map(|(_, picture)| picture.id).collect();
        while started.elapsed() < SCROLL + SETTLE {
            if started.elapsed() < SCROLL && Instant::now() >= notch {
                let _ = update(&mut self.app, Message::Wheel(-1.0));
                notch += gap;
            }
            let ticked = Instant::now();
            self.frame();
            run.ticks.push(ticked.elapsed());
            let pictures = &self.app.scene.render.renderer.sharp;
            let fresh: Vec<_> =
                pictures.iter().filter(|(_, picture)| !held.contains(&picture.id)).collect();
            run.landings
                .push((fresh.len(), fresh.iter().map(|(_, picture)| picture.bytes()).sum()));
            held = pictures.iter().map(|(_, picture)| picture.id).collect();
            let at = started.elapsed();
            for (store, blend) in self.slices() {
                run.pieces += 1;
                run.stand_ins += usize::from(blend == 0.0);
                run.pulling += usize::from(blend > 0.0 && blend < 1.0);
                run.seen.insert(store);
                if before.contains(&store) {
                    continue;
                }
                run.entered.entry(store).or_insert(at);
                if blend > 0.0 {
                    run.still.entry(store).or_insert(at);
                }
                if blend >= 1.0 {
                    run.sharp.entry(store).or_insert(at);
                }
            }
            run.shelf = run.shelf.max(self.app.runtime_state.shelf.bytes());
            std::thread::sleep(FRAME_STEP.saturating_sub(ticked.elapsed()));
        }
        run.decoded = self.decoded.len();
        run.repeats = run.decoded - self.decoded.iter().collect::<HashSet<_>>().len();
        run.wasted = self.decoded.iter().filter(|store| !run.seen.contains(store)).count();
        run.rss = peak_rss();
        run
    }

    fn kind(&self, store: u32) -> WallpaperKind {
        self.app.library_session.library.catalog().items[store as usize].kind
    }

    fn burst(&mut self) -> (Step, Option<(WallpaperKind, bool)>) {
        self.delivered.clear();
        for _ in 0..NOTCHES {
            let _ = update(&mut self.app, Message::Wheel(-1.0));
            let until = Instant::now() + NOTCH_GAP;
            while Instant::now() < until {
                self.frame();
                std::thread::sleep(FRAME_STEP.min(until.saturating_duration_since(Instant::now())));
            }
        }
        let mut step = self.watch(Instant::now());
        let picked = sharp_wedges(&self.app).into_iter().find(|wedge| wedge.2);
        step.landed = picked.and_then(|wedge| step.picks.get(&wedge.0).copied());
        (step, picked.map(|wedge| (self.kind(wedge.0), self.delivered.contains(&wedge.0))))
    }

    fn dwell(&mut self) {
        let until = Instant::now() + DWELL;
        while Instant::now() < until {
            std::thread::sleep(FRAME_STEP);
            self.frame();
        }
    }
}

fn inputs() -> (Option<tempfile::TempDir>, Vec<(WallpaperKind, String)>) {
    if let Ok(list) = std::env::var(FILES_VAR) {
        let files = std::fs::read_to_string(list)
            .expect("probe list")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(listed)
            .collect();
        return (None, files);
    }
    let dir = tempfile::tempdir().expect("probe dir");
    let (width, height) = GENERATED_SIDE;
    let files = (0..GENERATED)
        .map(|idx| {
            let path = dir.path().join(format!("probe-{idx:03}.png"));
            let picture = image::RgbImage::from_fn(width, height, |x, y| {
                let shade = (idx * 11 % 256) as u8;
                image::Rgb([(x * 255 / width) as u8, (y * 255 / height) as u8, shade])
            });
            picture.save(&path).expect("probe picture");
            (WallpaperKind::Static, path.to_string_lossy().into_owned())
        })
        .collect();
    (Some(dir), files)
}

fn listed(line: &str) -> (WallpaperKind, String) {
    let tagged = line.split_once(':').and_then(|(tag, path)| {
        KINDS.into_iter().find(|kind| kind.as_str() == tag).map(|kind| (kind, path.to_owned()))
    });
    tagged.unwrap_or_else(|| (WallpaperKind::Static, line.to_owned()))
}

fn peak_rss() -> u64 {
    let status = std::fs::read_to_string(STATUS).expect("status");
    let line = status.lines().find(|line| line.starts_with(PEAK_RSS)).expect("peak");
    let kib: u64 = line.split_whitespace().nth(1).and_then(|kib| kib.parse().ok()).expect("kib");
    kib * KIB
}

fn spread(sorted: &[Duration]) -> String {
    let at =
        |pct: usize| sorted.get((sorted.len() * pct / 100).min(sorted.len().saturating_sub(1)));
    let picks: Vec<String> = PERCENTILES.iter().map(|pct| ms(at(*pct).copied())).collect();
    format!("p50/p90/p99 {} max {}", picks.join("/"), ms(sorted.last().copied()))
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / (KIB * KIB) as f64
}

fn ms(value: Option<Duration>) -> String {
    value.map_or_else(|| String::from("timeout"), |at| format!("{:.1}", at.as_secs_f64() * 1e3))
}

fn by_kind(samples: &[(WallpaperKind, Duration)], kind: WallpaperKind) -> (String, usize) {
    let mut times: Vec<Duration> =
        samples.iter().filter(|sample| sample.0 == kind).map(|sample| sample.1).collect();
    times.sort_unstable();
    (ms(times.get(times.len() / 2).copied()), times.len())
}

fn median(steps: &[Step], pick: fn(&Step) -> Option<Duration>) -> String {
    let mut values: Vec<Duration> = steps.iter().filter_map(pick).collect();
    values.sort_unstable();
    let missed = steps.len() - values.len();
    let mid = values.get(values.len() / 2).copied();
    format!("{} ({missed} timeouts)", ms(mid))
}

#[test]
#[ignore = "needs a Vulkan adapter; SKWD_SHARP_PROBE_FILES swaps in real wallpapers"]
fn sharp_step_probe() {
    let mut probe = Probe::new();
    let opened = Instant::now();
    probe.app.open_on_applied();
    let open = probe.watch(opened);
    eprintln!(
        "open: picked {} first {} all {} shown {} layers {}",
        ms(open.picked),
        ms(open.first),
        ms(open.all),
        open.shown,
        open.layers
    );
    probe.dwell();
    let mut steps = Vec::new();
    for (idx, forward) in (0..FORWARD).map(|_| true).chain((0..BACK).map(|_| false)).enumerate() {
        let started = Instant::now();
        let key = if forward { Message::KeyNext } else { Message::KeyPrev };
        let _ = update(&mut probe.app, key);
        let step = probe.watch(started);
        eprintln!(
            "step {idx:02} {}: picked {} first {} all {} shown {} glide frames {} evicted {} copies {} relanded {} layers {}",
            if forward { "next" } else { "back" },
            ms(step.picked),
            ms(step.first),
            ms(step.all),
            step.shown,
            step.gliding,
            step.evicted,
            step.copies,
            step.relanded,
            step.layers
        );
        steps.push(step);
        probe.dwell();
    }
    eprintln!(
        "total: glide frames {} evicted mid-glide {} array copies mid-glide {} relanded {}",
        steps.iter().map(|step| step.gliding).sum::<usize>(),
        steps.iter().map(|step| step.evicted).sum::<usize>(),
        steps.iter().map(|step| step.copies).sum::<usize>(),
        steps.iter().map(|step| step.relanded).sum::<usize>()
    );
    let stills: Vec<_> =
        steps.iter().chain([&open]).flat_map(|step| step.stills.iter().copied()).collect();
    for kind in KINDS {
        let (still, landed) = by_kind(&stills, kind);
        let (decode, decoded) = by_kind(&probe.decodes, kind);
        eprintln!(
            "still {}: median {still} over {landed}, decode median {decode} over {decoded}",
            kind.as_str()
        );
    }
    let (ahead, back) = steps.split_at(FORWARD);
    for (what, part) in [("next", ahead), ("back", back), ("every", &steps[..])] {
        eprintln!(
            "median {what}: picked {} first {} all {}",
            median(part, |step| step.picked),
            median(part, |step| step.first),
            median(part, |step| step.all)
        );
    }
    let mut bursts = Vec::new();
    for idx in 0..BURSTS {
        let (burst, landed) = probe.burst();
        let kind = landed.map(|landed| landed.0);
        eprintln!(
            "burst {idx:02} onto {}: landed {} first {} all {} decoded {}",
            kind.map_or("nothing", WallpaperKind::as_str),
            ms(burst.landed),
            ms(burst.first),
            ms(burst.all),
            landed.is_some_and(|landed| landed.1)
        );
        if kind == Some(WallpaperKind::Static) {
            bursts.push(burst);
        }
        probe.dwell();
    }
    eprintln!(
        "median burst onto pictures ({}): landed {} first {} all {}",
        bursts.len(),
        median(&bursts, |step| step.landed),
        median(&bursts, |step| step.first),
        median(&bursts, |step| step.all)
    );
}

#[test]
#[ignore = "needs a Vulkan adapter; SKWD_SHARP_PROBE_FILES swaps in real wallpapers"]
fn sharp_scroll_probe() {
    let speeds = std::env::var(SPEEDS_VAR).unwrap_or_else(|_| SPEEDS.into());
    for speed in speeds.split(',').map(|speed| speed.parse::<f32>().expect("speed")) {
        let mut probe = Probe::new();
        probe.app.open_on_applied();
        probe.watch(Instant::now());
        probe.dwell();
        std::fs::write(CLEAR_REFS, RESET_PEAK).expect("reset peak");
        let rested = peak_rss();
        probe.decoded.clear();
        let run = probe.scroll(speed);
        let mut ticks = run.ticks.clone();
        ticks.sort_unstable();
        let (still, never) = run.waits(&run.still);
        let (sharp, blurred) = run.waits(&run.sharp);
        eprintln!(
            "speed {speed}/s: frames {} slice-frames {} stand-in {:.1}% pulling {:.1}%",
            run.ticks.len(),
            run.pieces,
            run.stand_ins as f64 * 100.0 / run.pieces as f64,
            run.pulling as f64 * 100.0 / run.pieces as f64
        );
        eprintln!(
            "speed {speed}/s: entered {} to still {} never {never}",
            run.entered.len(),
            spread(&still)
        );
        eprintln!("speed {speed}/s: to sharp {} never {blurred}", spread(&sharp));
        eprintln!(
            "speed {speed}/s: decodes {} repeats {} wasted {} shelf peak {:.1} MiB rss rest {:.1} peak {:.1} MiB",
            run.decoded,
            run.repeats,
            run.wasted,
            mib(run.shelf),
            mib(rested),
            mib(run.rss)
        );
        eprintln!("speed {speed}/s: frame cpu {}", spread(&ticks));
        let most = run.landings.iter().map(|landing| landing.0).max().unwrap_or(0);
        let heaviest = run.landings.iter().map(|landing| landing.1).max().unwrap_or(0);
        let busy = run.landings.iter().filter(|landing| landing.0 > 0).count();
        eprintln!(
            "speed {speed}/s: landing frames {busy} most stills {most} heaviest {:.1} MiB",
            mib(heaviest)
        );
    }
}
