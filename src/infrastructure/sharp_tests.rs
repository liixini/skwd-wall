use std::sync::mpsc;
use std::time::Duration;

use std::sync::atomic::{AtomicUsize, Ordering};

use paper_geom::{Background, FillMode};

use super::{Budget, Job, Lane, Loader, Shelf, Source, held, needs_rgba, sharpen};
use crate::contracts::rendering::{
    Blocks, Colour, FrameLayout, Placement, SharpStill, Texels, Yuv,
};

const WAIT: Duration = Duration::from_secs(5);
const THREADS: usize = 3;
const FREE: Budget = Budget { bytes: u64::MAX, measure: |_| 0 };
const MEGA: u64 = 1_000_000;

fn job(store: u32) -> Job {
    Job {
        store,
        lane: Lane::Shown(u64::from(store)),
        path: std::path::PathBuf::from("/none"),
        start: None,
        layout: layout([1, 1]),
        baked: None,
    }
}

fn layout(size: [u32; 2]) -> FrameLayout {
    FrameLayout { size, fill: FillMode::Fill, background: Background::default(), span: None }
}

fn settled(loader: &Loader, want: (usize, usize)) {
    let start = std::time::Instant::now();
    while loader.depth() != want {
        assert!(start.elapsed() < WAIT, "depth {:?}", loader.depth());
        std::thread::yield_now();
    }
}

fn gated(threads: usize) -> (Loader, mpsc::Sender<()>, mpsc::Receiver<u32>) {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    let gate = std::sync::Mutex::new(gate_rx);
    let done = std::sync::Mutex::new(done_tx);
    let loader = Loader::new(
        threads,
        FREE,
        move |_| {
            gate.lock().unwrap().recv().unwrap();
            None
        },
        move |loaded| done.lock().unwrap().send(loaded.store).unwrap(),
    )
    .unwrap();
    (loader, gate_tx, done_rx)
}

#[test]
fn keeps_request_order() {
    let (loader, gate, done) = gated(1);
    loader.request(vec![job(1), job(2), job(3)]);
    settled(&loader, (1, 2));
    for want in 1..=3 {
        gate.send(()).unwrap();
        assert_eq!(done.recv_timeout(WAIT).unwrap(), want);
    }
}

#[test]
fn drops_left_slices() {
    let (loader, gate, done) = gated(1);
    loader.request(vec![job(1), job(2), job(3), job(4)]);
    settled(&loader, (1, 3));
    let dropped = loader.keep(|store, _| store != 2 && store != 3);
    assert_eq!(dropped, [(2, 2), (3, 3)]);
    assert_eq!(loader.depth(), (1, 1));
    gate.send(()).unwrap();
    gate.send(()).unwrap();
    assert_eq!(done.recv_timeout(WAIT).unwrap(), 1);
    assert_eq!(done.recv_timeout(WAIT).unwrap(), 4);
    settled(&loader, (0, 0));
}

#[test]
fn runs_side_by_side() {
    let (loader, gate, done) = gated(THREADS);
    loader.request((1..=4).map(job).collect());
    settled(&loader, (THREADS, 1));
    for _ in 0..4 {
        gate.send(()).unwrap();
    }
    let mut stores: Vec<_> = (0..4).map(|_| done.recv_timeout(WAIT).unwrap()).collect();
    stores.sort_unstable();
    assert_eq!(stores, [1, 2, 3, 4]);
}

#[test]
fn idle_until_asked() {
    let (done_tx, done_rx) = mpsc::channel();
    let done = std::sync::Mutex::new(done_tx);
    let loader = Loader::new(
        THREADS,
        FREE,
        |_| None,
        move |loaded| done.lock().unwrap().send(loaded.store).unwrap(),
    )
    .unwrap();
    assert!(done_rx.recv_timeout(Duration::from_millis(50)).is_err());
    loader.request(vec![job(7)]);
    assert_eq!(done_rx.recv_timeout(WAIT).unwrap(), 7);
}

fn peak(budget: Budget) -> usize {
    let active = std::sync::Arc::new(AtomicUsize::new(0));
    let most = std::sync::Arc::new(AtomicUsize::new(0));
    let (done_tx, done_rx) = mpsc::channel();
    let done = std::sync::Mutex::new(done_tx);
    let (now, top) = (std::sync::Arc::clone(&active), std::sync::Arc::clone(&most));
    let loader = Loader::new(
        THREADS,
        budget,
        move |_| {
            let running = now.fetch_add(1, Ordering::SeqCst) + 1;
            top.fetch_max(running, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(100));
            now.fetch_sub(1, Ordering::SeqCst);
            None
        },
        move |loaded| done.lock().unwrap().send(loaded.store).unwrap(),
    )
    .unwrap();
    loader.request((1..=4).map(job).collect());
    for _ in 0..4 {
        done_rx.recv_timeout(WAIT).unwrap();
    }
    most.load(Ordering::SeqCst)
}

