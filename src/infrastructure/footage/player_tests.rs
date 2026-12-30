use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::super::clip::{Clip, Frame, Opened, Source};
use super::super::decoder::START_TOLERANCE;
use super::{Job, Player, pace_for};
use crate::contracts::rendering::{Canvas, Colour, LiveFrame, Pixels, Plane, Planes, SharedFeed};
use crate::infrastructure::footage::StandIn;

const WAIT: Duration = Duration::from_secs(5);

fn job(token: u64, path: &std::path::Path) -> Job {
    Job { token, path: path.to_path_buf(), start: Duration::ZERO, anchor: None }
}

fn fed(feed: &SharedFeed, token: u64) -> bool {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        let mut shared = feed.lock().unwrap();
        if shared.lane(token).is_some_and(|lane| lane.frame.take().is_some()) {
            return true;
        }
        drop(shared);
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

#[test]
fn two_streams_play() {
    let clip = tempfile::NamedTempFile::new().unwrap();
    let feed = SharedFeed::default();
    feed.lock().unwrap().route(1, Canvas::Card);
    feed.lock().unwrap().route(2, Canvas::Outgoing);
    let mut player = Player::start(StandIn, feed.clone(), |_| {}).unwrap();
    player.play(job(1, clip.path()));
    player.play(job(2, clip.path()));
    assert!(fed(&feed, 1));
    assert!(fed(&feed, 2));
    player.retain(&[1]);
    assert_eq!(player.open(), [1]);
    assert!(fed(&feed, 1));
}

#[test]
fn missing_clip_ends() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut player = Player::start(StandIn, SharedFeed::default(), move |token| {
        let _ = tx.send(token);
    })
    .unwrap();
    player.play(job(4, std::path::Path::new("/missing.mp4")));
    assert_eq!(rx.recv_timeout(WAIT), Ok(4));
    let polled = player.take(4).expect("polled");
    assert!(polled.ended && polled.frame.is_none());
    assert!(player.open().is_empty());
}

const FAIL_AT: u8 = 5;
const SEEN_PAST: u8 = FAIL_AT + 2;
const SHARED: u8 = 1;
const COPIED: u8 = 2;
const STEP: Duration = Duration::from_millis(33);
const TAG_SIDE: u32 = 2;
const NEUTRAL: [u8; 2] = [128; 2];

struct Tagged {
    luma: [u8; 4],
}

impl Planes for Tagged {
    fn size(&self) -> [u32; 2] {
        [TAG_SIDE, TAG_SIDE]
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Memory {
            luma: Plane { bytes: &self.luma, stride: TAG_SIDE },
            chroma: Plane { bytes: &NEUTRAL, stride: TAG_SIDE },
        }
    }

    fn colour(&self) -> Colour {
        Colour::Bt709Limited
    }
}

struct Flaky {
    demoted: Arc<AtomicBool>,
}

struct Session {
    bytes: usize,
    at: Duration,
    shared: bool,
}

impl Session {
    fn frame(&mut self) -> Frame<Tagged> {
        let index = (self.at.as_millis() / STEP.as_millis()) as u8;
        let route = if self.shared { SHARED } else { COPIED };
        let at = self.at;
        self.at += STEP;
        Frame { picture: Tagged { luma: [index, route, 0, 0] }, at, blend: 1.0 }
    }
}

impl Source for Flaky {
    type Clip = Session;

    fn open(&mut self, _path: &Path, start: Duration) -> Result<Opened<Session>, &'static str> {
        let mut session =
            Session { at: start, shared: !self.demoted.load(Ordering::Acquire), bytes: 0 };
        let frame = session.frame();
        Ok((session, frame))
    }

    fn demote(&mut self) {
        self.demoted.store(true, Ordering::Release);
    }
}

impl Clip for Session {
    type Picture = Tagged;
    type Error = &'static str;

    fn estimated_bytes(&self) -> usize {
        self.bytes
    }

    fn hardware(&self) -> bool {
        true
    }

    fn shared(&self) -> bool {
        self.shared
    }

    fn period(&self) -> Duration {
        STEP
    }

    fn transfer(&self) -> Duration {
        Duration::ZERO
    }

    fn limit(&mut self, _fps: u32) {}

