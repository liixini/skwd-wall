use std::sync::Arc;
use std::time::Instant;

use super::{Content, Entry, Held, Sharp};
use crate::contracts::rendering::{Colour, SharpPicture, Yuv};
use crate::frontend::scene::lighthouse::SHARPEN;

fn picture(id: u64) -> Content {
    let still = Yuv { size: [2, 2], colour: Colour::Bt601Full, planes: Arc::new(vec![0; 6]) };
    Content::Picture(Arc::new(SharpPicture::new(id, still, false)))
}

fn ask(sharp: &mut Sharp, store: u32, seen: u64) -> Content {
    let generation = sharp.issue();
    let asked = Instant::now();
    let entry = Entry { generation, held: Held::Asked, seen, moving: false, asked };
    sharp.entries.insert(store, entry);
    picture(generation)
}

fn held(layers: u32, shown: &[u32], ready: &[u32]) -> Sharp {
    let mut sharp = Sharp { shown: shown.to_vec(), layers, ..Sharp::default() };
    for &store in ready {
        let content = ask(&mut sharp, store, 0);
        assert!(sharp.ready(store, content));
    }
    sharp
}

fn slots(sharp: &Sharp) -> Vec<(u32, u32)> {
    let mut slots: Vec<(u32, u32)> = sharp
        .entries
        .iter()
        .filter_map(|(store, entry)| match entry.held {
            Held::Ready { slot, .. } => Some((*store, slot)),
            Held::Asked | Held::Refused => None,
        })
        .collect();
    slots.sort_unstable();
    slots
}

fn ready_stores(sharp: &Sharp) -> Vec<u32> {
    let mut stores: Vec<u32> = sharp
        .entries
        .iter()
        .filter(|(_, entry)| matches!(entry.held, Held::Ready { .. }))
        .map(|(store, _)| *store)
        .collect();
    stores.sort_unstable();
    stores
}

#[test]
fn visible_never_evicted() {
    let mut sharp = held(2, &[4, 5, 6], &[4, 5]);
    let content = ask(&mut sharp, 6, 0);
    assert!(!sharp.ready(6, content));
    assert_eq!(ready_stores(&sharp), [4, 5]);
}

#[test]
fn eviction_is_ordered() {
    for order in [[7, 3, 9], [9, 7, 3], [3, 9, 7]] {
        let mut sharp = held(3, &[], &order);
        sharp.shown = vec![1];
        let content = ask(&mut sharp, 1, 1);
        assert!(sharp.ready(1, content));
        assert_eq!(ready_stores(&sharp), [1, 7, 9], "{order:?}");
    }
}

#[test]
fn cache_keeps_visible() {
    let mut sharp = held(SHARPEN.cap, &[3, 4, 5, 6, 7], &[1, 2, 3, 4, 5, 6, 7]);
    let before = slots(&sharp);
    sharp.size = Some([7680, 4320]);
    assert!(sharp.trim());
    assert_eq!(ready_stores(&sharp), [3, 4, 5, 6, 7]);
    assert_eq!(slots(&sharp), before[2..]);
}

#[test]
fn trim_frees_slots() {
    let stores: Vec<u32> = (1..=SHARPEN.cap).collect();
    let mut sharp = held(SHARPEN.cap, &[1], &stores);
    assert!(slots(&sharp).iter().all(|(_, slot)| *slot < SHARPEN.cap));
    sharp.size = Some([3840, 2160]);
    assert!(sharp.trim());
    assert!(!sharp.trim());
    let kept = ready_stores(&sharp);
    assert!(kept.contains(&1));
    let content = ask(&mut sharp, 99, 1);
    assert!(sharp.ready(99, content));
    assert_eq!(ready_stores(&sharp).len(), kept.len() + 1);
}
