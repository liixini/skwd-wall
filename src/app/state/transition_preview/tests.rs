use std::time::Instant;

use paper_control::transitions::TransitionColours;

use super::{FrameFor, PAIR_WAIT, PairAsk, PairStep, TransitionPreviewState};
use crate::contracts::rendering::PreviewRequest;
use crate::domain::effects::ShaderSpec;
use crate::infrastructure::preview::{PREVIEW_H, PREVIEW_W, PreviewRun};

#[test]
fn stop_clears_frame() {
    let mut preview = TransitionPreviewState {
        handle: Some(iced::advanced::image::Handle::from_rgba(1, 1, vec![0, 0, 0, 255])),
        frame: Some(PreviewRequest {
            rgba: std::sync::Arc::new(vec![0, 0, 0, 255]),
            width: 1,
            height: 1,
            version: 1,
            shader: ShaderSpec::default(),
        }),
        ..TransitionPreviewState::default()
    };
    preview.stop();
    assert!(preview.handle.is_none());
    assert!(preview.frame.is_none());
}

#[test]
fn stop_ends_drag() {
    let mut preview =
        TransitionPreviewState { dragging: true, ..TransitionPreviewState::default() };
    preview.stop();
    assert!(!preview.dragging);
}

fn keys(from: &str) -> [String; 2] {
    [from.to_string(), String::from("static:applied.png")]
}

fn answer() -> wall_proto::transitions::Pair {
    let unready = wall_proto::transitions::PairSide::Unready {
        reason: wall_proto::transitions::Reason::Stale,
    };
    wall_proto::transitions::Pair { from: unready.clone(), to: unready }
}

#[test]
fn pair_asked_once() {
    let mut ask = PairAsk::default();
    let now = Instant::now();
    assert_eq!(ask.step(&keys("static:a.png"), now), PairStep::Ask(1));
    assert_eq!(ask.step(&keys("static:a.png"), now), PairStep::Wait);
    ask.adopt(1, Some(answer()));
    assert_eq!(ask.step(&keys("static:a.png"), now), PairStep::Play(Some(answer())));
}

#[test]
fn late_answer_ignored() {
    let mut ask = PairAsk::default();
    let now = Instant::now();
    ask.step(&keys("static:a.png"), now);
    assert_eq!(ask.step(&keys("static:b.png"), now), PairStep::Ask(2));
    ask.adopt(1, Some(answer()));
    assert_eq!(ask.step(&keys("static:b.png"), now), PairStep::Wait);
    ask.forget();
    ask.adopt(2, Some(answer()));
    assert_eq!(ask.step(&keys("static:b.png"), now), PairStep::Ask(3));
}

#[test]
fn silence_plays_stock() {
    let mut ask = PairAsk::default();
    let now = Instant::now();
    ask.step(&keys("static:a.png"), now);
    assert_eq!(ask.step(&keys("static:a.png"), now + PAIR_WAIT), PairStep::Play(None));
    ask.adopt(1, Some(answer()));
    assert_eq!(ask.step(&keys("static:a.png"), now + PAIR_WAIT), PairStep::Play(None));
}

#[test]
fn stop_forgets_pair() {
    let mut preview = TransitionPreviewState::default();
    preview.pair.step(&keys("static:a.png"), Instant::now());
    preview.stop();
    assert_eq!(preview.pair.step(&keys("static:a.png"), Instant::now()), PairStep::Ask(2));
}

const SIZE: [u32; 2] = [PREVIEW_W, PREVIEW_H];

fn ask(preview: &mut TransitionPreviewState, from: &str) -> Option<u64> {
    let colours = TransitionColours::default();
    preview.still_for(&PreviewRun {
        from,
        to: "/b.png",
        shader: "fade",
        fill_mode: "fill",
        duration_ms: 1000,
        frame_ms: 16,
        colours: &colours,
        size: SIZE,
        once: true,
        analysis: None,
    })
}

fn solid(red: u8) -> Vec<u8> {
    [red, 8, 9, u8::MAX].repeat((PREVIEW_W * PREVIEW_H) as usize)
}

fn stream(preview: &mut TransitionPreviewState) {
    preview.worker.feed(&solid(1));
    preview.take_frame(FrameFor::Studio);
}

fn shown(preview: &TransitionPreviewState) -> Option<u8> {
    preview.frame.as_ref().map(|frame| frame.rgba[0])
}

#[test]
fn still_shows_first() {
    let mut preview = TransitionPreviewState::default();
    let generation = ask(&mut preview, "/a.png").expect("still asked");
    assert_eq!(ask(&mut preview, "/a.png"), None, "asked once");
    assert!(preview.show_still(generation, solid(7), SIZE));
    assert_eq!(shown(&preview), Some(7));
}

#[test]
fn stream_replaces_still() {
    let mut preview = TransitionPreviewState::default();
    let generation = ask(&mut preview, "/a.png").unwrap();
    preview.show_still(generation, solid(7), SIZE);
    stream(&mut preview);
    assert_eq!(shown(&preview), Some(1));
}

#[test]
fn late_still_dropped() {
    let mut preview = TransitionPreviewState::default();
    let generation = ask(&mut preview, "/a.png").unwrap();
    stream(&mut preview);
    assert!(!preview.show_still(generation, solid(7), SIZE));
    assert_eq!(shown(&preview), Some(1));
}

#[test]
fn stale_still_dropped() {
    let mut preview = TransitionPreviewState::default();
    let first = ask(&mut preview, "/a.png").unwrap();
    let second = ask(&mut preview, "/c.png").unwrap();
    assert!(!preview.show_still(first, solid(7), SIZE), "replaced run");
    preview.stop();
    assert!(!preview.show_still(second, solid(7), SIZE), "stopped run");
    assert!(preview.frame.is_none());
}
