use std::path::Path;
use std::time::Duration;

use ff::format::Pixel;
use paper_geom::{Background, FillMode};

use super::{converted, ff, footage, picture, placed, probed};
use crate::contracts::rendering::{CONVERTED, Colour, FrameLayout, Span, Yuv};
use crate::infrastructure::footage::encode;

const FLAT: &str = "color=c=0xC86432:s=64x32:r=12:d=1";
const DETAILED: &str = "testsrc2=s=64x32:r=12:d=1";
const FLAT_RGB: [u8; 3] = [200, 100, 50];
const LOSSY: u8 = 4;
const EXACT: u8 = 2;
const STILL: [&str; 2] = ["-frames:v", "1"];
const BLUE: u8 = 90;
const RED: u8 = 170;

fn layout(fill: FillMode, size: [u32; 2]) -> FrameLayout {
    FrameLayout { size, fill, background: Background::default(), span: None }
}

fn ramp([width, height]: [u32; 2]) -> ff::frame::Video {
    let mut video = ff::frame::Video::new(Pixel::YUV420P, width, height);
    let stride = video.stride(0);
    for (y, row) in video.data_mut(0).chunks_mut(stride).take(height as usize).enumerate() {
        for (x, luma) in row.iter_mut().take(width as usize).enumerate() {
            *luma = (x + y * 16) as u8;
        }
    }
    for (plane, value) in [(1, BLUE), (2, RED)] {
        video.data_mut(plane).fill(value);
    }
    video
}

fn place(source: [u32; 2], layout: &FrameLayout) -> Yuv {
    placed(&ramp(source), Colour::Bt601Limited, layout.crop(source), layout.size).unwrap()
}

#[test]
fn fill_fits_target() {
    let yuv = place([64, 32], &layout(FillMode::Fill, [16, 16]));
    assert_eq!(yuv.size, [16, 16]);
    assert_eq!(yuv.colour, Colour::Bt601Limited);
    assert_eq!(yuv.planes.len(), Yuv::bytes([16, 16]));
}

#[test]
fn small_stays_native() {
    let yuv = place([8, 6], &layout(FillMode::Fill, [32, 32]));
    assert_eq!(yuv.size, [6, 6]);
    assert_eq!(yuv.planes[..6], [0, 1, 2, 3, 4, 5]);
}

#[test]
fn stretch_takes_whole() {
    assert_eq!(place([40, 20], &layout(FillMode::Stretch, [16, 16])).size, [16, 16]);
    assert_eq!(place([10, 8], &layout(FillMode::Stretch, [16, 16])).size, [10, 8]);
}

#[test]
fn wide_short_source() {
    assert_eq!(place([40, 10], &layout(FillMode::Stretch, [20, 16])).size, [20, 10]);
    let filled = place([40, 10], &layout(FillMode::Fill, [20, 16]));
    assert_eq!(filled.size, [13, 10]);
}

#[test]
fn span_crops_output() {
    let span = Span { bounds: (0, 0, 16, 4), output: (8, 0, 8, 4) };
    let spanned = FrameLayout { span: Some(span), ..layout(FillMode::Span, [8, 4]) };
    let yuv = place([16, 8], &spanned);
    assert_eq!(yuv.size, [8, 4]);
    assert_eq!(yuv.planes[0], 8 + 2 * 16);
}

#[test]
fn native_keeps_pixels() {
    let yuv = placed(&ramp([16, 8]), Colour::Bt601Full, [5, 3, 6, 4], [32, 32]).unwrap();
    assert_eq!(yuv.size, [6, 4]);
    let luma: Vec<u8> = (2..6).flat_map(|y| (4..10).map(move |x| (x + y * 16) as u8)).collect();
    assert_eq!(yuv.planes[..24], luma);
    assert!(yuv.planes[24..].chunks_exact(2).all(|pair| pair == [BLUE, RED]));
}

#[test]
fn scaled_keeps_colour() {
    let yuv = placed(&ramp([64, 64]), Colour::Bt709Full, [0, 0, 64, 64], [16, 8]).unwrap();
    assert_eq!((yuv.size, yuv.colour), ([16, 8], Colour::Bt709Full));
    let chroma = &yuv.planes[Yuv::luma_bytes(yuv.size)..];
    assert!(chroma.chunks_exact(2).all(|pair| pair == [BLUE, RED]));
}

fn close(rgba: &[u8], want: [u8; 3], slack: u8) -> bool {
    rgba.iter().zip(want).all(|(got, want)| got.abs_diff(want) <= slack)
}