#[test]
fn budget_limits_decodes() {
    let budget = |measure| Budget { bytes: 36 * MEGA, measure };
    assert_eq!(peak(budget(|_| 33 * MEGA)), 1, "8k sources");
    assert_eq!(peak(budget(|_| 16 * MEGA)), 2, "two at once");
    assert_eq!(peak(budget(|_| 8 * MEGA)), THREADS, "small sources");
}

const TIGHT: Budget = Budget { bytes: MEGA, measure: |_| MEGA };

struct Watched {
    loader: Loader,
    gate: mpsc::Sender<()>,
    begun: mpsc::Receiver<u32>,
    done: mpsc::Receiver<u32>,
}

fn watched(budget: Budget) -> Watched {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (begun_tx, begun_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let (gate, begun, done) = (
        std::sync::Mutex::new(gate_rx),
        std::sync::Mutex::new(begun_tx),
        std::sync::Mutex::new(done_tx),
    );
    let loader = Loader::new(
        2,
        budget,
        move |job| {
            begun.lock().unwrap().send(job.store).unwrap();
            gate.lock().unwrap().recv().unwrap();
            None
        },
        move |loaded| done.lock().unwrap().send(loaded.store).unwrap(),
    )
    .unwrap();
    Watched { loader, gate: gate_tx, begun: begun_rx, done: done_rx }
}

#[test]
fn cancels_budget_wait() {
    let Watched { loader, gate: gate_tx, begun: begun_rx, done: done_rx } = watched(TIGHT);
    loader.request(vec![job(1)]);
    assert_eq!(begun_rx.recv_timeout(WAIT).unwrap(), 1);
    loader.request(vec![job(2)]);
    settled(&loader, (2, 0));
    assert_eq!(loader.keep(|store, _| store == 1), [(2, 2)]);
    gate_tx.send(()).unwrap();
    assert_eq!(done_rx.recv_timeout(WAIT).unwrap(), 1);
    settled(&loader, (0, 0));
    assert!(begun_rx.try_recv().is_err());
}

fn ahead(store: u32) -> Job {
    Job { lane: Lane::Ahead, ..job(store) }
}

#[test]
fn dropped_ahead_keeps_shown() {
    let Watched { loader, gate, begun, .. } = watched(TIGHT);
    loader.request(vec![job(9)]);
    assert_eq!(begun.recv_timeout(WAIT).unwrap(), 9);
    loader.request(vec![ahead(1)]);
    settled(&loader, (2, 0));
    loader.request(vec![job(1)]);
    loader.keep(|store, lane| store == 9 || lane != Lane::Ahead);
    gate.send(()).unwrap();
    assert_eq!(begun.recv_timeout(WAIT).unwrap(), 1);
    gate.send(()).unwrap();
}

#[test]
fn shown_before_ahead() {
    let (loader, gate, done) = gated(1);
    loader.request(vec![job(1)]);
    settled(&loader, (1, 0));
    loader.request(vec![ahead(2), ahead(3), job(4)]);
    for want in [1, 4, 2, 3] {
        gate.send(()).unwrap();
        assert_eq!(done.recv_timeout(WAIT).unwrap(), want);
    }
}

#[test]
fn ahead_not_doubled() {
    let (loader, gate, done) = gated(1);
    loader.request(vec![ahead(1), ahead(2)]);
    settled(&loader, (1, 1));
    loader.request(vec![ahead(1), ahead(2), job(2)]);
    assert_eq!(loader.depth(), (1, 1));
    for want in [1, 2] {
        gate.send(()).unwrap();
        assert_eq!(done.recv_timeout(WAIT).unwrap(), want);
    }
}

#[test]
fn running_ahead_serves_shown() {
    let Watched { loader, gate, begun, done } = watched(FREE);
    loader.request(vec![ahead(1)]);
    assert_eq!(begun.recv_timeout(WAIT).unwrap(), 1);
    loader.request(vec![job(1)]);
    assert_eq!(loader.depth(), (1, 0));
    gate.send(()).unwrap();
    assert_eq!(done.recv_timeout(WAIT).unwrap(), 1);
    settled(&loader, (0, 0));
}

#[test]
fn shown_replaces_budget_wait() {
    let Watched { loader, gate, begun, done } = watched(TIGHT);
    loader.request(vec![job(9)]);
    assert_eq!(begun.recv_timeout(WAIT).unwrap(), 9);
    loader.request(vec![ahead(1)]);
    settled(&loader, (2, 0));
    loader.request(vec![job(1)]);
    gate.send(()).unwrap();
    assert_eq!(done.recv_timeout(WAIT).unwrap(), 9);
    assert_eq!(begun.recv_timeout(WAIT).unwrap(), 1);
    gate.send(()).unwrap();
    assert_eq!(done.recv_timeout(WAIT).unwrap(), 1);
    settled(&loader, (0, 0));
    assert!(begun.try_recv().is_err(), "second decode");
}

static ADMIT: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn gated_ahead(job: &Job) -> u64 {
    if job.lane == Lane::Ahead {
        drop(ADMIT.lock());
    }
    0
}

#[test]
fn shown_after_dropped_ahead() {
    let gate = ADMIT.lock().unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let done = std::sync::Mutex::new(done_tx);
    let budget = Budget { bytes: u64::MAX, measure: gated_ahead };
    let deliver = move |loaded: super::Loaded| done.lock().unwrap().send(loaded.lane).unwrap();
    let loader = Loader::new(1, budget, |_| None, deliver).unwrap();
    loader.request(vec![ahead(1)]);
    settled(&loader, (1, 0));
    loader.keep(|_, lane| lane != Lane::Ahead);
    loader.request(vec![job(1)]);
    drop(gate);
    assert_eq!(done_rx.recv_timeout(WAIT).unwrap(), Lane::Shown(1));
}

fn source(name: &str, side: u32) -> Source {
    let size = [side, side];
    let planes = std::sync::Arc::new(vec![0; Yuv::bytes(size)]);
    Source {
        path: std::path::PathBuf::from(name),
        layout: layout([8, 8]),
        picture: Yuv { size, colour: Colour::Bt601Limited, planes }.into(),
        decode: Duration::ZERO,
    }
}

fn holds(shelf: &Shelf, name: &str) -> bool {
    shelf.holds(name.as_ref(), &layout([8, 8]))
}

#[test]
fn shelf_drops_oldest() {
    let mut shelf = Shelf::default();
    for name in ["a", "b", "c"] {
        shelf.put(source(name, 2), 12);
    }
    assert!(!holds(&shelf, "a"));
    assert!(shelf.claim("b".as_ref(), &layout([8, 8])).is_some());
    shelf.put(source("d", 2), 12);
    assert!(holds(&shelf, "c") && holds(&shelf, "d"));
    assert!(!holds(&shelf, "b"));
}

#[test]
fn shelf_counts_yuv() {
    let mut shelf = Shelf::default();
    shelf.put(source("a", 4), u64::MAX);
    shelf.put(source("b", 3), u64::MAX);
    assert_eq!(shelf.bytes(), 24 + 17);
    shelf.put(source("a", 4), u64::MAX);
    assert_eq!(shelf.bytes(), 24 + 17);
}

#[test]
fn shelf_hands_over_blocks() {
    let layout = layout([8, 8]);
    let blocks = Blocks {
        shape: [8, 8],
        origin: [0, 0],
        alpha: false,
        placement: Placement::new([8, 8], &layout),
    };
    let picture = SharpStill::blocks([8, 8], blocks, vec![0; 64]);
    let mut shelf = Shelf::default();
    shelf.put(Source { picture, ..source("a", 8) }, u64::MAX);
    shelf.put(source("b", 8), u64::MAX);
    assert!(shelf.claim("a".as_ref(), &layout).is_some());
    assert!(!holds(&shelf, "a"));
    assert!(shelf.claim("b".as_ref(), &layout).is_some());
    assert!(holds(&shelf, "b"));
    assert_eq!(shelf.bytes(), Yuv::bytes([8, 8]) as u64);
}

#[test]
fn shelf_keys_layout() {
    let mut shelf = Shelf::default();
    shelf.put(source("a", 2), u64::MAX);
    assert!(shelf.holds("a".as_ref(), &layout([8, 8])));
    assert!(!shelf.holds("a".as_ref(), &layout([16, 8])));
}

#[test]
fn shelf_fits_average() {
    let mut shelf = Shelf::default();
    assert_eq!(shelf.fits(18), usize::MAX);
    shelf.put(source("a", 2), 18);
    shelf.put(source("b", 2), 18);
    assert_eq!(shelf.fits(18), 3);
}

#[test]
fn held_counts_rgba_copy() {
    const SOURCE: [u32; 2] = [64, 32];
    const TARGET: [u32; 2] = [16, 8];
    const RGBA_BUFFERS: usize = 2;
    const YUV_BUFFERS: usize = 2;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.png");
    image::RgbaImage::new(SOURCE[0], SOURCE[1]).save(&path).unwrap();
    let job = Job { path, layout: layout(TARGET), ..job(1) };
    let source = Yuv::luma_bytes(SOURCE) * size_of::<image::Rgba<u8>>() * RGBA_BUFFERS;
    let target = Yuv::bytes(TARGET) * YUV_BUFFERS;
    let scaled = Yuv::luma_bytes(TARGET) * size_of::<image::Rgba<u8>>();
    let intermediate = Yuv::luma_bytes([SOURCE[0], TARGET[1]]) * size_of::<image::Rgba<f32>>();
    assert_eq!(held(&job), (source + target + scaled + intermediate) as u64);
}

const LOSSY_WEBP: &[u8] = b"RIFF\x20\0\0\0WEBPVP8 \x14\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
const LOSSLESS_WEBP: &[u8] = b"RIFF\x20\0\0\0WEBPVP8L\x14\0\0\0\x2f\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
const EXTENDED_LOSSLESS: &[u8] =
    b"RIFF\x30\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\0\0\0\0\0\0VP8L\x08\0\0\0\x2f\0\0\0\0\0\0\0";
const EXTENDED_ALPHA: &[u8] =
    b"RIFF\x30\0\0\0WEBPVP8X\x0a\0\0\0\x10\0\0\0\0\0\0\0\0\0ALPH\x08\0\0\0\0\0\0\0\0\0\0\0";

const PROFILED_LOSSY: &[u8] = b"RIFF\x30\0\0\0WEBPVP8X\x0a\0\0\0\x20\0\0\0\0\0\0\0\0\0\
    ICCP\x03\0\0\0abc\0VP8 \x04\0\0\0\0\0\0\0";
const PROFILED_LOSSLESS: &[u8] = b"RIFF\x30\0\0\0WEBPVP8X\x0a\0\0\0\x20\0\0\0\0\0\0\0\0\0\
    ICCP\x03\0\0\0abc\0VP8L\x04\0\0\0\x2f\0\0\0";
const PROFILED_ALPHA: &[u8] = b"RIFF\x3c\0\0\0WEBPVP8X\x0a\0\0\0\x30\0\0\0\0\0\0\0\0\0\
    ICCP\x03\0\0\0abc\0ALPH\x04\0\0\0\0\0\0\0VP8 \x04\0\0\0\0\0\0\0";

fn sniffed(name: &str, bytes: &[u8]) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    needs_rgba(&path)
}

