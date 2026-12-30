use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::clip::{Clip, Frame, Opened, Source};
use super::decoder::START_TOLERANCE;
use super::orders::{Receiver, Sender, channel};
use super::pace::{Pace, SEAM_FRAMES, seam_blend};
use crate::contracts::rendering::{LiveFrame, Planes, SharedFeed};

const PARKED: usize = 2;
const PARK_BYTES: usize = 128 * 1024 * 1024;
const PARK_TIME: Duration = Duration::from_secs(2);
const THREAD: &str = "footage";
const MS_PER_SECOND: f64 = 1_000.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub token: u64,
    pub path: PathBuf,
    pub start: Duration,
    pub anchor: Option<Instant>,
}

pub(super) enum Order {
    Show(Job),
    Play(Job),
    Stop(u64),
    Limit(u32),
}

pub struct Polled {
    pub frame: Option<LiveFrame>,
    pub ended: bool,
}

type Mailbox = Arc<Mutex<HashMap<u64, Polled>>>;
type Picture<S> = <<S as Source>::Clip as Clip>::Picture;
type Decoded<S> = Result<Option<Frame<Picture<S>>>, <<S as Source>::Clip as Clip>::Error>;

pub struct Player {
    orders: Sender,
    mailbox: Mailbox,
    open: Vec<u64>,
    fps: u32,
}

impl Player {
    pub fn start(
        source: impl Source,
        feed: SharedFeed,
        wake: impl Fn(u64) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (orders, inbox) = channel();
        let mailbox = Mailbox::default();
        let shared = Arc::clone(&mailbox);
        std::thread::Builder::new().name(THREAD.into()).spawn(move || {
            Worker::new(source, shared, feed, wake).run(&inbox);
        })?;
        Ok(Self { orders, mailbox, open: Vec::new(), fps: 0 })
    }

    pub fn limit(&mut self, fps: u32) {
        if self.fps != fps {
            self.fps = fps;
            let _ = self.orders.send(Order::Limit(fps));
        }
    }

    pub fn show(&mut self, job: Job) {
        self.open.push(job.token);
        let _ = self.orders.send(Order::Show(job));
    }

    pub fn play(&mut self, job: Job) {
        self.open.push(job.token);
        let _ = self.orders.send(Order::Play(job));
    }

    pub fn retain(&mut self, keep: &[u64]) {
        let (kept, gone): (Vec<u64>, Vec<u64>) =
            self.open.iter().partition(|token| keep.contains(token));
        self.open = kept;
        let mut mailbox = self.mailbox.lock().unwrap_or_else(PoisonError::into_inner);
        for token in gone {
            mailbox.remove(&token);
            let _ = self.orders.send(Order::Stop(token));
        }
    }

    #[cfg(test)]
    pub fn open(&self) -> &[u64] {
        &self.open
    }

    pub fn take(&mut self, token: u64) -> Option<Polled> {
        if !self.open.contains(&token) {
            return None;
        }
        let polled = self.mailbox.lock().unwrap_or_else(PoisonError::into_inner).remove(&token)?;
        if polled.ended {
            self.open.retain(|open| *open != token);
        }
        Some(polled)
    }
}

struct Parked<C> {
    since: Instant,
    path: PathBuf,
    start: Option<Duration>,
    first: Duration,
    decoder: C,
}

struct Playing<C: Clip> {
    token: u64,
    path: PathBuf,
    decoder: C,
    pace: Pace,
    next: Option<(Frame<C::Picture>, Instant)>,
    at: Duration,
    seam: u32,
    frames: u32,
    decode: Duration,
    transfer: Duration,
}

struct Worker<S: Source, W> {
    source: S,
    parked: VecDeque<Parked<S::Clip>>,
    playing: Vec<Playing<S::Clip>>,
    fps: u32,
    mailbox: Mailbox,
    feed: SharedFeed,
    wake: W,
}

fn pace_for(job: &Job, first: Duration) -> Pace {
    let Some(anchor) = job.anchor else { return Pace::new(first, Instant::now()) };
    let wrapped = first + START_TOLERANCE < job.start;
    Pace::new(if wrapped { first } else { job.start }, anchor)
}

