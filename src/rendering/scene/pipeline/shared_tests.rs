use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ash::vk;
use wgpu::hal::api::Vulkan;

use super::cards_tests::compiled;
use super::edge_tests::{HALF, Ramp, SIDE, framed, ramp, slot_planes, worst_error};
use super::footage_resources::{CARD, PLAYING};
use super::footage_tests::{
    Sequence, new_card, new_layer, old_card, old_layer, read_texture, scene, worst,
};
use crate::contracts::rendering::{
    Canvas, Colour, DeviceFrame, FrameLayout, FramePicture, ImageState, LiveFrame, Pixels, Planes,
    RawImage, RendererSnapshot, SharedFeed, Wrapped, Wrapper,
};
use crate::infrastructure::footage::{Clip, Devices, Source};
use crate::rendering::video;

const PADDED: u32 = SIDE + 16;
const JUNK_LUMA: u8 = 235;
const JUNK_CHROMA: [u8; 2] = [16, 240];
const WAIT: Duration = Duration::from_secs(5);
const GATE_OPEN: u64 = 1;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const CLIP_FRAMES: usize = 12;
const CLIP_LENGTH: usize = CLIP_FRAMES * 2;
const WRAP_LENGTH: usize = 90;
const WRAP_ENCODER: [&str; 3] =
    ["libx264", "-x264-params", "log-level=error:bframes=2:b-pyramid=none:ref=3:weightp=0"];

static PICKER: Mutex<()> = Mutex::new(());
const CLIP_SIZE: [u32; 2] = [1920, 1080];
const CODECS: [(&str, [&str; 3]); 3] = [
    ("hevc", ["libx265", "-x265-params", "log-level=error"]),
    ("h264", ["libx264", "-x264-params", "log-level=error"]),
    ("vp9", ["libvpx-vp9", "-deadline", "realtime"]),
];
const EIGHT_BIT: &str = "yuv420p";
const TEN_BIT: &str = "yuv420p10le";
const SOFTWARE_CHROMA_STEP: u8 = 1;

struct Shared {
    wrap: Arc<Wrapped>,
    state: Mutex<ImageState>,
    decoder: Option<Decoder>,
}

struct Decoder {
    device: ash::Device,
    queue: vk::Queue,
    gate: vk::Semaphore,
}

impl Decoder {
    fn new(device: &wgpu::Device, open: bool) -> Self {
        let hal = unsafe { device.as_hal::<Vulkan>() }.expect("vulkan device");
        let raw = hal.raw_device().clone();
        let family = video::shared()
            .expect("shared device")
            .queues
            .iter()
            .find(|queue| queue.family != hal.queue_family_index())
            .expect("side queue")
            .family;
        let mut timeline =
            vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE);
        let info = vk::SemaphoreCreateInfo::default().push_next(&mut timeline);
        let gate = unsafe { raw.create_semaphore(&info, None) }.expect("gate");
        let queue = unsafe { raw.get_device_queue(family, 0) };
        let decoder = Self { device: raw, queue, gate };
        if open {
            decoder.release();
        }
        decoder
    }

    fn advance(&self, state: ImageState) -> ImageState {
        let next = state.value + 1;
        let waited = [self.gate, state.semaphore];
        let waits = [GATE_OPEN, state.value];
        let signals = [next];
        let stages = [vk::PipelineStageFlags::ALL_COMMANDS; 2];
        let semaphores = [state.semaphore];
        let mut values = vk::TimelineSemaphoreSubmitInfo::default()
            .wait_semaphore_values(&waits)
            .signal_semaphore_values(&signals);
        let submit = vk::SubmitInfo::default()
            .wait_semaphores(&waited)
            .wait_dst_stage_mask(&stages)
            .signal_semaphores(&semaphores)
            .push_next(&mut values);
        unsafe { self.device.queue_submit(self.queue, &[submit], vk::Fence::null()) }
            .expect("decode submit");
        ImageState { value: next, ..state }
    }

    fn release(&self) {
        let info = vk::SemaphoreSignalInfo::default().semaphore(self.gate).value(GATE_OPEN);
        unsafe { self.device.signal_semaphore(&info) }.expect("gate opens");
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { self.device.destroy_semaphore(self.gate, None) };
    }
}

impl Planes for Shared {
    fn size(&self) -> [u32; 2] {
        [SIDE, SIDE]
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Device(self)
    }