#[test]
fn sniffs_lossless() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("a.png");
    let jpeg = dir.path().join("a.jpg");
    image::RgbaImage::new(2, 2).save(&png).unwrap();
    image::RgbImage::new(2, 2).save(&jpeg).unwrap();
    assert!(needs_rgba(&png));
    assert!(!needs_rgba(&jpeg));
    assert!(sniffed("a.webp", LOSSLESS_WEBP));
    assert!(sniffed("b.webp", EXTENDED_LOSSLESS));
    assert!(!sniffed("c.webp", LOSSY_WEBP));
    assert!(sniffed("d.webp", EXTENDED_ALPHA));
    assert!(!sniffed("e.webp", PROFILED_LOSSY));
    assert!(sniffed("f.webp", PROFILED_LOSSLESS));
    assert!(sniffed("g.webp", PROFILED_ALPHA));
    assert!(sniffed("h.webp", &PROFILED_LOSSY[..34]));
    assert!(!needs_rgba(&dir.path().join("none")));
}

#[test]
fn png_keeps_rgba() {
    const SIZE: [u32; 2] = [2, 1];
    const PIXELS: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 64];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sharp.png");
    image::save_buffer(&path, &PIXELS, SIZE[0], SIZE[1], image::ColorType::Rgba8).unwrap();
    let job = Job { path, layout: layout(SIZE), ..job(1) };
    let picture = sharpen(&job).unwrap().picture;
    assert_eq!(picture.texels, Texels::Rgba);
    assert_eq!(picture.pixels.as_slice(), PIXELS);
}