fn live<P: Planes + 'static>(token: u64, frame: Frame<P>) -> LiveFrame {
    LiveFrame { token, blend: frame.blend, at: frame.at, planes: Arc::new(frame) }
}

impl<S: Source, W: Fn(u64)> Worker<S, W> {
    fn new(source: S, mailbox: Mailbox, feed: SharedFeed, wake: W) -> Self {
        let parked = VecDeque::new();
        Self { source, parked, playing: Vec::new(), fps: 0, mailbox, feed, wake }
    }

    fn run(mut self, inbox: &Receiver) {
        loop {
            self.parked.retain(|parked| parked.since.elapsed() < PARK_TIME);
            let frames = self.playing.iter().filter_map(|playing| playing.next.as_ref());
            let expiry = self.parked.iter().map(|parked| parked.since + PARK_TIME);
            let due = frames.map(|next| next.1).chain(expiry).min();
            let order = match due {
                Some(due) => {
                    match inbox.recv_timeout(due.saturating_duration_since(Instant::now())) {
                        Ok(order) => Some(order),
                        Err(RecvTimeoutError::Timeout) => None,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                None => match inbox.recv() {
                    Ok(order) => Some(order),
                    Err(_) => return,
                },
            };
            match order {
                Some(Order::Show(job)) => self.show(job),
                Some(Order::Play(job)) => self.play(job),
                Some(Order::Stop(token)) => self.stop(token),
                Some(Order::Limit(fps)) => self.limit(fps),
                None => self.advance(),
            }
            inbox.finish(self.playing.iter().map(|playing| playing.token));
        }
    }

    fn deliver(&self, token: u64, frame: Option<Frame<Picture<S>>>, ended: bool) {
        let polled = Polled { frame: frame.map(|frame| live(token, frame)), ended };
        self.mailbox.lock().unwrap_or_else(PoisonError::into_inner).insert(token, polled);
        (self.wake)(token);
    }

    fn unpark(&mut self, path: &PathBuf) -> Option<Parked<S::Clip>> {
        let at = self.parked.iter().position(|parked| &parked.path == path)?;
        self.parked.remove(at)
    }

    fn park(&mut self, parked: Parked<S::Clip>) {
        self.parked.push_front(parked);
        self.parked.truncate(PARKED);
        while self.parked.len() > 1
            && self.parked.iter().map(|parked| parked.decoder.estimated_bytes()).sum::<usize>()
                > PARK_BYTES
        {
            self.parked.pop_back();
        }
    }

    fn first(&mut self, job: &Job) -> Option<Opened<S::Clip>> {
        let started = Instant::now();
        let opened = match self.unpark(&job.path) {
            Some(mut parked) => {
                parked.decoder.restart(job.start).map(|frame| (parked.decoder, frame))
            }
            None => self.source.open(&job.path, job.start),
        };
        match opened {
            Ok((decoder, frame)) => {
                log::debug!(
                    "footage: {} first frame in {:.1}ms, hardware {}",
                    job.path.display(),
                    started.elapsed().as_secs_f64() * MS_PER_SECOND,
                    decoder.hardware()
                );
                Some((decoder, frame))
            }
            Err(error) => {
                log::warn!("footage: {} unreadable: {error}", job.path.display());
                None
            }
        }
    }

    fn show(&mut self, job: Job) {
        let Some((decoder, frame)) = self.first(&job) else {
            self.deliver(job.token, None, true);
            return;
        };
        let first = frame.at;
        self.deliver(job.token, Some(frame), true);
        self.park(Parked {
            since: Instant::now(),
            path: job.path,
            start: Some(job.start),
            first,
            decoder,
        });
    }

    fn play(&mut self, job: Job) {
        let resumed = self
            .parked
            .iter()
            .position(|parked| parked.path == job.path && parked.start == Some(job.start))
            .and_then(|at| self.parked.remove(at));
        let (mut decoder, first) = if let Some(parked) = resumed {
            (parked.decoder, parked.first)
        } else {
            let Some((decoder, frame)) = self.first(&job) else {
                self.deliver(job.token, None, true);
                return;
            };
            let first = frame.at;
            self.deliver(job.token, Some(frame), false);
            (decoder, first)
        };
        decoder.limit(self.fps);
        let pace = pace_for(&job, first);
        let mut playing = Playing {
            token: job.token,
            path: job.path,
            decoder,
            pace,
            next: None,
            at: first,
            seam: 0,
            frames: 0,
            decode: Duration::ZERO,
            transfer: Duration::ZERO,
        };
        if self.decode_ahead(&mut playing) {
            self.playing.push(playing);
        }
    }

    fn limit(&mut self, fps: u32) {
        self.fps = fps;
        for playing in &mut self.playing {
            playing.decoder.limit(fps);
        }
    }

    fn stop(&mut self, token: u64) {
        self.mailbox.lock().unwrap_or_else(PoisonError::into_inner).remove(&token);
        if let Some(at) = self.playing.iter().position(|playing| playing.token == token) {
            let playing = self.playing.remove(at);
            self.retire(playing);
        }
    }

    fn retire(&mut self, playing: Playing<S::Clip>) {
        if playing.frames > 0 {
            let average =
                |total: Duration| total.as_secs_f64() * MS_PER_SECOND / f64::from(playing.frames);
            log::debug!(
                "footage: {} frames, decode {:.3}ms, transfer {:.3}ms",
                playing.frames,
                average(playing.decode),
                average(playing.transfer)
            );
        }
        let first = Duration::ZERO;
        self.park(Parked {
            since: Instant::now(),
            path: playing.path,
            start: None,
            first,
            decoder: playing.decoder,
        });
    }

    fn advance(&mut self) {
        let now = Instant::now();
        for mut playing in std::mem::take(&mut self.playing) {
            if playing.next.as_ref().is_some_and(|next| next.1 <= now) {
                self.hand_over(&mut playing);
                if !self.decode_ahead(&mut playing) {
                    continue;
                }
                self.announce(&playing);
            }
            self.playing.push(playing);
        }
    }

    fn reopen(&mut self, playing: &mut Playing<S::Clip>) -> Decoded<S> {
        self.source.demote();
        let (mut decoder, frame) = self.source.open(&playing.path, playing.at)?;
        decoder.limit(self.fps);
        playing.decoder = decoder;
        Ok(Some(frame))
    }

    fn hand_over(&self, playing: &mut Playing<S::Clip>) {
        let Some((frame, _)) = playing.next.take() else { return };
        let token = playing.token;
        let mut feed = self.feed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(lane) = feed.lane(token) {
            lane.frame = Some(live(token, frame));
            lane.next = Some(Instant::now() + playing.decoder.period());
        } else {
            drop(feed);
            self.deliver(token, Some(frame), false);
        }
    }

    fn announce(&self, playing: &Playing<S::Clip>) {
        let Some((_, due)) = playing.next.as_ref() else { return };
        let mut feed = self.feed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(lane) = feed.lane(playing.token) {
            lane.next = Some(*due);
        }
    }

    fn decode_ahead(&mut self, playing: &mut Playing<S::Clip>) -> bool {
        let started = Instant::now();
        let mut decoded = playing.decoder.next();
        if matches!(decoded, Ok(None)) {
            playing.pace.wrap(playing.decoder.period());
            playing.seam = SEAM_FRAMES;
            decoded = playing.decoder.rewind().and_then(|()| playing.decoder.next());
        }
        if let Err(error) = &decoded
            && playing.decoder.shared()
        {
            log::warn!("footage: {} failed on the picker device: {error}", playing.path.display());
            decoded = self.reopen(playing);
        }
        let Ok(Some(mut frame)) = decoded else {
            log::warn!("footage: {} stopped playing", playing.path.display());
            self.deliver(playing.token, None, true);
            return false;
        };
        let spent = started.elapsed();
        playing.at = frame.at;
        playing.frames += 1;
        playing.transfer += playing.decoder.transfer();
        playing.decode += spent.saturating_sub(playing.decoder.transfer());
        if playing.seam > 0 {
            frame.blend = seam_blend(playing.seam);
            playing.seam -= 1;
        }
        let due = playing.pace.due(frame.at, Instant::now());
        playing.next = Some((frame, due));
        true
    }
}

#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
