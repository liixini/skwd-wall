use std::time::Instant;

use super::effects::EFFECT;
use super::scene::{
    BLUR_COPY, CARDS, FLIPS, FRAME_CHROMA, FRAME_LUMA, SANDY, SANDY_BLIT, SLOT_CHROMA, SLOT_LUMA,
    TRANSITION,
};

const VERTEX_ENTRY: &str = "vs_main";
pub(super) const FS_MAIN: &str = "fs_main";
pub(super) const FRAGMENT: wgpu::ShaderStages = wgpu::ShaderStages::FRAGMENT;
pub(super) const EVERY_STAGE: wgpu::ShaderStages = wgpu::ShaderStages::VERTEX_FRAGMENT;
pub(super) const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};
pub(super) const PICTURE: wgpu::BindingType = sampled(wgpu::TextureViewDimension::D2);
pub(super) const ATLAS: wgpu::BindingType = sampled(wgpu::TextureViewDimension::D2Array);
pub(super) const SAMPLER: wgpu::BindingType =
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
const MS_PER_SECOND: f64 = 1_000.0;

pub(super) struct Slots {
    pub(super) label: &'static str,
    pub(super) entries: &'static [(u32, wgpu::ShaderStages, wgpu::BindingType)],
}

impl Slots {
    pub(super) fn layout(&self, device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let entry = |&(binding, visibility, ty)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let entries: Vec<_> = self.entries.iter().map(entry).collect();
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(self.label),
            entries: &entries,
        })
    }
}

pub(super) struct Blueprint {
    pub(super) label: &'static str,
    pub(super) source: &'static str,
    pub(super) entry: &'static str,
    pub(super) vertices: &'static [wgpu::VertexBufferLayout<'static>],
    pub(super) slots: &'static Slots,
    pub(super) format: Option<wgpu::TextureFormat>,
    pub(super) blend: wgpu::BlendState,
}

const fn sampled(view_dimension: wgpu::TextureViewDimension) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension,
        multisampled: false,
    }
}

macro_rules! programs {
    ($($name:ident => $blueprint:ident),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(super) enum Program {
            $($name),*
        }

        impl Program {
            pub(super) const ALL: &[Self] = &[$(Self::$name),*];

            pub(super) const fn blueprint(self) -> &'static Blueprint {
                match self {
                    $(Self::$name => &$blueprint),*
                }
            }
        }
    };
}

programs! {
    Cards => CARDS,
    Flips => FLIPS,
    Sandy => SANDY,
    SandyBlit => SANDY_BLIT,
    BlurCopy => BLUR_COPY,
    Transition => TRANSITION,
    FrameLuma => FRAME_LUMA,
    FrameChroma => FRAME_CHROMA,
    SlotLuma => SLOT_LUMA,
    SlotChroma => SLOT_CHROMA,
    Effect => EFFECT,
}

impl Program {
    pub(super) fn create(
        self,
        device: &wgpu::Device,
        surface: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        #[cfg(test)]
        tests::CREATED.with_borrow_mut(|created| created.push(self));
        self.blueprint().create(device, surface)
    }
}

impl Blueprint {
    pub(super) fn create(
        &self,
        device: &wgpu::Device,
        surface: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let started = Instant::now();
        let label = Some(self.label);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(self.source.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label,
            bind_group_layouts: &[&self.slots.layout(device)],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(VERTEX_ENTRY),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: self.vertices,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(self.entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format.unwrap_or(surface),
                    blend: Some(self.blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let spent = started.elapsed().as_secs_f64() * MS_PER_SECOND;
        log::info!("gpu: {} pipeline created in {spent:.1} ms", self.label);
        pipeline
    }
}

#[cfg(test)]
#[path = "programs_tests.rs"]
pub(super) mod tests;
