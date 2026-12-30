use std::mem::{offset_of, size_of};
use std::sync::Arc;
use std::time::Instant;

use paper_geom::{Background, FillMode, Raster};

use super::super::edge_tests::{GPU_WAIT, SIDE, bc_gpu_for, gpu_for, own_gpu};
use super::super::footage_tests::{REACH, draw_scene};
use super::super::model::ScenePipeline;
use super::super::shaders::ITEM_WGSL;
use super::super::staging::{KEPT, KEPT_BYTES, Staging};
use super::SlotRaw;
use crate::contracts::rendering::{
    FrameLayout, INSTANCE_FLAGS, InstanceRaw, RendererSnapshot, SHARP, SHARP_LAYER,
    SHARP_LAYER_LIMIT, SharpPicture, SharpStill, Span, StillSize, TAP_LIMIT, TAP_REACH, Yuv,
    bc7_bytes,
};
use crate::infrastructure::footage::converted;
use crate::infrastructure::sharp::sharpen;
use crate::infrastructure::still_blocks::tests::baked_job;
use crate::rendering::wgsl_test_support::{assert_uniform_layout, parsed_wgsl};

const ROUNDS: usize = 5;
const SCREEN: [u32; 2] = [2560, 1440];
const HUGE: [u32; 2] = [7680, 4320];
const WARM: [u32; 2] = [64, 36];
const SLACK_KIB: u64 = 2048;
const SLOTS_BINDING: u32 = 12;
const PLACED_WORST: u8 = 6;
const PLACED_MEAN: f32 = 1.0;

#[test]
fn slot_uniform_layout() {
    assert_uniform_layout(
        "item",
        ITEM_WGSL,
        "Slot",
        &[
            ("size", offset_of!(SlotRaw, size)),
            ("kind", offset_of!(SlotRaw, kind)),
            ("layer", offset_of!(SlotRaw, layer)),
            ("uv_scale", offset_of!(SlotRaw, uv_scale)),
            ("uv_off", offset_of!(SlotRaw, uv_off)),
            ("origin", offset_of!(SlotRaw, origin)),
            ("fill", offset_of!(SlotRaw, fill)),
            ("flags", offset_of!(SlotRaw, flags)),
            ("background", offset_of!(SlotRaw, background)),
        ],
        size_of::<SlotRaw>(),
    );
}

#[test]
fn slots_cover_limit() {
    let module = parsed_wgsl("item", ITEM_WGSL);
    let (_, slots) = module
        .global_variables
        .iter()
        .find(|(_, global)| {
            global.binding.as_ref().is_some_and(|bound| bound.binding == SLOTS_BINDING)
        })
        .expect("slots binding");
    let naga::TypeInner::Array { size, .. } = module.types[slots.ty].inner else {
        panic!("slots array");
    };
    let length = size.resolve(module.to_ctx()).expect("sized");
    assert!(matches!(length, naga::proc::IndexableLength::Known(SHARP_LAYER_LIMIT)));
}

fn gradient([width, height]: [u32; 2]) -> Vec<u8> {
    (0..width * height)
        .flat_map(|at| {
            let (x, y) = (at % width, at / width);
            [
                (x * 255 / width) as u8,
                (y * 255 / height) as u8,
                ((x + y) * 127 / (width + height)) as u8,
                u8::MAX,
            ]
        })
        .collect()
}

fn placed(fill: FillMode, source: [u32; 2], screen: [u32; 2], id: u64) -> RendererSnapshot {
    let layout = FrameLayout { size: screen, fill, background: Background::default(), span: None };
    let still =
        converted(source, &gradient(source), layout.crop(source), screen).expect("converted");
    RendererSnapshot {
        sharp: vec![(0, Arc::new(SharpPicture::new(id, still, false)))],
        sharp_layers: 1,
        frame_layout: Some(layout),
        ..RendererSnapshot::default()
    }
}

