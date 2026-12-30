use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::contracts::rendering::{
    BLUR, Canvas, FAR, FrameLayout, FramePicture, INSTANCE_FLAGS, NEAR, Planes, SHARP, SHARP_LAYER,
    STAND_IN, SharpPicture, Yuv, placed,
};
use crate::domain::library::catalog::Catalog;
use crate::frontend::animation::{MS_PER_SECOND, MotionProfile, Tween};
use crate::frontend::scene::glide::SPEED_CAP;
use crate::frontend::scene::layout::{self, Mode};
use crate::frontend::scene::{ExitTiming, InstanceRaw, SharpenSpec};

use super::exit_state::Exit;
use super::footage_state::Stream;
use super::layout_helpers::{THUMB_H, THUMB_W};
use super::model::{RebuildCtx, SceneCore};

const CACHE_BYTES: u64 = 128 * 1024 * 1024;
const STREAM_DWELL: f32 = 2.0 / SPEED_CAP;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landed {
    Dropped,
    Fresh,
    Live,
}

pub(super) struct Stance {
    pub(super) spec: &'static SharpenSpec,
    pub(super) resting: bool,
    pub(super) frozen: bool,
    pub(super) exit: &'static ExitTiming,
    pub(super) brace: Option<fn(&mut SceneCore)>,
    pub(super) wait: Option<f32>,
    pub(super) picked: Option<u32>,
    pub(super) landing: i64,
    pub(super) sides: bool,
}

pub(super) struct Sight<'a> {
    pub(super) shown: Vec<u32>,
    pub(super) seen: Option<(i64, i64)>,
    pub(super) filtered: &'a [u32],
    pub(super) catalog: &'a Catalog,
}

impl<'a> Sight<'a> {
    pub(super) fn empty(ctx: &RebuildCtx<'a>) -> Self {
        Self { shown: Vec::new(), seen: None, filtered: ctx.filtered, catalog: ctx.catalog }
    }
}

#[derive(Default)]
struct Pace {
    last: Option<(usize, usize, Instant)>,
    speed: f32,
    dir: i64,
}

impl Pace {
    fn step(&mut self, at: usize, count: usize, now: Instant) {
        if count == 0 {
            return;
        }
        let Some((from, total, since)) = self.last.filter(|last| last.1 == count) else {
            *self = Self { last: Some((at, count, now)), ..Self::default() };
            return;
        };
        let gap = now.saturating_duration_since(since).as_secs_f32();
        if at == from {
            if gap > 0.0 {
                self.speed = self.speed.min(gap.recip());
            }
            return;
        }
        let span = total as i64;
        let delta = (at as i64 - from as i64 + span / 2).rem_euclid(span) - span / 2;
        if gap > 0.0 {
            self.speed = delta.unsigned_abs() as f32 / gap;
        }
        self.dir = delta.signum();
        self.last = Some((at, total, now));
    }

    fn reach(&self, spec: &SharpenSpec, (lo, hi): (i64, i64)) -> Vec<i64> {
        let extra = (self.speed * spec.lead) as usize;
        let lead = (spec.ahead + extra).min(spec.reach);
        let trail = spec.ahead.saturating_sub(extra);
        let (front, back, dir) = if self.dir < 0 { (lo, hi, -1) } else { (hi, lo, 1) };
        let fore = (1..=lead).map(|step| (step, front + dir * step as i64));
        let aft = (1..=trail).map(|step| (step, back - dir * step as i64));
        let mut slots: Vec<(usize, i64)> = fore.chain(aft).collect();
        slots.sort_by_key(|slot| slot.0);
        slots.into_iter().map(|slot| slot.1).collect()
    }
}

impl Stance {
    fn wants(&self, store: u32) -> bool {
        !self.frozen || self.picked == Some(store)
    }
}

enum Content {
    Picture(Arc<SharpPicture>),
    Frame(Arc<FramePicture>),
}

enum Held {
    Asked,
    Refused,
    Ready { content: Content, slot: u32, live: Option<Tween> },
}

struct Entry {
    generation: u64,
    held: Held,
    seen: u64,
    moving: bool,
    asked: Instant,
}

