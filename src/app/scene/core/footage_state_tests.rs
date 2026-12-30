use super::{Stream, Streams};

const CAP: usize = 3;

fn stores(started: &[Stream]) -> Vec<u32> {
    started.iter().map(|stream| stream.store).collect()
}

#[test]
fn picked_plays_first() {
    let mut streams = Streams::default();
    let started = streams.plan(Some(7), &[4, 5, 6], CAP);
    assert_eq!(stores(&started), [7, 4, 5]);
}

#[test]
fn leaving_closes() {
    let mut streams = Streams::default();
    let first = streams.plan(Some(7), &[4], CAP);
    streams.plan(Some(8), &[], CAP);
    for stream in first {
        assert_eq!(streams.find(stream.token), None, "{stream:?}");
    }
    assert_eq!(streams.tokens().count(), 1);
}

#[test]
fn ended_frees_room() {
    let mut streams = Streams::default();
    let started = streams.plan(None, &[1, 2, 3, 4], CAP);
    assert_eq!(streams.ended(started[0].token), Some(started[0]));
    let next = streams.plan(None, &[2, 3, 4], CAP);
    assert_eq!(stores(&next), [4]);
}

#[test]
fn steady_plan_is_quiet() {
    let mut streams = Streams::default();
    streams.plan(Some(7), &[4, 5], CAP);
    assert!(streams.plan(Some(7), &[4, 5], CAP).is_empty());
    streams.clear();
    assert_eq!(streams.tokens().count(), 0);
}

#[test]
fn play_of_store() {
    let mut streams = Streams::default();
    let started = streams.plan(Some(7), &[], CAP);
    assert_eq!(streams.play_of(7), Some(started[0].token));
    assert_eq!(streams.play_of(4), None);
    streams.plan(None, &[], CAP);
    assert_eq!(streams.play_of(7), None);
}

#[test]
fn extra_becomes_picked() {
    let mut streams = Streams::default();
    let first = streams.plan(Some(7), &[4, 5], CAP);
    let moved = streams.plan(Some(4), &[7, 5], CAP);
    assert!(moved.is_empty());
    assert!(first.iter().all(|stream| streams.find(stream.token).is_some()));
}

#[test]
fn picked_evicts_extra() {
    let mut streams = Streams::default();
    streams.plan(None, &[4, 5, 6], CAP);
    let started = streams.plan(Some(9), &[4, 5, 6], CAP);
    assert_eq!(stores(&started), [9]);
    assert_eq!(streams.tokens().count(), CAP);
}

#[test]
fn hidden_extra_closes() {
    let mut streams = Streams::default();
    let first = streams.plan(Some(7), &[4, 5], CAP);
    streams.plan(Some(7), &[4], CAP);
    assert_eq!(streams.find(first[2].token), None);
    assert_eq!(streams.tokens().count(), 2);
}
