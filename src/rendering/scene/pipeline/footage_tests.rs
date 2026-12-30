use std::sync::Arc;
use std::time::Duration;

use paper_geom::{Background, FillMode};

use super::super::atlas;
use super::edge_tests::{SIDE, decoded, encoded, gpu_for};
use super::footage_resources::{CARD, OUTGOING, PLAYING};
use super::frame_resources::{Drawn, FRAME_VIEW, FramePass, PlaneTextures, Target};
use super::geometry::UNFRAMED_RECT;
use super::model::{Globals, ScenePipeline};
use crate::contracts::rendering::{
    Canvas, Colour, DeviceFrame, FOOTAGE, FrameLayout, FramePicture, INSTANCE_FLAGS, ImageState,
    InstanceRaw, LiveFrame, Pixels, Plane, Planes, RendererSnapshot, SHARP, SHARP_LAYER,
    SharedFeed, Wrapped,
};

pub(super) const SURFACE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const PREVIEW: u32 = 3;
pub(super) const TOKEN: u64 = 7;
const CARD_SIZE: [u32; 2] = [atlas::NEAR_W, atlas::NEAR_H];
const SMALL_CARD: [u32; 2] = [160, 90];
const WIDE: [u32; 2] = [1920, 1080];
pub(super) const LAYER: [u32; 2] = [SIDE, SIDE];
const LUMA_SLACK: f32 = 48.0;
const CHROMA_SLACK: f32 = 48.0;
const STRIPE: u32 = 5;
const LIT: u32 = 2;
const DARK_LUMA: u8 = 16;
const BRIGHT_LUMA: u8 = 235;
const NEUTRAL: u8 = 128;
const MUTED_LUMA: u32 = 60;
const MUTED_SPAN: u32 = 120;
const MUTED_CHROMA: u32 = 24;
const SEAM: [f32; 3] = [1.0, 1.0 / 9.0, 2.0 / 9.0];
const SEAM_WORST: u8 = 4;
const SEAM_MEAN: f32 = 0.75;
pub(super) const REACH: u32 = 4;
const BLUE: Background = Background { color: [20, 40, 200], blur: false };
pub(super) const BLURRED: Background = Background { color: [0; 3], blur: true };

pub(super) struct Pattern {
    size: [u32; 2],
    luma: Vec<u8>,
    chroma: Vec<u8>,
}

impl Planes for Pattern {
    fn size(&self) -> [u32; 2] {
        self.size
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Memory {
            luma: Plane { bytes: &self.luma, stride: self.size[0] },
            chroma: Plane { bytes: &self.chroma, stride: self.size[0].div_ceil(2) * 2 },
        }
    }

    fn colour(&self) -> Colour {
        Colour::Bt709Limited
    }
}

struct Foreign(Colour);

impl Planes for Foreign {
    fn size(&self) -> [u32; 2] {
        CARD_SIZE
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Device(self)
    }

    fn colour(&self) -> Colour {
        self.0
    }
}

impl DeviceFrame for Foreign {
    fn wrap(&self) -> &Wrapped {
        &()
    }

    fn submit(&self, draw: &mut dyn FnMut(ImageState) -> Option<ImageState>) {
        let _ = draw;
    }
}

pub(super) fn pattern([width, height]: [u32; 2], seed: u32) -> Pattern {
    let luma = (0..width * height)
        .map(|at| (16 + (at % width * 7 + at / width * 3 + seed) % 220) as u8)
        .collect();
    let half = [width.div_ceil(2), height.div_ceil(2)];
    let chroma = (0..half[0] * half[1])
        .flat_map(|at| {
            let (x, y) = (at % half[0], at / half[0]);
            [(16 + (x * 11 + y * 5 + seed) % 224) as u8, (16 + (x * 3 + y * 13) % 224) as u8]
        })
        .collect();
    Pattern { size: [width, height], luma, chroma }
}

