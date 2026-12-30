use super::model::ScenePipeline;
use super::staging::Staging;
use super::textures::{
    BLOCKS_FORMAT, Layer, Pool, SHARP_IDLE, SlotRaw, make_sharp, make_sharp_rgba,
    upload_sharp_blocks,
};
use crate::contracts::rendering::{
    BLOCK_EDGE, Blocks, RendererSnapshot, SharpPicture, StillSize, bc7_bytes,
};

const WASTE_LIMIT: u64 = 2;

pub(super) type StillArrays = [wgpu::Texture; StillSize::ALL.len()];

pub(super) fn idle_arrays(device: &wgpu::Device) -> StillArrays {
    StillSize::ALL.map(|_| make_sharp_rgba(device, SHARP_IDLE, 1))
}

fn array_bytes([width, height]: [u32; 2], layers: u32) -> u64 {
    bc7_bytes([width, height]) as u64 * u64::from(layers)
}

fn roomy(shape: [u32; 2], limit: u32) -> [u32; 2] {
    shape.map(|side| (side + BLOCK_EDGE).min(limit))
}

fn copy_layer(
    encoder: &mut wgpu::CommandEncoder,
    [source, target]: [(&wgpu::Texture, u32); 2],
    [width, height]: [u32; 2],
) {
    let place = |(texture, layer)| wgpu::TexelCopyTextureInfo {
        texture,
        mip_level: 0,
        origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
        aspect: wgpu::TextureAspect::All,
    };
    let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    encoder.copy_texture_to_texture(place(source), place(target), extent);
}

impl ScenePipeline {
    pub(super) fn upload_blocks(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: u32,
        picture: &SharpPicture,
        blocks: &Blocks,
    ) -> Option<SlotRaw> {
        if !device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC) {
            return None;
        }
        let raw = SlotRaw::blocks(picture.size, blocks);
        let class = raw.still_class()?;
        let layer = self.sharp_layer(slot, Pool::Blocks(class));
        self.grow_stills(device, queue, class, layer, blocks.shape);
        let staging = self.staging.get_or_insert_with(Staging::default);
        let target = Layer { texture: &self.sharp_blocks[class as usize], layer };
        upload_sharp_blocks(device, queue, staging, target, picture, blocks)
            .then_some(SlotRaw { layer, ..raw })
    }

    fn grow_stills(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        class: StillSize,
        layer: u32,
        shape: [u32; 2],
    ) {
        let array = &self.sharp_blocks[class as usize];
        let used = array.format() == BLOCKS_FORMAT;
        let held = if used { [array.width(), array.height()] } else { SHARP_IDLE };
        let layers = if used { array.depth_or_array_layers() } else { 0 };
        let wider = roomy(shape, device.limits().max_texture_dimension_2d);
        let extent =
            std::array::from_fn(
                |axis| {
                    if shape[axis] <= held[axis] { held[axis] } else { wider[axis] }
                },
            );
        if extent != held || layer >= layers {
            self.move_stills(device, queue, class, extent, layers.max(layer + 1), |layer, _| layer);
        }
    }

    pub(super) fn free_stills(&mut self, queue: &wgpu::Queue, render: &RendererSnapshot) {
        for slot in 0..self.sharp_ids.len() as u32 {
            let kept = self.live == Some(slot)
                || render.sharp.iter().any(|(held, _)| *held == slot)
                || render.frames.iter().any(|(held, _)| *held == slot);
            if !kept && self.slots[slot as usize].still_class().is_some() {
                self.sharp_ids[slot as usize] = None;
                self.slotted(queue, slot, bytemuck::Zeroable::zeroed());
            }
        }
    }

    pub(super) fn shrink_stills(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let limit = device.limits().max_texture_dimension_2d;
        for class in StillSize::ALL {
            let array = &self.sharp_blocks[class as usize];
            if array.format() != BLOCKS_FORMAT {
                continue;
            }
            let held = self.slots.iter().filter(|slot| slot.still_class() == Some(class));
            let (layers, shape) = held.fold((0, [0, 0]), |(layers, shape), slot| {
                let [width, height] = slot.block_shape();
                (layers + 1, [shape[0].max(width), shape[1].max(height)])
            });
            if layers == 0 {
                self.sharp_blocks[class as usize] = make_sharp_rgba(device, SHARP_IDLE, 1);
                self.rebind(device);
                continue;
            }
            let extent = roomy(shape, limit);
            let taken = array_bytes([array.width(), array.height()], array.depth_or_array_layers());
            if array_bytes(extent, layers) * WASTE_LIMIT <= taken {
                self.move_stills(device, queue, class, extent, layers, |_, nth| nth);
            }
        }
    }

    fn move_stills(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        class: StillSize,
        extent: [u32; 2],
        layers: u32,
        place: impl Fn(u32, u32) -> u32,
    ) {
        let array = make_sharp(device, BLOCKS_FORMAT, extent, layers);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut nth = 0;
        for slot in 0..self.slots.len() as u32 {
            let raw = self.slots[slot as usize];
            let Some(from) = raw.layer_in(Pool::Blocks(class)) else { continue };
            let layer = place(from, nth);
            let source = (&self.sharp_blocks[class as usize], from);
            copy_layer(&mut encoder, [source, (&array, layer)], raw.block_shape());
            self.slotted(queue, slot, SlotRaw { layer, ..raw });
            nth += 1;
        }
        queue.submit(Some(encoder.finish()));
        self.sharp_blocks[class as usize] = array;
        self.rebind(device);
    }
}