    fn colour(&self) -> Colour {
        Colour::Bt709Limited
    }
}

impl DeviceFrame for Shared {
    fn wrap(&self) -> &Wrapped {
        &*self.wrap
    }

    fn submit(&self, draw: &mut dyn FnMut(ImageState) -> Option<ImageState>) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(decoder) = &self.decoder {
            *state = decoder.advance(*state);
        }
        if let Some(next) = draw(*state) {
            *state = next;
        }
    }
}

struct Raw {
    device: ash::Device,
    image: vk::Image,
    memory: vk::DeviceMemory,
    staging: vk::Buffer,
    staged: vk::DeviceMemory,
    semaphore: vk::Semaphore,
    pool: vk::CommandPool,
}

impl Raw {
    fn new(device: &wgpu::Device) -> Self {
        let hal = unsafe { device.as_hal::<Vulkan>() }.expect("vulkan device");
        let raw = hal.raw_device().clone();
        let memory_types = unsafe {
            hal.shared_instance()
                .raw_instance()
                .get_physical_device_memory_properties(hal.raw_physical_device())
        };
        let pick = |bits: u32, want: vk::MemoryPropertyFlags| {
            (0..memory_types.memory_type_count)
                .find(|&kind| {
                    bits & (1 << kind) != 0
                        && memory_types.memory_types[kind as usize].property_flags.contains(want)
                })
                .expect("memory type")
        };
        let image_info = vk::ImageCreateInfo::default()
            .flags(vk::ImageCreateFlags::MUTABLE_FORMAT)
            .image_type(vk::ImageType::TYPE_2D)
            .format(vk::Format::G8_B8R8_2PLANE_420_UNORM)
            .extent(vk::Extent3D { width: SIDE, height: PADDED, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        let staged_size = u64::from(SIDE * PADDED * 3 / 2);
        let mut timeline =
            vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE);
        unsafe {
            let image = raw.create_image(&image_info, None).expect("image");
            let need = raw.get_image_memory_requirements(image);
            let kind = pick(need.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL);
            let info = vk::MemoryAllocateInfo::default()
                .allocation_size(need.size)
                .memory_type_index(kind);
            let memory = raw.allocate_memory(&info, None).expect("image memory");
            raw.bind_image_memory(image, memory, 0).expect("bind image");
            let buffer_info = vk::BufferCreateInfo::default()
                .size(staged_size)
                .usage(vk::BufferUsageFlags::TRANSFER_SRC);
            let staging = raw.create_buffer(&buffer_info, None).expect("staging");
            let need = raw.get_buffer_memory_requirements(staging);
            let host =
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
            let info = vk::MemoryAllocateInfo::default()
                .allocation_size(need.size)
                .memory_type_index(pick(need.memory_type_bits, host));
            let staged = raw.allocate_memory(&info, None).expect("staging memory");
            raw.bind_buffer_memory(staging, staged, 0).expect("bind staging");
            let semaphore = raw
                .create_semaphore(
                    &vk::SemaphoreCreateInfo::default().push_next(&mut timeline),
                    None,
                )
                .expect("semaphore");
            let pool_info =
                vk::CommandPoolCreateInfo::default().queue_family_index(hal.queue_family_index());
            let pool = raw.create_command_pool(&pool_info, None).expect("pool");
            Self { device: raw, image, memory, staging, staged, semaphore, pool }
        }
    }

    fn fill(&self, ramp: &Ramp) {
        let side = SIDE as usize;
        let staged = side * PADDED as usize * 3 / 2;
        let mut bytes = ramp.luma.clone();
        bytes.resize(side * PADDED as usize, JUNK_LUMA);
        bytes.extend_from_slice(&ramp.chroma);
        bytes.extend(JUNK_CHROMA.repeat((side * PADDED as usize / 2 - ramp.chroma.len()) / 2));
        assert_eq!(bytes.len(), staged, "staged planes");
        unsafe {
            let size = bytes.len() as u64;
            let mapped = self.device.map_memory(self.staged, 0, size, vk::MemoryMapFlags::empty());
            let mapped = mapped.expect("map staging").cast::<u8>();
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped, bytes.len());
            self.device.unmap_memory(self.staged);
        }
    }

