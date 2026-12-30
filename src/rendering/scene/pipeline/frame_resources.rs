use std::time::{Duration, Instant};

use ash::vk;
use wgpu::util::DeviceExt;

use super::footage_resources::Showing;
use super::shaders::FRAME_WGSL;
use super::textures::{FOOTAGE_BINDING, unit};
use crate::contracts::rendering::{Colour, DeviceFrame, FrameLayout, Pixels, Plane, Planes, Yuv};
#[cfg(test)]
use crate::rendering::programs::FS_MAIN;
use crate::rendering::programs::{
    Blueprint, EVERY_STAGE, PICTURE, Program, SAMPLER, Slots, UNIFORM,
};
use crate::rendering::video;

#[cfg(test)]
pub(super) const FRAME_VIEW: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(super) const WHOLE: [f32; 2] = [1.0; 2];
pub(super) const NO_LIVE: i32 = -1;
pub(super) const LABEL: &str = "skwd frame";
const LUMA: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
const CHROMA: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
const LUMA_ENTRY: &str = "fs_luma";
const CHROMA_ENTRY: &str = "fs_chroma";
const SLOT_LUMA_ENTRY: &str = "fs_slot_luma";
const SLOT_CHROMA_ENTRY: &str = "fs_slot_chroma";
const FOREIGN_IMAGE: &str = "not a decoder image";
const NO_BARRIER: &str = "no Vulkan barrier";
pub(super) const STAGED: wgpu::TextureUsages =
    wgpu::TextureUsages::TEXTURE_BINDING.union(wgpu::TextureUsages::COPY_DST);
pub(super) const CANVAS: wgpu::TextureUsages =
    STAGED.union(wgpu::TextureUsages::COPY_SRC).union(wgpu::TextureUsages::RENDER_ATTACHMENT);
const MS_PER_SECOND: f64 = 1_000.0;
const SEAM_BLEND: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Constant,
    dst_factor: wgpu::BlendFactor::OneMinusConstant,
    operation: wgpu::BlendOperation::Add,
};
const SEAM: wgpu::BlendState = wgpu::BlendState { color: SEAM_BLEND, alpha: SEAM_BLEND };
pub(in crate::rendering) const FRAME_LUMA: Blueprint = Blueprint {
    label: "skwd frame luma",
    source: FRAME_WGSL,
    entry: LUMA_ENTRY,
    vertices: &[],
    slots: &FRAME_SLOTS,
    format: Some(LUMA),
    blend: SEAM,
};
pub(in crate::rendering) const FRAME_CHROMA: Blueprint = Blueprint {
    label: "skwd frame chroma",
    entry: CHROMA_ENTRY,
    format: Some(CHROMA),
    ..FRAME_LUMA
};
pub(in crate::rendering) const SLOT_LUMA: Blueprint =
    Blueprint { label: "skwd slot luma", entry: SLOT_LUMA_ENTRY, format: Some(LUMA), ..FRAME_LUMA };
pub(in crate::rendering) const SLOT_CHROMA: Blueprint = Blueprint {
    label: "skwd slot chroma",
    entry: SLOT_CHROMA_ENTRY,
    format: Some(CHROMA),
    ..FRAME_LUMA
};
#[cfg(test)]
const FRAME_RGBA: Blueprint =
    Blueprint { label: "skwd frame rgba", entry: FS_MAIN, format: None, ..FRAME_LUMA };
