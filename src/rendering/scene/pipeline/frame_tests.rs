use std::mem::{offset_of, size_of};

use super::super::shaders::FRAME_WGSL;
use super::{FootageRaw, Shown, shown};
use crate::contracts::rendering::{Colour, FrameLayout, Span};
use crate::rendering::wgsl_test_support::assert_uniform_layout;

#[test]
fn footage_uniform_layout() {
    assert_uniform_layout(
        "frame",
        FRAME_WGSL,
        "Shown",
        &[
            ("uv_scale", offset_of!(Shown, uv_scale)),
            ("uv_off", offset_of!(Shown, uv_off)),
            ("fill", offset_of!(Shown, fill)),
            ("background_blur", offset_of!(Shown, background_blur)),
            ("extent", offset_of!(Shown, extent)),
            ("background", offset_of!(Shown, background)),
            ("colour", offset_of!(Shown, colour)),
        ],
        size_of::<Shown>(),
    );
    assert_uniform_layout(
        "frame",
        FRAME_WGSL,
        "Footage",
        &[
            ("shown", offset_of!(FootageRaw, shown)),
            ("live", offset_of!(FootageRaw, live)),
            ("taps", offset_of!(FootageRaw, taps)),
        ],
        size_of::<FootageRaw>(),
    );
}

#[test]
fn span_crops_uv() {
    let span = Span { bounds: (0, 0, 16, 4), output: (8, 0, 8, 4) };
    let layout = FrameLayout {
        size: [8, 4],
        fill: paper_geom::FillMode::Span,
        background: paper_geom::Background::default(),
        span: Some(span),
    };
    let uniform = shown([16, 8], &layout, [1.0, 1.0], Colour::Bt601Full);
    assert_eq!(uniform.uv_scale, [0.5, 0.5]);
    assert_eq!(uniform.uv_off, [0.5, 0.25]);
}

#[test]
fn shown_carries_colour() {
    let layout = FrameLayout {
        size: [8, 4],
        fill: paper_geom::FillMode::Fill,
        background: paper_geom::Background::default(),
        span: None,
    };
    assert_eq!(shown([8, 4], &layout, [1.0, 1.0], Colour::Bt601Full).colour, 1);
    assert_eq!(shown([8, 4], &layout, [1.0, 1.0], Colour::Bt709Limited).colour, 2);
}