#[test]
fn rgba_chart_converts() {
    let chart = [[0, 0, 0], [255, 255, 255], FLAT_RGB, [255, 0, 0], [0, 255, 0], [0, 0, 255]];
    let size = [chart.len() as u32 * 2, 2];
    let rgba: Vec<u8> = (0..2)
        .flat_map(|_| chart.iter().flat_map(|rgb| [rgb[0], rgb[1], rgb[2], u8::MAX].repeat(2)))
        .collect();
    let yuv = converted(size, &rgba, [0, 0, size[0], size[1]], size).unwrap();
    assert_eq!(yuv.colour, CONVERTED);
    let back = Yuv::rgba(yuv.size, yuv.colour, &yuv.planes);
    for (at, rgb) in chart.iter().enumerate() {
        let pixel = &back[at * 2 * 4..at * 2 * 4 + 3];
        assert!(close(pixel, *rgb, EXACT), "{rgb:?} {pixel:?}");
    }
}

fn encoded(dir: &Path, name: &str, args: &[&str]) -> std::path::PathBuf {
    encode(dir, name, FLAT, &[&STILL[..], args].concat())
}

#[test]
fn pictures_tag_colour() {
    let dir = tempfile::tempdir().unwrap();
    let target = layout(FillMode::Fill, [64, 32]);
    let cases = [
        ("lossy.webp", vec!["-c:v", "libwebp"], Colour::Bt601Limited),
        ("flat.jpg", vec!["-pix_fmt", "yuvj420p"], Colour::Bt601Full),
        ("full.jpg", vec!["-pix_fmt", "yuvj444p"], Colour::Bt601Full),
        ("lossless.webp", vec!["-c:v", "libwebp", "-lossless", "1"], CONVERTED),
        ("flat.png", vec![], CONVERTED),
    ];
    for (name, args, colour) in cases {
        let yuv = picture(&encoded(dir.path(), name, &args), &target).unwrap();
        assert_eq!((yuv.size, yuv.colour), ([64, 32], colour), "{name}");
        let rgba = Yuv::rgba(yuv.size, yuv.colour, &yuv.planes);
        assert!(close(&rgba[..3], FLAT_RGB, LOSSY), "{name} {:?}", &rgba[..3]);
    }
}

#[test]
fn webp_matches_probed() {
    let dir = tempfile::tempdir().unwrap();
    let lossy = [&STILL[..], &["-c:v", "libwebp"]].concat();
    let path = encode(dir.path(), "a.webp", DETAILED, &lossy);
    let target = layout(FillMode::Fill, [48, 32]);
    let yuv = picture(&path, &target).unwrap();
    let (video, colour) = probed(&path).unwrap();
    let want = placed(&video, colour, target.crop([64, 32]), target.size).unwrap();
    assert_eq!((yuv.size, yuv.colour), (want.size, want.colour));
    assert_eq!(yuv.planes, want.planes);
}

#[test]
fn footage_follows_stream() {
    let dir = tempfile::tempdir().unwrap();
    let target = layout(FillMode::Fill, [64, 32]);
    let h264 = ["-c:v", "libx264", "-pix_fmt", "yuv420p"];
    let cases = [
        ("tagged.mp4", vec!["-colorspace", "bt709", "-color_range", "tv"], Colour::Bt709Limited),
        ("sd.mp4", vec!["-colorspace", "bt470bg", "-color_range", "tv"], Colour::Bt601Limited),
        ("plain.mp4", vec![], Colour::Bt709Limited),
    ];
    for (name, tags, colour) in cases {
        let path = encode(dir.path(), name, FLAT, &[&h264[..], &tags].concat());
        let yuv = footage(&path, Duration::ZERO, &target).unwrap();
        assert_eq!((yuv.size, yuv.colour), ([64, 32], colour), "{name}");
    }
}
#[test]
fn scales_rgba_with_alpha() {
    const SIZE: [u32; 2] = [8, 4];
    const TARGET: [u32; 2] = [4, 2];
    const RECT: [u32; 4] = [0, 0, SIZE[0], SIZE[1]];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 64];
    let band = |x: u32| if x < SIZE[0] / 2 { RED } else { BLUE };
    let pixels: Vec<_> = (0..SIZE[0] * SIZE[1]).flat_map(|at| band(at % SIZE[0])).collect();
    let scaled = super::scale_rgba(SIZE, &pixels, RECT, TARGET).unwrap();
    assert_eq!(scaled.len(), (TARGET[0] * TARGET[1]) as usize * RED.len());
    for row in scaled.chunks_exact(TARGET[0] as usize * RED.len()) {
        assert_eq!(&row[..RED.len()], RED);
        assert_eq!(&row[row.len() - BLUE.len()..], BLUE);
    }
}
