use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use paper_geom::FillMode;

use super::desktop::{composed, decode, image_header};
use super::footage::{converted, footage, picture, scale_rgba, still, still_cost};
use super::still_blocks::{self, Baked};
use crate::contracts::rendering::{FrameLayout, SharpStill, Yuv};

const THREAD: &str = "sharp-slice";
const HEADER: u64 = 40;
const WEBP_CHUNKS: u64 = 12;
const WEBP_CHUNK_HEAD: usize = 8;
const FOURCC: usize = 4;
const RGBA_BYTES: u64 = size_of::<image::Rgba<u8>>() as u64;
const RGBA_FLOAT_BYTES: u64 = size_of::<image::Rgba<f32>>() as u64;
const CONVERSION_BUFFERS: u64 = 2;
const LOSSY_WEBP: &[u8; FOURCC] = b"VP8 ";
const RGBA_WEBP: [&[u8; FOURCC]; 3] = [b"VP8L", b"ALPH", b"ANIM"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Shown(u64),
    Ahead,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub store: u32,
    pub lane: Lane,
    pub path: PathBuf,
    pub start: Option<Duration>,
    pub layout: FrameLayout,
    pub baked: Option<Baked>,
}

#[derive(Debug, Clone)]
pub struct Source {
    pub path: PathBuf,
    pub layout: FrameLayout,
    pub picture: SharpStill,
    pub decode: Duration,
}

pub struct Loaded {
    pub store: u32,
    pub lane: Lane,
    pub picture: Option<Source>,
}

#[derive(Clone, Copy)]
pub struct Budget {
    pub bytes: u64,
    pub measure: fn(&Job) -> u64,
}

type Key = (u32, Lane);

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Job>,
    admitting: Vec<Key>,
    decoding: Vec<Key>,
    running: Vec<Key>,
    load: u64,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

pub struct Loader {
    shared: Arc<Shared>,
}

pub fn scaled(fill: FillMode) -> bool {
    matches!(fill, FillMode::Fill | FillMode::Stretch | FillMode::Span)
}

pub fn sharpen(job: &Job) -> Option<Source> {
    let started = Instant::now();
    let picture = still_blocks::load(job)
        .or_else(|| if scaled(job.layout.fill) { placed(job) } else { composed_still(job) })?;
    Some(Source { path: job.path.clone(), layout: job.layout, picture, decode: started.elapsed() })
}

fn needs_rgba(path: &Path) -> bool {
    let mut head = Vec::new();
    let Ok(mut file) = File::open(path) else { return false };
    if (&mut file).take(HEADER).read_to_end(&mut head).is_err() {
        return false;
    }
    match image::guess_format(&head) {
        Ok(image::ImageFormat::Jpeg) | Err(_) => false,
        Ok(image::ImageFormat::WebP) => !lossy_webp(&mut file).unwrap_or(false),
        Ok(_) => true,
    }
}

fn lossy_webp(file: &mut File) -> io::Result<bool> {
    file.seek(SeekFrom::Start(WEBP_CHUNKS))?;
    loop {
        let mut head = [0; WEBP_CHUNK_HEAD];
        file.read_exact(&mut head)?;
        let [tag, size] = [0, FOURCC].map(|at| std::array::from_fn(|byte| head[at + byte]));
        if &tag == LOSSY_WEBP {
            return Ok(true);
        }
        if RGBA_WEBP.contains(&&tag) {
            return Ok(false);
        }
        let size = u32::from_le_bytes(size);
        file.seek(SeekFrom::Current(i64::from(size) + i64::from(size % 2)))?;
    }
}

fn placed(job: &Job) -> Option<SharpStill> {
    let layout = &job.layout;
    let decoded = match job.start {
        Some(start) => footage(&job.path, start, layout),
        None if needs_rgba(&job.path) => return rgba(job),
        None => picture(&job.path, layout),
    };
    let error = match decoded {
        Ok(picture) => return Some(picture.into()),
        Err(error) => error,
    };
    if job.start.is_some() {
        log::warn!("footage: {} has no still: {error}", job.path.display());
        return None;
    }
    log::debug!("desktop: {} not decoded by ffmpeg: {error}", job.path.display());
    rgba(job)
}

fn rgba(job: &Job) -> Option<SharpStill> {
    let layout = &job.layout;
    let picture = decode(&job.path)?;
    let source = [picture.width(), picture.height()];
    let rect @ [x, y, width, height] = layout.crop(source);
    let target = still_size([width, height], layout.size);
    if [x, y, width, height] == [0, 0, source[0], source[1]] && target == source {
        return Some(SharpStill::rgba(source, picture.into_raw()));
    }
    if target != [width, height]
        && let Ok(pixels) = scale_rgba(source, picture.as_raw(), rect, target)
    {
        return Some(SharpStill::rgba(target, pixels));
    }
    let cropped = image::imageops::crop_imm(&picture, x, y, width, height);
    let pixels = if target == [width, height] {
        cropped.to_image()
    } else {
        image::imageops::resize(
            &*cropped,
            target[0],
            target[1],
            image::imageops::FilterType::Triangle,
        )
    };
    Some(SharpStill::rgba(target, pixels.into_raw()))
}

