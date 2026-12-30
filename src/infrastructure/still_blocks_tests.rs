use std::time::{Duration, SystemTime};

use image::{Rgba, RgbaImage};
use paper_geom::Background;
use wall_proto::blocks::Level;

use super::*;
use crate::contracts::rendering::Texels;
use crate::infrastructure::sharp::{Lane, sharpen};

const SECOND: Duration = Duration::from_secs(1);
const SCREEN: [u32; 2] = [64, 36];

fn encoded(picture: &RgbaImage) -> Vec<u8> {
    let (width, height) = picture.dimensions();
    let (wide, high) = (aligned(width), aligned(height));
    let padded = RgbaImage::from_fn(wide, high, |x, y| {
        *picture.get_pixel(x.min(width - 1), y.min(height - 1))
    });
    let mut out = Vec::with_capacity(bc7_bytes([wide, high]));
    for top in (0..high).step_by(4) {
        for left in (0..wide).step_by(4) {
            let block =
                std::array::from_fn(|at| padded[(left + at as u32 % 4, top + at as u32 / 4)].0);
            out.extend_from_slice(&mode_six(&block));
        }
    }
    out
}

const WEIGHTS: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

struct Bits {
    value: u128,
    used: u32,
}

impl Bits {
    fn push(&mut self, value: u32, count: u32) {
        self.value |= u128::from(value) << self.used;
        self.used += count;
    }
}

fn distance(left: [u8; 4], right: [u8; 4]) -> u32 {
    left.iter().zip(right).map(|(x, y)| u32::from(x.abs_diff(y)).pow(2)).sum()
}

fn snapped(pixel: [u8; 4]) -> ([u8; 4], u8) {
    let with = |parity: u8| {
        pixel.map(|value| (value.saturating_sub(parity).saturating_add(1) & 0xfe) | parity)
    };
    [0, 1]
        .map(|parity| (with(parity), parity))
        .into_iter()
        .min_by_key(|end| distance(end.0, pixel))
        .unwrap()
}

fn mode_six(block: &[[u8; 4]; 16]) -> [u8; 16] {
    let low = *block.iter().min_by_key(|pixel| pixel[0]).unwrap();
    let high = *block.iter().max_by_key(|pixel| pixel[0]).unwrap();
    let mut ends = [snapped(low), snapped(high)];
    let blend = |x: u8, y: u8, weight: u32| {
        ((u32::from(x) * (64 - weight) + u32::from(y) * weight + 32) >> 6) as u8
    };
    let palette: [[u8; 4]; 16] =
        WEIGHTS.map(|weight| std::array::from_fn(|at| blend(ends[0].0[at], ends[1].0[at], weight)));
    let mut picks = block
        .map(|pixel| (0..16).min_by_key(|pick| distance(palette[*pick as usize], pixel)).unwrap());
    if picks[0] > 7 {
        ends.swap(0, 1);
        picks = picks.map(|pick| 15 - pick);
    }
    let mut bits = Bits { value: 0, used: 0 };
    bits.push(1 << 6, 7);
    for channel in 0..4 {
        for (end, _) in ends {
            bits.push(u32::from(end[channel] >> 1), 7);
        }
    }
    for (_, parity) in ends {
        bits.push(u32::from(parity), 1);
    }
    for (at, pick) in picks.into_iter().enumerate() {
        bits.push(pick, if at == 0 { 3 } else { 4 });
    }
    bits.value.to_le_bytes()
}

pub(crate) fn packed(picture: &RgbaImage, reduced: bool) -> Vec<u8> {
    let packed = lz4_flex::block::compress(&encoded(picture));
    let size = [picture.width() as u16, picture.height() as u16];
    let levels = vec![Level { size, bytes: packed.len() as u32 }];
    let alpha = picture.pixels().any(|pixel| pixel[3] < u8::MAX);
    let mut out = Index { format: FMT_BC7_LZ4, size, reduced, alpha, levels }.encode();
    out.extend_from_slice(&packed);
    out
}

pub(crate) fn baked_job(
    dir: &Path,
    picture: &RgbaImage,
    layout: FrameLayout,
    reduced: bool,
) -> Job {
    let path = dir.join("a.png");
    let thumb = dir.join("a.webp");
    std::fs::write(&thumb, b"thumb").unwrap();
    let baked = Baked { path: dir.join("a.bc7z"), thumb: Some(thumb) };
    picture.save(&path).unwrap();
    std::fs::write(&baked.path, packed(picture, reduced)).unwrap();
    Job { store: 1, lane: Lane::Shown(1), path, start: None, layout, baked: Some(baked) }
}

fn layout(fill: FillMode) -> FrameLayout {
    FrameLayout { size: SCREEN, fill, background: Background::default(), span: None }
}

