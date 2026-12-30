use std::fs::File;
use std::io::Write;
use std::os::fd::{AsFd, AsRawFd};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use paper_runtime::mirror::{AB24, AR24, Layout, Link, Memory, Message, Plane, XB24};

use super::{Feed, Miss, Picture};

const PROC_FD: &str = "/proc/self/fd";

const WAIT: Duration = Duration::from_secs(5);
const SHORT: Duration = Duration::from_millis(150);
const PIXELS: [[u8; 4]; 4] = [[10, 20, 30, 0], [40, 50, 60, 7], [70, 80, 90, 9], [1, 2, 3, 4]];

pub(crate) struct ShortDir {
    path: PathBuf,
    _held: File,
    _dir: tempfile::TempDir,
}

impl ShortDir {
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let held = File::open(dir.path()).unwrap();
        let path = PathBuf::from(format!("{PROC_FD}/{}", held.as_raw_fd()));
        Self { path, _held: held, _dir: dir }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

type Outcome = mpsc::Receiver<Result<Picture, Miss>>;

fn feed(dir: &ShortDir, wait: Duration) -> (Feed, Outcome) {
    let (tx, rx) = mpsc::channel();
    let feed = Feed::open(dir.path(), wait, move |_, result| {
        let _ = tx.send(result);
    })
    .unwrap();
    (feed, rx)
}

fn layout(fourcc: u32, memory: Memory) -> Layout {
    Layout {
        width: 2,
        height: 2,
        fourcc,
        modifier: 0,
        memory,
        planes: [Plane { stride: 8, offset: 0 }, Plane::default()],
        plane_count: 1,
    }
}

fn memory(bytes: &[u8]) -> std::fs::File {
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(bytes).unwrap();
    file
}

fn publish(feed: &Feed, layout: Layout, bytes: &[u8], source: [u32; 4]) -> Link {
    let link = Link::connect(feed.path()).unwrap();
    offer(&link, layout, bytes);
    link.send(&Message::Show { id: 1, source }, &[]).unwrap();
    link
}

fn offer(link: &Link, layout: Layout, bytes: &[u8]) {
    let file = memory(bytes);
    link.send(&Message::Buffer { id: 1, layout }, &[file.as_fd()]).unwrap();
}

fn refused(rx: &Outcome) -> Miss {
    rx.recv_timeout(WAIT).unwrap().unwrap_err()
}

fn picture(rx: &Outcome) -> Picture {
    rx.recv_timeout(WAIT).unwrap().expect("picture")
}

#[test]
fn reads_ab24() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link = publish(&feed, layout(AB24, Memory::Shm), PIXELS.as_flattened(), [0, 0, 2, 2]);
    let shot = picture(&rx);
    assert_eq!(shot.size, [2, 2]);
    assert_eq!(&shot.rgba[..8], [10, 20, 30, 255, 40, 50, 60, 255]);
}

#[test]
fn reads_paper_still() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let layout = Layout::shm(2, 2, XB24, Plane { stride: 8, offset: 0 });
    let mut link = Link::connect(feed.path()).unwrap();
    link.send_still(layout, [1, 0, 1, 2], PIXELS.as_flattened()).unwrap();
    drop(link);
    let shot = picture(&rx);
    assert_eq!(shot.size, [1, 2]);
    assert_eq!(shot.rgba, [40, 50, 60, 255, 1, 2, 3, 255]);
}

#[test]
fn refusal_misses_now() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    Link::connect(feed.path()).unwrap().refuse().unwrap();
    assert_eq!(rx.recv_timeout(SHORT).unwrap().unwrap_err(), Miss::Unusable);
}

#[test]
fn swaps_ar24() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link = publish(&feed, layout(AR24, Memory::Shm), PIXELS.as_flattened(), [0, 0, 2, 2]);
    assert_eq!(&picture(&rx).rgba[..4], [30, 20, 10, 255]);
}

#[test]
fn crops_to_source() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link = publish(&feed, layout(AB24, Memory::Shm), PIXELS.as_flattened(), [1, 1, 1, 1]);
    let shot = picture(&rx);
    assert_eq!(shot.size, [1, 1]);
    assert_eq!(shot.rgba, [1, 2, 3, 255]);
}

#[test]
fn survives_probe() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    drop(Link::connect(feed.path()).unwrap());
    let _link = publish(&feed, layout(AB24, Memory::Shm), PIXELS.as_flattened(), [0, 0, 2, 2]);
    assert_eq!(picture(&rx).size, [2, 2]);
}

#[test]
fn refuses_dmabuf() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link = publish(&feed, layout(AB24, Memory::Dmabuf), PIXELS.as_flattened(), [0, 0, 2, 2]);
    assert_eq!(rx.recv_timeout(WAIT).unwrap().unwrap_err(), Miss::Unusable);
}

