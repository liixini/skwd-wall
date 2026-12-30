use super::footage_resources::{OUTGOING, PLAYING};
use super::model::{SandyTarget, SandyUniformRaw, ScenePipeline};
use super::shaders::{BLIT_WGSL, SANDY_WGSL};
use super::textures::{
    FOOTAGE_BINDING, FOOTAGE_CHROMA_BINDING, FOOTAGE_LUMA_BINDING, OUTGOING_CHROMA_BINDING,
    OUTGOING_LUMA_BINDING,
};
use crate::rendering::programs::{
    ATLAS, Blueprint, EVERY_STAGE, FRAGMENT, FS_MAIN, PICTURE, Program, SAMPLER, Slots, UNIFORM,
};

pub(in crate::rendering) const SANDY: Blueprint = Blueprint {
    label: "skwd sandy",
    source: SANDY_WGSL,
    entry: FS_MAIN,
    vertices: &[],
    slots: &SANDY_SLOTS,
    format: None,
    blend: wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
};
pub(in crate::rendering) const SANDY_BLIT: Blueprint =
    Blueprint { label: "skwd sandy blit", source: BLIT_WGSL, slots: &BLIT_SLOTS, ..SANDY };

pub(super) const SANDY_SLOTS: Slots = Slots {
    label: "skwd sandy layout",
    entries: &[
        (0, EVERY_STAGE, UNIFORM),
        (1, EVERY_STAGE, ATLAS),
        (2, EVERY_STAGE, SAMPLER),
        (FOOTAGE_BINDING, EVERY_STAGE, UNIFORM),
        (FOOTAGE_LUMA_BINDING, EVERY_STAGE, PICTURE),
        (FOOTAGE_CHROMA_BINDING, EVERY_STAGE, PICTURE),
        (OUTGOING_LUMA_BINDING, EVERY_STAGE, PICTURE),
        (OUTGOING_CHROMA_BINDING, EVERY_STAGE, PICTURE),
    ],
};

pub(super) fn make_sandy_uniform(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("skwd sandy uniform"),
        size: std::mem::size_of::<SandyUniformRaw>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(super) const BLIT_SLOTS: Slots = Slots {
    label: "skwd sandy blit layout",
    entries: &[(0, FRAGMENT, PICTURE), (1, FRAGMENT, SAMPLER)],
};

impl ScenePipeline {
    pub(super) fn release_sandy_target(&mut self) {
        self.sandy_blit_bind = None;
        self.sandy_target = None;
    }

    pub(super) fn ensure_sandy(&mut self, device: &wgpu::Device) {
        if self.sandy_pipeline.is_none() {
            self.sandy_pipeline = Some(Program::Sandy.create(device, self.format));
        }
        if self.sandy_bind.is_none() {
            let near_view = self.near_tex.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            });
            let flat = wgpu::TextureViewDescriptor::default();
            let [luma, chroma] = self.footage_planes(PLAYING).map(|plane| plane.create_view(&flat));
            let [out_luma, out_chroma] =
                self.footage_planes(OUTGOING).map(|plane| plane.create_view(&flat));
            self.sandy_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("skwd sandy bind"),
                layout: &self.sandy_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.sandy_uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&near_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: FOOTAGE_BINDING,
                        resource: self.footage.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: FOOTAGE_LUMA_BINDING,
                        resource: wgpu::BindingResource::TextureView(&luma),
                    },
                    wgpu::BindGroupEntry {
                        binding: FOOTAGE_CHROMA_BINDING,
                        resource: wgpu::BindingResource::TextureView(&chroma),
                    },
                    wgpu::BindGroupEntry {
                        binding: OUTGOING_LUMA_BINDING,
                        resource: wgpu::BindingResource::TextureView(&out_luma),
                    },
                    wgpu::BindGroupEntry {
                        binding: OUTGOING_CHROMA_BINDING,
                        resource: wgpu::BindingResource::TextureView(&out_chroma),
                    },
                ],
            }));
        }
    }

    pub(super) fn ensure_sandy_blit(&mut self, device: &wgpu::Device) {
        if self.sandy_blit_pipeline.is_none() {
            self.sandy_blit_pipeline = Some(Program::SandyBlit.create(device, self.format));
        }
    }

    pub(super) fn ensure_sandy_target(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        if let Some(target) = &self.sandy_target
            && target.width == width
            && target.height == height
        {
            return;
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("skwd sandy target"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.sandy_blit_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skwd sandy blit bind"),
            layout: &self.blit_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
        self.sandy_target = Some(SandyTarget { view, width, height });
    }
}
