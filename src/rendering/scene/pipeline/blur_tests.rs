use super::super::edge_tests::{SIDE, bc_gpu, render};
use super::super::geometry::{BACKDROP, GHOST};
use super::super::model::{Globals, ScenePipeline};
use super::{blurred_layers, copy_lanes};
use crate::contracts::preview::Upload;
use crate::contracts::rendering::{BLUR, FAR, INSTANCE_FLAGS, InstanceRaw, NEAR, OPACITY};
use crate::rendering::scene::atlas::{NEAR_H, NEAR_MIPS, NEAR_W};

const LAYER: u32 = 37;
const HIGH_LAYER: u32 = 63;

fn blurred(kind: u32, layer: u32, flags: u32) -> InstanceRaw {
    let half = SIDE as f32 * 0.5;
    let mut inst = InstanceRaw {
        rect: [half, half, half, half],
        fill: [0.0, 0.0, 0.0, 1.0],
        uv: [0.0, 0.0, 1.0, 1.0],
        crop: [0.0, 0.0, 1.0, 1.0],
        ..Default::default()
    };
    inst.params[OPACITY] = 1.0;
    inst.params[3] = 1.0;
    inst.misc[0] = kind;
    inst.misc[1] = layer;
    inst.misc[INSTANCE_FLAGS] = flags;
    inst.flip[BLUR] = 1.5;
    inst
}

#[test]
fn picks_blurred_layers() {
    let cases = [
        (vec![blurred(NEAR, 3, BACKDROP)], [1 << 3, 0]),
        (vec![blurred(NEAR, HIGH_LAYER, GHOST)], [0, 1 << 31]),
        (vec![blurred(NEAR, 3, 0), blurred(FAR, 4, GHOST)], [0, 0]),
        (vec![blurred(NEAR, 1, GHOST), blurred(NEAR, 1, BACKDROP)], [1 << 1, 0]),
    ];
    for (instances, mask) in cases {
        assert_eq!(blurred_layers(&instances), mask);
    }
}

fn bc7_container(seed: u32) -> Vec<u8> {
    let levels: Vec<(u32, u32)> =
        (0..NEAR_MIPS).map(|mip| (NEAR_W >> mip, NEAR_H >> mip)).collect();
    let mut data = b"SKB1".to_vec();
    data.extend_from_slice(&[0, NEAR_MIPS as u8]);
    data.extend_from_slice(&(NEAR_W as u16).to_le_bytes());
    data.extend_from_slice(&(NEAR_H as u16).to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    let mut payload = 0;
    for &(width, height) in &levels {
        let bytes = width.next_multiple_of(4) * height.next_multiple_of(4);
        data.extend_from_slice(&(width as u16).to_le_bytes());
        data.extend_from_slice(&(height as u16).to_le_bytes());
        data.extend_from_slice(&bytes.to_le_bytes());
        payload += bytes;
    }
    let mut state = seed;
    data.extend((0..payload).map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state.to_le_bytes()[0]
    }));
    data
}

fn near_upload(seed: u32) -> Upload {
    Upload {
        tier: 1,
        layer: LAYER,
        x: 0,
        y: 0,
        w: NEAR_W,
        h: NEAR_H,
        compressed: true,
        data: bc7_container(seed),
        recycle: None,
    }
}

fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &ScenePipeline,
    inst: InstanceRaw,
    copies: [u32; 4],
) -> Vec<u8> {
    let globals = Globals {
        resolution: [SIDE as f32; 2],
        time: 0.0,
        vis: 1.0,
        clip: [0.0; 4],
        encoding: [0.0; 4],
        still: [0.0; 4],
        blur_copies: copies,
    };
    render(device, queue, pipeline, inst, globals)
}

fn worst(lhs: &[u8], rhs: &[u8]) -> u8 {
    lhs.iter().zip(rhs).map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(u8::MAX)
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn copies_match_atlas() {
    let (device, queue, mut pipeline) = bc_gpu();
    assert!(pipeline.near_format.is_compressed());
    pipeline.recreate_near(&device, &queue, LAYER + 1);
    for seed in [7, 11] {
        pipeline.upload_near(&queue, &near_upload(seed));
        for flags in [BACKDROP, GHOST] {
            let inst = blurred(NEAR, LAYER, flags);
            pipeline.sync_blur(&device, &queue, &[inst]);
            assert_eq!(pipeline.blur_mask, [0, 1 << (LAYER - 32)]);
            let direct = draw(&device, &queue, &pipeline, inst, [0; 4]);
            let copied = draw(&device, &queue, &pipeline, inst, copy_lanes(pipeline.blur_mask));
            assert!(worst(&direct, &copied) <= 1, "seed {seed} flags {flags}");
        }
    }
    pipeline.sync_blur(&device, &queue, &[blurred(NEAR, LAYER, 0)]);
    assert!(pipeline.blur.is_none());
    assert_eq!(pipeline.blur_mask, [0; 2]);
}