    fn restart(&mut self, start: Duration) -> Result<Frame<Tagged>, &'static str> {
        self.at = start;
        Ok(self.frame())
    }

    fn rewind(&mut self) -> Result<(), &'static str> {
        self.at = Duration::ZERO;
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Frame<Tagged>>, &'static str> {
        if self.shared && self.at >= STEP * u32::from(FAIL_AT) {
            return Err("device session failed");
        }
        Ok(Some(self.frame()))
    }
}

fn tag(frame: &LiveFrame) -> [u8; 2] {
    let Pixels::Memory { luma, .. } = frame.planes.pixels() else { panic!("memory frame") };
    [luma.bytes[0], luma.bytes[1]]
}

#[test]
fn failed_session_demotes() {
    let clip = tempfile::NamedTempFile::new().unwrap();
    let feed = SharedFeed::default();
    feed.lock().unwrap().route(7, Canvas::Card);
    let demoted = Arc::new(AtomicBool::new(false));
    let source = Flaky { demoted: Arc::clone(&demoted) };
    let mut player = Player::start(source, feed.clone(), |_| {}).unwrap();
    player.play(job(7, clip.path()));
    let mut seen = Vec::new();
    let started = Instant::now();
    while seen.last().is_none_or(|[index, _]: &[u8; 2]| *index < SEEN_PAST) {
        assert!(started.elapsed() < WAIT, "frames {seen:?}");
        let frame = feed.lock().unwrap().lane(7).and_then(|lane| lane.frame.take());
        seen.extend(frame.as_ref().map(tag));
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(demoted.load(Ordering::Acquire));
    let polled = player.take(7).expect("first frame");
    assert!(!polled.ended && polled.frame.is_some_and(|frame| tag(&frame) == [0, SHARED]));
    let after: Vec<_> = seen.iter().skip_while(|[_, route]| *route == SHARED).collect();
    assert!(after.iter().all(|[_, route]| *route == COPIED), "{seen:?}");
    assert!(after.first().is_some_and(|[index, _]| *index + 1 >= FAIL_AT), "{seen:?}");
    assert!(seen.windows(2).all(|pair| pair[0][0] <= pair[1][0]), "{seen:?}");
}

#[test]
fn anchor_sets_pace() {
    let path = Path::new("a.mp4");
    let anchor = Instant::now().checked_sub(Duration::from_millis(150)).unwrap();
    let start = Duration::from_secs(5);
    let anchored = Job { start, anchor: Some(anchor), ..job(1, path) };
    let mut pace = pace_for(&anchored, Duration::from_secs(9));
    assert_eq!(pace.due(start, anchor), anchor);
    assert_eq!(pace.due(start + STEP, anchor), anchor + STEP);
    let mut early = pace_for(&anchored, start.checked_sub(START_TOLERANCE).unwrap());
    assert_eq!(early.due(start + STEP, anchor), anchor + STEP);
    let before = Instant::now();
    let mut free = pace_for(&Job { start, ..job(1, path) }, start);
    assert!(free.due(start, before) >= before);
}

struct Outrun;

impl Source for Outrun {
    type Clip = Session;

    fn open(&mut self, _path: &Path, _start: Duration) -> Result<Opened<Session>, &'static str> {
        let mut session = Session { at: Duration::ZERO, shared: false, bytes: 0 };
        let frame = session.frame();
        Ok((session, frame))
    }
}

#[test]
fn wrapped_start_paces() {
    let anchor = Instant::now() + WAIT;
    let start = Duration::from_secs(5);
    let late = Job { start, anchor: Some(anchor), ..job(1, Path::new("short")) };
    for shown in [false, true] {
        let mut worker =
            super::Worker::new(Outrun, super::Mailbox::default(), SharedFeed::default(), |_| {});
        if shown {
            worker.show(late.clone());
        }
        worker.play(late.clone());
        let mut playing = worker.playing.pop().unwrap();
        assert_eq!(playing.next.as_ref().unwrap().1, anchor + STEP, "shown {shown}");
        assert!(worker.decode_ahead(&mut playing));
        assert_eq!(playing.next.as_ref().unwrap().1, anchor + STEP * 2, "shown {shown}");
    }
}

