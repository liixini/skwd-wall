use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::Rectangle;
use iced::widget::shader::{self, Action, Pipeline, Primitive, Viewport};
use iced::{Element, Event, Length, mouse};

use crate::contracts::rendering::{PreviewRenderer, PreviewRequest};
use crate::rendering::programs::{
    Blueprint, FRAGMENT, FS_MAIN, PICTURE, Program, SAMPLER, Slots, UNIFORM,
};

pub(in crate::rendering) const EFFECT: Blueprint = Blueprint {
    label: "skwd effect preview",
    source: include_str!("../../../shaders/effect_preview.wgsl"),
    entry: FS_MAIN,
    vertices: &[],
    slots: &EFFECT_SLOTS,
    format: None,
    blend: wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
};

pub struct GpuPreviewRenderer;

impl<Message> PreviewRenderer<Message> for GpuPreviewRenderer {
    type Output = Element<'static, Message>;

    fn view(&self, request: PreviewRequest) -> Element<'static, Message>
    where
        Message: 'static,
    {
        iced::widget::shader(EffectProgram::<Message> { request, message: PhantomData })
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    bounds: [f32; 4],
    tex_size: [f32; 2],
    effect: u32,
    out_srgb: u32,
    params: [f32; 4],
    color_a: [f32; 4],
    color_b: [f32; 4],
}

struct EffectProgram<Message> {
    request: PreviewRequest,
    message: PhantomData<fn() -> Message>,
}

impl<Message> shader::Program<Message> for EffectProgram<Message> {
    type State = ();
    type Primitive = EffectPrimitive;

    fn update(
        &self,
        _state: &mut (),
        _event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        None
    }

    fn draw(&self, _state: &(), _cursor: mouse::Cursor, _bounds: Rectangle) -> EffectPrimitive {
        EffectPrimitive {
            rgba: self.request.rgba.clone(),
            width: self.request.width,
            height: self.request.height,
            version: self.request.version,
            effect: self.request.shader.effect,
            params: self.request.shader.params,
            color_a: self.request.shader.color_a,
            color_b: self.request.shader.color_b,
        }
    }
}

#[derive(Debug)]
pub struct EffectPrimitive {
    rgba: Arc<Vec<u8>>,
    width: u32,
    height: u32,
    version: u64,
    effect: u32,
    params: [f32; 4],
    color_a: [f32; 4],
    color_b: [f32; 4],
}

impl Primitive for EffectPrimitive {
    type Pipeline = EffectPipeline;

    fn prepare(
        &self,
        pipeline: &mut EffectPipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let frame = Held { version: self.version, size: [self.width, self.height] };
        pipeline.slot.used = true;
        if let Some(plan) = pipeline.slot.plan(frame, self.rgba.len()) {
            if plan == Upload::Create {
                pipeline.create(device, frame);
            }
            pipeline.write(device, queue, &self.rgba, frame);
        }
        let [tex_w, tex_h] = pipeline.slot.sized.unwrap_or(frame.size);

        let sf = viewport.scale_factor();
        let uniforms = Uniforms {
            bounds: [
                bounds.x * sf,
                bounds.y * sf,
                (bounds.width * sf).max(1.0),
                (bounds.height * sf).max(1.0),
            ],
            tex_size: [tex_w.max(1) as f32, tex_h.max(1) as f32],
            effect: self.effect,
            out_srgb: u32::from(pipeline.out_srgb),
            params: self.params,
            color_a: self.color_a,
            color_b: self.color_b,
        };
        queue.write_buffer(&pipeline.uniform, 0, bytemuck::bytes_of(&uniforms));
    }

    fn draw(&self, _pipeline: &EffectPipeline, _render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        false
    }