fn still_size(crop: [u32; 2], screen: [u32; 2]) -> [u32; 2] {
    std::array::from_fn(|axis| crop[axis].min(screen[axis]).max(1))
}

fn composed_still(job: &Job) -> Option<SharpStill> {
    let picture = match job.start {
        Some(start) => still(&job.path, start)?,
        None => decode(&job.path)?,
    };
    let FrameLayout { size, fill, background, span } = job.layout;
    let composed = composed(&picture, size, fill, background, span);
    if job.start.is_none() && needs_rgba(&job.path) {
        return Some(SharpStill::rgba(composed.size, composed.rgba));
    }
    let [width, height] = composed.size;
    yuv(converted(composed.size, &composed.rgba, [0, 0, width, height], size), &job.path)
        .map(SharpStill::from)
}

fn yuv(converted: Result<Yuv, ffmpeg_the_third::Error>, path: &Path) -> Option<Yuv> {
    converted
        .inspect_err(|error| log::warn!("desktop: {} not converted: {error}", path.display()))
        .ok()
}

pub fn held(job: &Job) -> u64 {
    if let Some(cost) = still_blocks::cost(job) {
        return cost;
    }
    let pixels = |[width, height]: [u32; 2]| u64::from(width) * u64::from(height);
    let rgba = |size| pixels(size).saturating_mul(RGBA_BYTES);
    let scaled = scaled(job.layout.fill);
    let decoding = match job.start {
        Some(_) => still_cost(&job.path)
            .map(|(size, bytes)| if scaled { bytes } else { bytes.saturating_add(rgba(size)) }),
        None => image_header(&job.path).map(|(size, channels)| {
            let decoding =
                pixels(size).saturating_mul(u64::from(channels).max(RGBA_BYTES) + RGBA_BYTES);
            if !scaled {
                return decoding;
            }
            let [_, _, width, height] = job.layout.crop(size);
            let target = still_size([width, height], job.layout.size);
            if target == [width, height] {
                return decoding;
            }
            let vertical_pass = pixels([width, target[1]]).saturating_mul(RGBA_FLOAT_BYTES);
            let scaled = rgba(target).saturating_mul(CONVERSION_BUFFERS);
            decoding.saturating_add(vertical_pass.max(scaled)).saturating_add(rgba(target))
        }),
    };
    let Some(decoding) = decoding else { return 0 };
    let target = job.layout.size;
    let composed = if scaled { 0 } else { rgba(target).saturating_mul(CONVERSION_BUFFERS) };
    let yuv = (Yuv::bytes(target) as u64).saturating_mul(CONVERSION_BUFFERS);
    decoding.saturating_add(composed).saturating_add(yuv)
}

impl Loader {
    pub fn new(
        threads: usize,
        budget: Budget,
        work: impl Fn(&Job) -> Option<Source> + Send + Sync + 'static,
        deliver: impl Fn(Loaded) + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let work = Arc::new(work);
        let deliver = Arc::new(deliver);
        for _ in 0..threads {
            let (worker, work, deliver) =
                (Arc::clone(&shared), Arc::clone(&work), Arc::clone(&deliver));
            std::thread::Builder::new().name(THREAD.into()).spawn(move || {
                while let Some(job) = worker.next() {
                    let key = (job.store, job.lane);
                    let cost = (budget.measure)(&job).min(budget.bytes);
                    if !worker.admit(key, cost, budget.bytes) {
                        continue;
                    }
                    let picture = work(&job);
                    worker.finish(key, cost);
                    deliver(Loaded { store: job.store, lane: job.lane, picture });
                }
            })?;
        }
        Ok(Self { shared })
    }

    pub fn request(&self, jobs: Vec<Job>) {
        if jobs.is_empty() {
            return;
        }
        let mut queue = self.shared.lock();
        for job in jobs {
            let (store, key) = (job.store, (job.store, job.lane));
            if job.lane == Lane::Ahead {
                let running = queue.running.iter().any(|held| held.0 == store);
                if running || queue.waiting.iter().any(|held| held.store == store) {
                    continue;
                }
            } else if queue.decoding.contains(&(store, Lane::Ahead))
                || queue.running.contains(&key)
                || queue.waiting.iter().any(|held| (held.store, held.lane) == key)
            {
                continue;
            } else {
                queue.waiting.retain(|held| held.store != store || held.lane != Lane::Ahead);
                queue.admitting.retain(|held| *held != (store, Lane::Ahead));
            }
            queue.waiting.push_back(job);
        }
        drop(queue);
        self.shared.wake.notify_all();
    }