fn muted([width, height]: [u32; 2], seed: u32) -> Pattern {
    let luma = (0..width * height)
        .map(|at| (MUTED_LUMA + (at % width * 3 + at / width + seed) % MUTED_SPAN) as u8)
        .collect();
    let half = [width.div_ceil(2), height.div_ceil(2)];
    let shade = |value: u32| (u32::from(NEUTRAL) - MUTED_CHROMA / 2 + value % MUTED_CHROMA) as u8;
    let chroma = (0..half[0] * half[1])
        .flat_map(|at| [shade(at % half[0] + seed), shade(at / half[0] * 3 + seed)])
        .collect();
    Pattern { size: [width, height], luma, chroma }
}

fn stripes([width, height]: [u32; 2]) -> Pattern {
    let lit = |x: u32| if x % STRIPE < LIT { BRIGHT_LUMA } else { DARK_LUMA };
    let luma = (0..width * height).map(|at| lit(at % width)).collect();
    let chroma = vec![NEUTRAL; (width.div_ceil(2) * height.div_ceil(2) * 2) as usize];
    Pattern { size: [width, height], luma, chroma }
}

pub(super) fn read_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mut encoder: wgpu::CommandEncoder,
    texture: &wgpu::Texture,
) -> Vec<u8> {
    let (width, height) = (texture.width(), texture.height());
    let texel = texture.format().block_copy_size(None).expect("plain format");
    let row = (width * texel).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    readback.map_async(wgpu::MapMode::Read, .., |mapped| mapped.expect("map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("gpu poll");
    let mapped = readback.get_mapped_range(..);
    let tight = mapped
        .chunks_exact(row as usize)
        .flat_map(|line| &line[..(width * texel) as usize])
        .copied()
        .collect();
    drop(mapped);
    readback.unmap();
    tight
}

pub(super) fn draw_scene(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
    instance: InstanceRaw,
    [width, height]: [u32; 2],
    still: f32,
) -> Vec<u8> {
    let globals = Globals {
        resolution: [width as f32, height as f32],
        time: 0.0,
        vis: 1.0,
        clip: [0.0; 4],
        encoding: [f32::from(u8::from(pipeline.format.is_srgb())), 0.0, 0.0, 0.0],
        still: [still, 0.0, 0.0, 0.0],
        blur_copies: [0; 4],
    };
    queue.write_buffer(&pipeline.globals, 0, bytemuck::bytes_of(&globals));
    queue.write_buffer(&pipeline.instances, 0, bytemuck::bytes_of(&instance));
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: pipeline.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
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
    read_texture(device, queue, encoder, &texture)
}

pub(super) fn card(mode: u32, [width, height]: [u32; 2]) -> InstanceRaw {
    let [x, y] = [width as f32 * 0.5, height as f32 * 0.5];
    InstanceRaw {
        rect: [x, y, x, y],
        fill: [0.0, 0.0, 0.0, 1.0],
        params: [0.0, 0.0, 1.0, 1.0],
        misc: [mode, 0, 0, UNFRAMED_RECT],
        ..Default::default()
    }
}

fn canvas(mode: u32, size: [u32; 2]) -> InstanceRaw {
    let shown = REACH as f32;
    InstanceRaw { crop: [0.0, 0.0, shown, shown], ..card(mode, size.map(|side| side * REACH)) }
}

fn sharp_card() -> InstanceRaw {
    let mut instance = card(0, LAYER);
    instance.misc[INSTANCE_FLAGS] = SHARP;
    instance.quad_w[SHARP_LAYER] = 0.0;
    instance
}

pub(super) type Sequence = [(Arc<dyn Planes>, f32)];

pub(super) fn old_card(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frames: &Sequence,
    size: [u32; 2],
) -> Vec<u8> {
    let [width, height] = CARD_SIZE;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SURFACE,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[FRAME_VIEW],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(FRAME_VIEW),
        ..Default::default()
    });
    let mut pass = FramePass::new(device);
    for (planes, blend) in frames {
        let drawn = Drawn { planes: planes.as_ref(), layout: &CARD, blend: *blend };
        pass.draw(device, queue, &drawn, &Target::Rgba(&view));
    }
    let mut pipeline = scene(device, queue);
    pipeline.preview_tex = texture;
    pipeline.rebind(device);
    draw_scene(device, queue, &pipeline, canvas(PREVIEW, size), size, 0.0)
}