fn screen_card(screen: [u32; 2]) -> InstanceRaw {
    let [x, y] = screen.map(|side| (side * REACH) as f32 * 0.5);
    let mut card = InstanceRaw {
        rect: [x, y, x, y],
        fill: [0.0, 0.0, 0.0, 1.0],
        params: [0.0, 0.0, 1.0, 1.0],
        misc: [0, 0, 0, super::super::geometry::UNFRAMED_RECT],
        ..Default::default()
    };
    card.misc[INSTANCE_FLAGS] = SHARP;
    card.quad_w[SHARP_LAYER] = 0.0;
    card
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn placed_matches_compose() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let screen = [SIDE, SIDE];
    let cases = [
        (FillMode::Fill, [300, 200]),
        (FillMode::Fill, [80, 50]),
        (FillMode::Fill, [90, 410]),
        (FillMode::Fill, [400, 60]),
        (FillMode::Stretch, [300, 200]),
        (FillMode::Stretch, [64, 96]),
        (FillMode::Stretch, [400, 60]),
        (FillMode::Fill, [SIDE, SIDE]),
    ];
    for (id, (fill, source)) in cases.into_iter().enumerate() {
        let pixels = gradient(source);
        let raster = Raster { width: source[0], height: source[1], pixels: &pixels };
        let (.., want) = paper_geom::compose(raster, screen, fill, Background::default());
        pipeline.sync_sharp(&device, &queue, &placed(fill, source, screen, id as u64));
        let got = draw_scene(&device, &queue, &pipeline, screen_card(screen), screen, 0.0);
        let gaps: Vec<u8> = got
            .chunks_exact(4)
            .zip(want.chunks_exact(4))
            .flat_map(|(gpu, cpu)| (0..3).map(|at| gpu[at].abs_diff(cpu[at])))
            .collect();
        let worst = gaps.iter().copied().max().unwrap_or(0);
        let mean = gaps.iter().map(|gap| f32::from(*gap)).sum::<f32>() / gaps.len() as f32;
        eprintln!("{fill:?} {source:?}: worst {worst}, mean {mean:.2}");
        assert!(worst <= PLACED_WORST && mean <= PLACED_MEAN, "{fill:?} {source:?}");
    }
}

#[test]
fn taps_match_shader() {
    let module = parsed_wgsl("item", ITEM_WGSL);
    let value = |name: &str| {
        let found = |constant: &&naga::Constant| constant.name.as_deref() == Some(name);
        let constant = module.constants.iter().map(|(_, constant)| constant).find(found);
        module.global_expressions[constant.expect(name).init].clone()
    };
    for (name, want) in [("TAP_REACH", TAP_REACH), ("TAP_LIMIT", TAP_LIMIT)] {
        let naga::Expression::Literal(naga::Literal::F32(got)) = value(name) else {
            panic!("{name}")
        };
        assert_eq!(got, want as f32, "{name}");
    }
}

const BLOCKS_WORST: u8 = 4;
const BLOCKS_MEAN: f32 = 1.0;
const LARGE: [u32; 2] = [3840, 2160];
const SMALL: [u32; 2] = [1366, 768];
const RIPPLE: f32 = 0.25;
const BLUE: Background = Background { color: [20, 40, 200], blur: false };
const BLURRED: Background = Background { color: [0; 3], blur: true };
const HALF_SPAN: Span =
    Span { bounds: (0, 0, SIDE * 2, SIDE), output: (SIDE as i32, 0, SIDE, SIDE) };

fn shot(id: u64, layout: FrameLayout, still: SharpStill) -> RendererSnapshot {
    RendererSnapshot {
        sharp: vec![(0, Arc::new(SharpPicture::new(id, still, false)))],
        sharp_layers: 1,
        frame_layout: Some(layout),
        ..RendererSnapshot::default()
    }
}

fn diagonal([width, height]: [u32; 2]) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, y| {
        let level = ((x + y) * 255 / (width + height)) as u8;
        image::Rgba([level, u8::MAX - level, level / 2, u8::MAX])
    })
}

fn gap(left: &[u8], right: &[u8]) -> (u8, f32) {
    let gaps: Vec<u8> = left.iter().zip(right).map(|(got, want)| got.abs_diff(*want)).collect();
    let total: f32 = gaps.iter().map(|gap| f32::from(*gap)).sum();
    (gaps.iter().copied().max().unwrap_or(0), total / gaps.len() as f32)
}

type BlockGpu = (wgpu::Device, wgpu::Queue, ScenePipeline);

fn drawn(
    (device, queue, pipeline): &mut BlockGpu,
    still: SharpStill,
    layout: FrameLayout,
    id: u64,
) -> Vec<u8> {
    pipeline.sync_sharp(device, queue, &shot(id, layout, still));
    assert_eq!(pipeline.sharp_ids, [Some(id)]);
    draw_scene(device, queue, pipeline, screen_card(layout.size), layout.size, 0.0)
}