#[derive(Default)]
pub(super) struct Sharp {
    due: Option<Instant>,
    starved: Option<Instant>,
    chosen: Option<u32>,
    changed: Option<Instant>,
    open: Option<Instant>,
    pace: Pace,
    pub(super) shown: Vec<u32>,
    ahead: Vec<u32>,
    fresh: bool,
    entries: HashMap<u32, Entry>,
    landed: VecDeque<(u32, SharpPicture)>,
    layers: u32,
    size: Option<[u32; 2]>,
    clock: u64,
    next: u64,
    layout: Option<FrameLayout>,
}

impl Sharp {
    fn choose(&mut self, store: Option<u32>, now: Instant) {
        if self.chosen == store {
            return;
        }
        let dwell = Duration::from_secs_f32(STREAM_DWELL);
        let isolated = self.changed.is_none_or(|at| now.duration_since(at) >= dwell);
        self.open = Some(if isolated { now } else { now + dwell });
        self.changed = Some(now);
        self.chosen = store;
    }

    fn trim(&mut self) -> bool {
        let Some(size) = self.size else { return false };
        let cost = Yuv::bytes(size) as u64;
        if cost == 0 {
            return false;
        }
        let budget = (CACHE_BYTES / cost).clamp(1, u64::from(self.layers.max(1))) as usize;
        let mut cached: Vec<_> = self
            .entries
            .iter()
            .filter_map(|(&store, entry)| {
                matches!(entry.held, Held::Ready { .. }).then_some((entry.seen, store))
            })
            .collect();
        cached.sort_unstable();
        let mut count = cached.len();
        let mut changed = false;
        for (_, store) in cached {
            if count <= budget {
                break;
            }
            if !self.shown.contains(&store) {
                self.entries.remove(&store);
                count -= 1;
                changed = true;
            }
        }
        changed
    }

    fn issue(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    fn slot(&mut self, keep: u32) -> Option<u32> {
        let taken: Vec<u32> = self
            .entries
            .values()
            .filter_map(|entry| match entry.held {
                Held::Ready { slot, .. } => Some(slot),
                Held::Asked | Held::Refused => None,
            })
            .collect();
        if let Some(free) = (0..self.layers).find(|slot| !taken.contains(slot)) {
            return Some(free);
        }
        let oldest = self
            .entries
            .iter()
            .filter(|(store, entry)| {
                **store != keep
                    && !self.shown.contains(store)
                    && matches!(entry.held, Held::Ready { .. })
            })
            .min_by_key(|(store, entry)| (entry.seen, **store))
            .map(|(store, _)| *store)?;
        match self.entries.remove(&oldest)?.held {
            Held::Ready { slot, .. } => Some(slot),
            Held::Asked | Held::Refused => None,
        }
    }

    fn ready(&mut self, store: u32, content: Content) -> bool {
        let held = match self.entries.get(&store).map(|entry| &entry.held) {
            Some(Held::Ready { slot, .. }) => Some(*slot),
            _ => self.slot(store),
        };
        let Some(slot) = held else {
            self.entries.remove(&store);
            log::debug!("scene: sharp slice {store} dropped, every layer is on screen");
            return false;
        };
        let was_moving = self.entries.get(&store).is_some_and(|entry| entry.moving);
        let (generation, moving) = match &content {
            Content::Picture(picture) => (picture.id, was_moving),
            Content::Frame(frame) => (frame.id, true),
        };
        let asked = self.entries.get(&store).map_or_else(Instant::now, |entry| entry.asked);
        if let Content::Picture(picture) = &content {
            log::debug!(
                "scene: sharp slice {store} landed from {}, {:.1}ms after asked",
                picture.texels.name(),
                asked.elapsed().as_secs_f32() * MS_PER_SECOND
            );
        }
        let held = Held::Ready { content, slot, live: None };
        let seen = self.clock;
        self.entries.insert(store, Entry { generation, held, seen, moving, asked });
        true
    }

    fn asked(&self, store: u32, generation: u64) -> bool {
        self.entries.get(&store).is_some_and(|entry| {
            entry.generation == generation && matches!(entry.held, Held::Asked)
        })
    }
}

fn rising(from: f32, ms: f32) -> Tween {
    let mut tween = MotionProfile::default().override_tween(from, ms);
    tween.retarget(1.0);
    tween
}

pub(super) fn sharpens(catalog: &Catalog, store: u32, placed: bool) -> bool {
    placed && catalog.items.get(store as usize).is_some_and(|item| item.still().is_some())
}

impl SceneCore {
    pub(super) fn stance(&self) -> Option<Stance> {
        match self.mode {
            Mode::Lighthouse => Some(self.lighthouse_stance()),
            Mode::Crescents => Some(self.crescents_stance()),
            Mode::Bias => Some(self.bias_stance()),
            _ => None,
        }
    }