    fn render(
        &self,
        pipeline: &EffectPipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: &Rectangle<u32>,
    ) {
        let Some(bind) = &pipeline.bind else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("skwd effect preview"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_scissor_rect(clip_bounds.x, clip_bounds.y, clip_bounds.width, clip_bounds.height);
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    version: u64,
    size: [u32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Upload {
    Create,
    Write,
}

#[derive(Debug, Default)]
struct Slot {
    held: Option<Held>,
    sized: Option<[u32; 2]>,
    used: bool,
}

impl Slot {
    fn plan(&self, frame: Held, bytes: usize) -> Option<Upload> {
        let [width, height] = frame.size;
        let expected = width as usize * height as usize * RGBA as usize;
        if expected == 0 || bytes != expected {
            return None;
        }
        if self.sized != Some(frame.size) {
            return Some(Upload::Create);
        }
        (self.held != Some(frame)).then_some(Upload::Write)
    }

    fn trim(&mut self) -> bool {
        let idle = !self.used && self.sized.is_some();
        self.used = false;
        if idle {
            *self = Self::default();
        }
        idle
    }
}

pub struct EffectPipeline {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    layout: wgpu::BindGroupLayout,
    out_srgb: bool,
    tex: Option<wgpu::Texture>,
    bind: Option<wgpu::BindGroup>,
    slot: Slot,
    staging: Vec<(wgpu::Buffer, Arc<AtomicBool>)>,
}

impl EffectPipeline {
    fn create(&mut self, device: &wgpu::Device, frame: Held) {
        let [width, height] = frame.size;
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("skwd effect src"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skwd effect bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
        self.tex = Some(tex);
        self.staging.clear();
        self.slot.sized = Some(frame.size);
        self.slot.held = None;
    }

    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, rgba: &[u8], frame: Held) {
        let Some(tex) = &self.tex else { return };
        let [width, height] = frame.size;
        let stride = width * RGBA;
        let padded = stride.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let ready = self.staging.iter().position(|(_, mapped)| mapped.load(Ordering::Acquire));
        let (upload, mapped) = match ready {
            Some(idx) => self.staging.swap_remove(idx),
            None => (
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(UPLOAD),
                    size: u64::from(padded * height),
                    usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: true,
                }),
                Arc::default(),
            ),
        };
        pack(rgba, [stride, padded], &mut upload.slice(..).get_mapped_range_mut());
        upload.unmap();
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(UPLOAD) });
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &upload,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        queue.submit([encoder.finish()]);
        if self.staging.len() < STAGED {
            mapped.store(false, Ordering::Release);
            let done = mapped.clone();
            upload.slice(..).map_async(wgpu::MapMode::Write, move |res| {
                done.store(res.is_ok(), Ordering::Release);
            });
            self.staging.push((upload, mapped));
        }
        self.slot.held = Some(frame);
    }
}

const RGBA: u32 = 4;
const STAGED: usize = 2;
const UPLOAD: &str = "skwd effect upload";

fn pack(rgba: &[u8], [stride, padded]: [u32; 2], mapped: &mut [u8]) {
    let rows = rgba.chunks_exact(stride as usize);
    for (into, row) in mapped.chunks_exact_mut(padded as usize).zip(rows) {
        into[..row.len()].copy_from_slice(row);
    }
}

impl std::fmt::Debug for EffectPipeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EffectPipeline").finish()
    }
}

const EFFECT_SLOTS: Slots = Slots {
    label: "skwd effect layout",
    entries: &[(0, FRAGMENT, UNIFORM), (1, FRAGMENT, PICTURE), (2, FRAGMENT, SAMPLER)],
};

impl Pipeline for EffectPipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skwd effect uniform"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("skwd effect sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            pipeline: Program::Effect.create(device, format),
            uniform,
            sampler,
            layout: EFFECT_SLOTS.layout(device),
            out_srgb: format.is_srgb(),
            tex: None,
            bind: None,
            slot: Slot::default(),
            staging: Vec::new(),
        }
    }

    fn trim(&mut self) {
        if self.slot.trim() {
            self.tex = None;
            self.bind = None;
            self.staging.clear();
        }
    }
}

#[cfg(test)]
#[path = "pipeline_tests.rs"]
mod tests;
