use super::footage_resources::PLAYING;
use super::model::ScenePipeline;
use super::still_arrays::StillArrays;
use super::textures::{
    BLUR_COPY_BINDING, FOOTAGE_BINDING, FOOTAGE_CHROMA_BINDING, FOOTAGE_LUMA_BINDING,
    SHARP_BINDING, SHARP_CHROMA_BINDING, SHARP_RGBA_BINDING, SHARP_SLOTS_BINDING,
    STILLS_FHD_BINDING, STILLS_NATIVE_BINDING, STILLS_QHD_BINDING, STILLS_UHD_BINDING,
};
use crate::rendering::programs::{ATLAS, EVERY_STAGE, FRAGMENT, PICTURE, SAMPLER, Slots, UNIFORM};

pub(super) const SCENE_SLOTS: Slots = Slots {
    label: "skwd scene layout",
    entries: &[
        (0, EVERY_STAGE, UNIFORM),
        (1, FRAGMENT, ATLAS),
        (2, FRAGMENT, ATLAS),
        (3, FRAGMENT, SAMPLER),
        (4, FRAGMENT, PICTURE),
        (SHARP_BINDING, FRAGMENT, ATLAS),
        (SHARP_CHROMA_BINDING, FRAGMENT, ATLAS),
        (SHARP_RGBA_BINDING, FRAGMENT, ATLAS),
        (STILLS_NATIVE_BINDING, FRAGMENT, ATLAS),
        (STILLS_UHD_BINDING, FRAGMENT, ATLAS),
        (STILLS_QHD_BINDING, FRAGMENT, ATLAS),
        (STILLS_FHD_BINDING, FRAGMENT, ATLAS),
        (SHARP_SLOTS_BINDING, FRAGMENT, UNIFORM),
        (FOOTAGE_BINDING, FRAGMENT, UNIFORM),
        (FOOTAGE_LUMA_BINDING, FRAGMENT, PICTURE),
        (FOOTAGE_CHROMA_BINDING, FRAGMENT, PICTURE),
        (BLUR_COPY_BINDING, FRAGMENT, ATLAS),
    ],
};

pub(super) struct Bindings<'a> {
    pub(super) layout: &'a wgpu::BindGroupLayout,
    pub(super) globals: &'a wgpu::Buffer,
    pub(super) near: &'a wgpu::Texture,
    pub(super) far: &'a wgpu::Texture,
    pub(super) preview: &'a wgpu::Texture,
    pub(super) sharp: [&'a wgpu::Texture; 2],
    pub(super) rgba: &'a wgpu::Texture,
    pub(super) blocks: &'a StillArrays,
    pub(super) slots: &'a wgpu::Buffer,
    pub(super) sampler: &'a wgpu::Sampler,
    pub(super) footage: &'a wgpu::Buffer,
    pub(super) planes: [&'a wgpu::Texture; 2],
    pub(super) blur: &'a wgpu::Texture,
}

impl ScenePipeline {
    pub(super) fn rebind(&mut self, device: &wgpu::Device) {
        self.bind_group = Self::build_bind_group(
            device,
            &Bindings {
                layout: &self.bind_layout,
                globals: &self.globals,
                near: &self.near_tex,
                far: &self.far_tex,
                preview: &self.preview_tex,
                sharp: self.sharp_planes.each_ref(),
                rgba: &self.sharp_rgba,
                blocks: &self.sharp_blocks,
                slots: &self.sharp_slots,
                sampler: &self.sampler,
                footage: &self.footage,
                planes: self.footage_planes(PLAYING),
                blur: self.blur.as_ref().map_or(&self.near_tex, |copies| &copies.texture),
            },
        );
    }

    pub(super) fn build_bind_group(
        device: &wgpu::Device,
        bindings: &Bindings<'_>,
    ) -> wgpu::BindGroup {
        let array = wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        };
        let flat = wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            ..Default::default()
        };
        let near_view = bindings.near.create_view(&array);
        let far_view = bindings.far.create_view(&array);
        let preview_view = bindings.preview.create_view(&flat);
        let [sharp_luma, sharp_chroma] = bindings.sharp.map(|plane| plane.create_view(&array));
        let sharp_rgba = bindings.rgba.create_view(&array);
        let [native, uhd, qhd, fhd] =
            bindings.blocks.each_ref().map(|still| still.create_view(&array));
        let [luma_view, chroma_view] = bindings.planes.map(|plane| plane.create_view(&flat));
        let blur_view = bindings.blur.create_view(&array);
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skwd scene bind"),
            layout: bindings.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: bindings.globals.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&near_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&far_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(bindings.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&preview_view),
                },
                wgpu::BindGroupEntry {
                    binding: SHARP_BINDING,
                    resource: wgpu::BindingResource::TextureView(&sharp_luma),
                },
                wgpu::BindGroupEntry {
                    binding: SHARP_CHROMA_BINDING,
                    resource: wgpu::BindingResource::TextureView(&sharp_chroma),
                },
                wgpu::BindGroupEntry {
                    binding: SHARP_RGBA_BINDING,
                    resource: wgpu::BindingResource::TextureView(&sharp_rgba),
                },
                wgpu::BindGroupEntry {
                    binding: STILLS_NATIVE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&native),
                },
                wgpu::BindGroupEntry {
                    binding: STILLS_UHD_BINDING,
                    resource: wgpu::BindingResource::TextureView(&uhd),
                },
                wgpu::BindGroupEntry {
                    binding: STILLS_QHD_BINDING,
                    resource: wgpu::BindingResource::TextureView(&qhd),
                },
                wgpu::BindGroupEntry {
                    binding: STILLS_FHD_BINDING,
                    resource: wgpu::BindingResource::TextureView(&fhd),
                },
                wgpu::BindGroupEntry {
                    binding: SHARP_SLOTS_BINDING,
                    resource: bindings.slots.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: FOOTAGE_BINDING,
                    resource: bindings.footage.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: FOOTAGE_LUMA_BINDING,
                    resource: wgpu::BindingResource::TextureView(&luma_view),
                },
                wgpu::BindGroupEntry {
                    binding: FOOTAGE_CHROMA_BINDING,
                    resource: wgpu::BindingResource::TextureView(&chroma_view),
                },
                wgpu::BindGroupEntry {
                    binding: BLUR_COPY_BINDING,
                    resource: wgpu::BindingResource::TextureView(&blur_view),
                },
            ],
        })
    }
}