    pub fn sharpening(&self) -> Option<&'static SharpenSpec> {
        self.stance().map(|stance| stance.spec)
    }

    fn scaled_ms(&self, seconds: f32) -> f32 {
        seconds * MS_PER_SECOND * self.motion.scale
    }

    pub(super) fn track_sharp(&mut self, sight: &Sight<'_>) {
        let Some(stance) = self.stance() else { return };
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let items = sight.filtered.len();
        let placed = self.placed();
        let still = |store: &u32| sharpens(sight.catalog, *store, placed);
        let sharp = &mut self.sharp;
        sharp.layers = stance.spec.cap;
        sharp.pace.step(self.current, items, now);
        if stance.landing != 0 {
            sharp.pace.dir = stance.landing.signum();
        }
        let landing = (self.current as i64 + stance.landing).rem_euclid(items.max(1) as i64);
        sharp.choose(sight.filtered.get(landing as usize).copied(), now);
        let mut shown = Vec::new();
        for store in sight.filtered.get(landing as usize).into_iter().chain(&sight.shown) {
            if still(store) && !shown.contains(store) {
                shown.push(*store);
            }
        }
        if stance.sides {
            let span = items as i64;
            let key = |store: &u32| {
                let at = self
                    .lighthouse
                    .entry_for(*store)
                    .and_then(|idx| self.lighthouse.entries[idx].filtered);
                at.map_or((i64::MAX, false), |at| {
                    let delta = (at as i64 - landing + span / 2).rem_euclid(span) - span / 2;
                    (delta.abs(), delta * sharp.pace.dir < 0)
                })
            };
            shown.sort_by_cached_key(key);
        }
        let ahead = sight.seen.map_or_else(Vec::new, |seen| {
            let ahead = sharp.pace.reach(stance.spec, seen);
            let mut stores: Vec<u32> = Vec::new();
            for slot in ahead {
                let store = sight.filtered[slot.rem_euclid(items as i64) as usize];
                if still(&store) && !shown.contains(&store) && !stores.contains(&store) {
                    stores.push(store);
                }
            }
            stores
        });
        if sharp.ahead != ahead {
            sharp.ahead = ahead;
            sharp.fresh = true;
        }
        shown.truncate(stance.spec.cap as usize);
        if sharp.shown == shown || stance.frozen {
            return;
        }
        sharp.clock += 1;
        let clock = sharp.clock;
        sharp.entries.retain(|store, entry| {
            matches!(entry.held, Held::Ready { .. } | Held::Asked) || shown.contains(store)
        });
        for store in &shown {
            if let Some(entry) = sharp.entries.get_mut(store) {
                entry.seen = clock;
            }
        }
        sharp.shown = shown;
        sharp.due = Some(now + Duration::from_secs_f32(stance.spec.rest));
    }

    pub fn sharp_sized(&mut self, size: [u32; 2]) -> bool {
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let sharp = &mut self.sharp;
        if sharp.size.replace(size).is_none_or(|old| old == size) {
            return false;
        }
        sharp.entries.clear();
        sharp.landed.clear();
        self.preview_state.streams.clear();
        if !sharp.shown.is_empty() {
            sharp.due = Some(now);
        }
        true
    }

    pub(super) fn sharpen_now(&mut self) {
        self.sharp.starved = None;
        self.sharp.due = Some(self.motion.last_tick.unwrap_or_else(Instant::now));
    }

    pub(super) fn sharp_resume(&mut self) {
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let sharp = &mut self.sharp;
        if sharp.shown.iter().any(|store| !sharp.entries.contains_key(store)) {
            sharp.due = Some(now);
        }
    }

