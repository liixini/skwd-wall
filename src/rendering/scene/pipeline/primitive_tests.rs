use std::sync::Arc;

use iced::widget::shader::{Primitive, Viewport};
use iced::{Point, Rectangle, Size};

use super::edge_tests::{SIDE, gpu_for, read_back};
use super::model::{ScenePipeline, ScenePrimitive};
use crate::contracts::rendering::{InstanceRaw, RendererSnapshot, SandySnap, TransSnap};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SCREEN: Rectangle<u32> = Rectangle { x: 0, y: 0, width: SIDE, height: SIDE };

fn card() -> InstanceRaw {
    InstanceRaw {
        rect: [40.0, 40.0, 48.0, 48.0],
        radii: [4.0; 4],
        fill: [1.0; 4],
        border: [0.0, 0.0, 0.0, 1.0],
        params: [0.0, 1.0, 1.0, 0.0],
        flip: [0.0, 0.0, 1.0, 0.0],
        ..Default::default()
    }
}

fn sandy(res_scale: f32) -> SandySnap {
    SandySnap {
        layer_a: 0,
        layer_b: 0,
        progress: 0.5,
        center: [64.0, 64.0],
        hero: [32.0, 32.0],
        dir: 1.0,
        seed: 0.0,
        carry: 0.0,
        layer_b2: 0,
        layer_b3: 0,
        bcut: 0.0,
        bmix: 1.0,
        swirl: 0.0,
        wave: 0.0,
        ring: [1.0; 4],
        grid: [8.0, 8.0],
        res_scale,
        video_in: 0.0,
        video_out: 0.0,
        knobs: [8.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0],
    }
}

pub(super) fn scene(render: RendererSnapshot) -> ScenePrimitive {
    ScenePrimitive {
        render: Arc::new(RendererSnapshot { instances: vec![card()], vis: 1.0, ..render }),
        uploads: Arc::default(),
        feed: None,
        flips: None,
        shutter: None,
        fade: 1.0,
        stage: None,
        compiler: Arc::new(crate::contracts::rendering::Inline),
    }
}

fn frame(scene: &ScenePrimitive, iced_view: [f32; 4]) -> (bool, Vec<u8>) {
    let (device, queue, mut pipeline) = gpu_for(FORMAT);
    present((&device, &queue), &mut pipeline, scene, iced_view)
}

pub(super) fn present(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    pipeline: &mut ScenePipeline,
    scene: &ScenePrimitive,
    iced_view: [f32; 4],
) -> (bool, Vec<u8>) {
    let side = SIDE as f32;
    let viewport = Viewport::with_physical_size(Size::new(SIDE, SIDE), 1.0);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(side, side));
    scene.prepare(pipeline, device, queue, &bounds, &viewport);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene pass test"),
        size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let inside = {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene pass test"),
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
        let [x, y, width, height] = iced_view;
        pass.set_viewport(x, y, width, height, 0.0, 1.0);
        scene.draw(pipeline, &mut pass)
    };
    if !inside {
        scene.render(pipeline, &mut encoder, &view, &SCREEN);
    }
    (inside, read_back(device, queue, encoder, texture.as_image_copy()))
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn draw_owns_viewport() {
    let side = SIDE as f32;
    let plain = scene(RendererSnapshot::default());
    let (inside, full) = frame(&plain, [0.0, 0.0, side, side]);
    let (_, corner) = frame(&plain, [side * 0.5, side * 0.5, side * 0.25, side * 0.25]);
    assert!(inside);
    assert!(full.chunks_exact(4).any(|px| px == [255, 255, 255, 255]), "card drawn");
    assert!(full == corner, "card moved");
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn own_pass_paths() {
    let side = SIDE as f32;
    let transition = TransSnap {
        old: Arc::new(vec![card()]),
        progress: 0.5,
        kind: 0,
        origin: [0.5, 0.5],
        accent: [1.0; 4],
    };
    for (render, inside) in [
        (RendererSnapshot::default(), true),
        (RendererSnapshot { sandy: Some(sandy(1.0)), ..RendererSnapshot::default() }, true),
        (RendererSnapshot { sandy: Some(sandy(0.5)), ..RendererSnapshot::default() }, false),
        (RendererSnapshot { transition: Some(transition), ..RendererSnapshot::default() }, false),
    ] {
        let (drawn, pixels) = frame(&scene(render), [0.0, 0.0, side, side]);
        assert_eq!(drawn, inside);
        assert!(pixels.chunks_exact(4).any(|px| px[3] > 0), "scene drawn");
    }
}

const FRAMES_OUT: &str = "SKWD_SCENE_FRAMES_OUT";
const PROGRESS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const TRANSITION_KINDS: u32 = 4;

#[test]
#[ignore = "manual offscreen render of transition and Sandy frames"]
fn render_animated_frames() {
    let [out] = crate::infrastructure::tool_env::tool_env([FRAMES_OUT]);
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let old = InstanceRaw { fill: [1.0, 0.0, 0.0, 1.0], ..card() };
    let mut frames = Vec::new();
    for kind in 0..TRANSITION_KINDS {
        for progress in PROGRESS {
            let transition = TransSnap {
                old: Arc::new(vec![old]),
                progress,
                kind,
                origin: [0.3, 0.6],
                accent: [0.2, 0.8, 0.4, 1.0],
            };
            let render =
                RendererSnapshot { transition: Some(transition), ..RendererSnapshot::default() };
            frames.push((format!("transition-{kind}-{progress}"), render));
        }
    }
    for scale in [1.0, 0.5] {
        for progress in PROGRESS {
            let render = RendererSnapshot {
                sandy: Some(SandySnap { progress, ..sandy(scale) }),
                ..RendererSnapshot::default()
            };
            frames.push((format!("sandy-{scale}-{progress}"), render));
        }
    }
    let side = SIDE as f32;
    for (name, render) in frames {
        let (_, pixels) = frame(&scene(render), [0.0, 0.0, side, side]);
        assert!(pixels.chunks_exact(4).any(|px| px[3] > 0), "{name} drawn");
        std::fs::write(out.join(format!("{name}.rgba")), pixels).unwrap();
    }
}
