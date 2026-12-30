use std::sync::mpsc;
use std::time::Duration;

use iced::futures::executor::block_on;

use std::sync::Arc;

use super::cards_tests::compiled;
use super::footage_tests::read_texture;
use super::model::{Globals, ScenePipeline};
use super::textures::SlotRaw;
use crate::contracts::rendering::{
    BLUR, Colour, FrameLayout, FramePicture, INSTANCE_FLAGS, InstanceRaw, NEAR, Pixels, Plane,
    Planes, RendererSnapshot, SHARP, SHARP_LAYER, STAND_IN, SharpPicture, SharpStill, Yuv,
};
use crate::frontend::headless::{COMPRESSED, Gpu, PLAIN};

pub(super) const GPU_WAIT: Duration = Duration::from_secs(60);

pub(super) const SIDE: u32 = 128;
const ROW_BYTES: u32 = SIDE * 4;
const AREA_GRID: u32 = 16;

fn gpu() -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    gpu_for(wgpu::TextureFormat::Rgba8Unorm)
}

pub(super) fn gpu_for(format: wgpu::TextureFormat) -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    piped(&PLAIN, format)
}

pub(super) fn own_gpu(format: wgpu::TextureFormat) -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    piped(&Gpu::open(false), format)
}

pub(super) fn bc_gpu_for(
    format: wgpu::TextureFormat,
) -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    piped(&COMPRESSED, format)
}

pub(super) fn bc_gpu() -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    bc_gpu_for(wgpu::TextureFormat::Rgba8Unorm)
}

fn piped(gpu: &Gpu, format: wgpu::TextureFormat) -> (wgpu::Device, wgpu::Queue, ScenePipeline) {
    let pipeline = compiled(&gpu.device, &gpu.queue, format);
    (gpu.device.clone(), gpu.queue.clone(), pipeline)
}

fn render_card(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
    card: InstanceRaw,
) -> Vec<u8> {
    let globals = Globals {
        resolution: [SIDE as f32; 2],
        time: 0.0,
        vis: 1.0,
        clip: [0.0; 4],
        encoding: [0.0; 4],
        still: [0.0; 4],
        blur_copies: [0; 4],
    };
    render(device, queue, pipeline, card, globals)
}