    pub fn sharp_requests(&mut self, now: Instant) -> Vec<(u32, u64)> {
        let Some(stance) = self.stance().filter(|stance| !stance.frozen) else {
            return Vec::new();
        };
        let sharp = &mut self.sharp;
        if sharp.due.is_some_and(|due| due <= now) {
            sharp.due = None;
            if stance.resting {
                self.motion.needs_frame |= sharp.trim();
            } else {
                sharp.due = Some(now + Duration::from_secs_f32(stance.spec.rest));
            }
        }
        if sharp.starved.is_some_and(|retry| retry > now) {
            return Vec::new();
        }
        sharp.starved = None;
        let missing: Vec<u32> = sharp
            .shown
            .iter()
            .copied()
            .filter(|store| !sharp.entries.contains_key(store))
            .collect();
        let mut asks = Vec::new();
        for store in missing {
            let generation = sharp.issue();
            let (held, seen) = (Held::Asked, sharp.clock);
            let entry = Entry { generation, held, seen, moving: false, asked: Instant::now() };
            sharp.entries.insert(store, entry);
            asks.push((store, generation));
        }
        asks
    }

    pub fn sharp_wants(&self, store: u32) -> bool {
        let Some(stance) = self.stance() else { return false };
        let sharp = &self.sharp;
        let wanted =
            if stance.frozen { stance.picked == Some(store) } else { sharp.shown.contains(&store) };
        wanted && sharp.entries.get(&store).is_some_and(|entry| matches!(entry.held, Held::Asked))
    }

    pub fn take_sharp_ahead(&mut self) -> Vec<u32> {
        let frozen = self.stance().is_none_or(|stance| stance.frozen);
        let sharp = &mut self.sharp;
        if frozen || !sharp.fresh {
            return Vec::new();
        }
        sharp.fresh = false;
        sharp.ahead.iter().copied().filter(|store| !sharp.entries.contains_key(store)).collect()
    }

    pub fn sharp_ahead_wants(&self, store: u32) -> bool {
        let frozen = self.stance().is_none_or(|stance| stance.frozen);
        !frozen && (self.sharp.ahead.contains(&store) || self.sharp_wants(store))
    }

    pub fn sharp_waiting(&self, store: u32) -> Option<u64> {
        let entry = self.sharp.entries.get(&store)?;
        matches!(entry.held, Held::Asked).then_some(entry.generation)
    }

    pub fn sharp_dropped(&mut self, store: u32, generation: u64, reason: &str) {
        let sharp = &mut self.sharp;
        if sharp.asked(store, generation) {
            sharp.entries.remove(&store);
            log::debug!("scene: sharp slice {store}/{generation} dropped, {reason}");
        }
    }

    pub fn sharp_starved(&mut self, asks: &[(u32, u64)]) {
        let rest = self.sharpening().map_or(0.0, |spec| spec.rest);
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let sharp = &mut self.sharp;
        for (store, generation) in asks {
            if sharp.entries.get(store).is_some_and(|entry| entry.generation == *generation) {
                sharp.entries.remove(store);
            }
        }
        sharp.starved = Some(now + Duration::from_secs_f32(rest));
    }

    pub fn sharp_retry(&mut self) {
        if self.sharp.starved.is_some() {
            self.sharpen_now();
            self.motion.needs_frame = true;
        }
    }

    pub fn sharp_refused(&mut self, store: u32, generation: u64) {
        if let Some(entry) = self.sharp.entries.get_mut(&store)
            && entry.generation == generation
        {
            entry.held = Held::Refused;
        }
    }

    pub fn sharp_ready(&mut self, store: u32, generation: u64, picture: SharpPicture) -> bool {
        let frozen = self.stance().is_some_and(|stance| !stance.wants(store));
        let sharp = &mut self.sharp;
        if !sharp.asked(store, generation) || picture.id != generation {
            log::debug!("scene: sharp slice {store}/{generation} dropped, stale");
            return false;
        }
        if frozen {
            sharp.entries.remove(&store);
            log::debug!("scene: sharp slice {store}/{generation} dropped, exit started");
            return false;
        }
        sharp.landed.push_back((store, picture));
        self.motion.needs_frame = true;
        true
    }