fn ramp(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([(x * 2) as u8, (y * 4) as u8, ((x + y) * 3) as u8, u8::MAX])
    })
}

fn head(size: [u16; 2], reduced: bool) -> Index {
    Index { format: FMT_BC7_LZ4, size, reduced, alpha: false, levels: Vec::new() }
}

fn blocks_of(still: &SharpStill) -> Blocks {
    let Texels::Blocks(blocks) = still.texels else { panic!("{:?}", still.texels) };
    blocks
}

#[test]
fn whole_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    for (width, height) in [(64, 36), (61, 35), (3, 1)] {
        let picture = ramp(width, height);
        let job = baked_job(dir.path(), &picture, layout(FillMode::Stretch), false);
        let still = sharpen(&job).unwrap().picture;
        assert_eq!(still.size, [width, height]);
        assert_eq!(blocks_of(&still).shape, [aligned(width), aligned(height)]);
        assert_eq!(*still.pixels, encoded(&picture));
    }
}

#[test]
fn fill_cuts_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let picture = ramp(98, 36);
    let job = baked_job(dir.path(), &picture, layout(FillMode::Fill), false);
    let still = sharpen(&job).unwrap().picture;
    let blocks = blocks_of(&still);
    assert_eq!((still.size, blocks.origin, blocks.shape), (SCREEN, [1, 0], [68, 36]));
    let cropped = image::imageops::crop_imm(&picture, 16, 0, 68, 36).to_image();
    assert_eq!(*still.pixels, encoded(&cropped));
}

#[test]
fn unusable_blocks_decode() {
    let dir = tempfile::tempdir().unwrap();
    let picture = ramp(64, 36);
    let decodes = |job: &Job| {
        assert_eq!(cost(job), None);
        !sharpen(job).unwrap().picture.texels.baked()
    };
    let fresh = || baked_job(dir.path(), &picture, layout(FillMode::Fill), false);
    let mut off = fresh();
    off.baked = None;
    assert!(decodes(&off), "off");
    let missing = fresh();
    std::fs::remove_file(&missing.baked.as_ref().unwrap().path).unwrap();
    assert!(decodes(&missing), "missing");
    for name in ["a.png", "a.webp"] {
        let stale = fresh();
        let file = File::options().append(true).open(dir.path().join(name)).unwrap();
        file.set_modified(SystemTime::now() + SECOND).unwrap();
        assert!(decodes(&stale), "newer {name}");
    }
    let damaged = fresh();
    std::fs::write(&damaged.baked.as_ref().unwrap().path, b"SKB1").unwrap();
    assert!(decodes(&damaged), "damaged");
}

#[test]
fn truncated_blocks_decode() {
    let dir = tempfile::tempdir().unwrap();
    let job = baked_job(dir.path(), &ramp(64, 36), layout(FillMode::Fill), false);
    let path = &job.baked.as_ref().unwrap().path;
    let bytes = std::fs::read(path).unwrap();
    std::fs::write(path, &bytes[..bytes.len() - 4]).unwrap();
    assert!(!sharpen(&job).unwrap().picture.texels.baked());
}

#[test]
fn reduced_keeps_scaling_modes() {
    let serves = |size, reduced, fill| region(&head(size, reduced), &layout(fill)).is_some();
    for (fill, scales) in [
        (FillMode::Fill, true),
        (FillMode::Stretch, true),
        (FillMode::Fit, true),
        (FillMode::Center, false),
        (FillMode::Tile, false),
    ] {
        for size in [[64, 48], [40, 30]] {
            assert_eq!(serves(size, true, fill), scales, "{size:?} {fill:?}");
            assert!(serves(size, false, fill), "native {size:?} {fill:?}");
        }
    }
}

#[test]
fn small_screens_take_blocks() {
    for (size, screen) in [
        ([3840, 2160], [1366, 768]),
        ([3840, 2160], [1600, 900]),
        ([4552, 2560], [1366, 768]),
        ([6827, 3840], [1366, 768]),
        ([7680, 4320], [1366, 768]),
        ([2560, 1440], [768, 1366]),
    ] {
        let small = FrameLayout { size: screen, ..layout(FillMode::Fill) };
        assert!(region(&head(size, true), &small).is_some(), "{size:?} on {screen:?}");
    }
}

#[test]
fn huge_layers_decode() {
    let fits = |size, fill| region(&head(size, false), &layout(fill)).is_some();
    assert!(fits([1024, 576], FillMode::Fit));
    assert!(!fits([1040, 585], FillMode::Fit));
    assert!(fits([8192, 36], FillMode::Tile));
    assert!(!fits([8193, 36], FillMode::Tile));
    assert!(fits([2048, 36], FillMode::Fill), "only the crop counts");
}
