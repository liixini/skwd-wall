use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::shader::Pipeline;

use super::super::atlas;
use super::cards::CardPipeline;
use super::cards_tests::Held;
use super::edge_tests::{GPU_WAIT, SIDE, gpu_for};
use super::flips::Flips;
use super::footage_tests::{
    BLURRED, LAYER, SURFACE, TOKEN, card, draw_scene, layout, new_layer, pattern, scene, worst,
};
use super::model::{ScenePipeline, ScenePrimitive};
use super::primitive_tests;
use crate::contracts::rendering::{
    Canvas, FOOTAGE, FlipGate, InstanceRaw, LiveFrame, NEAR, RendererSnapshot, SharedFeed,
};
use crate::infrastructure::runtime::run_in_background;
use crate::rendering::programs::{Program, tests::created};

const FRAMES_OUT: &str = "SKWD_SCENE_FRAMES_OUT";
const CARD: [u32; 2] = [320, 180];
const SOURCES: [(&str, u32); 2] = [("near", NEAR), ("footage", FOOTAGE)];
const EFFECTS: std::ops::RangeInclusive<u32> = 0..=12;
const PROGRESS: [f32; 4] = [0.1, 0.35, 0.6, 0.9];
const SEED: f32 = 0.4;

fn picture(queue: &wgpu::Queue, pipeline: &ScenePipeline) {
    let (width, height) = (atlas::NEAR_W, atlas::NEAR_H);
    let pixels: Vec<u8> = (0..width * height)
        .flat_map(|at| {
            let (x, y) = (at % width, at / width);
            [(x * 3 + y) as u8, (y * 5) as u8, (x / 4 * y / 4) as u8, u8::MAX]
        })
        .collect();
    queue.write_texture(
        pipeline.near_tex.as_image_copy(),
        &pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
}

fn play(device: &wgpu::Device, queue: &wgpu::Queue, pipeline: &mut ScenePipeline) {
    let feed = SharedFeed::default();
    let planes = Arc::new(pattern([SIDE * 2, SIDE], 0));
    let frame = LiveFrame { token: TOKEN, planes, blend: 1.0, at: Duration::ZERO };
    feed.lock().expect("feed").route(TOKEN, Canvas::Card).frame = Some(frame);
    pipeline.sync_feed(device, queue, &feed, &RendererSnapshot::default());
}

fn loaded(device: &wgpu::Device, queue: &wgpu::Queue) -> ScenePipeline {
    let mut pipeline = scene(device, queue);
    picture(queue, &pipeline);
    play(device, queue, &mut pipeline);
    pipeline
}

fn flipping(source: u32, effect: u32, progress: f32) -> InstanceRaw {
    InstanceRaw { flip: [progress, SEED, effect as f32, 0.0], ..card(source, CARD) }
}

fn shown(instance: InstanceRaw) -> RendererSnapshot {
    RendererSnapshot { instances: vec![instance], ..RendererSnapshot::default() }
}

fn staged(progress: f32, flips: Option<FlipGate>) -> ScenePrimitive {
    let side = SIDE as f32 / 2.0;
    let instance = InstanceRaw { rect: [side; 4], ..flipping(NEAR, 0, progress) };
    let mut scene = primitive_tests::scene(RendererSnapshot::default());
    Arc::make_mut(&mut scene.render).instances = vec![instance];
    ScenePrimitive { flips, ..scene }
}

struct Stage {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: ScenePipeline,
}

impl Stage {
    fn on_adapter() -> Self {
        let (device, queue, pipeline) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
        picture(&queue, &pipeline);
        Self { device, queue, pipeline }
    }

    fn present(&mut self, scene: &ScenePrimitive) -> Vec<u8> {
        let gpu = (&self.device, &self.queue);
        let side = SIDE as f32;
        primitive_tests::present(gpu, &mut self.pipeline, scene, [0.0, 0.0, side, side]).1
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn first_frame_needs_cards() {
    created();
    let mut stage = Stage::on_adapter();
    let gate = FlipGate::new(run_in_background);
    let first = stage.present(&staged(0.0, Some(gate.clone())));
    assert!(first.chunks_exact(4).any(|px| px[..3] != [0; 3]), "card drawn");
    assert_eq!(created(), [Program::Cards]);
    assert!(matches!(stage.pipeline.flips, Flips::Due), "built too early");
    assert!(gate.held());

    let started = Instant::now();
    while gate.held() {
        assert!(started.elapsed() < GPU_WAIT, "never ready");
        assert!(stage.present(&staged(0.0, Some(gate.clone()))) == first, "picture changed");
    }
    assert!(matches!(stage.pipeline.flips, Flips::Ready(_)));
    assert!(created().is_empty(), "built while drawing");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn flips_wait_for_cards() {
    let mut stage = Stage::on_adapter();
    stage.pipeline = ScenePipeline::new(&stage.device, &stage.queue, stage.pipeline.format);
    created();
    let gate = FlipGate::new(drop);
    let scene = staged(0.5, Some(gate.clone()));
    let scene = ScenePrimitive { compiler: Arc::new(Held::default()), ..scene };
    for _ in 0..3 {
        stage.present(&scene);
        assert!(matches!(stage.pipeline.flips, Flips::Idle), "built before cards");
        assert!(gate.held());
    }
    assert!(created().is_empty());
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn early_flip_draws_right() {
    let gate = FlipGate::new(run_in_background);
    let mut plain = Stage::on_adapter();
    let still = plain.present(&staged(0.0, None));
    let mut reference = Stage::on_adapter();
    reference.pipeline.cards =
        CardPipeline::Ready(Program::Flips.create(&reference.device, reference.pipeline.format));
    let expected = reference.present(&staged(0.5, None));
    assert!(plain.present(&staged(0.5, None)) == expected, "flip drawn");
    assert!(plain.present(&staged(0.0, None)) == still, "still again");
    for frames in 0..3 {
        let mut stage = Stage::on_adapter();
        for _ in 0..frames {
            stage.present(&staged(0.0, Some(gate.clone())));
        }
        assert!(stage.present(&staged(0.5, Some(gate.clone()))) == expected, "after {frames}");
        assert!(!gate.held());
    }
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn lost_worker_opens_gate() {
    let mut stage = Stage::on_adapter();
    let gate = FlipGate::new(drop);
    for _ in 0..3 {
        stage.present(&staged(0.0, Some(gate.clone())));
    }
    assert!(!gate.held());
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn flip_keeps_other_cards() {
    let mut stage = Stage::on_adapter();
    let still = stage.present(&staged(0.0, None));
    stage.present(&staged(0.5, None));
    let flips = stage.pipeline.card_program().expect("flips").clone();
    stage.pipeline.cards = CardPipeline::Ready(flips);
    let beside = stage.present(&staged(0.0, None));
    assert_eq!(worst(&still, &beside), 0);
}

#[test]
#[ignore = "manual offscreen render of every flip effect"]
fn render_flip_frames() {
    let [out] = crate::infrastructure::tool_env::tool_env([FRAMES_OUT]);
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let save = |name: String, pixels: Vec<u8>| {
        assert!(pixels.chunks_exact(4).any(|px| px[3] > 0), "{name} drawn");
        std::fs::write(out.join(format!("{name}.rgba")), pixels).unwrap();
    };
    let (device, queue, _) = gpu_for(SURFACE);
    let mut pipeline = loaded(&device, &queue);
    for (name, source) in SOURCES {
        pipeline.sync_flips(&device, None, &RendererSnapshot::default());
        let still = draw_scene(&device, &queue, &pipeline, flipping(source, 0, 0.0), CARD, 0.0);
        save(format!("{name}-still"), still);
        for effect in EFFECTS {
            for progress in PROGRESS {
                let flip = flipping(source, effect, progress);
                pipeline.sync_flips(&device, None, &shown(flip));
                let pixels = draw_scene(&device, &queue, &pipeline, flip, CARD, 0.0);
                save(format!("{name}-{effect}-{progress}"), pixels);
            }
        }
    }
    let wide = Arc::new(pattern([SIDE, SIDE / 2], 0));
    let bars = layout(LAYER, paper_geom::FillMode::Fit, BLURRED);
    let [live, _] = new_layer(&device, &queue, wide, bars);
    save(String::from("letterbox"), live);
}