fn parked(path: &str, bytes: usize) -> super::Parked<Session> {
    super::Parked {
        since: Instant::now(),
        path: path.into(),
        start: None,
        first: Duration::ZERO,
        decoder: Session { at: Duration::ZERO, shared: false, bytes },
    }
}

fn parked_worker() -> super::Worker<Flaky, fn(u64)> {
    let source = Flaky { demoted: Arc::new(AtomicBool::new(false)) };
    super::Worker::new(source, super::Mailbox::default(), SharedFeed::default(), |_| {})
}

#[test]
fn parked_bytes_bound() {
    let mut worker = parked_worker();
    for (path, bytes) in [("1", super::PARK_BYTES / 2), ("2", super::PARK_BYTES / 2), ("3", 1)] {
        worker.park(parked(path, bytes));
    }
    assert_eq!(worker.parked.len(), super::PARKED);
    assert_eq!(worker.parked.back().unwrap().path, Path::new("2"));
    worker.park(parked("medium", super::PARK_BYTES));
    assert_eq!(worker.parked.len(), 1);
    assert_eq!(worker.parked.front().unwrap().path, Path::new("medium"));
}

#[test]
fn oversized_parks_alone() {
    let mut worker = parked_worker();
    worker.park(parked("small", 1));
    worker.park(parked("uhd", super::PARK_BYTES * 3 / 2));
    assert_eq!(worker.parked.len(), 1);
    assert_eq!(worker.parked.front().unwrap().path, Path::new("uhd"));
    worker.park(parked("larger", super::PARK_BYTES * 2));
    assert_eq!(worker.parked.len(), 1);
    assert_eq!(worker.parked.front().unwrap().path, Path::new("larger"));
}

struct Gated {
    entered: std::sync::mpsc::Sender<()>,
    release: std::sync::mpsc::Receiver<()>,
    exited: std::sync::mpsc::Sender<()>,
    opened: Arc<std::sync::Mutex<Vec<std::path::PathBuf>>>,
}

impl Source for Gated {
    type Clip = Session;

    fn open(&mut self, path: &Path, start: Duration) -> Result<Opened<Session>, &'static str> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        self.entered.send(()).unwrap();
        self.release.recv_timeout(WAIT).unwrap();
        let mut session = Session { at: start, shared: false, bytes: 0 };
        let frame = session.frame();
        Ok((session, frame))
    }
}

impl Drop for Gated {
    fn drop(&mut self) {
        let _ = self.exited.send(());
    }
}

#[test]
fn queued_opens_cancel() {
    for shutdown in [false, true] {
        let (entered, entry) = std::sync::mpsc::channel();
        let (release, gate) = std::sync::mpsc::channel();
        let (exited, exit) = std::sync::mpsc::channel();
        let (wake, woke) = std::sync::mpsc::channel();
        let opened = Arc::new(std::sync::Mutex::new(Vec::new()));
        let source = Gated { entered, release: gate, exited, opened: Arc::clone(&opened) };
        let mut player = Player::start(source, SharedFeed::default(), move |token| {
            let _ = wake.send(token);
        })
        .unwrap();
        player.show(job(1, Path::new("first")));
        entry.recv_timeout(WAIT).unwrap();
        player.show(job(2, Path::new("second")));
        player.play(job(3, Path::new("third")));
        if shutdown {
            drop(player);
            release.send(()).unwrap();
        } else {
            player.retain(&[1]);
            release.send(()).unwrap();
            assert_eq!(woke.recv_timeout(WAIT), Ok(1));
            assert!(player.take(1).unwrap().ended);
            assert!(player.open().is_empty());
            drop(player);
        }
        exit.recv_timeout(WAIT).unwrap();
        assert_eq!(*opened.lock().unwrap(), [Path::new("first")]);
    }
}

#[test]
fn stop_clears_mailbox() {
    let source = Flaky { demoted: Arc::new(AtomicBool::new(false)) };
    let mailbox = super::Mailbox::default();
    let mut worker =
        super::Worker::new(source, Arc::clone(&mailbox), SharedFeed::default(), |_| {});
    worker.play(job(1, Path::new("clip")));
    assert!(mailbox.lock().unwrap().contains_key(&1));
    worker.stop(1);
    assert!(worker.playing.is_empty());
    assert!(mailbox.lock().unwrap().is_empty());
    assert_eq!(worker.parked.len(), 1);
}
