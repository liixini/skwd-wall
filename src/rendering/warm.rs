use std::time::Instant;

use iced::futures::executor::block_on;
use iced_wgpu::Engine;
use iced_wgpu::graphics::{Antialiasing, Shell};

use super::programs::Program;

pub type DeviceOpener =
    fn(&wgpu::Adapter, &wgpu::DeviceDescriptor<'_>) -> Option<(wgpu::Device, wgpu::Queue)>;

const LABEL: &str = "skwd warm shaders";
const BIND_GROUPS: u32 = 2;
const BINDINGS: u32 = 2048;
const SURFACE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;

pub fn warm(open: Option<DeviceOpener>) -> Result<(), String> {
    let started = Instant::now();
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        flags: wgpu::InstanceFlags::empty(),
        ..wgpu::InstanceDescriptor::default()
    });
    let options = wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::from_env()
            .unwrap_or(wgpu::PowerPreference::HighPerformance),
        ..wgpu::RequestAdapterOptions::default()
    };
    let Ok(adapter) = block_on(instance.request_adapter(&options)) else {
        log::info!("warm shaders: nothing to do, no GPU");
        return Ok(());
    };
    let (device, queue) = opened(&adapter, open)?;
    compile(&adapter, &device, queue)?;
    log::info!(
        "warm shaders: {} pipelines ready on {} for {SURFACE_FORMAT:?} in {} ms",
        Program::ALL.len(),
        adapter.get_info().name,
        started.elapsed().as_millis()
    );
    Ok(())
}

fn opened(
    adapter: &wgpu::Adapter,
    open: Option<DeviceOpener>,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let required_features = if crate::contracts::preview::compressed_thumbnails() {
        adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC
    } else {
        wgpu::Features::empty()
    };
    let mut failure = String::new();
    for limits in [wgpu::Limits::default(), wgpu::Limits::downlevel_defaults()] {
        let descriptor = wgpu::DeviceDescriptor {
            label: Some(LABEL),
            required_features,
            required_limits: wgpu::Limits {
                max_bind_groups: BIND_GROUPS,
                max_non_sampler_bindings: BINDINGS,
                ..limits
            },
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..wgpu::DeviceDescriptor::default()
        };
        if let Some(opened) = open.and_then(|open| open(adapter, &descriptor)) {
            return Ok(opened);
        }
        match block_on(adapter.request_device(&descriptor)) {
            Ok(opened) => return Ok(opened),
            Err(error) => failure = error.to_string(),
        }
    }
    Err(format!("warm shaders: no device: {failure}"))
}

fn compile(
    adapter: &wgpu::Adapter,
    device: &wgpu::Device,
    queue: wgpu::Queue,
) -> Result<(), String> {
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    for program in Program::ALL {
        program.create(device, SURFACE_FORMAT);
    }
    let smooth = Some(Antialiasing::MSAAx4);
    drop(Engine::new(adapter, device.clone(), queue, SURFACE_FORMAT, smooth, Shell::headless()));
    block_on(device.pop_error_scope())
        .map_or(Ok(()), |error| Err(format!("warm shaders: failed: {error}")))
}

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;
