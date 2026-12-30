use std::sync::Arc;

use bytemuck::Zeroable;

use super::frame_resources::{Drawn, FramePass, Target};
use super::model::ScenePipeline;
use super::staging::Staging;
use super::still_arrays::idle_arrays;
use super::textures::{
    Pool, SHARP_IDLE, SlotRaw, Upload, make_array_texture, make_near_texture, make_sharp_planes,
    make_sharp_rgba, upload_near_container, upload_near_rgba, upload_sharp, upload_sharp_rgba,
};

use crate::contracts::preview::Upload as PreviewUpload;
use crate::contracts::rendering::{
    FrameLayout, FramePicture, RendererSnapshot, SHARP_LAYER_LIMIT, SharpPicture, Texels,
};

impl ScenePipeline {
    pub(super) fn sync_sharp(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        render: &RendererSnapshot,
    ) {
        let busy = !render.sharp.is_empty() || !render.frames.is_empty();
        let Some(layout) = render.frame_layout.filter(|_| busy) else {
            if !self.sharp_ids.is_empty() {
                self.reset_sharp(device, SHARP_IDLE);
                self.sharp_ids.clear();
                self.staging = None;
                self.drop_live(queue, None);
                self.rebind(device);
            }
            if !render.playing {
                self.release_frames();
            }
            return;
        };
        let layers = render.sharp_layers.clamp(1, SHARP_LAYER_LIMIT);
        if self.sharp_ids.len() != layers as usize || self.sharp_size() != layout.size {
            self.reset_sharp(device, layout.size);
            self.sharp_ids = vec![None; layers as usize];
            self.drop_live(queue, None);
            self.rebind(device);
        }
        self.free_stills(queue, render);
        for (slot, picture) in &render.sharp {
            let Some(&held) = self.sharp_ids.get(*slot as usize) else { continue };
            if held == Some(picture.id) {
                continue;
            }
            let started = std::time::Instant::now();
            let Some(raw) = self.upload_still(device, queue, *slot, picture) else {
                if self.sharp_missed.insert(picture.id) {
                    log::warn!("scene: sharp picture {} not uploaded", picture.id);
                }
                continue;
            };
            let bytes = picture.bytes();
            picture.release();
            self.sharp_ids[*slot as usize] = Some(picture.id);
            self.slotted(queue, *slot, raw);
            self.drop_live(queue, Some(*slot));
            log::debug!(
                "scene: sharp upload {:.1}ms, {bytes} bytes, {:?}, layer {slot}",
                started.elapsed().as_secs_f64() * f64::from(MS_PER_SECOND),
                picture.size
            );
        }
        if !render.frames.is_empty() {
            self.draw_frames(device, queue, &render.frames, &layout);
            if !render.playing {
                self.release_frames();
            }
        }
        self.shrink_stills(device, queue);
    }

    fn draw_frames(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frames: &[(u32, Arc<FramePicture>)],
        layout: &FrameLayout,
    ) {
        let mut covered = None;
        for (slot, frame) in frames {
            let Some(&held) = self.sharp_ids.get(*slot as usize) else { continue };
            if held == Some(frame.id) {
                continue;
            }
            let Some(planes) = frame.take() else { continue };
            let (layer, views) = self.slot_views(device, queue, *slot);
            let pass = self.frames.get_or_insert_with(|| FramePass::new(device));
            let drawn = Drawn { planes: planes.as_ref(), layout, blend: frame.blend };
            if !pass.draw(device, queue, &drawn, &Target::Slot(views.each_ref())) {
                continue;
            }
            self.sharp_ids[*slot as usize] = Some(frame.id);
            self.slotted(queue, *slot, SlotRaw::yuv(layout.size, planes.colour(), layer));
            covered = covered.or(self.live.filter(|live| live == slot));
        }
        if covered.is_some() {
            self.drop_live(queue, covered);
        }
    }

    fn reset_sharp(&mut self, device: &wgpu::Device, extent: [u32; 2]) {
        self.sharp_planes = make_sharp_planes(device, SHARP_IDLE, 1);
        self.sharp_rgba = make_sharp_rgba(device, SHARP_IDLE, 1);
        self.sharp_blocks = idle_arrays(device);
        self.sharp_extent = extent;
        self.slots.fill(SlotRaw::zeroed());
    }

    fn upload_still(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: u32,
        picture: &SharpPicture,
    ) -> Option<SlotRaw> {
        match picture.texels {
            Texels::Yuv(colour) => {
                let layer = self.sharp_layer(slot, Pool::Yuv);
                self.ensure_sharp_planes(device, queue, layer);
                let staging = self.staging.get_or_insert_with(Staging::default);
                let upload = Upload { planes: self.sharp_planes.each_ref(), layer, picture };
                upload_sharp(device, queue, staging, upload)
                    .then(|| SlotRaw::yuv(picture.size, colour, layer))
            }
            Texels::Rgba => {
                let layer = self.sharp_layer(slot, Pool::Rgba);
                let old = &self.sharp_rgba;
                if needs_layer(old, self.sharp_extent, layer) {
                    let grown = make_sharp_rgba(device, self.sharp_extent, layer + 1);
                    copy_layers(device, queue, [old], [&grown]);
                    self.sharp_rgba = grown;
                    self.rebind(device);
                }
                let staging = self.staging.get_or_insert_with(Staging::default);
                upload_sharp_rgba(device, queue, staging, &self.sharp_rgba, layer, picture)
                    .then(|| SlotRaw::rgba(picture.size, layer))
            }
            Texels::Blocks(blocks) => self.upload_blocks(device, queue, slot, picture, &blocks),
        }
    }