    pub fn keep(&self, wanted: impl Fn(u32, Lane) -> bool) -> Vec<(u32, u64)> {
        let mut queue = self.shared.lock();
        let (kept, dropped): (VecDeque<Job>, VecDeque<Job>) = std::mem::take(&mut queue.waiting)
            .into_iter()
            .partition(|job| wanted(job.store, job.lane));
        queue.waiting = kept;
        let (held, gone): (Vec<Key>, Vec<Key>) = std::mem::take(&mut queue.admitting)
            .into_iter()
            .partition(|(store, lane)| wanted(*store, *lane));
        queue.admitting = held;
        drop(queue);
        self.shared.wake.notify_all();
        let dropped = dropped.into_iter().map(|job| (job.store, job.lane)).chain(gone);
        dropped
            .filter_map(|(store, lane)| match lane {
                Lane::Shown(generation) => Some((store, generation)),
                Lane::Ahead => None,
            })
            .collect()
    }

    #[cfg(test)]
    pub fn depth(&self) -> (usize, usize) {
        let queue = self.shared.lock();
        (queue.running.len(), queue.waiting.len())
    }
}

impl Shared {
    fn lock(&self) -> std::sync::MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn admit(&self, key: Key, cost: u64, bytes: u64) -> bool {
        let mut queue = self.lock();
        while queue.admitting.contains(&key) && queue.load > 0 && queue.load + cost > bytes {
            queue = self.wake.wait(queue).unwrap_or_else(PoisonError::into_inner);
        }
        let Some(at) = queue.admitting.iter().position(|held| *held == key) else {
            queue.release(key);
            return false;
        };
        queue.admitting.swap_remove(at);
        queue.decoding.push(key);
        queue.load += cost;
        true
    }

    fn finish(&self, key: Key, cost: u64) {
        let mut queue = self.lock();
        queue.release(key);
        queue.load -= cost;
        drop(queue);
        self.wake.notify_all();
    }

    fn next(&self) -> Option<Job> {
        let mut queue = self.lock();
        loop {
            if queue.closed {
                return None;
            }
            let shown = queue.waiting.iter().position(|job| job.lane != Lane::Ahead);
            if let Some(job) = queue.waiting.remove(shown.unwrap_or(0)) {
                queue.running.push((job.store, job.lane));
                queue.admitting.push((job.store, job.lane));
                return Some(job);
            }
            queue = self.wake.wait(queue).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

impl Queue {
    fn release(&mut self, key: Key) {
        for keys in [&mut self.running, &mut self.decoding] {
            if let Some(at) = keys.iter().position(|held| *held == key) {
                keys.swap_remove(at);
            }
        }
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.wake.notify_all();
    }
}

#[derive(Default)]
pub struct Shelf {
    held: VecDeque<Source>,
    bytes: u64,
}

impl Shelf {
    pub fn claim(&mut self, path: &Path, layout: &FrameLayout) -> Option<Source> {
        let held = |source: &Source| source.path == path && source.layout == *layout;
        let at = self.held.iter().position(held)?;
        if !self.held[at].picture.texels.baked() {
            return Some(self.held[at].clone());
        }
        let source = self.held.remove(at)?;
        self.bytes -= source.picture.pixels.len() as u64;
        Some(source)
    }

    pub fn holds(&self, path: &Path, layout: &FrameLayout) -> bool {
        self.held.iter().any(|source| source.path == path && source.layout == *layout)
    }

    pub fn put(&mut self, source: Source, room: u64) {
        let same = |held: &Source| held.path == source.path && held.layout == source.layout;
        if let Some(at) = self.held.iter().position(same)
            && let Some(old) = self.held.remove(at)
        {
            self.bytes -= old.picture.pixels.len() as u64;
        }
        self.bytes += source.picture.pixels.len() as u64;
        self.held.push_back(source);
        while self.bytes > room
            && let Some(old) = self.held.pop_front()
        {
            self.bytes -= old.picture.pixels.len() as u64;
        }
    }

    pub fn clear(&mut self) {
        self.held.clear();
        self.bytes = 0;
    }

    pub fn fits(&self, room: u64) -> usize {
        let held = self.held.len() as u64;
        if self.bytes == 0 {
            return usize::MAX;
        }
        usize::try_from(room * held / self.bytes).unwrap_or(usize::MAX)
    }

    #[cfg(test)]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

#[cfg(test)]
#[path = "sharp_tests.rs"]
mod tests;