#[test]
fn refuses_short_fd() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link =
        publish(&feed, layout(AB24, Memory::Shm), &PIXELS.as_flattened()[..8], [0, 0, 2, 2]);
    assert_eq!(rx.recv_timeout(WAIT).unwrap().unwrap_err(), Miss::Unusable);
}

#[test]
fn refuses_unknown_format() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let nv12 = u32::from_le_bytes(*b"NV12");
    let _link = publish(&feed, layout(nv12, Memory::Shm), PIXELS.as_flattened(), [0, 0, 2, 2]);
    assert_eq!(rx.recv_timeout(WAIT).unwrap().unwrap_err(), Miss::Unusable);
}

#[test]
fn times_out() {
    let dir = ShortDir::new();
    let (_feed, rx) = feed(&dir, SHORT);
    assert_eq!(rx.recv_timeout(WAIT).unwrap().unwrap_err(), Miss::TimedOut);
}

#[test]
fn unlinks_on_drop() {
    let dir = ShortDir::new();
    let (feed, _rx) = feed(&dir, SHORT);
    let path = feed.path().to_path_buf();
    assert!(path.exists());
    drop(feed);
    assert!(!path.exists());
}

#[test]
fn refuses_long_path() {
    let dir = tempfile::tempdir().unwrap();
    let deep = dir.path().join("d".repeat(120));
    std::fs::create_dir_all(&deep).unwrap();
    let error = Feed::open(&deep, SHORT, |_, _| {}).err().expect("refused");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn drop_stops_feed() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    drop(feed);
    assert_eq!(rx.recv_timeout(WAIT).unwrap_err(), mpsc::RecvTimeoutError::Disconnected);
}

#[test]
fn refuses_outside_source() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let _link = publish(&feed, layout(AB24, Memory::Shm), PIXELS.as_flattened(), [1, 1, 2, 2]);
    assert_eq!(refused(&rx), Miss::Unusable);
}

#[test]
fn refuses_short_stride() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let mut narrow = layout(AB24, Memory::Shm);
    narrow.planes[0].stride = 4;
    let _link = publish(&feed, narrow, PIXELS.as_flattened(), [0, 0, 2, 2]);
    assert_eq!(refused(&rx), Miss::Unusable);
}

#[test]
fn honours_offset() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let mut shifted = layout(AB24, Memory::Shm);
    shifted.planes[0].offset = 4;
    let bytes = [&[99; 4], PIXELS.as_flattened()].concat();
    let _link = publish(&feed, shifted, &bytes, [0, 0, 2, 2]);
    assert_eq!(&picture(&rx).rgba[..4], [10, 20, 30, 255]);
}

#[test]
fn waits_for_buffer() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let link = Link::connect(feed.path()).unwrap();
    link.send(&Message::Show { id: 1, source: [0, 0, 2, 2] }, &[]).unwrap();
    offer(&link, layout(AB24, Memory::Shm), PIXELS.as_flattened());
    link.send(&Message::Show { id: 1, source: [0, 0, 2, 2] }, &[]).unwrap();
    assert_eq!(&picture(&rx).rgba[..4], [10, 20, 30, 255]);
}

#[test]
fn reused_id_replaces() {
    let dir = ShortDir::new();
    let (feed, rx) = feed(&dir, WAIT);
    let link = Link::connect(feed.path()).unwrap();
    offer(&link, layout(AB24, Memory::Shm), &[0; 16]);
    offer(&link, layout(AR24, Memory::Shm), PIXELS.as_flattened());
    link.send(&Message::Show { id: 1, source: [0, 0, 2, 2] }, &[]).unwrap();
    assert_eq!(&picture(&rx).rgba[..4], [30, 20, 10, 255]);
}

#[test]
fn feeds_keep_apart() {
    let dir = ShortDir::new();
    let (first, _rx) = feed(&dir, WAIT);
    let (second, _other) = feed(&dir, WAIT);
    assert_ne!(first.path(), second.path());
    assert_ne!(first.id(), second.id());
    drop(second);
    assert!(first.path().exists());
}

#[test]
fn tags_delivery() {
    let dir = ShortDir::new();
    let (tx, rx) = mpsc::channel();
    let feed = Feed::open(dir.path(), SHORT, move |id, _| {
        let _ = tx.send(id);
    })
    .unwrap();
    assert_eq!(rx.recv_timeout(WAIT).unwrap(), feed.id());
}

#[test]
fn sweeps_dead_sockets() {
    let dir = ShortDir::new();
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let stale = dir.path().join(format!("skwd-wall-mirror-{dead}.sock"));
    let stale_new = dir.path().join(format!("skwd-wall-mirror-{dead}-7.sock"));
    let alive = dir.path().join("skwd-wall-mirror-1-3.sock");
    let other = dir.path().join("unrelated.sock");
    for path in [&stale, &stale_new, &alive, &other] {
        std::fs::write(path, b"").unwrap();
    }
    let (_feed, _rx) = feed(&dir, SHORT);
    assert!(!stale.exists() && !stale_new.exists());
    assert!(alive.exists() && other.exists());
}
