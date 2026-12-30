use super::model::{ScenePipeline, TransUniformRaw, TransitionTargets};
use super::shaders::TRANSITION_WGSL;
use crate::rendering::programs::{
    Blueprint, EVERY_STAGE, FRAGMENT, FS_MAIN, PICTURE, Program, SAMPLER, Slots, UNIFORM,
};

pub(in crate::rendering) const TRANSITION: Blueprint = Blueprint {
    label: "skwd transition",
    source: TRANSITION_WGSL,
    entry: FS_MAIN,
    vertices: &[],
    slots: &TRANSITION_SLOTS,
    format: None,
    blend: wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
};

pub(super) const TRANSITION_SLOTS: Slots = Slots {
    label: "skwd transition layout",
    entries: &[
        (0, EVERY_STAGE, UNIFORM),
        (1, FRAGMENT, PICTURE),
        (2, FRAGMENT, PICTURE),
        (3, FRAGMENT, SAMPLER),
    ],
};

pub(super) fn make_transition_uniform(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("skwd transition uniform"),
        size: std::mem::size_of::<TransUniformRaw>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl ScenePipeline {
    pub(super) fn release_transition_targets(&mut self) {
        self.trans_bind = None;
        self.targets = None;
    }

    pub(super) fn ensure_transition_pipeline(&mut self, device: &wgpu::Device) {
        if self.trans_pipeline.is_none() {
            self.trans_pipeline = Some(Program::Transition.create(device, self.format));
        }
    }

    pub(super) fn ensure_transition_targets(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) {
        if let Some(targets) = &self.targets
            && targets.width == width
            && targets.height == height
        {
            return;
        }
        let make = |label: &str| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let a_view = make("skwd transition a");
        let b_view = make("skwd transition b");
        self.trans_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skwd transition bind"),
            layout: &self.trans_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.trans_uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&a_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&b_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
        self.targets = Some(TransitionTargets { a_view, b_view, width, height });
    }
}