    fn upload(&self, queue: &wgpu::Queue, state: ImageState) -> ImageState {
        let hal = unsafe { queue.as_hal::<Vulkan>() }.expect("vulkan queue");
        let region = |aspect, offset, [width, height]: [u32; 2]| vk::BufferImageCopy {
            buffer_offset: offset,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: aspect,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_extent: vk::Extent3D { width, height, depth: 1 },
            ..Default::default()
        };
        let regions = [
            region(vk::ImageAspectFlags::PLANE_0, 0, [SIDE, PADDED]),
            region(vk::ImageAspectFlags::PLANE_1, u64::from(SIDE * PADDED), [HALF, PADDED / 2]),
        ];
        let barrier = vk::ImageMemoryBarrier::default()
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .old_layout(state.layout)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                level_count: 1,
                layer_count: 1,
                ..Default::default()
            });
        let next = state.value + 1;
        unsafe {
            let info = vk::CommandBufferAllocateInfo::default()
                .command_pool(self.pool)
                .command_buffer_count(1);
            let commands = self.device.allocate_command_buffers(&info).expect("commands")[0];
            let begin = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            self.device.begin_command_buffer(commands, &begin).expect("begin");
            self.device.cmd_pipeline_barrier(
                commands,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
            self.device.cmd_copy_buffer_to_image(
                commands,
                self.staging,
                self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &regions,
            );
            self.device.end_command_buffer(commands).expect("end");
            let waits = [state.value];
            let signals = [next];
            let mut values = vk::TimelineSemaphoreSubmitInfo::default()
                .wait_semaphore_values(&waits)
                .signal_semaphore_values(&signals);
            let semaphores = [self.semaphore];
            let stages = [vk::PipelineStageFlags::ALL_COMMANDS];
            let buffers = [commands];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&semaphores)
                .wait_dst_stage_mask(&stages)
                .command_buffers(&buffers)
                .signal_semaphores(&semaphores)
                .push_next(&mut values);
            self.device.queue_submit(hal.as_raw(), &[submit], vk::Fence::null()).expect("submit");
        }
        ImageState {
            layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            access: vk::AccessFlags2::TRANSFER_WRITE,
            value: next,
            ..state
        }
    }

    fn settle(&self, value: u64) {
        let semaphores = [self.semaphore];
        let values = [value];
        let info = vk::SemaphoreWaitInfo::default().semaphores(&semaphores).values(&values);
        let limit = u64::try_from(WAIT.as_nanos()).expect("wait limit");
        unsafe { self.device.wait_semaphores(&info, limit) }.expect("semaphore settles");
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_semaphore(self.semaphore, None);
            self.device.destroy_buffer(self.staging, None);
            self.device.free_memory(self.staged, None);
            self.device.destroy_image(self.image, None);
            self.device.free_memory(self.memory, None);
        }
    }
}

fn picker_gpu() -> (MutexGuard<'static, ()>, wgpu::Device, wgpu::Queue, Arc<dyn Wrapper>) {
    let held = PICKER.lock().unwrap_or_else(PoisonError::into_inner);
    let adapter = crate::frontend::headless::adapter().expect("adapter");
    let (device, queue) =
        video::open(&adapter, &wgpu::DeviceDescriptor::default()).expect("picker device");
    let wrapper = Arc::clone(&video::shared().expect("shared device").wrapper);
    (held, device, queue, wrapper)
}

fn layer(device: &wgpu::Device, queue: &wgpu::Queue, planes: Arc<dyn Planes>) -> (Vec<u8>, u8) {
    let mut pipeline = compiled(device, queue, FORMAT);
    pipeline.sync_sharp(device, queue, &framed(planes));
    (slot_planes(device, queue, &pipeline), worst_error(device, queue, &pipeline))
}

fn shared_frame(
    queue: &wgpu::Queue,
    wrapper: &Arc<dyn Wrapper>,
    raw: &Raw,
    decoder: Option<Decoder>,
) -> (Arc<Shared>, Arc<Wrapped>, ImageState) {
    raw.fill(&ramp());
    let empty = ImageState {
        layout: vk::ImageLayout::UNDEFINED,
        access: vk::AccessFlags2::NONE,
        semaphore: raw.semaphore,
        value: 0,
    };
    let image = RawImage { image: raw.image, size: [SIDE, PADDED], state: empty };
    let (wrap, state) = wrapper.wrap(&image).expect("wrap");
    let wrap = Arc::<Wrapped>::from(wrap);
    let state = raw.upload(queue, state);
    let frame = Arc::new(Shared { wrap: Arc::clone(&wrap), state: Mutex::new(state), decoder });
    (frame, wrap, state)
}