    pub(super) fn sharp_layer(&self, slot: u32, pool: Pool) -> u32 {
        self.slots[slot as usize].layer_in(pool).unwrap_or_else(|| {
            self.slots
                .iter()
                .filter_map(|slot| slot.layer_in(pool))
                .fold(0u32, |used, layer| used | (1 << layer))
                .trailing_ones()
        })
    }

    fn ensure_sharp_planes(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, layer: u32) {
        if needs_layer(&self.sharp_planes[0], self.sharp_extent, layer) {
            let grown = make_sharp_planes(device, self.sharp_extent, layer + 1);
            copy_layers(device, queue, self.sharp_planes.each_ref(), grown.each_ref());
            self.sharp_planes = grown;
            self.rebind(device);
        }
    }

    pub(super) fn sharp_size(&self) -> [u32; 2] {
        self.sharp_extent
    }

    pub(super) fn slot_views(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: u32,
    ) -> (u32, [wgpu::TextureView; 2]) {
        let layer = self.sharp_layer(slot, Pool::Yuv);
        self.ensure_sharp_planes(device, queue, layer);
        (layer, self.sharp_planes.each_ref().map(|plane| layer_view(plane, layer)))
    }

    pub(super) fn slotted(&mut self, queue: &wgpu::Queue, slot: u32, raw: SlotRaw) {
        let Some(held) = self.slots.get_mut(slot as usize) else { return };
        if *held == raw {
            return;
        }
        *held = raw;
        let offset = u64::from(slot) * size_of::<SlotRaw>() as u64;
        queue.write_buffer(&self.sharp_slots, offset, bytemuck::bytes_of(&raw));
    }

    fn release_frames(&mut self) {
        if let Some(pass) = &mut self.frames {
            pass.release();
        }
    }

    pub(super) fn recreate_far(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, layers: u32) {
        let grown =
            make_array_texture(device, layers, "skwd far atlas", self.far_format, self.atlas_size);
        copy_layers(device, queue, [&self.far_tex], [&grown]);
        self.far_tex = grown;
        self.far_layers = layers;
        self.rebind(device);
    }

    pub(super) fn upload_near(&mut self, queue: &wgpu::Queue, up: &PreviewUpload) {
        let Some(writes) = self.near_writes.get_mut(up.layer as usize) else { return };
        *writes = writes.wrapping_add(1);
        if up.compressed {
            upload_near_container(queue, &self.near_tex, up.layer, &up.data);
        } else {
            upload_near_rgba(queue, &self.near_tex, up.layer, up.w, up.h, &up.data);
        }
    }

    pub(super) fn recreate_near(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layers: u32,
    ) {
        let new_texture = make_near_texture(device, self.near_format, layers);
        copy_layers(device, queue, [&self.near_tex], [&new_texture]);
        self.near_tex = new_texture;
        self.near_layers = layers;
        self.near_writes.resize(layers as usize, 0);
        self.rebind(device);
        self.sandy_bind = None;
    }
}

const MS_PER_SECOND: u16 = 1_000;

fn needs_layer(texture: &wgpu::Texture, extent: [u32; 2], layer: u32) -> bool {
    [texture.width(), texture.height()] != extent || layer >= texture.depth_or_array_layers()
}

fn copy_layers<const N: usize>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: [&wgpu::Texture; N],
    destination: [&wgpu::Texture; N],
) {
    let [from, to] = [source[0].size(), destination[0].size()];
    if from.width > to.width
        || from.height > to.height
        || from.depth_or_array_layers > to.depth_or_array_layers
    {
        return;
    }
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    for (source, destination) in source.into_iter().zip(destination) {
        for mip_level in 0..source.mip_level_count() {
            let [width, height] = [source.width(), source.height()]
                .map(|base| copy_extent(base, mip_level, source.format()));
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo { mip_level, ..source.as_image_copy() },
                wgpu::TexelCopyTextureInfo { mip_level, ..destination.as_image_copy() },
                wgpu::Extent3d { width, height, ..source.size() },
            );
        }
    }
    queue.submit(Some(encoder.finish()));
}

pub(super) fn layer_view(texture: &wgpu::Texture, slot: u32) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_array_layer: slot,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

fn copy_extent(base: u32, mip: u32, format: wgpu::TextureFormat) -> u32 {
    let extent = (base >> mip).max(1);
    if format.is_compressed() { (extent + 3) & !3 } else { extent }
}

#[cfg(test)]
#[path = "atlas_resources_tests.rs"]
mod tests;
