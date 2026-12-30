use super::super::atlas;
use super::frame_resources::plane_textures;
use super::staging::Staging;
use crate::contracts::rendering::{
    BC7_BLOCK_BYTES, Blocks, Colour, InstanceRaw, SHARP_LAYER_LIMIT, SharpPicture, StillSize, Yuv,
    aligned, bc7_bytes,
};

pub(super) const SAMPLED_UPLOAD: wgpu::TextureUsages =
    wgpu::TextureUsages::TEXTURE_BINDING.union(wgpu::TextureUsages::COPY_DST);
pub(super) const COPY_SOURCE: wgpu::TextureUsages =
    SAMPLED_UPLOAD.union(wgpu::TextureUsages::COPY_SRC);
const DRAWN: wgpu::TextureUsages = COPY_SOURCE.union(wgpu::TextureUsages::RENDER_ATTACHMENT);
pub(super) const NEAR_USAGE: wgpu::TextureUsages = COPY_SOURCE;
pub(super) const FAR_USAGE: wgpu::TextureUsages = COPY_SOURCE;
pub(super) const PREVIEW_USAGE: wgpu::TextureUsages = SAMPLED_UPLOAD;
pub(super) const SHARP_USAGE: wgpu::TextureUsages = DRAWN;

pub(super) fn physical_array_layers(logical_layers: u32) -> u32 {
    let layers = logical_layers.max(2);
    if layers.is_multiple_of(6) { layers + 1 } else { layers }
}

pub(super) fn make_array_texture(
    device: &wgpu::Device,
    layers: u32,
    label: &str,
    format: wgpu::TextureFormat,
    size: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: physical_array_layers(layers),
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: FAR_USAGE,
        view_formats: &[],
    })
}

pub(super) fn make_near_texture(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    layers: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("skwd near atlas"),
        size: wgpu::Extent3d {
            width: atlas::NEAR_W,
            height: atlas::NEAR_H,
            depth_or_array_layers: physical_array_layers(layers),
        },
        mip_level_count: near_mip_levels(format),
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: NEAR_USAGE,
        view_formats: &[],
    })
}

pub(super) fn make_preview_texture(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: atlas::NEAR_W,
            height: atlas::NEAR_H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage,
        view_formats: &[],
    })
}

pub(super) const SHARP_IDLE: [u32; 2] = [1, 1];
pub(super) const SHARP_BINDING: u32 = 5;
pub(super) const FOOTAGE_BINDING: u32 = 6;
pub(super) const FOOTAGE_LUMA_BINDING: u32 = 7;
pub(super) const FOOTAGE_CHROMA_BINDING: u32 = 8;
pub(super) const OUTGOING_LUMA_BINDING: u32 = 9;
pub(super) const OUTGOING_CHROMA_BINDING: u32 = 10;
pub(super) const SHARP_CHROMA_BINDING: u32 = 11;
pub(super) const SHARP_SLOTS_BINDING: u32 = 12;
pub(super) const SHARP_RGBA_BINDING: u32 = 13;
pub(super) const BLUR_COPY_BINDING: u32 = 14;
pub(super) const STILLS_NATIVE_BINDING: u32 = 15;
pub(super) const STILLS_UHD_BINDING: u32 = 16;
pub(super) const STILLS_QHD_BINDING: u32 = 17;
pub(super) const STILLS_FHD_BINDING: u32 = 18;
pub(super) const BLOCKS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bc7RgbaUnorm;
const RGBA_TEXEL: u32 = 4;
const SHARP_LABEL: &str = "skwd sharp slice";
const CHROMA_TEXEL: u32 = 2;

