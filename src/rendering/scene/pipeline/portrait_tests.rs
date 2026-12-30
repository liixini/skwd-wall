use std::sync::mpsc::channel;

use super::super::edge_tests::{GPU_WAIT, SIDE, gpu_for};
use super::super::primitive_tests::{present, scene};
use super::*;
use crate::contracts::rendering::RendererSnapshot;

const TEXEL: usize = 4;

type Taken = (Option<[u32; 2]>, Vec<u8>);

fn taken() -> (Vec<u8>, Taken) {
    let (device, queue, mut pipeline) = gpu_for(wgpu::TextureFormat::Rgba8Unorm);
    let shutter = Shutter::new(|work| work());
    let (sender, receiver) = channel();
    shutter.press(Box::new(move |frame| {
        let copied = frame.map_or((None, Vec::new()), |frame| {
            let wide = frame.size[0] as usize * TEXEL;
            let rows = frame.texels.chunks_exact(frame.stride).flat_map(|row| &row[..wide]);
            (Some(frame.size), rows.copied().collect())
        });
        let _ = sender.send(copied);
    }));
    let mut scene = scene(RendererSnapshot::default());
    scene.shutter = Some(shutter.clone());
    let side = SIDE as f32;
    let (_, drawn) = present((&device, &queue), &mut pipeline, &scene, [0.0, 0.0, side, side]);
    assert!(shutter.release().is_none(), "still pressed");
    (drawn, receiver.recv_timeout(GPU_WAIT).expect("picture"))
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn picture_matches_frame() {
    let (drawn, (size, texels)) = taken();
    assert_eq!(size, Some([SIDE; 2]));
    for (seen, kept) in drawn.chunks_exact(TEXEL).zip(texels.chunks_exact(TEXEL)) {
        assert_eq!(seen[..3], kept[..3]);
        assert_eq!(kept[3], 255);
    }
    assert!(texels.chunks_exact(TEXEL).any(|texel| texel == [255; TEXEL]), "no card");
}

#[test]
fn byte_orders_known() {
    use wgpu::TextureFormat;
    assert_eq!(byte_order(TextureFormat::Bgra8UnormSrgb), Some(true));
    assert_eq!(byte_order(TextureFormat::Bgra8Unorm), Some(true));
    assert_eq!(byte_order(TextureFormat::Rgba8Unorm), Some(false));
    assert_eq!(byte_order(TextureFormat::Rgba16Float), None);
}
