use super::{Held, RGBA, Slot, Uniforms, Upload, pack};
use crate::rendering::wgsl_test_support::assert_uniform_layout;

#[test]
fn effect_preview_uniform_layout() {
    use std::mem::offset_of;
    assert_uniform_layout(
        "effect_preview",
        include_str!("../../../shaders/effect_preview.wgsl"),
        "Uniforms",
        &[
            ("bounds", offset_of!(Uniforms, bounds)),
            ("tex_size", offset_of!(Uniforms, tex_size)),
            ("effect", offset_of!(Uniforms, effect)),
            ("out_srgb", offset_of!(Uniforms, out_srgb)),
            ("params", offset_of!(Uniforms, params)),
            ("color_a", offset_of!(Uniforms, color_a)),
            ("color_b", offset_of!(Uniforms, color_b)),
        ],
        std::mem::size_of::<Uniforms>(),
    );
}

#[test]
fn effect_preview_uniform_alignment() {
    assert_eq!(std::mem::size_of::<Uniforms>() % 16, 0);
}

const FRAME: Held = Held { version: 1, size: [2210, 1243] };

fn bytes(frame: Held) -> usize {
    let [width, height] = frame.size;
    (width * height * RGBA) as usize
}

fn held(slot: &mut Slot, frame: Held) {
    slot.sized = Some(frame.size);
    slot.held = Some(frame);
    slot.used = true;
}

#[test]
fn first_frame_creates() {
    assert_eq!(Slot::default().plan(FRAME, bytes(FRAME)), Some(Upload::Create));
}

#[test]
fn same_size_rewrites() {
    let mut slot = Slot::default();
    held(&mut slot, FRAME);
    let next = Held { version: 2, ..FRAME };
    let resized = Held { size: [1920, 1080], ..FRAME };
    assert_eq!(slot.plan(FRAME, bytes(FRAME)), None);
    assert_eq!(slot.plan(next, bytes(next)), Some(Upload::Write));
    assert_eq!(slot.plan(resized, bytes(resized)), Some(Upload::Create));
}

#[test]
fn idle_frame_releases() {
    let mut slot = Slot::default();
    held(&mut slot, FRAME);
    assert!(!slot.trim(), "used this frame");
    assert!(slot.trim(), "unused frame");
    assert_eq!(slot.plan(FRAME, bytes(FRAME)), Some(Upload::Create));
}

#[test]
fn malformed_frame_ignored() {
    let mut slot = Slot::default();
    held(&mut slot, FRAME);
    let next = Held { version: 2, ..FRAME };
    assert_eq!(slot.plan(next, bytes(next) - 1), None);
    assert_eq!(slot.plan(next, bytes(next) + 1), None);
    assert_eq!(Slot::default().plan(Held { size: [0, 1243], ..FRAME }, 0), None);
}

#[test]
fn rows_pack_padded() {
    let rgba = [1, 2, 3, 4, 5, 6];
    let mut mapped = [0; 8];
    pack(&rgba, [3, 4], &mut mapped);
    assert_eq!(mapped, [1, 2, 3, 0, 4, 5, 6, 0]);
}