const RGBA_KIND: u32 = 4;
const BLOCKS_KIND: u32 = 5;
const ALPHA_FLAG: u32 = 1;
const BLUR_FLAG: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pool {
    Yuv,
    Rgba,
    Blocks(StillSize),
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct SlotRaw {
    pub(super) size: [u32; 2],
    pub(super) kind: u32,
    pub(super) layer: u32,
    pub(super) uv_scale: [f32; 2],
    pub(super) uv_off: [f32; 2],
    pub(super) origin: [u32; 2],
    pub(super) fill: i32,
    pub(super) flags: u32,
    pub(super) background: [f32; 4],
}

impl SlotRaw {
    pub(super) fn yuv(size: [u32; 2], colour: Colour, layer: u32) -> Self {
        Self { size, kind: colour.id(), layer, ..bytemuck::Zeroable::zeroed() }
    }

    pub(super) fn rgba(size: [u32; 2], layer: u32) -> Self {
        Self { size, kind: RGBA_KIND, layer, ..bytemuck::Zeroable::zeroed() }
    }

    pub(super) fn blocks(size: [u32; 2], blocks: &Blocks) -> Self {
        let Blocks { origin, alpha, placement, .. } = *blocks;
        let blurred = placement.background.blur;
        Self {
            size,
            kind: BLOCKS_KIND + still_class(size) as u32,
            layer: 0,
            uv_scale: placement.uv_scale,
            uv_off: placement.uv_off,
            origin,
            fill: placement.fill,
            flags: (u32::from(alpha) * ALPHA_FLAG) | (u32::from(blurred) * BLUR_FLAG),
            background: unit(placement.background.rgba()),
        }
    }

    pub(super) fn layer_in(self, pool: Pool) -> Option<u32> {
        let held = match self.kind {
            RGBA_KIND => Pool::Rgba,
            BLOCKS_KIND.. => Pool::Blocks(still_class(self.size)),
            _ => Pool::Yuv,
        };
        (self.size != SHARP_EMPTY && held == pool).then_some(self.layer)
    }

    pub(super) fn still_class(self) -> Option<StillSize> {
        (self.kind >= BLOCKS_KIND).then(|| still_class(self.size))
    }

    pub(super) fn block_shape(self) -> [u32; 2] {
        std::array::from_fn(|axis| aligned(self.origin[axis] + self.size[axis]))
    }
}

fn still_class(size: [u32; 2]) -> StillSize {
    let long = size[0].max(size[1]);
    StillSize::ALL.into_iter().rev().find(|class| long <= class.max_edge()).unwrap_or_default()
}

pub(super) fn unit(rgba: [u8; 4]) -> [f32; 4] {
    rgba.map(|channel| f32::from(channel) / f32::from(u8::MAX))
}

const SHARP_EMPTY: [u32; 2] = [0, 0];

pub(super) fn make_sharp_rgba(device: &wgpu::Device, size: [u32; 2], layers: u32) -> wgpu::Texture {
    make_sharp(device, wgpu::TextureFormat::Rgba8UnormSrgb, size, layers)
}

pub(super) fn make_sharp(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    [width, height]: [u32; 2],
    layers: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(SHARP_LABEL),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: COPY_SOURCE,
        view_formats: &[],
    })
}

pub(super) fn upload_sharp_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    staging: &mut Staging,
    texture: &wgpu::Texture,
    layer: u32,
    picture: &SharpPicture,
) -> bool {
    let [width, height] = picture.size;
    let bytes = picture.planes();
    let row = width * RGBA_TEXEL;
    if width > texture.width()
        || height > texture.height()
        || bytes.len() != row as usize * height as usize
    {
        return false;
    }
    let part = PlaneUpload { texture, bytes: &bytes, size: picture.size, texel: RGBA_TEXEL };
    upload_planes(device, queue, staging, layer, &[part]);
    true
}

pub(super) fn upload_sharp_blocks(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    staging: &mut Staging,
    Layer { texture, layer }: Layer<'_>,
    picture: &SharpPicture,
    blocks: &Blocks,
) -> bool {
    let bytes = picture.planes();
    let [width, height] = blocks.shape;
    if width > texture.width()
        || height > texture.height()
        || bytes.len() != bc7_bytes(blocks.shape)
    {
        return false;
    }
    let part =
        PlaneUpload { texture, bytes: &bytes, size: blocks.shape, texel: BC7_BLOCK_BYTES as u32 };
    upload_planes(device, queue, staging, layer, &[part]);
    true
}

pub(super) type SlotsRaw = [SlotRaw; SHARP_LAYER_LIMIT as usize];

pub(super) fn make_sharp_planes(
    device: &wgpu::Device,
    size: [u32; 2],
    layers: u32,
) -> [wgpu::Texture; 2] {
    plane_textures(device, SHARP_LABEL, size, layers, SHARP_USAGE)
}

pub(super) fn make_sharp_slots(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(SHARP_LABEL),
        size: size_of::<SlotsRaw>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(super) struct Layer<'a> {
    pub(super) texture: &'a wgpu::Texture,
    pub(super) layer: u32,
}

pub(super) struct Upload<'a> {
    pub(super) planes: [&'a wgpu::Texture; 2],
    pub(super) layer: u32,
    pub(super) picture: &'a SharpPicture,
}