    fn land_sharp(&mut self) {
        let Some(stance) = self.stance() else { return };
        let sharp = &mut self.sharp;
        sharp.landed.retain(|(store, picture)| {
            sharp.entries.get(store).is_some_and(|entry| {
                entry.generation == picture.id && matches!(entry.held, Held::Asked)
            }) && stance.wants(*store)
        });
        let mut spent = 0;
        loop {
            let first = sharp
                .shown
                .iter()
                .find_map(|shown| sharp.landed.iter().position(|(store, _)| store == shown))
                .unwrap_or(0);
            let Some(bytes) = sharp.landed.get(first).map(|(_, picture)| picture.bytes()) else {
                break;
            };
            if spent > 0 && spent + bytes > stance.spec.land {
                break;
            }
            let Some((store, picture)) = sharp.landed.remove(first) else { break };
            spent += bytes;
            sharp.ready(store, Content::Picture(Arc::new(picture)));
        }
    }

    pub fn remap_sharp(&mut self, moved: impl Fn(u32) -> Option<u32>) {
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let sharp = &mut self.sharp;
        let entries = std::mem::take(&mut sharp.entries);
        let mut dropped = !sharp.landed.is_empty();
        sharp.landed.clear();
        self.preview_state.streams.clear();
        for (store, entry) in entries {
            match (moved(store), &entry.held) {
                (Some(store), Held::Ready { .. }) => {
                    sharp.entries.insert(store, entry);
                }
                _ => dropped = true,
            }
        }
        sharp.shown = sharp.shown.iter().filter_map(|&store| moved(store)).collect();
        if dropped && !sharp.shown.is_empty() {
            sharp.due = Some(now);
        }
    }

    pub fn release_sharp(&mut self) {
        self.sharp = Sharp::default();
        self.preview_state.streams.clear();
    }

    pub fn sharp_loaded(&self) -> Option<Arc<SharpPicture>> {
        let store = self.stance()?.picked?;
        match &self.sharp.entries.get(&store)?.held {
            Held::Ready { content: Content::Picture(picture), .. } => Some(Arc::clone(picture)),
            Held::Ready { content: Content::Frame(_), .. } | Held::Asked | Held::Refused => None,
        }
    }

    pub(super) fn sharp_snapshot(&self) -> Vec<(u32, Arc<SharpPicture>)> {
        if self.sharpening().is_none() {
            return Vec::new();
        }
        let mut pictures: Vec<_> = self
            .sharp
            .entries
            .values()
            .filter_map(|entry| match &entry.held {
                Held::Ready { content: Content::Picture(picture), slot, .. } => {
                    Some((*slot, Arc::clone(picture)))
                }
                Held::Ready { content: Content::Frame(_), .. } | Held::Asked | Held::Refused => {
                    None
                }
            })
            .collect();
        pictures.sort_by_key(|(slot, _)| *slot);
        pictures
    }

    pub(super) fn frame_snapshot(&self) -> (Vec<(u32, Arc<FramePicture>)>, Option<FrameLayout>) {
        if self.sharpening().is_none() {
            return (Vec::new(), None);
        }
        let mut frames: Vec<_> = self
            .sharp
            .entries
            .values()
            .filter_map(|entry| match &entry.held {
                Held::Ready { content: Content::Frame(frame), slot, .. } => {
                    Some((*slot, Arc::clone(frame)))
                }
                Held::Ready { content: Content::Picture(_), .. } | Held::Asked | Held::Refused => {
                    None
                }
            })
            .collect();
        frames.sort_by_key(|(slot, _)| *slot);
        (frames, self.sharp.layout)
    }

    pub(super) fn footage_playing(&self) -> bool {
        self.preview_state.streams.playing() || self.preview_state.outgoing.is_some()
    }

    pub fn footage_layout(&mut self, layout: FrameLayout) {
        self.sharp.layout = Some(layout);
    }

    pub fn footage_asked(&mut self, store: u32, generation: u64) {
        if let Some(entry) = self.sharp.entries.get_mut(&store)
            && entry.generation == generation
        {
            entry.moving = true;
        }
    }

    fn play_after(&self) -> Option<Instant> {
        self.sharp.changed.map(|at| at + self.preview_delay())
    }