fn assert_close(got: &[u8], want: &[u8], shown: &str) {
    let (worst, mean) = gap(got, want);
    eprintln!("{shown}: worst {worst}, mean {mean:.2}");
    assert!(worst <= BLOCKS_WORST && mean <= BLOCKS_MEAN, "{shown}");
}

fn assert_blocks_match(
    gpu: &mut BlockGpu,
    picture: &image::RgbaImage,
    layout: FrameLayout,
    id: u64,
) {
    let dir = tempfile::tempdir().expect("scratch");
    let mut job = baked_job(dir.path(), picture, layout, false);
    let blocks = sharpen(&job).expect("blocks").picture;
    job.baked = None;
    let decoded = sharpen(&job).expect("decoded").picture;
    assert!(blocks.texels.baked() && !decoded.texels.baked());
    let [got, want] =
        [(id, blocks), (id + 1, decoded)].map(|(id, still)| drawn(gpu, still, layout, id));
    let shown = format!("{:?} {:?} on {:?}", layout.fill, picture.dimensions(), layout.size);
    assert_close(&got, &want, &shown);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn blocks_match_decode() {
    let mut gpu = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let plain = Background::default();
    let cases = [
        (FillMode::Fill, [300, 200], plain, None),
        (FillMode::Fill, [SIDE, SIDE], plain, None),
        (FillMode::Fill, [130, 129], plain, None),
        (FillMode::Fill, [80, 50], plain, None),
        (FillMode::Fill, [90, 410], plain, None),
        (FillMode::Fill, [401, 61], plain, None),
        (FillMode::Stretch, [200, 150], plain, None),
        (FillMode::Stretch, [64, 96], plain, None),
        (FillMode::Span, [512, 256], plain, Some(HALF_SPAN)),
        (FillMode::Fit, [240, 120], BLUE, None),
        (FillMode::Fit, [90, 200], BLUE, None),
        (FillMode::Fit, [240, 120], BLURRED, None),
        (FillMode::Center, [61, 45], BLUE, None),
        (FillMode::Center, [200, 45], BLUE, None),
        (FillMode::Center, [201, 199], BLUE, None),
        (FillMode::Tile, [50, 37], BLUE, None),
    ];
    for (id, (fill, source, background, span)) in (1..).step_by(4).zip(cases) {
        let layout = FrameLayout { size: [SIDE, SIDE], fill, background, span };
        let mut picture = diagonal(source);
        assert_blocks_match(&mut gpu, &picture, layout, id);
        picture.pixels_mut().for_each(|pixel| pixel[3] = pixel[0] / 2 + 64);
        assert_blocks_match(&mut gpu, &picture, layout, id + 2);
    }
}

fn rippled([width, height]: [u32; 2]) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, y| {
        let level = 128.0 + 100.0 * (x as f32 * RIPPLE).sin() * (y as f32 * RIPPLE).cos();
        image::Rgba([level as u8, level as u8, level as u8, u8::MAX])
    })
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn small_screen_matches_decode() {
    let mut gpu = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let cases = [
        (diagonal(LARGE), FillMode::Fill),
        (diagonal(LARGE), FillMode::Fit),
        (rippled(LARGE), FillMode::Fill),
        (diagonal(HUGE), FillMode::Fill),
    ];
    for (id, (picture, fill)) in (1..).step_by(2).zip(cases) {
        let layout = FrameLayout { size: SMALL, fill, background: BLUE, span: None };
        assert_blocks_match(&mut gpu, &picture, layout, id);
    }
}

fn shares(at: u32, side: u32, whole: u32) -> Vec<(u32, f32)> {
    let ratio = whole as f32 / side as f32;
    let (from, to) = (at as f32 * ratio, (at + 1) as f32 * ratio);
    (from as u32..(to.ceil() as u32).min(whole))
        .map(|texel| (texel, (to.min(texel as f32 + 1.0) - from.max(texel as f32)) / ratio))
        .collect()
}