pub(super) fn new_card(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frames: &Sequence,
    size: [u32; 2],
) -> Vec<u8> {
    let mut pipeline = scene(device, queue);
    let feed = SharedFeed::default();
    for (planes, blend) in frames {
        let frame = LiveFrame {
            token: TOKEN,
            planes: Arc::clone(planes),
            blend: *blend,
            at: Duration::ZERO,
        };
        feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
        pipeline.sync_feed(device, queue, &feed, &RendererSnapshot::default());
    }
    draw_scene(device, queue, &pipeline, canvas(FOOTAGE, size), size, 0.0)
}

fn snapshot(planes: Arc<dyn Planes>, layout: FrameLayout) -> RendererSnapshot {
    RendererSnapshot {
        frames: vec![(0, Arc::new(FramePicture::new(1, planes, 1.0)))],
        frame_layout: Some(layout),
        sharp_layers: 1,
        playing: true,
        ..RendererSnapshot::default()
    }
}

pub(super) fn old_layer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    planes: Arc<dyn Planes>,
    layout: FrameLayout,
) -> Vec<u8> {
    let mut pipeline = scene(device, queue);
    pipeline.sync_sharp(device, queue, &snapshot(planes, layout));
    draw_scene(device, queue, &pipeline, sharp_card(), LAYER, 0.0)
}

pub(super) fn new_layer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    planes: Arc<dyn Planes>,
    layout: FrameLayout,
) -> [Vec<u8>; 2] {
    let mut pipeline = scene(device, queue);
    let render = snapshot(Arc::new(pattern(LAYER, 1)), layout);
    pipeline.sync_sharp(device, queue, &render);
    let feed = SharedFeed::default();
    let frame = LiveFrame { token: TOKEN, planes, blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Layer(0)).frame = Some(frame);
    pipeline.sync_feed(device, queue, &feed, &render);
    assert_eq!(pipeline.live, Some(0), "live slot");
    let live = draw_scene(device, queue, &pipeline, sharp_card(), LAYER, 0.0);
    feed.lock().expect("feed").stop(|_| false);
    pipeline.sync_feed(device, queue, &feed, &render);
    assert_eq!(pipeline.live, None, "live ended");
    let baked = draw_scene(device, queue, &pipeline, sharp_card(), LAYER, 0.0);
    [live, baked]
}

pub(super) fn worst(left: &[u8], right: &[u8]) -> u8 {
    assert_eq!(left.len(), right.len(), "same size");
    left.iter().zip(right).map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(0)
}

fn mean(left: &[u8], right: &[u8]) -> f32 {
    let total: u32 =
        left.iter().zip(right).map(|(left, right)| u32::from(left.abs_diff(*right))).sum();
    total as f32 / left.len() as f32
}

pub(super) fn layout(size: [u32; 2], fill: FillMode, background: Background) -> FrameLayout {
    FrameLayout { size, fill, background, span: None }
}

