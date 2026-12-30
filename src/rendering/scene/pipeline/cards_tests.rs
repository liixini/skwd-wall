use std::sync::{Mutex, PoisonError};

use iced::widget::shader::Pipeline;

use super::cards::CardPipeline;
use super::edge_tests::{gpu_for, own_gpu};
use super::model::ScenePipeline;
use crate::contracts::rendering::{CompileJob, Compiler, Inline};

#[derive(Default)]
pub(super) struct Held(Mutex<Vec<CompileJob>>);

impl std::fmt::Debug for Held {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Held")
    }
}

impl Compiler for Held {
    fn compile(&self, job: CompileJob) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(job);
    }
}

impl Held {
    fn take(&self) -> Vec<CompileJob> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

#[derive(Debug)]
struct Dropped;

impl Compiler for Dropped {
    fn compile(&self, _job: CompileJob) {}
}

pub(super) fn compiled(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> ScenePipeline {
    let mut pipeline = ScenePipeline::new(device, queue, format);
    pipeline.cards.advance(&Inline);
    pipeline
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn compiles_on_worker() {
    let (device, queue, _) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    let mut pipeline = ScenePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    assert!(matches!(pipeline.cards, CardPipeline::Waiting(_)));
    let worker = Held::default();
    pipeline.cards.advance(&worker);
    assert!(matches!(pipeline.cards, CardPipeline::Compiling(_)));
    let jobs = worker.take();
    assert_eq!(jobs.len(), 1);
    for job in jobs {
        let outcome = std::thread::spawn(job).join().expect("worker");
        assert_eq!(outcome, Ok(()));
    }
    pipeline.cards.advance(&worker);
    assert!(pipeline.cards.ready().is_some());
    pipeline.cards.advance(&worker);
    assert!(worker.take().is_empty(), "compiled twice");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn bad_target_fails() {
    let (device, queue, _) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    let mut pipeline = ScenePipeline::new(&device, &queue, wgpu::TextureFormat::Depth32Float);
    let worker = Held::default();
    pipeline.cards.advance(&worker);
    for job in worker.take() {
        assert!(job().is_err());
    }
    pipeline.cards.advance(&worker);
    assert!(matches!(pipeline.cards, CardPipeline::Failed));
    assert!(pipeline.cards.ready().is_none());
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn dropped_job_fails() {
    let (device, queue, _) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    let mut pipeline = ScenePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    pipeline.cards.advance(&Dropped);
    assert!(matches!(pipeline.cards, CardPipeline::Failed));
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn foreign_errors_stay_foreign() {
    let (device, queue, _) = own_gpu(wgpu::TextureFormat::Rgba8Unorm);
    let caught = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = std::sync::Arc::clone(&caught);
    device.on_uncaptured_error(std::sync::Arc::new(move |_| {
        seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }));
    let mut pipeline = ScenePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let worker = Held::default();
    pipeline.cards.advance(&worker);
    let jobs = worker.take();
    let compile = std::thread::spawn(move || jobs.into_iter().map(|job| job()).collect::<Vec<_>>());
    let mut raised = 0;
    while !compile.is_finished() {
        let _ = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 4,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::MAP_WRITE,
            mapped_at_creation: false,
        });
        raised += 1;
    }
    assert_eq!(compile.join().expect("compile"), vec![Ok(())]);
    assert_eq!(caught.load(std::sync::atomic::Ordering::Relaxed), raised);
}