fn averaged(picture: &image::RgbaImage, [width, height]: [u32; 2]) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, y| {
        let mut total = [0.0; 4];
        for (row, high) in shares(y, height, picture.height()) {
            for (column, wide) in shares(x, width, picture.width()) {
                for (sum, value) in total.iter_mut().zip(picture[(column, row)].0) {
                    *sum += f32::from(value) * high * wide;
                }
            }
        }
        image::Rgba(total.map(|sum: f32| sum.round() as u8))
    })
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn fit_blocks_average_area() {
    let mut gpu = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let layout = FrameLayout { size: SMALL, fill: FillMode::Fit, background: BLUE, span: None };
    let picture = rippled(LARGE);
    let dir = tempfile::tempdir().expect("scratch");
    let still = sharpen(&baked_job(dir.path(), &picture, layout, false)).expect("blocks").picture;
    let (width, height) = paper_geom::fit_scaled_size(LARGE[0], LARGE[1], SMALL[0], SMALL[1]);
    let corner = [(SMALL[0] - width) / 2, (SMALL[1] - height) / 2].map(i64::from);
    let mut want = image::RgbaImage::from_pixel(SMALL[0], SMALL[1], image::Rgba(BLUE.rgba()));
    let shown = averaged(&picture, [width, height]);
    image::imageops::overlay(&mut want, &shown, corner[0], corner[1]);
    assert_close(&drawn(&mut gpu, still, layout, 1), &want, "ripples");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn blocks_pool_grows() {
    let (device, queue, mut pipeline) = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let layout = FrameLayout {
        size: [SIDE, SIDE],
        fill: FillMode::Stretch,
        background: Background::default(),
        span: None,
    };
    let dir = tempfile::tempdir().expect("scratch");
    let mut stills = [[64, 64], [250, 100], [100, 250]].map(|source| {
        let job = baked_job(dir.path(), &diagonal(source), layout, false);
        sharpen(&job).expect("blocks").picture
    });
    let mut render = shot(1, layout, stills[0].clone());
    render.sharp_layers = 3;
    pipeline.sync_sharp(&device, &queue, &render);
    let before = draw_scene(&device, &queue, &pipeline, screen_card(layout.size), layout.size, 0.0);
    for (slot, still) in (0..).zip(&mut stills).skip(1) {
        let picture = SharpPicture::new(u64::from(slot) + 1, still.clone(), false);
        render.sharp.push((slot, Arc::new(picture)));
    }
    pipeline.sync_sharp(&device, &queue, &render);
    assert_eq!(pipeline.sharp_ids, [Some(1), Some(2), Some(3)]);
    let pool = &pipeline.sharp_blocks[StillSize::Fhd as usize];
    assert_eq!([pool.width(), pool.height(), pool.depth_or_array_layers()], [256, 256, 3]);
    let after = draw_scene(&device, &queue, &pipeline, screen_card(layout.size), layout.size, 0.0);
    assert_eq!(before, after);
}

fn still_bytes(pipeline: &ScenePipeline) -> usize {
    let bytes = |array: &wgpu::Texture| {
        bc7_bytes([array.width(), array.height()]) * array.depth_or_array_layers() as usize
    };
    let used = |array: &&wgpu::Texture| array.format().is_compressed();
    pipeline.sharp_blocks.iter().filter(used).map(bytes).sum()
}

fn stills_shown(sizes: &[(u32, [u32; 2])]) -> RendererSnapshot {
    let layout = FrameLayout { size: SMALL, fill: FillMode::Stretch, background: BLUE, span: None };
    let dir = tempfile::tempdir().expect("scratch");
    let still = |&(slot, size): &(u32, [u32; 2])| {
        let job = baked_job(dir.path(), &diagonal(size), layout, false);
        let picture = sharpen(&job).expect("blocks").picture;
        (slot, Arc::new(SharpPicture::new(u64::from(slot) + 1, picture, false)))
    };
    RendererSnapshot {
        sharp: sizes.iter().map(still).collect(),
        sharp_layers: 4,
        frame_layout: Some(layout),
        ..RendererSnapshot::default()
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn large_still_sized_apart() {
    let (device, queue, mut pipeline) = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut bytes = |sizes: &[(u32, [u32; 2])]| {
        pipeline.sync_sharp(&device, &queue, &RendererSnapshot::default());
        pipeline.sync_sharp(&device, &queue, &stills_shown(sizes));
        still_bytes(&pipeline)
    };
    let small = [(0, [640, 360]), (1, [640, 360]), (2, [640, 360])];
    let large = (3, HUGE);
    let [few, lone, mixed] =
        [&small[..], &[large], &[&small[..], &[large]].concat()].map(&mut bytes);
    assert_eq!(mixed, few + lone);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn evicted_stills_free_memory() {
    let (device, queue, mut pipeline) = bc_gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut card = screen_card(SMALL);
    card.quad_w[SHARP_LAYER] = 2.0;
    let small = (2, [640, 360]);
    let mut render = stills_shown(&[(0, HUGE), (1, [1280, 720]), small]);
    pipeline.sync_sharp(&device, &queue, &render);
    render.sharp.drain(..2);
    pipeline.sync_sharp(&device, &queue, &render);
    assert_eq!(pipeline.sharp_ids, [None, None, Some(3), None]);
    assert_eq!(still_bytes(&pipeline), bc7_bytes([644, 364]));
    let moved = draw_scene(&device, &queue, &pipeline, card, SMALL, 0.0);
    pipeline.sync_sharp(&device, &queue, &RendererSnapshot::default());
    pipeline.sync_sharp(&device, &queue, &stills_shown(&[small]));
    let alone = draw_scene(&device, &queue, &pipeline, card, SMALL, 0.0);
    assert!(moved == alone, "moved still");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn blocks_need_device() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let layout = FrameLayout {
        size: [SIDE, SIDE],
        fill: FillMode::Fill,
        background: Background::default(),
        span: None,
    };
    let dir = tempfile::tempdir().expect("scratch");
    let picture = image::RgbaImage::new(SIDE, SIDE);
    let still = sharpen(&baked_job(dir.path(), &picture, layout, false)).expect("blocks").picture;
    pipeline.sync_sharp(&device, &queue, &shot(1, layout, still));
    assert_eq!(pipeline.sharp_ids, [None]);
}

fn settle(device: &wgpu::Device) {
    device
        .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(GPU_WAIT) })
        .expect("gpu poll");
}

fn device_mapped_kib() -> u64 {
    let smaps = std::fs::read_to_string("/proc/self/smaps").expect("smaps");
    let mut device = false;
    let mut total = 0;
    for line in smaps.lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("Rss:") if device => {
                total += fields.next().and_then(|kib| kib.parse::<u64>().ok()).expect("rss kib");
            }
            Some(head) if !head.ends_with(':') => {
                device = fields.nth(4).is_some_and(|path| path.starts_with("/dev/"));
            }
            _ => {}
        }
    }
    total
}

