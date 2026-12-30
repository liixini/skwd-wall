use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ash::vk;
use wgpu::hal::api::Vulkan;

use crate::contracts::rendering::{ImageState, RawImage, Wrapped, Wrapper};

const LABEL: &str = "skwd footage image";
const READY_WAIT: Duration = Duration::from_secs(1);
const DRAW_WAIT: Duration = Duration::from_millis(50);
const SAMPLED: vk::ImageLayout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
const SAMPLED_ACCESS: vk::AccessFlags2 = vk::AccessFlags2::SHADER_SAMPLED_READ;
const COLOR: vk::ImageSubresourceRange = vk::ImageSubresourceRange {
    aspect_mask: vk::ImageAspectFlags::COLOR,
    base_mip_level: 0,
    level_count: 1,
    base_array_layer: 0,
    layer_count: 1,
};
const LUMA: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
const CHROMA: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;

static SUBMIT: Mutex<()> = Mutex::new(());

pub(crate) struct Wrap {
    pub(crate) image: vk::Image,
    pub(crate) size: [u32; 2],
    pub(crate) luma: wgpu::TextureView,
    pub(crate) chroma: wgpu::TextureView,
    gone: Arc<AtomicBool>,
}

pub(super) struct Binder {
    device: wgpu::Device,
    queue: wgpu::Queue,
    raw: ash::Device,
}

impl Binder {
    pub(super) fn new(device: wgpu::Device, queue: wgpu::Queue, raw: ash::Device) -> Self {
        Self { device, queue, raw }
    }

    fn texture(&self, raw: &RawImage, gone: &Arc<AtomicBool>) -> wgpu::Texture {
        let [width, height] = raw.size;
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let hal_desc = wgpu::hal::TextureDescriptor {
            label: Some(LABEL),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::NV12,
            usage: wgpu::TextureUses::RESOURCE,
            memory_flags: wgpu::hal::MemoryFlags::empty(),
            view_formats: vec![],
        };
        let gone = Arc::clone(gone);
        let released = Box::new(move || gone.store(true, Ordering::Release));
        let desc = wgpu::TextureDescriptor {
            label: Some(LABEL),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::NV12,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        unsafe {
            let hal = self.device.as_hal::<Vulkan>().expect("vulkan device");
            let texture = hal.texture_from_raw(raw.image, &hal_desc, Some(released));
            drop(hal);
            self.device.create_texture_from_hal::<Vulkan>(texture, &desc)
        }
    }
}

impl Wrapper for Binder {
    fn wrap(&self, raw: &RawImage) -> Result<(Box<Wrapped>, ImageState), String> {
        wait(&self.raw, &raw.state, READY_WAIT)
            .map_err(|error| format!("decoder image not ready: {error}"))?;
        let gone = Arc::default();
        let texture = self.texture(raw, &gone);
        let view = |format, aspect| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some(LABEL),
                format: Some(format),
                aspect,
                ..Default::default()
            })
        };
        let luma = view(LUMA, wgpu::TextureAspect::Plane0);
        let chroma = view(CHROMA, wgpu::TextureAspect::Plane1);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(LABEL) });
        let first = wgpu::TextureTransition {
            texture: &texture,
            selector: None,
            state: wgpu::TextureUses::RESOURCE,
        };
        encoder.transition_resources(std::iter::empty(), std::iter::once(first));
        let state = submit(&self.queue, [encoder.finish()], &raw.state)
            .ok_or("no Vulkan queue behind wgpu")?;
        let wrap = Wrap { image: raw.image, size: raw.size, luma, chroma, gone };
        Ok((Box::new(wrap), state))
    }

    fn release(&self, wraps: Vec<Arc<Wrapped>>) {
        let gone: Vec<_> = wraps
            .iter()
            .filter_map(|wrap| wrap.downcast_ref::<Wrap>())
            .map(|wrap| Arc::clone(&wrap.gone))
            .collect();
        drop(wraps);
        let deadline = Instant::now() + READY_WAIT;
        loop {
            let polled = self
                .device
                .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(READY_WAIT) });
            let held = gone.iter().filter(|gone| !gone.load(Ordering::Acquire)).count();
            if held == 0 {
                return;
            }
            if polled.is_err() || Instant::now() >= deadline {
                log::error!(
                    "footage: {held} decoder images still held by wgpu at release: {polled:?}"
                );
                return;
            }
        }
    }
}

fn wait(raw: &ash::Device, state: &ImageState, limit: Duration) -> Result<(), vk::Result> {
    let semaphores = [state.semaphore];
    let values = [state.value];
    let info = vk::SemaphoreWaitInfo::default().semaphores(&semaphores).values(&values);
    let limit = u64::try_from(limit.as_nanos()).unwrap_or(u64::MAX);
    unsafe { raw.wait_semaphores(&info, limit) }
}

pub(crate) fn transition(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    image: vk::Image,
    from: vk::ImageLayout,
) -> Option<()> {
    let hal = unsafe { device.as_hal::<Vulkan>() }?;
    let barrier = vk::ImageMemoryBarrier::default()
        .src_access_mask(vk::AccessFlags::MEMORY_WRITE)
        .dst_access_mask(vk::AccessFlags::SHADER_READ)
        .old_layout(from)
        .new_layout(SAMPLED)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(COLOR);
    unsafe {
        encoder.as_hal_mut::<Vulkan, _, _>(|recording| {
            let recording = recording?;
            hal.raw_device().cmd_pipeline_barrier(
                recording.raw_handle(),
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
            Some(())
        })
    }
}

fn submit<I: IntoIterator<Item = wgpu::CommandBuffer>>(
    queue: &wgpu::Queue,
    buffers: I,
    state: &ImageState,
) -> Option<ImageState> {
    let next =
        ImageState { layout: SAMPLED, access: SAMPLED_ACCESS, value: state.value + 1, ..*state };
    let _held = SUBMIT.lock().unwrap_or_else(PoisonError::into_inner);
    unsafe { queue.as_hal::<Vulkan>() }?.add_signal_semaphore(next.semaphore, Some(next.value));
    queue.submit(buffers);
    Some(next)
}

pub(crate) fn draw<I: IntoIterator<Item = wgpu::CommandBuffer>>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffers: I,
    state: &ImageState,
) -> Result<ImageState, vk::Result> {
    let hal = unsafe { device.as_hal::<Vulkan>() }.ok_or(vk::Result::ERROR_DEVICE_LOST)?;
    wait(hal.raw_device(), state, DRAW_WAIT)?;
    drop(hal);
    submit(queue, buffers, state).ok_or(vk::Result::ERROR_DEVICE_LOST)
}