const LUMA_BINDING: u32 = 1;
const CHROMA_BINDING: u32 = 2;
const SAMPLER_BINDING: u32 = 3;
pub(super) const TRIANGLE: u32 = 3;
pub(super) const HELD_SIZES: usize = 2;
const LIVE_LANES: usize = 4;
const TAP_PAIRS: usize = 24;
const TAPS: [[f32; 4]; TAP_PAIRS] = [
    [0.143_986, 0.000_000, -0.184_861, 0.169_348],
    [0.028_447, -0.324_144, 0.235_530, 0.307_208],
    [-0.434_628, -0.076_880, 0.414_049, -0.263_384],
    [-0.139_290, 0.518_154, -0.267_206, -0.514_489],
    [0.583_213, 0.212_988, -0.610_458, 0.251_988],
    [0.296_125, -0.632_802, 0.220_230, 0.702_129],
    [-0.668_124, -0.387_191, 0.789_038, -0.173_468],
    [-0.484_842, 0.689_638, -0.112_797, -0.870_450],
    [0.697_458, 0.587_818, -0.945_504, 0.039_100],
    [0.694_913, -0.691_531, -0.046_855, 1.013_292],
    [-0.671_730, -0.804_957, 1.072_899, 0.144_357],
    [-0.916_820, 0.637_900, 0.252_734, -1.123_427],
    [0.589_879, 1.029_418, -1.164_014, -0.371_352],
    [1.141_724, -0.527_505, -0.499_632, 1.193_846],
    [-0.450_606, -1.252_8, 1.212_167, 0.637_081],
    [-1.361_83, 0.358_974, 0.783_349, -1.218_287],
    [0.252_320, 1.468_181, -1.211_596, -0.938_328],
    [1.571_497, -0.130_195, -1.102_315, 1.191_57],
    [0.008_156, -1.671_87, 1.157_802, 1.276_308],
    [-1.770_155, -0.164_058, 1.462_598, -1.110_059],
    [-0.339_947, 1.868_649, -1.048_437, -1.666_072],
    [1.972_749, 0.540_649, -1.897_702, 0.973_870],
    [0.777_101, -2.096_096, 0.890_284, 2.186_961],
    [-2.284_555, -1.082_693, 2.667_69, -0.822_477],
];

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Shown {
    uv_scale: [f32; 2],
    uv_off: [f32; 2],
    fill: i32,
    background_blur: f32,
    extent: [f32; 2],
    background: [f32; 4],
    colour: u32,
    pad: [u32; 3],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct FootageRaw {
    pub(super) shown: [Shown; 2],
    pub(super) live: [i32; LIVE_LANES],
    taps: [[f32; 4]; TAP_PAIRS],
}

impl Default for FootageRaw {
    fn default() -> Self {
        Self { shown: [bytemuck::Zeroable::zeroed(); 2], live: [NO_LIVE; LIVE_LANES], taps: TAPS }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Drawn<'a> {
    pub(super) planes: &'a dyn Planes,
    pub(super) layout: &'a FrameLayout,
    pub(super) blend: f32,
}

pub(super) enum Target<'a> {
    #[cfg(test)]
    Rgba(&'a wgpu::TextureView),
    Planes(&'a PlaneTextures),
    Slot([&'a wgpu::TextureView; 2]),
}

pub(super) struct PlaneTextures {
    pub(super) size: [u32; 2],
    pub(super) luma: wgpu::Texture,
    pub(super) chroma: wgpu::Texture,
    bind: wgpu::BindGroup,
}

#[derive(Default)]
struct Spent {
    upload: Duration,
    draw: Duration,
    frames: u32,
}

pub(super) struct FramePass {
    #[cfg(test)]
    rgba: wgpu::RenderPipeline,
    luma: wgpu::RenderPipeline,
    chroma: wgpu::RenderPipeline,
    slot_luma: wgpu::RenderPipeline,
    slot_chroma: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    staged: Vec<PlaneTextures>,
    spent: Spent,
    lost: bool,
    unsent: bool,
}

pub(super) fn footage_uniform(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(LABEL),
        contents: bytemuck::bytes_of(&FootageRaw::default()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}

const FRAME_SLOTS: Slots = Slots {
    label: LABEL,
    entries: &[
        (LUMA_BINDING, EVERY_STAGE, PICTURE),
        (CHROMA_BINDING, EVERY_STAGE, PICTURE),
        (SAMPLER_BINDING, EVERY_STAGE, SAMPLER),
        (FOOTAGE_BINDING, EVERY_STAGE, UNIFORM),
    ],
};

impl FramePass {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(LABEL),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            #[cfg(test)]
            rgba: FRAME_RGBA.create(device, FRAME_VIEW),
            luma: Program::FrameLuma.create(device, LUMA),
            chroma: Program::FrameChroma.create(device, CHROMA),
            slot_luma: Program::SlotLuma.create(device, LUMA),
            slot_chroma: Program::SlotChroma.create(device, CHROMA),
            layout: FRAME_SLOTS.layout(device),
            sampler,
            uniform: footage_uniform(device),
            staged: Vec::new(),
            spent: Spent::default(),
            lost: false,
            unsent: false,
        }
    }

    pub(super) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &Drawn<'_>,
        target: &Target<'_>,
    ) -> bool {
        match frame.planes.pixels() {
            Pixels::Memory { luma, chroma } => {
                self.upload(device, queue, frame, [&luma, &chroma], target);
                true
            }
            Pixels::Device(image) => self.sample(device, queue, frame, image, target),
        }
    }

    pub(super) fn bake(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        showing: &Showing,
        target: [&wgpu::TextureView; 2],
    ) {
        let Showing { planes, layout, colour } = showing;
        let uniform = shown(planes.size, layout, WHOLE, *colour);
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniform));
        queue.submit(Some(self.encode(device, &planes.bind, 1.0, &Target::Slot(target))));
    }

    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &Drawn<'_>,
        [luma, chroma]: [&Plane<'_>; 2],
        target: &Target<'_>,
    ) {
        let started = Instant::now();
        if let Target::Planes(canvas) = target
            && frame.blend >= 1.0
        {
            write_plane(queue, &canvas.luma, luma);
            write_plane(queue, &canvas.chroma, chroma);
            self.spent.upload += started.elapsed();
            self.spent.frames += 1;
            return;
        }
        let size = frame.planes.size();
        let textures =
            reuse(&mut self.staged, size).unwrap_or_else(|| self.planes(device, size, STAGED));
        write_plane(queue, &textures.luma, luma);
        write_plane(queue, &textures.chroma, chroma);
        let uniform = shown(size, frame.layout, WHOLE, frame.planes.colour());
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniform));
        let uploaded = Instant::now();
        queue.submit(Some(self.encode(device, &textures.bind, frame.blend, target)));
        recycle(&mut self.staged, textures, HELD_SIZES);
        self.spent.upload += uploaded - started;
        self.spent.draw += uploaded.elapsed();
        self.spent.frames += 1;
    }

    fn sample(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &Drawn<'_>,
        image: &dyn DeviceFrame,
        target: &Target<'_>,
    ) -> bool {
        if self.lost {
            return false;
        }
        let Some(wrap) = image.wrap().downcast_ref::<video::Wrap>() else {
            self.unsent(FOREIGN_IMAGE);
            return false;
        };
        let size = frame.planes.size();
        let extent = [0, 1].map(|axis| size[axis] as f32 / wrap.size[axis] as f32);
        let bind = self.bind(device, &wrap.luma, &wrap.chroma);
        let uniform = shown(size, frame.layout, extent, frame.planes.colour());
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniform));
        let mut pass = Some(self.encode(device, &bind, frame.blend, target));
        let mut sent = None;
        let started = Instant::now();
        image.submit(&mut |state| {
            let mut barrier = device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(LABEL) });
            video::transition(device, &mut barrier, wrap.image, state.layout)?;
            let buffers = [barrier.finish(), pass.take()?];
            sent = Some(video::draw(device, queue, buffers, &state));
            sent?.ok()
        });
        match sent {
            Some(Ok(_)) => {
                self.spent.draw += started.elapsed();
                self.spent.frames += 1;
                true
            }
            Some(Err(error)) => {
                self.lost = error == vk::Result::ERROR_DEVICE_LOST;
                log::warn!("footage: frame not drawn: {error}");
                false
            }
            None => {
                self.unsent(NO_BARRIER);
                false
            }
        }
    }

    fn unsent(&mut self, why: &str) {
        if !std::mem::replace(&mut self.unsent, true) {
            log::warn!("footage: frame not drawn: {why}");
        }
    }

    fn encode(
        &self,
        device: &wgpu::Device,
        bind: &wgpu::BindGroup,
        blend: f32,
        target: &Target<'_>,
    ) -> wgpu::CommandBuffer {
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(LABEL) });
        let mix = f64::from(blend);
        let constant = wgpu::Color { r: mix, g: mix, b: mix, a: mix };
        let mut run = |pipeline: &wgpu::RenderPipeline, view: &wgpu::TextureView| {
            cover(&mut encoder, pipeline, view, bind, constant);
        };
        match target {
            #[cfg(test)]
            Target::Rgba(view) => run(&self.rgba, view),
            Target::Planes(canvas) => {
                let [luma, chroma] = canvas.views();
                run(&self.luma, &luma);
                run(&self.chroma, &chroma);
            }
            Target::Slot([luma, chroma]) => {
                run(&self.slot_luma, luma);
                run(&self.slot_chroma, chroma);
            }
        }
        encoder.finish()
    }

    pub(super) fn release(&mut self) {
        if self.staged.is_empty() && self.spent.frames == 0 {
            return;
        }
        let sizes: Vec<[u32; 2]> = self.staged.drain(..).map(|held| held.size).collect();
        let spent = std::mem::take(&mut self.spent);
        let average =
            |total: Duration| total.as_secs_f64() * MS_PER_SECOND / f64::from(spent.frames.max(1));
        log::debug!(
            "footage: released planes {sizes:?} after {} frames, upload {:.3}ms, draw {:.3}ms",
            spent.frames,
            average(spent.upload),
            average(spent.draw)
        );
    }

    pub(super) fn planes(
        &self,
        device: &wgpu::Device,
        size: [u32; 2],
        usage: wgpu::TextureUsages,
    ) -> PlaneTextures {
        let [luma, chroma] = plane_textures(device, LABEL, size, 1, usage);
        let flat = wgpu::TextureViewDescriptor::default();
        let bind = self.bind(device, &luma.create_view(&flat), &chroma.create_view(&flat));
        PlaneTextures { size, luma, chroma, bind }
    }

    fn bind(
        &self,
        device: &wgpu::Device,
        luma: &wgpu::TextureView,
        chroma: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(LABEL),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: LUMA_BINDING,
                    resource: wgpu::BindingResource::TextureView(luma),
                },
                wgpu::BindGroupEntry {
                    binding: CHROMA_BINDING,
                    resource: wgpu::BindingResource::TextureView(chroma),
                },
                wgpu::BindGroupEntry {
                    binding: SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: FOOTAGE_BINDING,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        })
    }
}