    pub fn plan_streams(&mut self) -> Vec<Stream> {
        let Some(stance) = self.stance() else { return Vec::new() };
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let idle = self.exit.phase == Exit::Idle;
        let rested = self.play_after().is_none_or(|at| at <= now);
        let opens = |store: u32| idle && (rested || self.desktop_plays(store));
        let live = self.preview_state.preview_enabled
            && matches!(self.exit.phase, Exit::Idle | Exit::Windup | Exit::Hold)
            && self.sharp.open.is_some_and(|open| open <= now)
            && self.card.flipped.is_none();
        let sharp = &self.sharp;
        let streams = &self.preview_state.streams;
        let moving = |store: &u32| {
            (streams.play_of(*store).is_some() || opens(*store))
                && sharp
                    .entries
                    .get(store)
                    .is_some_and(|entry| entry.moving && !matches!(entry.held, Held::Asked))
        };
        let picked = sharp.chosen.filter(|store| live && moving(store));
        let playing: Vec<u32> = if stance.sides {
            sharp
                .shown
                .iter()
                .copied()
                .filter(|store| live && picked != Some(*store) && moving(store))
                .take(stance.spec.streams.saturating_sub(1))
                .collect()
        } else {
            Vec::new()
        };
        self.preview_state.streams.plan(picked, &playing, stance.spec.streams)
    }

    pub(super) fn stop_streams(&mut self) {
        self.preview_state.streams.clear();
        self.preview_state.outgoing = None;
    }

    pub fn live_canvas(&self, token: u64) -> Option<Canvas> {
        let stance = self.stance()?;
        let stream = self.preview_state.streams.find(token)?;
        let Held::Ready { content: Content::Frame(_), slot, .. } =
            self.sharp.entries.get(&stream.store)?.held
        else {
            return None;
        };
        let side = stance.sides && self.sharp.chosen != Some(stream.store);
        Some(if side { Canvas::Bake(slot) } else { Canvas::Layer(slot) })
    }

    pub fn live_routes(&self) -> Vec<(u64, Canvas)> {
        if !self.stance().is_some_and(|stance| stance.sides) {
            return Vec::new();
        }
        let tokens = self.preview_state.streams.tokens();
        tokens.filter_map(|token| Some((token, self.live_canvas(token)?))).collect()
    }

    pub fn footage_tokens(&self) -> Vec<u64> {
        self.preview_state.streams.tokens().chain(self.outgoing_token()).collect()
    }

    pub fn footage_frame(&mut self, token: u64, planes: Arc<dyn Planes>, blend: f32) -> Landed {
        let Some(spec) = self.sharpening() else { return Landed::Dropped };
        let live_ms = self.scaled_ms(spec.live);
        let Some(stream) = self.preview_state.streams.find(token) else { return Landed::Dropped };
        let sharp = &mut self.sharp;
        let id = sharp.issue();
        let Some(entry) = sharp.entries.get_mut(&stream.store).filter(|entry| entry.moving) else {
            return Landed::Dropped;
        };
        match &mut entry.held {
            Held::Ready { content, live, .. } => {
                *content = Content::Frame(Arc::new(FramePicture::live(id)));
                *live = Some(rising(0.0, live_ms));
                entry.generation = id;
            }
            Held::Refused => {
                let frame = Content::Frame(Arc::new(FramePicture::new(id, planes, blend)));
                if !sharp.ready(stream.store, frame) {
                    return Landed::Dropped;
                }
                self.motion.needs_frame = true;
                return Landed::Fresh;
            }
            Held::Asked => return Landed::Dropped,
        }
        self.motion.needs_frame = true;
        Landed::Live
    }

    pub fn footage_ended(&mut self, token: u64) {
        let Some(stream) = self.preview_state.streams.ended(token) else { return };
        if let Some(entry) = self.sharp.entries.get_mut(&stream.store) {
            entry.moving = false;
        }
    }

    pub(super) fn still_under_live(&self) -> f32 {
        let Some(stance) = self.stance() else { return 0.0 };
        let entry = self.sharp.chosen.and_then(|store| self.sharp.entries.get(&store));
        match entry.map(|entry| &entry.held) {
            Some(Held::Ready { live: Some(live), .. }) => 1.0 - (stance.spec.ease)(live.x),
            _ => 0.0,
        }
    }