pub(super) fn scene(device: &wgpu::Device, queue: &wgpu::Queue) -> ScenePipeline {
    super::cards_tests::compiled(device, queue, SURFACE)
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn card_matches_intermediate() {
    let (device, queue, _) = gpu_for(SURFACE);
    for size in [[SIDE, SIDE], CARD_SIZE, [SIDE * 2, SIDE]] {
        let frames: Vec<(Arc<dyn Planes>, f32)> = vec![(Arc::new(pattern(size, 0)), 1.0)];
        let old = old_card(&device, &queue, &frames, CARD_SIZE);
        let new = new_card(&device, &queue, &frames, CARD_SIZE);
        let error = worst(&old, &new);
        eprintln!("card {size:?}: worst {error}");
        assert!(error <= 1, "{size:?} {error}");
    }
}

const CHROMA_BLOCK: usize = 2;
const PIXEL: usize = 4;

fn coded(rgba: &[u8]) -> Vec<[f32; 3]> {
    let colour = Colour::Bt709Limited;
    let pixel = |bytes: &[u8]| colour.yuv([bytes[0], bytes[1], bytes[2]]).map(f32::from);
    rgba.chunks_exact(PIXEL).map(pixel).collect()
}

fn luma_gap(left: &[u8], right: &[u8]) -> f32 {
    let pairs = coded(left).into_iter().zip(coded(right));
    pairs.map(|(left, right)| (left[0] - right[0]).abs()).fold(0.0, f32::max)
}

fn blocks(rgba: &[u8], side: usize) -> Vec<[f32; 2]> {
    let (coded, cells) = (coded(rgba), side / CHROMA_BLOCK);
    let taps = (CHROMA_BLOCK * CHROMA_BLOCK) as f32;
    (0..cells * cells)
        .map(|cell| {
            let (x, y) = (cell % cells * CHROMA_BLOCK, cell / cells * CHROMA_BLOCK);
            let mut sum = [0.0; 2];
            for at in
                (0..CHROMA_BLOCK).flat_map(|dy| (0..CHROMA_BLOCK).map(move |dx| (x + dx, y + dy)))
            {
                let [_, blue, red] = coded[at.1 * side + at.0];
                sum = [sum[0] + blue, sum[1] + red];
            }
            sum.map(|total| total / taps)
        })
        .collect()
}

fn chroma_gap(left: &[u8], right: &[u8]) -> f32 {
    let side = SIDE as usize;
    let pairs = blocks(left, side).into_iter().zip(blocks(right, side));
    pairs
        .flat_map(|(left, right)| [0, 1].map(|at| (left[at] - right[at]).abs()))
        .fold(0.0, f32::max)
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn layer_matches_intermediate() {
    let (device, queue, _) = gpu_for(SURFACE);
    let cases = [
        ([SIDE, SIDE], FillMode::Fill, Background::default()),
        ([SIDE, SIDE / 2], FillMode::Fit, BLUE),
        ([SIDE, SIDE / 2], FillMode::Fit, BLURRED),
        ([SIDE / 2, SIDE], FillMode::Fit, BLURRED),
        ([SIDE / 4, SIDE / 4], FillMode::Tile, Background::default()),
        ([SIDE * 2, SIDE * 2], FillMode::Fill, Background::default()),
    ];
    for (size, fill, background) in cases {
        let frame = layout(LAYER, fill, background);
        let old = old_layer(&device, &queue, Arc::new(pattern(size, 0)), frame);
        let [live, baked] = new_layer(&device, &queue, Arc::new(pattern(size, 0)), frame);
        assert_eq!(worst(&old, &baked), 0, "{size:?} {fill:?} baked");
        let exact = size == LAYER;
        let (luma, chroma) = (luma_gap(&old, &live), chroma_gap(&old, &live));
        eprintln!(
            "layer {size:?} {fill:?} blur {} live: luma {luma} chroma {chroma}",
            background.blur
        );
        let (luma_limit, chroma_limit) =
            if exact { (0.0, 0.0) } else { (LUMA_SLACK, CHROMA_SLACK) };
        assert!(luma <= luma_limit && chroma <= chroma_limit, "{size:?} {fill:?} {luma} {chroma}");
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn still_under_live() {
    let (device, queue, _) = gpu_for(SURFACE);
    let frame = layout(LAYER, FillMode::Fill, Background::default());
    let still = old_layer(&device, &queue, Arc::new(pattern(LAYER, 1)), frame);
    let live = old_layer(&device, &queue, Arc::new(pattern(LAYER, 0)), frame);
    let mut pipeline = scene(&device, &queue);
    let render = snapshot(Arc::new(pattern(LAYER, 1)), frame);
    pipeline.sync_sharp(&device, &queue, &render);
    let feed = SharedFeed::default();
    let planes = Arc::new(pattern(LAYER, 0));
    let first = LiveFrame { token: TOKEN, planes, blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Layer(0)).frame = Some(first);
    pipeline.sync_feed(&device, &queue, &feed, &render);
    assert_eq!(pipeline.live, Some(0), "live slot");
    let under = draw_scene(&device, &queue, &pipeline, sharp_card(), LAYER, 1.0);
    let over = draw_scene(&device, &queue, &pipeline, sharp_card(), LAYER, 0.0);
    assert!(worst(&still, &under) <= 1 && worst(&live, &over) <= 1);
    assert!(worst(&under, &over) > 1, "patterns differ");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn side_bakes_into_layer() {
    let (device, queue, _) = gpu_for(SURFACE);
    let frame = layout(LAYER, FillMode::Fit, BLUE);
    let old = old_layer(&device, &queue, Arc::new(pattern([SIDE, SIDE / 2], 0)), frame);
    let mut pipeline = scene(&device, &queue);
    let render = snapshot(Arc::new(pattern(LAYER, 1)), frame);
    pipeline.sync_sharp(&device, &queue, &render);
    let feed = SharedFeed::default();
    let planes = Arc::new(pattern([SIDE, SIDE / 2], 0));
    let live = LiveFrame { token: TOKEN, planes, blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Bake(0)).frame = Some(live);
    pipeline.sync_feed(&device, &queue, &feed, &render);
    assert_eq!(pipeline.live, None, "no live slot");
    assert!(feed.lock().expect("feed").shown(TOKEN).is_some(), "side shown");
    let baked = draw_scene(&device, &queue, &pipeline, sharp_card(), LAYER, 0.0);
    assert_eq!(worst(&old, &baked), 0);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn seam_matches_intermediate() {
    let (device, queue, _) = gpu_for(SURFACE);
    let frames: Vec<(Arc<dyn Planes>, f32)> = SEAM
        .iter()
        .zip(0..)
        .map(|(blend, seed)| (Arc::new(muted(CARD_SIZE, seed * 40)) as Arc<dyn Planes>, *blend))
        .collect();
    let old = old_card(&device, &queue, &frames, CARD_SIZE);
    let new = new_card(&device, &queue, &frames, CARD_SIZE);
    let (error, drift) = (worst(&old, &new), mean(&old, &new));
    eprintln!("seam: worst {error} mean {drift:.3}");
    assert!(error <= SEAM_WORST && drift <= SEAM_MEAN, "{error} {drift}");
}

fn level(luma: f32) -> f32 {
    ((luma / f32::from(u8::MAX) - 16.0 / 255.0) * (255.0 / 219.0)).clamp(0.0, 1.0)
}

fn rows(columns: &[u8], height: u32) -> Vec<u8> {
    (0..height)
        .flat_map(|_| columns.iter().flat_map(|level| [*level, *level, *level, u8::MAX]))
        .collect()
}

fn byte(value: f32) -> u8 {
    (value * f32::from(u8::MAX)).round() as u8
}

fn box_reference(source: &Pattern, [width, height]: [u32; 2]) -> Vec<u8> {
    let span = source.size[0] / width;
    let column = |x: u32| {
        let sum: u32 =
            (x * span..(x + 1) * span).map(|at| u32::from(source.luma[at as usize])).sum();
        byte(level(sum as f32 / span as f32))
    };
    rows(&(0..width).map(column).collect::<Vec<_>>(), height)
}

fn linear_tap(values: &[f32], at: f32) -> f32 {
    let low = (at - 0.5).floor();
    let weight = at - 0.5 - low;
    let pick = |index: f32| values[index.clamp(0.0, (values.len() - 1) as f32) as usize];
    pick(low) * (1.0 - weight) + pick(low + 1.0) * weight
}

fn single_tap_card(source: &Pattern, [width, height]: [u32; 2]) -> Vec<u8> {
    let luma: Vec<f32> =
        source.luma[..source.size[0] as usize].iter().map(|&value| f32::from(value)).collect();
    let canvas = CARD_SIZE[0];
    let down = source.size[0] as f32 / canvas as f32;
    let stored: Vec<f32> = (0..canvas)
        .map(|at| {
            let quantized = byte(level(linear_tap(&luma, (at as f32 + 0.5) * down)));
            decoded(f32::from(quantized) / f32::from(u8::MAX))
        })
        .collect();
    let shrink = canvas as f32 / width as f32;
    let column = |x: u32| byte(encoded(linear_tap(&stored, (x as f32 + 0.5) * shrink)));
    rows(&(0..width).map(column).collect::<Vec<_>>(), height)
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn minified_card_filtered() {
    let (device, queue, _) = gpu_for(SURFACE);
    let source = Arc::new(stripes(WIDE));
    let reference = box_reference(&source, SMALL_CARD);
    let old = single_tap_card(&source, SMALL_CARD);
    let frames: Vec<(Arc<dyn Planes>, f32)> = vec![(source, 1.0)];
    let new = new_card(&device, &queue, &frames, SMALL_CARD);
    let mean = |pixels: &[u8]| {
        let total: u32 =
            pixels.iter().zip(&reference).map(|(got, want)| u32::from(got.abs_diff(*want))).sum();
        total as f32 / pixels.len() as f32
    };
    let (old_worst, new_worst) = (worst(&old, &reference), worst(&new, &reference));
    eprintln!(
        "minified {WIDE:?} -> {SMALL_CARD:?}: old worst {old_worst} mean {:.2}, new worst {new_worst} mean {:.2}",
        mean(&old),
        mean(&new)
    );
    assert!(new_worst <= 2, "filtered {new_worst}");
    assert!(old_worst > new_worst, "old {old_worst}");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn planes_copy_exact() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let source = Arc::new(pattern([SIDE, SIDE / 2], 3));
    let feed = SharedFeed::default();
    let frame = LiveFrame { token: TOKEN, planes: source.clone(), blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let held = pipeline.showing[PLAYING].as_ref().expect("playing canvas");
    let read = |texture| {
        let encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        read_texture(&device, &queue, encoder, texture)
    };
    assert!(read(&held.planes.luma) == source.luma, "luma bytes");
    assert!(read(&held.planes.chroma) == source.chroma, "chroma bytes");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn drawn_frame_shown() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let at = Duration::from_millis(6_120);
    let card = LiveFrame { token: TOKEN, planes: Arc::new(pattern(CARD_SIZE, 0)), blend: 1.0, at };
    let layer = LiveFrame { token: TOKEN + 1, planes: Arc::new(pattern(LAYER, 0)), blend: 1.0, at };
    {
        let mut shared = feed.lock().expect("feed");
        shared.route(TOKEN, Canvas::Card).frame = Some(card);
        shared.route(TOKEN + 1, Canvas::Layer(0)).frame = Some(layer);
    }
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let shared = feed.lock().expect("feed");
    let shown = shared.shown(TOKEN).expect("card shown");
    assert_eq!(shown.start_ms, 6_120);
    assert!(shown.anchor_ms.is_some_and(|anchor| anchor <= paper_control::monotonic_ms()));
    assert_eq!(shared.shown(TOKEN + 1), None, "no layer layout");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn freeze_keeps_outgoing() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let first = LiveFrame {
        token: TOKEN,
        planes: Arc::new(pattern(CARD_SIZE, 0)),
        blend: 1.0,
        at: Duration::ZERO,
    };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(first);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let before = draw_scene(&device, &queue, &pipeline, card(FOOTAGE, CARD_SIZE), CARD_SIZE, 0.0);
    pipeline.freeze_outgoing(&device, &queue);
    let next = LiveFrame {
        token: TOKEN,
        planes: Arc::new(pattern(CARD_SIZE, 90)),
        blend: 1.0,
        at: Duration::ZERO,
    };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(next);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let held = pipeline.showing[OUTGOING].as_ref().expect("outgoing canvas");
    let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let frozen = read_texture(&device, &queue, encoder, &held.planes.luma);
    assert!(frozen == pattern(CARD_SIZE, 0).luma, "frozen luma");
    let after = draw_scene(&device, &queue, &pipeline, card(FOOTAGE, CARD_SIZE), CARD_SIZE, 0.0);
    assert!(worst(&before, &after) > 0, "playing moved on");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn freeze_reuses_planes() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let read = |planes: &PlaneTextures| {
        [&planes.luma, &planes.chroma].map(|texture| {
            let encoder =
                device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            read_texture(&device, &queue, encoder, texture)
        })
    };
    show_frame(&device, &queue, &mut pipeline, &feed, Arc::new(pattern(CARD_SIZE, 0)), 1.0);
    pipeline.freeze_outgoing(&device, &queue);
    show_frame(&device, &queue, &mut pipeline, &feed, Arc::new(pattern(WIDE, 0)), 1.0);
    let held: Vec<_> =
        pipeline.showing.iter().flatten().map(|held| held.planes.luma.clone()).collect();
    for (size, seed) in [(CARD_SIZE, 30), (WIDE, 60)] {
        let leaving = read(&pipeline.showing[PLAYING].as_ref().expect("playing canvas").planes);
        pipeline.freeze_outgoing(&device, &queue);
        let next = Arc::new(pattern(size, seed));
        let playing = show_frame(&device, &queue, &mut pipeline, &feed, next.clone(), SEAM[1]);
        let outgoing = pipeline.showing[OUTGOING].as_ref().expect("outgoing canvas");
        assert!(read(&outgoing.planes) == leaving, "outgoing kept");
        assert!(held.contains(&playing), "planes reused");
        assert!(pipeline.spare.is_empty(), "two sets held");
        let encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        assert!(read_texture(&device, &queue, encoder, &playing) == next.luma, "no stale frame");
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn spare_reuses_planes() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let kept = RendererSnapshot { keep_planes: true, ..RendererSnapshot::default() };
    let first =
        show_frame(&device, &queue, &mut pipeline, &feed, Arc::new(pattern(CARD_SIZE, 0)), 1.0);
    stop_feed(&device, &queue, &mut pipeline, &feed);
    pipeline.prune_footage(&device, &kept);
    assert!(pipeline.showing[PLAYING].is_none(), "canvas cleared");
    let next = Arc::new(pattern(CARD_SIZE, 90));
    let second = show_frame(&device, &queue, &mut pipeline, &feed, next.clone(), SEAM[1]);
    assert_eq!(second, first, "planes reused");
    let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    assert!(read_texture(&device, &queue, encoder, &second) == next.luma, "no stale frame");
    stop_feed(&device, &queue, &mut pipeline, &feed);
    pipeline.prune_footage(&device, &kept);
    pipeline.prune_footage(&device, &RendererSnapshot::default());
    assert!(pipeline.spare.is_empty(), "spare released");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn spare_stays_bounded() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let kept = RendererSnapshot { keep_planes: true, ..RendererSnapshot::default() };
    for size in [CARD_SIZE, SMALL_CARD, WIDE, LAYER] {
        show_frame(&device, &queue, &mut pipeline, &feed, Arc::new(pattern(size, 0)), 1.0);
        stop_feed(&device, &queue, &mut pipeline, &feed);
        pipeline.prune_footage(&device, &kept);
    }
    let sizes: Vec<[u32; 2]> = pipeline.spare.iter().map(|planes| planes.size).collect();
    assert_eq!(sizes, [LAYER, WIDE]);
}

fn stop_feed(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &mut ScenePipeline,
    feed: &SharedFeed,
) {
    feed.lock().expect("feed").stop(|_| false);
    pipeline.sync_feed(device, queue, feed, &RendererSnapshot::default());
}

fn show_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &mut ScenePipeline,
    feed: &SharedFeed,
    planes: Arc<Pattern>,
    blend: f32,
) -> wgpu::Texture {
    let frame = LiveFrame { token: TOKEN, planes, blend, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    pipeline.sync_feed(device, queue, feed, &RendererSnapshot::default());
    pipeline.showing[PLAYING].as_ref().expect("playing canvas").planes.luma.clone()
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn stale_snapshot_keeps_canvas() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let planes = Arc::new(pattern(CARD_SIZE, 0));
    let frames: Vec<(Arc<dyn Planes>, f32)> = vec![(planes.clone(), 1.0)];
    let want = new_card(&device, &queue, &frames, CARD_SIZE);
    let feed = SharedFeed::default();
    let frame = LiveFrame { token: TOKEN, planes, blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    let stale = RendererSnapshot::default();
    pipeline.sync_feed(&device, &queue, &feed, &stale);
    pipeline.prune_footage(&device, &stale);
    let got = draw_scene(&device, &queue, &pipeline, canvas(FOOTAGE, CARD_SIZE), CARD_SIZE, 0.0);
    assert!(worst(&want, &got) <= 1, "canvas dropped");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn undrawn_frame_hidden() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let frame = LiveFrame {
        token: TOKEN,
        planes: Arc::new(Foreign(Colour::Bt709Limited)),
        blend: 1.0,
        at: Duration::ZERO,
    };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    assert!(pipeline.showing[PLAYING].is_none(), "canvas installed");
    assert_eq!(feed.lock().expect("feed").shown(TOKEN), None);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn undrawn_layer_keeps_live() {
    let (device, queue, _) = gpu_for(SURFACE);
    let frame = layout(LAYER, FillMode::Fill, Background::default());
    let mut pipeline = scene(&device, &queue);
    let render = snapshot(Arc::new(pattern(LAYER, 1)), frame);
    pipeline.sync_sharp(&device, &queue, &render);
    let feed = SharedFeed::default();
    let live = LiveFrame {
        token: TOKEN,
        planes: Arc::new(pattern(LAYER, 0)),
        blend: 1.0,
        at: Duration::ZERO,
    };
    feed.lock().expect("feed").route(TOKEN, Canvas::Layer(0)).frame = Some(live);
    pipeline.sync_feed(&device, &queue, &feed, &render);
    assert_eq!(pipeline.live, Some(0), "live slot");
    let held = pipeline.sharp_ids.clone();
    let next = FramePicture::new(2, Arc::new(Foreign(Colour::Bt709Limited)), 1.0);
    let undrawn = RendererSnapshot { frames: vec![(0, Arc::new(next))], ..render };
    pipeline.sync_sharp(&device, &queue, &undrawn);
    assert_eq!(pipeline.sharp_ids, held, "slot marked held");
    assert_eq!(pipeline.live, Some(0), "live layer dropped");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn failed_draw_keeps_frame() {
    let (device, queue, mut pipeline) = gpu_for(SURFACE);
    let feed = SharedFeed::default();
    let canvas =
        show_frame(&device, &queue, &mut pipeline, &feed, Arc::new(pattern(CARD_SIZE, 0)), 1.0);
    let first = feed.lock().expect("feed").shown(TOKEN);
    assert!(first.is_some(), "first frame unshown");
    let foreign = Arc::new(Foreign(Colour::Bt709Full));
    let frame =
        LiveFrame { token: TOKEN, planes: foreign, blend: 0.5, at: Duration::from_millis(40) };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let held = pipeline.showing[PLAYING].as_ref().expect("canvas dropped");
    assert!(held.planes.luma == canvas, "canvas replaced");
    assert_eq!(held.layout, CARD);
    assert_eq!(held.colour, Colour::Bt709Limited);
    assert_eq!(feed.lock().expect("feed").shown(TOKEN), first, "failed draw acknowledged");
}
