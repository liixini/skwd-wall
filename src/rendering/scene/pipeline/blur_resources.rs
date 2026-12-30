use super::super::atlas;
use super::frame_resources::TRIANGLE;
use super::geometry::{BACKDROP, GHOST};
use super::model::ScenePipeline;
use super::sandy_resources::BLIT_SLOTS;
use super::shaders::BLIT_WGSL;
use super::textures::physical_array_layers;
use crate::contracts::rendering::{INSTANCE_FLAGS, InstanceRaw, NEAR};
use crate::rendering::programs::{Blueprint, Program};

const BASE_MIP: u32 = 1;
const LABEL: &str = "skwd blur copy";
const ENTRY: &str = "fs_texel";
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const USAGE: wgpu::TextureUsages =
    wgpu::TextureUsages::TEXTURE_BINDING.union(wgpu::TextureUsages::RENDER_ATTACHMENT);
const MASK_BITS: u32 = u32::BITS;
const _: () = assert!(atlas::BC_NEAR_CAP <= MASK_BITS * 2);

pub(in crate::rendering) const BLUR_COPY: Blueprint = Blueprint {
    label: LABEL,
    source: BLIT_WGSL,
    entry: ENTRY,
    vertices: &[],
    slots: &BLIT_SLOTS,
    format: Some(FORMAT),
    blend: wgpu::BlendState::REPLACE,
};

pub(super) type CopyMask = [u32; 2];

pub(super) struct BlurCopies {
    pub(super) texture: wgpu::Texture,
    copied: Vec<Option<u32>>,
}

pub(super) fn blurred_layers(instances: &[InstanceRaw]) -> CopyMask {
    instances
        .iter()
        .filter(|inst| inst.misc[0] == NEAR && inst.misc[INSTANCE_FLAGS] & (GHOST | BACKDROP) != 0)
        .fold([0; 2], |mask, inst| mark(mask, inst.misc[1]))
}

pub(super) fn copy_lanes(mask: CopyMask) -> [u32; 4] {
    [mask[0], mask[1], 0, 0]
}

fn mark(mut mask: CopyMask, layer: u32) -> CopyMask {
    mask[(layer / MASK_BITS) as usize] |= 1 << (layer % MASK_BITS);
    mask
}

fn layers(mask: CopyMask) -> impl Iterator<Item = u32> {
    (0..MASK_BITS * 2)
        .filter(move |layer| mask[(layer / MASK_BITS) as usize] >> (layer % MASK_BITS) & 1 != 0)
}

fn single(base_mip_level: u32, base_array_layer: u32) -> wgpu::TextureViewDescriptor<'static> {
    wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level,
        mip_level_count: Some(1),
        base_array_layer,
        array_layer_count: Some(1),
        ..Default::default()
    }
}

impl ScenePipeline {
    pub(super) fn sync_blur(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[InstanceRaw],
    ) {
        let wanted =
            if self.near_format.is_compressed() { blurred_layers(instances) } else { [0; 2] };
        self.blur_mask = wanted;
        if wanted == [0; 2] {
            if self.blur.take().is_some() {
                self.rebind(device);
            }
            return;
        }
        if self.blur.as_ref().is_none_or(|copies| copies.copied.len() != self.near_writes.len()) {
            self.blur = Some(self.make_blur_copies(device));
            self.rebind(device);
        }
        let Some(copies) = &self.blur else { return };
        let stale = layers(wanted)
            .filter(|&layer| {
                copies.copied[layer as usize] != Some(self.near_writes[layer as usize])
            })
            .fold([0; 2], mark);
        if stale == [0; 2] {
            return;
        }
        self.ensure_blur_pipeline(device);
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(LABEL) });
        for layer in layers(stale) {
            self.copy_layer(device, &mut encoder, layer);
        }
        queue.submit(Some(encoder.finish()));
    }

    fn make_blur_copies(&self, device: &wgpu::Device) -> BlurCopies {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(LABEL),
            size: wgpu::Extent3d {
                width: atlas::NEAR_W >> BASE_MIP,
                height: atlas::NEAR_H >> BASE_MIP,
                depth_or_array_layers: physical_array_layers(self.near_layers),
            },
            mip_level_count: atlas::NEAR_MIPS - BASE_MIP,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: USAGE,
            view_formats: &[],
        });
        BlurCopies { texture, copied: vec![None; self.near_writes.len()] }
    }

    fn ensure_blur_pipeline(&mut self, device: &wgpu::Device) {
        if self.blur_pipeline.is_none() {
            self.blur_pipeline = Some(Program::BlurCopy.create(device, self.format));
        }
    }

    fn copy_layer(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        layer: u32,
    ) {
        let (Some(pipeline), Some(copies)) = (&self.blur_pipeline, &mut self.blur) else { return };
        for mip in 0..copies.texture.mip_level_count() {
            let source = self.near_tex.create_view(&single(mip + BASE_MIP, layer));
            let target = copies.texture.create_view(&single(mip, layer));
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(LABEL),
                layout: &self.blit_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&source),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(LABEL),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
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
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..TRIANGLE, 0..1);
        }
        copies.copied[layer as usize] = Some(self.near_writes[layer as usize]);
    }
}

#[cfg(test)]
#[path = "blur_tests.rs"]
mod tests;