pub(super) fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
    card: InstanceRaw,
    globals: Globals,
) -> Vec<u8> {
    let extent = wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("card edge test"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: pipeline.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    queue.write_buffer(&pipeline.globals, 0, bytemuck::bytes_of(&globals));
    queue.write_buffer(&pipeline.instances, 0, bytemuck::bytes_of(&card));

    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("card edge test"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(pipeline.card_program().expect("cards"));
        pass.set_bind_group(0, &pipeline.bind_group, &[]);
        pass.set_vertex_buffer(0, pipeline.instances.slice(..));
        pass.draw(0..6, 0..1);
    }
    read_back(device, queue, encoder, texture.as_image_copy())
}

pub(super) fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mut encoder: wgpu::CommandEncoder,
    source: wgpu::TexelCopyTextureInfo<'_>,
) -> Vec<u8> {
    let extent = wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 };
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("card edge readback"),
        size: u64::from(ROW_BYTES * SIDE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        source,
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ROW_BYTES),
                rows_per_image: Some(SIDE),
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);

    let (sender, receiver) = mpsc::channel();
    readback.map_async(wgpu::MapMode::Read, .., move |result| {
        sender.send(result).expect("map reply");
    });
    device
        .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(GPU_WAIT) })
        .expect("gpu poll");
    receiver.recv_timeout(GPU_WAIT).expect("map wait").expect("map read");
    let pixels = readback.get_mapped_range(..).to_vec();
    readback.unmap();
    pixels
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn framed_edge_coverage() {
    let (device, queue, pipeline) = gpu();

    for (skew, edge_tilt, radius, border_width, wobble) in [
        (0.0, 12.0, 4.0, 3.0, false),
        (36.0, 0.0, 0.0, 1.0, false),
        (36.0, 12.0, 4.0, 3.0, false),
        (36.0, 12.0, 4.0, 3.0, true),
    ] {
        let card = InstanceRaw {
            rect: [64.25, 64.25, 40.0, 40.0],
            radii: [radius; 4],
            fill: [1.0; 4],
            border: [0.0, 0.0, 0.0, 1.0],
            params: [skew, border_width, 1.0, 0.0],
            shape: [edge_tilt, 0.0, 0.0, 0.0],
            misc: [u32::from(wobble), 0, 0, if wobble { 32 } else { 0 }],
            flip: [0.0, 0.0, 1.0, 0.0],
            ..Default::default()
        };
        let pixels = render_card(&device, &queue, &pipeline, card);
        let edge_limit = if border_width <= 1.0 { 128 } else { 235 };
        let edge: Vec<&[u8]> =
            pixels.chunks_exact(4).filter(|px| (20..edge_limit).contains(&px[3])).collect();
        assert!(!edge.is_empty(), "fractional edge");
        assert!(edge.iter().all(|px| px[0] <= 2 && px[1] <= 2 && px[2] <= 2), "border fringe");
        assert!(pixels.chunks_exact(4).any(|px| px == [255, 255, 255, 255]), "interior fill");
    }

    let card = InstanceRaw {
        rect: [64.25, 64.25, 40.0, 40.0],
        radii: [4.0; 4],
        fill: [1.0, 1.0, 1.0, 0.5],
        border: [0.0, 0.0, 0.0, 0.5],
        params: [36.0, 3.0, 1.0, 0.0],
        shape: [12.0, 0.0, 0.0, 0.0],
        ..Default::default()
    };
    let pixels = render_card(&device, &queue, &pipeline, card);
    let edge: Vec<&[u8]> = pixels.chunks_exact(4).filter(|px| (20..90).contains(&px[3])).collect();
    assert!(!edge.is_empty(), "translucent edge");
    assert!(
        edge.iter().all(|px| (3 * i16::from(px[0]) - i16::from(px[3])).abs() <= 4),
        "edge alpha"
    );
}