fn flat(id: u64, size: [u32; 2]) -> RendererSnapshot {
    pooled(id, size, SCREEN)
}

fn pooled(id: u64, size: [u32; 2], screen: [u32; 2]) -> RendererSnapshot {
    let planes = Arc::new(vec![id as u8; Yuv::bytes(size)]);
    let still = Yuv { size, colour: crate::contracts::rendering::CONVERTED, planes };
    let layout = FrameLayout {
        size: screen,
        fill: FillMode::Fill,
        background: Background::default(),
        span: None,
    };
    RendererSnapshot {
        sharp: vec![(0, Arc::new(SharpPicture::new(id, still, false)))],
        sharp_layers: 1,
        frame_layout: Some(layout),
        ..RendererSnapshot::default()
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_upload_returns_memory() {
    let (device, queue, mut pipeline) = own_gpu(wgpu::TextureFormat::Rgba8Unorm);
    pipeline.sync_sharp(&device, &queue, &flat(0, WARM));
    settle(&device);
    let before = device_mapped_kib();
    for id in 1..=ROUNDS as u64 {
        pipeline.sync_sharp(&device, &queue, &flat(id, SCREEN));
        settle(&device);
    }
    pipeline.sync_sharp(&device, &queue, &RendererSnapshot::default());
    settle(&device);
    let kept = device_mapped_kib().saturating_sub(before);
    assert!(kept < SLACK_KIB, "kept {kept} KiB after uploads");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn staging_stays_bounded() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    for id in 1..=ROUNDS as u64 {
        pipeline.sync_sharp(&device, &queue, &flat(id, SCREEN));
    }
    assert!(pipeline.staging.as_ref().map_or(0, Staging::held) <= KEPT);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn huge_upload_not_kept() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    pipeline.sync_sharp(&device, &queue, &pooled(1, HUGE, HUGE));
    assert_eq!(pipeline.sharp_ids, [Some(1)]);
    let staging = pipeline.staging.as_ref().expect("staging");
    assert!(staging.largest() <= KEPT_BYTES);
    assert!(staging.held() <= KEPT);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_upload_cost() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    let mut id = 0;
    for size in [[1920, 1080], [2560, 1440]] {
        for round in 0..ROUNDS {
            id += 1;
            let render = flat(id, size);
            let start = Instant::now();
            pipeline.sync_sharp(&device, &queue, &render);
            let sent = start.elapsed();
            settle(&device);
            eprintln!(
                "{size:?} -> {SCREEN:?} round {round}: sync {sent:?}, idle {:?}",
                start.elapsed()
            );
        }
    }
}
