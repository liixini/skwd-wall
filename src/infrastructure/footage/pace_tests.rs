use std::time::{Duration, Instant};

use super::{Cap, Pace, SEAM_FRAMES, seam_blend};

const FRAME: Duration = Duration::from_millis(40);

#[test]
fn starts_at_anchor() {
    let anchor = Instant::now();
    let mut pace = Pace::new(Duration::from_secs(2), anchor);
    assert_eq!(pace.due(Duration::from_secs(2), anchor), anchor);
    assert_eq!(pace.due(Duration::from_secs(2) + FRAME, anchor), anchor + FRAME);
}

#[test]
fn loops_without_gap() {
    let anchor = Instant::now();
    let mut pace = Pace::new(Duration::from_secs(2), anchor);
    pace.due(Duration::from_secs(3), anchor);
    pace.wrap(FRAME);
    assert_eq!(pace.due(Duration::ZERO, anchor), anchor + Duration::from_secs(1) + FRAME);
    assert_eq!(pace.due(FRAME, anchor), anchor + Duration::from_secs(1) + FRAME * 2);
}

#[test]
fn late_frames_reanchor() {
    let anchor = Instant::now();
    let mut pace = Pace::new(Duration::ZERO, anchor);
    let late = anchor + Duration::from_secs(1);
    assert_eq!(pace.due(FRAME, late), late);
    assert_eq!(pace.due(FRAME * 2, late), late + FRAME);
}

#[test]
fn seam_rises_to_one() {
    let blends: Vec<f32> = (1..=SEAM_FRAMES).rev().map(seam_blend).collect();
    assert!(blends.windows(2).all(|pair| pair[0] < pair[1]), "{blends:?}");
    assert!(blends[0] > 0.0);
    assert!(blends[blends.len() - 1] < 1.0);
    assert_eq!(seam_blend(0), 1.0);
}

#[test]
fn cap_drops_extra_frames() {
    let table = [(60, 30, 30), (30, 20, 20), (24, 30, 24), (30, 0, 30)];
    for (source, fps, kept) in table {
        let period = Duration::from_secs(1) / source;
        let mut cap = Cap::new(fps);
        let admitted = (0..source).filter(|frame| cap.admit(period * *frame, period)).count();
        assert_eq!(admitted, kept as usize, "{source} at {fps}");
    }
}

#[test]
fn cap_restarts_on_reset() {
    let mut cap = Cap::new(30);
    assert!(cap.admit(Duration::from_secs(5), FRAME));
    assert!(!cap.admit(Duration::ZERO, FRAME));
    cap.reset();
    assert!(cap.admit(Duration::ZERO, FRAME));
}