pub(super) fn upload_sharp(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    staging: &mut Staging,
    Upload { planes, layer, picture }: Upload<'_>,
) -> bool {
    let size = picture.size;
    let bytes = picture.planes();
    if bytes.len() != Yuv::bytes(size)
        || size[0] > planes[0].width()
        || size[1] > planes[0].height()
    {
        return false;
    }
    let (luma, chroma) = bytes.split_at(Yuv::luma_bytes(size));
    let half = Yuv::chroma(size);
    let parts = [
        PlaneUpload { texture: planes[0], bytes: luma, size, texel: 1 },
        PlaneUpload { texture: planes[1], bytes: chroma, size: half, texel: CHROMA_TEXEL },
    ];
    upload_planes(device, queue, staging, layer, &parts);
    true
}

struct PlaneUpload<'a> {
    texture: &'a wgpu::Texture,
    bytes: &'a [u8],
    size: [u32; 2],
    texel: u32,
}

impl PlaneUpload<'_> {
    fn cells(&self) -> [u32; 2] {
        let (wide, high) = self.texture.format().block_dimensions();
        [self.size[0].div_ceil(wide), self.size[1].div_ceil(high)]
    }
}

fn upload_planes<const N: usize>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    staging: &mut Staging,
    layer: u32,
    parts: &[PlaneUpload<'_>; N],
) {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
    let mut total = 0;
    let ranges = parts.each_ref().map(|part| {
        let [columns, rows] = part.cells();
        let row = (columns * part.texel) as usize;
        let stride = row.next_multiple_of(align);
        let start = total;
        total += stride * rows as usize;
        (start, stride, row)
    });
    let total = total as u64;
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(SHARP_LABEL) });
    let staged = staging.take(device, total);
    {
        let mut mapped = staged.slice(..total).get_mapped_range_mut();
        for (part, (offset, stride, row)) in parts.iter().zip(ranges) {
            let rows = mapped[offset..].chunks_exact_mut(stride).zip(part.bytes.chunks_exact(row));
            for (dst, src) in rows {
                dst[..row].copy_from_slice(src);
            }
        }
    }
    for (part, (offset, stride, _)) in parts.iter().zip(ranges) {
        let [width, height] = part.size;
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: staged,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: offset as u64,
                    bytes_per_row: Some(stride as u32),
                    rows_per_image: Some(part.cells()[1]),
                },
            },
            wgpu::TexelCopyTextureInfo {
                texture: part.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }
    staging.finish();
    queue.submit(Some(encoder.finish()));
    staging.recall();
}

pub(super) fn near_mip_levels(format: wgpu::TextureFormat) -> u32 {
    if format.is_compressed() { atlas::NEAR_MIPS } else { 1 }
}

pub(super) fn upload_instances(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffer: &mut wgpu::Buffer,
    capacity: &mut u64,
    data: &[InstanceRaw],
) -> u32 {
    let bytes: &[u8] = bytemuck::cast_slice(data);
    if bytes.is_empty() {
        return 0;
    }
    if bytes.len() as u64 > *capacity {
        *buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skwd instances"),
            size: (bytes.len() as u64).next_power_of_two(),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *capacity = buffer.size();
    }
    queue.write_buffer(buffer, 0, bytes);
    data.len() as u32
}

pub(super) fn upload_near_container(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    layer: u32,
    data: &[u8],
) {
    if data.len() < 12 || &data[0..4] != b"SKB1" {
        return;
    }
    if data.len() < 12 + (data[5] as usize) * 8 {
        return;
    }
    let levels = (data[5] as u32).min(atlas::NEAR_MIPS) as usize;
    let index_offset = 12;
    let mut data_offset = index_offset + (data[5] as usize) * 8;
    for mip in 0..levels {
        let index = index_offset + mip * 8;
        let width = u16::from_le_bytes([data[index], data[index + 1]]) as u32;
        let height = u16::from_le_bytes([data[index + 2], data[index + 3]]) as u32;
        let length = u32::from_le_bytes([
            data[index + 4],
            data[index + 5],
            data[index + 6],
            data[index + 7],
        ]) as usize;
        if data_offset + length > data.len() {
            return;
        }
        let aligned_width = (width + 3) & !3;
        let aligned_height = (height + 3) & !3;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: mip as u32,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                aspect: wgpu::TextureAspect::All,
            },
            &data[data_offset..data_offset + length],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some((aligned_width / 4) * 16),
                rows_per_image: Some(aligned_height / 4),
            },
            wgpu::Extent3d {
                width: aligned_width,
                height: aligned_height,
                depth_or_array_layers: 1,
            },
        );
        data_offset += length;
    }
}

pub(super) fn upload_near_rgba(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    layer: u32,
    width: u32,
    height: u32,
    data: &[u8],
) {
    if data.len() != (width as usize) * (height as usize) * 4 {
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
}

#[cfg(test)]
#[path = "textures_tests.rs"]
mod tests;