    pub(super) fn placed(&self) -> bool {
        self.sharp.layout.is_none_or(|layout| placed(layout.fill, layout.span))
    }

    pub(super) fn sharp_layers(&self) -> u32 {
        self.sharpening().map_or(0, |_| self.sharp.layers)
    }

    pub(super) fn sharp_layer(&self, store: u32) -> Option<u32> {
        match &self.sharp.entries.get(&store)?.held {
            Held::Ready { slot, .. } => Some(*slot),
            Held::Asked | Held::Refused => None,
        }
    }

    pub(super) fn sharpen(&self, body: &mut InstanceRaw, ctx: &RebuildCtx<'_>, store: u32) {
        match self.sharp_layer(store) {
            Some(layer) => {
                body.misc[INSTANCE_FLAGS] |= SHARP;
                body.quad_w[SHARP_LAYER] = layer as f32;
            }
            None => self.stand_in(body, ctx, store),
        }
    }

    fn stand_in(&self, body: &mut InstanceRaw, ctx: &RebuildCtx<'_>, store: u32) {
        let Some(spec) = self.sharpening() else { return };
        if !sharpens(ctx.catalog, store, self.placed()) || !matches!(body.misc[0], NEAR | FAR) {
            return;
        }
        let atlas = ctx.atlas.as_ref();
        if let Some(([x, y], [w, h], layer)) =
            atlas.and_then(|atlas| Some(atlas.far_uv(atlas.far.ready(store as usize)?)))
        {
            body.misc[..2].copy_from_slice(&[FAR, layer]);
            body.uv = [x, y, w, h];
        }
        body.misc[INSTANCE_FLAGS] |= STAND_IN;
        body.flip[BLUR] = spec.stand_in;
    }

    pub(super) fn pin_to_screen(&self, body: &mut InstanceRaw, rect: [f32; 4]) {
        if body.misc[0] == 0 {
            return;
        }
        let [cx, cy, hw, hh] = rect;
        let [vw, vh] = [self.viewport.0, self.viewport.1];
        let (offset, size) = layout::cover_crop(vw, vh, THUMB_W, THUMB_H);
        body.crop = [
            offset[0] + size[0] * (cx - hw) / vw,
            offset[1] + size[1] * (cy - hh) / vh,
            size[0] * hw * 2.0 / vw,
            size[1] * hh * 2.0 / vh,
        ];
    }

    pub(super) fn tick_sharp(&mut self, dt: f32) {
        self.land_sharp();
        for entry in self.sharp.entries.values_mut() {
            if let Held::Ready { live: Some(live), .. } = &mut entry.held {
                live.tick(dt);
            }
        }
    }

    pub(super) fn sharp_settled(&self) -> bool {
        let sharp = &self.sharp;
        sharp.landed.is_empty()
            && sharp.entries.values().all(|entry| match &entry.held {
                Held::Ready { live, .. } => live.as_ref().is_none_or(Tween::settled),
                Held::Asked | Held::Refused => true,
            })
    }

    pub fn sharp_due(&self) -> Option<Instant> {
        let now = self.motion.last_tick;
        let dwell = self.sharp.open.filter(|open| now.is_none_or(|now| *open > now));
        let play = self.play_after().filter(|at| now.is_none_or(|now| *at > now));
        let due =
            self.sharp.due.into_iter().chain(self.sharp.starved).chain(dwell).chain(play).min();
        due.filter(|_| self.stance().is_some_and(|stance| !stance.frozen))
    }

    #[cfg(test)]
    pub fn sharp_all_ready(&self) -> bool {
        self.sharp.shown.iter().all(|store| self.sharp_layer(*store).is_some())
    }

    #[cfg(test)]
    pub fn sharp_in_flight(&self) -> bool {
        let sharp = &self.sharp;
        sharp.entries.iter().any(|(store, entry)| {
            matches!(entry.held, Held::Asked)
                && !sharp
                    .landed
                    .iter()
                    .any(|(landed, picture)| landed == store && picture.id == entry.generation)
        })
    }
}

#[cfg(test)]
#[path = "sharp_state_tests.rs"]
mod tests;