pub(super) fn cover(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::RenderPipeline,
    view: &wgpu::TextureView,
    bind: &wgpu::BindGroup,
    constant: wgpu::Color,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(LABEL),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_blend_constant(constant);
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..TRIANGLE, 0..1);
}

impl PlaneTextures {
    pub(super) fn views(&self) -> [wgpu::TextureView; 2] {
        let flat = wgpu::TextureViewDescriptor::default();
        [self.luma.create_view(&flat), self.chroma.create_view(&flat)]
    }
}

pub(super) fn reuse(held: &mut Vec<PlaneTextures>, size: [u32; 2]) -> Option<PlaneTextures> {
    let at = held.iter().position(|planes| planes.size == size)?;
    Some(held.remove(at))
}

pub(super) fn recycle(held: &mut Vec<PlaneTextures>, planes: PlaneTextures, room: usize) {
    held.insert(0, planes);
    held.truncate(room);
}

pub(super) fn plane_textures(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    layers: u32,
    usage: wgpu::TextureUsages,
) -> [wgpu::Texture; 2] {
    let plane = |format, [width, height]: [u32; 2]| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    [plane(LUMA, size), plane(CHROMA, Yuv::chroma(size))]
}

fn write_plane(queue: &wgpu::Queue, texture: &wgpu::Texture, plane: &Plane<'_>) {
    let (width, height) = (texture.width(), texture.height());
    queue.write_texture(
        texture.as_image_copy(),
        plane.bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(plane.stride),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
}

pub(super) fn shown(
    [width, height]: [u32; 2],
    layout: &FrameLayout,
    extent: [f32; 2],
    colour: Colour,
) -> Shown {
    let [screen_w, screen_h] = layout.size;
    let (uv_scale, uv_off) = match layout.span {
        Some(span) => {
            let [x, y, columns, rows] = span.crop([width, height]);
            let [wide, high] = [width.max(1) as f32, height.max(1) as f32];
            ([columns as f32 / wide, rows as f32 / high], [x as f32 / wide, y as f32 / high])
        }
        None => paper_geom::fill_uv_remap(width, height, screen_w, screen_h, layout.fill),
    };
    Shown {
        uv_scale,
        uv_off,
        fill: paper_geom::fill_flag(layout.fill),
        background_blur: f32::from(u8::from(layout.background.blur)),
        extent,
        background: unit(layout.background.rgba()),
        colour: colour.id(),
        pad: Default::default(),
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