fn settled(frame: Arc<Shared>, wrap: Arc<Wrapped>, wrapper: &Arc<dyn Wrapper>, raw: &Raw) {
    let last = *frame.state.lock().unwrap_or_else(PoisonError::into_inner);
    raw.settle(last.value);
    drop(frame);
    wrapper.release(vec![wrap]);
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn shared_direct_matches() {
    let (_held, device, queue, wrapper) = picker_gpu();
    let raw = Raw::new(&device);
    let (frame, wrap, _) = shared_frame(&queue, &wrapper, &raw, None);
    let shared: Arc<dyn Planes> = frame.clone();
    let copied: Arc<dyn Planes> = Arc::new(ramp());
    let mut pipeline = scene(&device, &queue);
    let feed = SharedFeed::default();
    let live = LiveFrame { token: 1, planes: shared.clone(), blend: 1.0, at: Duration::ZERO };
    feed.lock().unwrap_or_else(PoisonError::into_inner).route(1, Canvas::Card).frame = Some(live);
    pipeline.sync_feed(&device, &queue, &feed, &RendererSnapshot::default());
    let held = pipeline.showing[PLAYING].as_ref().expect("playing canvas");
    let read = |texture| {
        let encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        read_texture(&device, &queue, encoder, texture)
    };
    let reference = ramp();
    assert!(read(&held.planes.luma) == reference.luma, "luma bytes");
    assert!(read(&held.planes.chroma) == reference.chroma, "chroma bytes");
    let size = CARD.size;
    let sequence = |planes: &Arc<dyn Planes>| -> Vec<(Arc<dyn Planes>, f32)> {
        vec![(Arc::clone(planes), 1.0)]
    };
    let cards: [&Sequence; 2] = [&sequence(&shared), &sequence(&copied)];
    let old = old_card(&device, &queue, cards[0], size);
    let direct = new_card(&device, &queue, cards[0], size);
    let copy = new_card(&device, &queue, cards[1], size);
    let layout = FrameLayout {
        size: [SIDE, SIDE],
        fill: paper_geom::FillMode::Fit,
        background: paper_geom::Background { color: [0; 3], blur: true },
        span: None,
    };
    let layer = old_layer(&device, &queue, shared.clone(), layout);
    let [live, baked] = new_layer(&device, &queue, shared.clone(), layout);
    settled(frame, wrap, &wrapper, &raw);
    let errors =
        [worst(&old, &direct), worst(&direct, &copy), worst(&layer, &live), worst(&layer, &baked)];
    eprintln!("shared card old/direct, direct/copy, layer old/live, old/baked: {errors:?}");
    assert!(errors[0] <= 1 && errors[1] == 0 && errors[2] <= 1 && errors[3] == 0, "{errors:?}");
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn shared_matches_copy() {
    let (_held, device, queue, wrapper) = picker_gpu();
    let raw = Raw::new(&device);
    let (frame, wrap, state) = shared_frame(&queue, &wrapper, &raw, None);
    let (shared, error) = layer(&device, &queue, frame.clone());
    let (copied, _) = layer(&device, &queue, Arc::new(ramp()));
    let last = *frame.state.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(last.value, state.value + 1, "draw signalled");
    assert_eq!(last.layout, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    settled(frame, wrap, &wrapper, &raw);
    assert!(error <= 1, "{error}");
    assert!(shared == copied, "routes differ");
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn busy_frame_draws() {
    let (_held, device, queue, wrapper) = picker_gpu();
    let raw = Raw::new(&device);
    let decoder = Some(Decoder::new(&device, true));
    let (frame, wrap, state) = shared_frame(&queue, &wrapper, &raw, decoder);
    let (shared, _) = layer(&device, &queue, frame.clone());
    let (copied, _) = layer(&device, &queue, Arc::new(ramp()));
    let last = *frame.state.lock().unwrap_or_else(PoisonError::into_inner);
    settled(frame, wrap, &wrapper, &raw);
    assert_eq!(last.value, state.value + 2, "drawn after decode");
    assert_eq!(last.layout, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    assert!(shared == copied, "routes differ");
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn stalled_frame_skips() {
    let (_held, device, queue, wrapper) = picker_gpu();
    let raw = Raw::new(&device);
    let decoder = Some(Decoder::new(&device, false));
    let (frame, wrap, state) = shared_frame(&queue, &wrapper, &raw, decoder);
    let mut pipeline = compiled(&device, &queue, FORMAT);
    pipeline.sync_sharp(&device, &queue, &framed(frame.clone()));
    let flushed = queue.submit([]);
    let polled =
        device.poll(wgpu::PollType::Wait { submission_index: Some(flushed), timeout: Some(WAIT) });
    let last = *frame.state.lock().unwrap_or_else(PoisonError::into_inner);
    frame.decoder.as_ref().expect("decoder").release();
    settled(frame, wrap, &wrapper, &raw);
    assert!(polled.is_ok(), "queue stalled");
    assert_eq!(last.value, state.value + 1, "draw skipped");
}

fn clip(
    name: &str,
    [encoder, option, value]: [&str; 3],
    pixels: &str,
    length: usize,
) -> std::path::PathBuf {
    let dir = crate::infrastructure::config::test_dir();
    std::fs::create_dir_all(&dir).expect("clip dir");
    let path = dir.join(format!("routes-{name}.mp4"));
    let [width, height] = CLIP_SIZE;
    let source = format!("testsrc2=size={width}x{height}:rate=30");
    let frames = length.to_string();
    let status = std::process::Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "lavfi", "-i", &source, "-frames:v", &frames])
        .args(["-c:v", encoder, "-pix_fmt", pixels, option, value])
        .arg(&path)
        .status()
        .expect("ffmpeg runs");
    assert!(status.success(), "clip encoded");
    path
}

fn drawn(device: &wgpu::Device, queue: &wgpu::Queue, planes: Arc<dyn Planes>) -> Vec<u8> {
    let size = planes.size();
    let layout = FrameLayout {
        size,
        fill: paper_geom::FillMode::Fill,
        background: paper_geom::Background::default(),
        span: None,
    };
    let snapshot = RendererSnapshot {
        frames: vec![(0, Arc::new(FramePicture::new(1, planes, 1.0)))],
        frame_layout: Some(layout),
        sharp_layers: 1,
        ..RendererSnapshot::default()
    };
    let mut pipeline = compiled(device, queue, FORMAT);
    pipeline.sync_sharp(device, queue, &snapshot);
    slot_planes(device, queue, &pipeline)
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn decoded_routes_match() {
    let (_held, device, queue, _) = picker_gpu();
    for (name, encoder) in CODECS {
        let clip = clip(name, encoder, EIGHT_BIT, CLIP_LENGTH);
        let mut shared = Devices::new(video::shared());
        let mut copied = Devices::new(None);
        let (mut fast, first) = shared.open(&clip, Duration::ZERO).expect("shared open");
        let (mut slow, reference) = copied.open(&clip, Duration::ZERO).expect("copied open");
        assert!(fast.shared() && !slow.shared(), "{name} routes");
        let mut pairs = vec![(first, reference)];
        for _ in 1..CLIP_FRAMES {
            let left = fast.next().expect("shared decode").expect("shared frame");
            let right = slow.next().expect("copied decode").expect("copied frame");
            pairs.push((left, right));
        }
        let differing: Vec<usize> = pairs
            .into_iter()
            .map(|(left, right)| {
                assert_eq!(left.at, right.at, "same frame");
                let left = drawn(&device, &queue, Arc::new(left));
                let right = drawn(&device, &queue, Arc::new(right));
                left.iter().zip(&right).filter(|(left, right)| left != right).count()
            })
            .collect();
        assert!(differing.iter().all(|count| *count == 0), "{name} {differing:?}");
    }
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn ten_bit_on_picker() {
    let (_held, device, queue, _) = picker_gpu();
    let [(name, encoder), ..] = CODECS;
    let clip = clip(&format!("{name}-10"), encoder, TEN_BIT, CLIP_LENGTH);
    let mut picker = Devices::new(video::shared());
    let mut copied = Devices::new(None);
    let (fast, first) = picker.open(&clip, Duration::ZERO).expect("picker open");
    let (slow, reference) = copied.open(&clip, Duration::ZERO).expect("copied open");
    assert!(fast.hardware() && !fast.shared(), "copy route");
    assert!(!picker.second_vulkan(), "second device");
    let step = if slow.hardware() { 0 } else { SOFTWARE_CHROMA_STEP };
    let left = drawn(&device, &queue, Arc::new(first));
    let right = drawn(&device, &queue, Arc::new(reference));
    assert_eq!(left.len(), right.len(), "plane sizes");
    let luma = CLIP_SIZE.iter().product::<u32>() as usize;
    assert!(left[..luma] == right[..luma], "luma differs");
    let chroma = left[luma..].iter().zip(&right[luma..]);
    let worst = chroma.map(|(left, right)| left.abs_diff(*right)).max();
    assert!(worst.is_some_and(|worst| worst <= step), "chroma off {worst:?}");
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn demoted_skips_vulkan() {
    let _gpu = picker_gpu();
    let [(name, encoder), ..] = CODECS;
    let clip = clip(name, encoder, EIGHT_BIT, CLIP_LENGTH);
    let mut picker = Devices::new(video::shared());
    let (fast, _) = picker.open(&clip, Duration::ZERO).expect("picker open");
    assert!(fast.shared(), "copy-free first");
    picker.demote();
    let (slow, _) = picker.open(&clip, Duration::ZERO).expect("demoted open");
    assert!(!slow.shared() && slow.hardware(), "demoted route");
    assert!(!picker.second_vulkan(), "second device");
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn no_picker_skips_vulkan() {
    let [(name, encoder), ..] = CODECS;
    let clip = clip(name, encoder, EIGHT_BIT, CLIP_LENGTH);
    let mut devices = Devices::new(None);
    let (decoder, _) = devices.open(&clip, Duration::ZERO).expect("open");
    assert!(decoder.hardware(), "hardware fallback");
    assert!(!devices.second_vulkan(), "second device");
}

fn image(planes: &dyn Planes) -> vk::Image {
    let Pixels::Device(frame) = planes.pixels() else { panic!("device frame") };
    frame.wrap().downcast_ref::<video::Wrap>().expect("wrapped image").image
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn held_frames_grow_pool() {
    let (_held, device, queue, _) = picker_gpu();
    let [(name, encoder), ..] = CODECS;
    let clip = clip(name, encoder, EIGHT_BIT, CLIP_LENGTH);
    let mut shared = Devices::new(video::shared());
    let mut copied = Devices::new(None);
    let (mut fast, first) = shared.open(&clip, Duration::ZERO).expect("shared open");
    let (mut slow, reference) = copied.open(&clip, Duration::ZERO).expect("copied open");
    let mut held = vec![(first, reference)];
    while let Some(left) = fast.next().expect("shared decode") {
        let right = slow.next().expect("copied decode").expect("copied frame");
        held.push((left, right));
    }
    let images: HashSet<vk::Image> = held.iter().map(|(left, _)| image(left)).collect();
    assert_eq!(images.len(), CLIP_LENGTH, "image per frame");
    for (left, right) in held.into_iter().rev() {
        let left = drawn(&device, &queue, Arc::new(left));
        let right = drawn(&device, &queue, Arc::new(right));
        assert!(left == right, "grown pool frame differs");
    }
}

#[test]
#[ignore = "requires Vulkan video decode"]
fn h264_wrap_matches() {
    let (_held, device, queue, _) = picker_gpu();
    let clip = clip("h264-wrap", WRAP_ENCODER, EIGHT_BIT, WRAP_LENGTH);
    let mut shared = Devices::new(video::shared());
    let mut copied = Devices::new(None);
    let (mut fast, first) = shared.open(&clip, Duration::ZERO).expect("shared open");
    let (mut slow, reference) = copied.open(&clip, Duration::ZERO).expect("copied open");
    assert!(fast.shared() && !slow.shared(), "routes");
    let mut differing = Vec::new();
    let mut pair = Some((first, reference));
    while let Some((left, right)) = pair {
        assert_eq!(left.at, right.at, "same frame");
        let left = drawn(&device, &queue, Arc::new(left));
        let right = drawn(&device, &queue, Arc::new(right));
        differing.push(left.iter().zip(&right).filter(|(left, right)| left != right).count());
        pair = fast.next().expect("shared decode").zip(slow.next().expect("copied decode"));
    }
    assert_eq!(differing.len(), WRAP_LENGTH, "decoded frames");
    assert!(differing.iter().all(|count| *count == 0), "{differing:?}");
}