fn polygon_coverage(x: u32, y: u32, corners: [[f32; 2]; 4]) -> f32 {
    let mut covered = 0;
    for sy in 0..AREA_GRID {
        for sx in 0..AREA_GRID {
            let px = x as f32 + (sx as f32 + 0.5) / AREA_GRID as f32;
            let py = y as f32 + (sy as f32 + 0.5) / AREA_GRID as f32;
            let inside = (0..4).all(|idx| {
                let start = corners[idx];
                let end = corners[(idx + 1) % 4];
                (end[0] - start[0]) * (py - start[1]) - (end[1] - start[1]) * (px - start[0]) >= 0.0
            });
            covered += u32::from(inside);
        }
    }
    covered as f32 / (AREA_GRID * AREA_GRID) as f32
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn tilted_edge_matches_area() {
    let (device, queue, pipeline) = gpu();
    let card = InstanceRaw {
        rect: [64.25, 64.25, 50.0, 40.0],
        fill: [1.0; 4],
        params: [70.0, 0.0, 1.0, 0.0],
        shape: [16.0, 0.0, 0.0, 0.0],
        ..Default::default()
    };
    let pixels = render_card(&device, &queue, &pipeline, card);
    let corners = [[84.25, 40.25], [114.25, 24.25], [44.25, 88.25], [14.25, 104.25]];
    let mut edges = 0;
    for y in 24..42 {
        for x in 90..108 {
            let expected = polygon_coverage(x, y, corners);
            if !(0.1..0.9).contains(&expected) {
                continue;
            }
            edges += 1;
            let alpha = f32::from(pixels[((y * SIDE + x) * 4 + 3) as usize]) / 255.0;
            assert!((alpha - expected).abs() < 0.03, "edge coverage at {x},{y}");
        }
    }
    assert!(edges > 5, "sampled edge");
}

fn sector_card(a0: f32, a1: f32, flags: u32) -> InstanceRaw {
    let (a0, a1) = (a0.to_radians(), a1.to_radians());
    InstanceRaw {
        rect: [64.0, 64.0, 64.0, 64.0],
        fill: [1.0; 4],
        border: [1.0, 0.0, 0.0, 1.0],
        params: [0.0, 3.0, 1.0, 0.0],
        shape: [0.0, 64.0, 128.0, 1000.0],
        quad_l: [a0.cos(), a0.sin(), -a1.cos(), -a1.sin()],
        misc: [0, 0, 0, crate::contracts::rendering::SECTOR | flags],
        quad_w: [0.0; 4],
        ..Default::default()
    }
}

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let at = ((y * SIDE + x) * 4) as usize;
    [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sector_seams_stroke() {
    let (device, queue, pipeline) = gpu();
    let bare = crate::contracts::rendering::SECTOR_BARE_END;
    let pixels = render_card(&device, &queue, &pipeline, sector_card(-30.0, 30.0, bare));
    assert_eq!(pixel(&pixels, 64, 60), [255, 255, 255, 255], "inside");
    assert_eq!(pixel(&pixels, 120, 120)[3], 0, "outside");
    let seam = pixel(&pixels, 40, 83);
    assert!(seam[0] > 200 && seam[1] < 60 && seam[3] == 255, "stroked {seam:?}");
    let open = pixel(&pixels, 87, 83);
    assert!(open[1] > 200 && open[3] == 255, "bare {open:?}");
    let reflex = render_card(&device, &queue, &pipeline, sector_card(-120.0, 120.0, 0));
    assert_eq!(pixel(&reflex, 10, 125), [255, 255, 255, 255], "reflex inside");
    assert_eq!(pixel(&reflex, 64, 127)[3], 255, "behind hub row");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn hole_cuts_through() {
    let (device, queue, pipeline) = gpu();
    let mut holed = opaque_card([1.0; 4]);
    holed.misc[INSTANCE_FLAGS] |= crate::contracts::rendering::HOLE;
    holed.quad_l = [40.0, 64.0, 20.0, 0.0];
    let pixels = render_card(&device, &queue, &pipeline, holed);
    assert_eq!(pixel(&pixels, 40, 64), [0; 4], "hole centre");
    assert_eq!(pixel(&pixels, 56, 64), [0; 4], "inside the hole");
    assert_eq!(pixel(&pixels, 64, 64), [255; 4], "beside the hole");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sector_inner_radius() {
    let (device, queue, pipeline) = gpu();
    let mut band = sector_card(-30.0, 30.0, 0);
    band.shape[crate::contracts::rendering::SECTOR_INNER] = 40.0;
    let pixels = render_card(&device, &queue, &pipeline, band);
    assert_eq!(pixel(&pixels, 64, 100)[3], 0, "inside the inner radius");
    assert_eq!(pixel(&pixels, 64, 60), [255, 255, 255, 255], "inside the band");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sector_ribs_centre() {
    use crate::contracts::rendering::{SECTOR_BARE_END, SECTOR_BARE_START, SECTOR_RIB};
    let (device, queue, pipeline) = gpu();
    let rib = sector_card(0.0, 0.0, SECTOR_RIB | SECTOR_BARE_START);
    let pixels = render_card(&device, &queue, &pipeline, rib);
    let line = pixel(&pixels, 64, 60);
    assert!(line[0] > 200 && line[1] < 60 && line[3] == 255, "rib {line:?}");
    assert_eq!(pixel(&pixels, 70, 60)[3], 0, "beside the rib");
    let blade = sector_card(-30.0, 30.0, SECTOR_RIB | SECTOR_BARE_END);
    let pixels = render_card(&device, &queue, &pipeline, blade);
    let outside = pixel(&pixels, 30, 68);
    assert!(outside[0] > 200 && outside[1] < 60 && outside[3] > 0, "centred {outside:?}");
    assert_eq!(pixel(&pixels, 64, 60), [255, 255, 255, 255], "inside");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_upload_cost() {
    let (device, queue, _) = gpu();
    for (width, height) in [(1920, 1080), (2560, 1440), (2160, 3840)] {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sharp upload probe"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let rgba = vec![7u8; (width * height * 4) as usize];
        for round in 0..5 {
            let start = std::time::Instant::now();
            queue.write_texture(
                texture.as_image_copy(),
                &rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            );
            let written = start.elapsed();
            queue.submit([]);
            device
                .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(GPU_WAIT) })
                .expect("gpu poll");
            eprintln!(
                "{width}x{height} round {round}: write {written:?}, idle {:?}",
                start.elapsed()
            );
        }
    }
}

const COVER: f32 = 80.0;
const CENTRE: usize = ((SIDE / 2) * SIDE + SIDE / 2) as usize * 4;

fn opaque_card(fill: [f32; 4]) -> InstanceRaw {
    InstanceRaw {
        rect: [SIDE as f32 * 0.5, SIDE as f32 * 0.5, COVER, COVER],
        fill,
        params: [0.0, 0.0, 1.0, 0.0],
        ..Default::default()
    }
}

pub(super) fn decoded(encoded: f32) -> f32 {
    if encoded <= 0.04045 { encoded / 12.92 } else { ((encoded + 0.055) / 1.055).powf(2.4) }
}

pub(super) fn encoded(linear: f32) -> f32 {
    if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 }
}

fn faded_globals(vis: f32, srgb: f32) -> Globals {
    Globals {
        resolution: [SIDE as f32; 2],
        time: 0.0,
        vis,
        clip: [0.0; 4],
        encoding: [srgb, 0.0, 0.0, 0.0],
        still: [0.0; 4],
        blur_copies: [0; 4],
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn fade_keeps_encoding() {
    let (device, queue, pipeline) = gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    let red = 149.0;
    let card = opaque_card([decoded(red / 255.0), 0.0, 0.0, 1.0]);
    for fade in [0.25, 0.5, 0.75] {
        let pixels = render(&device, &queue, &pipeline, card, faded_globals(fade, 1.0));
        let pixel = &pixels[CENTRE..CENTRE + 4];
        assert!((f32::from(pixel[0]) - red * fade).abs() <= 1.5, "{fade} {pixel:?}");
        assert!((f32::from(pixel[3]) - 255.0 * fade).abs() <= 1.0, "{fade} {pixel:?}");
        let linear = render(&device, &queue, &pipeline, card, faded_globals(fade, 0.0));
        assert!(f32::from(linear[CENTRE]) > red * fade + 10.0, "linear premultiply brightens");
    }
    let half = opaque_card([decoded(red / 255.0), 0.0, 0.0, 0.5]);
    let stored = encoded(decoded(red / 255.0) * 0.5) * 255.0;
    let mut last = None;
    for fade in [0.25, 0.5, 0.999, 1.0] {
        let pixels = render(&device, &queue, &pipeline, half, faded_globals(fade, 1.0));
        let pixel = [pixels[CENTRE], pixels[CENTRE + 3]];
        assert!((f32::from(pixel[0]) - stored * fade).abs() <= 1.5, "{fade} {pixel:?}");
        assert!((f32::from(pixel[1]) - 127.5 * fade).abs() <= 1.5, "{fade} {pixel:?}");
        if let Some(before) = last.replace(pixel) {
            assert!(fade < 1.0 || pixel[0].abs_diff(before[0]) <= 1, "step at 1.0 {pixel:?}");
        }
    }
}

fn yuv(size: [u32; 2], luma: impl Fn(u32, u32) -> u8) -> Yuv {
    let [width, height] = size;
    let mut planes: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| luma(x, y))
        .collect();
    planes.resize(Yuv::bytes(size), NEUTRAL);
    Yuv { size, colour: Colour::Bt601Full, planes: Arc::new(planes) }
}

fn picture(id: u64, still: Yuv) -> Arc<SharpPicture> {
    Arc::new(SharpPicture::new(id, still, false))
}

fn opaque_picture(id: u64, side: u32) -> Arc<SharpPicture> {
    picture(id, yuv([side, side], |_, _| id as u8))
}

fn sharp(pictures: &[(u32, Arc<SharpPicture>)], layers: u32, side: u32) -> RendererSnapshot {
    let layout = FrameLayout {
        size: [side, side],
        fill: paper_geom::FillMode::Fill,
        background: paper_geom::Background::default(),
        span: None,
    };
    RendererSnapshot {
        sharp: pictures.to_vec(),
        sharp_layers: layers,
        frame_layout: Some(layout),
        ..RendererSnapshot::default()
    }
}

fn layer_card(layer: u32) -> InstanceRaw {
    let mut card = opaque_card([0.0, 0.0, 0.0, 1.0]);
    card.misc[INSTANCE_FLAGS] = SHARP;
    card.quad_w[SHARP_LAYER] = layer as f32;
    card
}

const GROWTHS: u32 = 3;
const SMALL_SIDE: u32 = 64;
const NEUTRAL: u8 = 128;
const BAND: u32 = 16;
const CHART_SLACK: u8 = 3;
const CHART: [[u8; 3]; 8] = [
    [0, 0, 0],
    [255, 255, 255],
    [200, 100, 50],
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [128, 128, 128],
    [30, 160, 220],
];
const COLOURS: [Colour; 4] =
    [Colour::Bt601Limited, Colour::Bt601Full, Colour::Bt709Limited, Colour::Bt709Full];

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_samples_exact() {
    let (device, queue, mut pipeline) = gpu();
    let lit = |x: u32, y: u32| if (x + y).is_multiple_of(2) { u8::MAX } else { 0 };
    let checker = picture(1, yuv([SIDE, SIDE], lit));
    let blank = picture(2, yuv([SIDE, SIDE], |_, _| 0));
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, blank), (1, checker)], 2, SIDE));
    let pixels = render_card(&device, &queue, &pipeline, layer_card(1));
    let want: Vec<u8> = (0..SIDE * SIDE)
        .flat_map(|at| {
            let value = lit(at % SIDE, at / SIDE);
            [value, value, value, u8::MAX]
        })
        .collect();
    assert!(pixels == want, "one texel per pixel");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn small_content_fills() {
    let (device, queue, mut pipeline) = gpu();
    let half = yuv([SMALL_SIDE, SMALL_SIDE], |x, _| if x < SMALL_SIDE / 2 { u8::MAX } else { 0 });
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, picture(3, half))], 1, SIDE));
    let pixels = render_card(&device, &queue, &pipeline, layer_card(0));
    let row = (SIDE / 2 * SIDE) as usize * 4;
    let at = |x: u32| pixels[row + x as usize * 4];
    assert_eq!([at(SIDE / 4), at(SIDE * 3 / 4)], [u8::MAX, 0]);
    assert_eq!([at(0), at(SIDE - 1)], [u8::MAX, 0]);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_keeps_rgba() {
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 64];
    const DRAWN_BLUE: [u8; 4] = [0, 0, 64, 64];
    let (device, queue, mut pipeline) = gpu();
    let pixels = [RED, BLUE].repeat((SIDE * SIDE / 2) as usize).into_flattened();
    let rgba = Arc::new(SharpPicture::new(1, SharpStill::rgba([SIDE, SIDE], pixels), false));
    let yuv = opaque_picture(2, SIDE);
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, rgba), (1, yuv)], 3, SIDE));
    assert_eq!(pipeline.sharp_rgba.depth_or_array_layers(), 1);
    assert_eq!(pipeline.sharp_planes[0].depth_or_array_layers(), 1);
    let pixels = render_card(&device, &queue, &pipeline, layer_card(0));
    let expected = [RED, DRAWN_BLUE].repeat((SIDE * SIDE / 2) as usize).into_flattened();
    assert_eq!(pixels, expected);

    let opaque = RED.repeat((SIDE * SIDE) as usize);
    let second = Arc::new(SharpPicture::new(3, SharpStill::rgba([SIDE, SIDE], opaque), false));
    pipeline.sync_sharp(&device, &queue, &sharp(&[(2, second)], 3, SIDE));
    assert_eq!(pipeline.sharp_rgba.depth_or_array_layers(), 2);
    assert_eq!(render_card(&device, &queue, &pipeline, layer_card(0)), expected);
    let held = pipeline.sharp_rgba.clone();
    let replacement = opaque_picture(4, SIDE);
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, replacement)], 3, SIDE));
    assert_eq!(pipeline.sharp_rgba, held);
    assert_eq!(pipeline.slots[0], SlotRaw::yuv([SIDE, SIDE], Colour::Bt601Full, 1));
    let pixels = [RED, BLUE].repeat((SIDE * SIDE / 2) as usize).into_flattened();
    let reused = Arc::new(SharpPicture::new(5, SharpStill::rgba([SIDE, SIDE], pixels), false));
    pipeline.sync_sharp(&device, &queue, &sharp(&[(1, reused)], 3, SIDE));
    assert_eq!(pipeline.sharp_rgba, held);
    assert_eq!(pipeline.slots[1], SlotRaw::rgba([SIDE, SIDE], 0));
    assert_eq!(render_card(&device, &queue, &pipeline, layer_card(1)), expected);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn chart_matches_reference() {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8UnormSrgb);
    for (id, colour) in COLOURS.into_iter().enumerate() {
        let coded = CHART.map(|rgb| colour.yuv(rgb));
        let band = |x: u32| coded[(x / BAND) as usize % CHART.len()];
        let mut planes: Vec<u8> = (0..SIDE * SIDE).map(|at| band(at % SIDE)[0]).collect();
        planes.extend((0..HALF * HALF).flat_map(|at| {
            let [_, u, v] = band(at % HALF * 2);
            [u, v]
        }));
        let still = Yuv { size: [SIDE, SIDE], colour, planes: Arc::new(planes) };
        pipeline.sync_sharp(&device, &queue, &sharp(&[(0, picture(id as u64, still))], 1, SIDE));
        let pixels = render_card(&device, &queue, &pipeline, layer_card(0));
        let row = (SIDE / 2 * SIDE) as usize * 4;
        for (at, want) in CHART.iter().enumerate() {
            let x = at as u32 * BAND + BAND / 2;
            let got = &pixels[row + x as usize * 4..][..3];
            let worst = got.iter().zip(want).map(|(got, want)| got.abs_diff(*want)).max();
            assert!(worst <= Some(CHART_SLACK), "{colour:?} {want:?} {got:?}");
        }
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_session_recreates() {
    let (device, queue, mut pipeline) = gpu();
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, opaque_picture(0, SIDE))], 12, SIDE));
    assert_eq!(pipeline.sharp_planes[0].depth_or_array_layers(), 1);
    let held = pipeline.sharp_planes[0].clone();
    let next = u64::from(u8::MAX);
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, opaque_picture(next, SIDE))], 6, SIDE));
    assert_ne!(pipeline.sharp_planes[0], held);
    assert_eq!(pipeline.sharp_planes.each_ref().map(wgpu::Texture::depth_or_array_layers), [1, 1]);
    assert_eq!(pipeline.sharp_ids, [Some(next), None, None, None, None, None]);
    let pixels = render_card(&device, &queue, &pipeline, layer_card(0));
    assert_eq!(pixels[CENTRE], u8::MAX);
}

fn fill_near(queue: &wgpu::Queue, pipeline: &ScenePipeline) {
    if pipeline.near_format.is_compressed() {
        return;
    }
    let tile = vec![
        9u8;
        (crate::rendering::scene::atlas::NEAR_W * crate::rendering::scene::atlas::NEAR_H * 4)
            as usize
    ];
    for layer in 0..pipeline.near_layers {
        super::textures::upload_near_rgba(
            queue,
            &pipeline.near_tex,
            layer,
            crate::rendering::scene::atlas::NEAR_W,
            crate::rendering::scene::atlas::NEAR_H,
            &tile,
        );
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn atlases_grow_clean() {
    let (device, queue, mut pipeline) = own_gpu(wgpu::TextureFormat::Rgba8Unorm);
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let chunk = pipeline.near_grow_chunk;
    for _ in 0..GROWTHS {
        fill_near(&queue, &pipeline);
        pipeline.recreate_near(&device, &queue, pipeline.near_layers + chunk);
    }
    let far = pipeline.far_layers;
    let tile = vec![9u8; (ROW_BYTES * SIDE) as usize];
    super::textures::upload_near_rgba(&queue, &pipeline.far_tex, far - 1, SIDE, SIDE, &tile);
    pipeline.recreate_far(&device, &queue, far + 1);
    let kept = wgpu::TexelCopyTextureInfo {
        origin: wgpu::Origin3d { x: 0, y: 0, z: far - 1 },
        ..pipeline.far_tex.as_image_copy()
    };
    let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    assert_eq!(read_back(&device, &queue, encoder, kept), tile);
    pipeline.sync_sharp(&device, &queue, &sharp(&[(0, opaque_picture(1, SIDE))], 1, SIDE));
    let pair = [(0, opaque_picture(1, SIDE)), (2, opaque_picture(3, SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&pair, 3, SIDE));
    let small = [(0, opaque_picture(2, SMALL_SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&small, 1, SMALL_SIDE));
    pipeline.sync_sharp(&device, &queue, &sharp(&[], 0, SIDE));
    render_card(&device, &queue, &pipeline, opaque_card([1.0; 4]));
    let scope = block_on(device.pop_error_scope());
    assert!(scope.is_none(), "validation {scope:?}");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn stand_in_keeps_flat() {
    let (device, queue, pipeline) = gpu();
    fill_near(&queue, &pipeline);
    let mut card = opaque_card([0.0, 0.0, 0.0, 1.0]);
    card.misc[0] = NEAR;
    let plain = render_card(&device, &queue, &pipeline, card);
    card.misc[INSTANCE_FLAGS] |= STAND_IN;
    card.flip[BLUR] = crate::frontend::scene::lighthouse::SHARPEN.stand_in;
    assert_eq!(render_card(&device, &queue, &pipeline, card), plain);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_pool_fixed() {
    let (device, queue, mut pipeline) = gpu();
    let first = opaque_picture(u64::from(u8::MAX), SIDE);
    let initial = [(0, first.clone()), (1, opaque_picture(1, SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&initial, 2, SIDE));
    assert!(first.planes().is_empty());
    assert_eq!(pipeline.sharp_planes[0].depth_or_array_layers(), 2);
    let held = pipeline.sharp_planes[0].clone();
    let both = [(0, first), (1, opaque_picture(0, SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&both, 2, SIDE));
    assert_eq!(pipeline.sharp_planes[0], held);
    assert_eq!(pipeline.sharp_ids, [Some(u64::from(u8::MAX)), Some(0)]);
    for (layer, value) in [(0, u8::MAX), (1, 0)] {
        let pixels = render_card(&device, &queue, &pipeline, layer_card(layer));
        assert_eq!(pixels[CENTRE], value, "layer {layer}");
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn sharp_resize_clean() {
    let (device, queue, mut pipeline) = gpu();
    let old = [(0, opaque_picture(5, SIDE)), (1, opaque_picture(6, SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&old, 2, SIDE));
    assert_eq!(pipeline.sharp_ids, [Some(5), Some(6)]);
    let new = u64::from(u8::MAX);
    let small = [(0, opaque_picture(new, SMALL_SIDE))];
    pipeline.sync_sharp(&device, &queue, &sharp(&small, 2, SMALL_SIDE));
    assert_eq!(pipeline.sharp_ids, [Some(new), None]);
    assert_eq!(pipeline.sharp_size(), [SMALL_SIDE, SMALL_SIDE]);
    let pixels = render_card(&device, &queue, &pipeline, layer_card(0));
    assert_eq!(pixels[CENTRE], u8::MAX);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn failed_upload_kept() {
    let (device, queue, mut pipeline) = gpu();
    let big = opaque_picture(7, SIDE * 2);
    let pictures = [(0, opaque_picture(6, SIDE)), (1, big.clone())];
    pipeline.sync_sharp(&device, &queue, &sharp(&pictures, 2, SIDE));
    assert_eq!(pipeline.sharp_ids, [Some(6), None]);
    assert!(!big.planes().is_empty());
}

pub(super) struct Ramp {
    pub(super) luma: Vec<u8>,
    pub(super) chroma: Vec<u8>,
}

pub(super) const HALF: u32 = SIDE / 2;

impl Planes for Ramp {
    fn size(&self) -> [u32; 2] {
        [SIDE, SIDE]
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Memory {
            luma: Plane { bytes: &self.luma, stride: SIDE },
            chroma: Plane { bytes: &self.chroma, stride: SIDE },
        }
    }

    fn colour(&self) -> Colour {
        Colour::Bt709Limited
    }
}

pub(super) fn ramp() -> Ramp {
    let luma =
        (0..SIDE * SIDE).map(|at| (16 + (at % SIDE * 7 + at / SIDE * 3) % 220) as u8).collect();
    let chroma = (0..HALF * HALF)
        .flat_map(|at| {
            let (x, y) = (at % HALF, at / HALF);
            [(16 + (x * 11 + y * 5) % 224) as u8, (16 + (x * 3 + y * 13) % 224) as u8]
        })
        .collect();
    Ramp { luma, chroma }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn frame_fills_slot() {
    let (device, queue, mut pipeline) = gpu();
    let render = framed(Arc::new(ramp()));
    pipeline.sync_sharp(&device, &queue, &render);
    assert_eq!(pipeline.sharp_ids, [Some(9)]);
    assert_eq!(pipeline.slots[0], SlotRaw::yuv([SIDE, SIDE], Colour::Bt709Limited, 0));
    assert!(worst_error(&device, &queue, &pipeline) <= 1);
}

pub(super) fn framed(planes: Arc<dyn Planes>) -> RendererSnapshot {
    let layout = FrameLayout {
        size: [SIDE, SIDE],
        fill: paper_geom::FillMode::Fill,
        background: paper_geom::Background::default(),
        span: None,
    };
    let frame = FramePicture::new(9, planes, 1.0);
    RendererSnapshot {
        frames: vec![(0, Arc::new(frame))],
        frame_layout: Some(layout),
        sharp_layers: 1,
        ..RendererSnapshot::default()
    }
}

pub(super) fn slot_planes(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
) -> Vec<u8> {
    let read = |texture| {
        let encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        read_texture(device, queue, encoder, texture)
    };
    let [luma, chroma] = &pipeline.sharp_planes;
    [read(luma), read(chroma)].concat()
}

pub(super) fn worst_error(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
) -> u8 {
    let reference = ramp();
    let want = [reference.luma, reference.chroma].concat();
    let got = slot_planes(device, queue, pipeline);
    got.iter().zip(&want).map(|(got, want)| got.abs_diff(*want)).max().unwrap_or(u8::MAX)
}
