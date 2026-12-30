use iced::widget::shader::Pipeline;

use super::super::atlas;
use super::bindings::{Bindings, SCENE_SLOTS};
use super::cards::{CardPipeline, Recipe};
use super::flips::Flips;
use super::frame_resources::{LABEL as FRAME_LABEL, STAGED, footage_uniform, plane_textures};
use super::model::{BrowserScenePipeline, Globals, ScenePipeline, ThumbFormat};
use super::sandy_resources::{BLIT_SLOTS, SANDY_SLOTS, make_sandy_uniform};
use super::still_arrays::idle_arrays;
use super::textures::{
    PREVIEW_USAGE, SHARP_IDLE, make_array_texture, make_near_texture, make_preview_texture,
    make_sharp_planes, make_sharp_rgba, make_sharp_slots,
};
use super::transition_resources::{TRANSITION_SLOTS, make_transition_uniform};
use crate::contracts::rendering::InstanceRaw;

const INITIAL_INSTANCES: usize = 128;

impl Pipeline for ScenePipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::create(device, format, ThumbFormat::Compressed)
    }
}

impl ScenePipeline {
    fn create(device: &wgpu::Device, format: wgpu::TextureFormat, thumbs: ThumbFormat) -> Self {
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skwd globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_layout = SCENE_SLOTS.layout(device);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("skwd sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let compressed = crate::contracts::preview::compressed_thumbnails();
        let bc = matches!(thumbs, ThumbFormat::Compressed)
            && compressed
            && device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let budget = match thumbs {
            ThumbFormat::Compressed => atlas::budget(bc),
            ThumbFormat::Rgba => atlas::browser_budget(compressed),
        };
        let near_format = if bc {
            wgpu::TextureFormat::Bc7RgbaUnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8UnormSrgb
        };
        let far_format = if bc {
            wgpu::TextureFormat::Bc1RgbaUnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8UnormSrgb
        };
        log::info!(
            "thumbnail atlas formats: near={near_format:?}, far={far_format:?}, device_bc={}",
            device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
        );
        let atlas_size = budget.size;
        let near_layers = budget.near_init_layers;
        let far_layers = budget.far_initial_layers;
        let near_tex = make_near_texture(device, near_format, near_layers);
        let far_tex =
            make_array_texture(device, far_layers, "skwd far atlas", far_format, atlas_size);
        let preview_tex = make_preview_texture(device, "skwd preview", PREVIEW_USAGE);

        let sharp_planes = make_sharp_planes(device, SHARP_IDLE, 1);
        let sharp_rgba = make_sharp_rgba(device, SHARP_IDLE, 1);
        let sharp_blocks = idle_arrays(device);
        let sharp_slots = make_sharp_slots(device);
        let footage = footage_uniform(device);
        let blank = plane_textures(device, FRAME_LABEL, SHARP_IDLE, 1, STAGED);
        let bind_group = Self::build_bind_group(
            device,
            &Bindings {
                layout: &bind_layout,
                globals: &globals,
                near: &near_tex,
                far: &far_tex,
                preview: &preview_tex,
                sharp: sharp_planes.each_ref(),
                rgba: &sharp_rgba,
                blocks: &sharp_blocks,
                slots: &sharp_slots,
                sampler: &sampler,
                footage: &footage,
                planes: blank.each_ref(),
                blur: &near_tex,
            },
        );

        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skwd instances"),
            size: (std::mem::size_of::<InstanceRaw>() * INITIAL_INSTANCES) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instance_capacity = instances.size();
        let old_instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skwd old instances"),
            size: (std::mem::size_of::<InstanceRaw>() * INITIAL_INSTANCES) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let old_capacity = old_instances.size();

        let trans_layout = TRANSITION_SLOTS.layout(device);
        let trans_uniform = make_transition_uniform(device);
        let sandy_layout = SANDY_SLOTS.layout(device);
        let sandy_uniform = make_sandy_uniform(device);
        let blit_layout = BLIT_SLOTS.layout(device);
        Self {
            cards: CardPipeline::Waiting(Recipe { device: device.clone(), format }),
            flips: Flips::Idle,
            flipping: false,
            globals,
            bind_layout,
            bind_group,
            sampler,
            near_tex,
            far_tex,
            preview_tex,
            sharp_planes,
            sharp_rgba,
            sharp_blocks,
            sharp_extent: SHARP_IDLE,
            sharp_slots,
            slots: bytemuck::Zeroable::zeroed(),
            sharp_ids: Vec::new(),
            sharp_missed: std::collections::HashSet::new(),
            frames: None,
            staging: None,
            footage,
            showing: [None, None],
            spare: Vec::new(),
            live: None,
            fed: false,
            blank,
            out_copy: false,
            near_format,
            far_format,
            atlas_size,
            near_cap: budget.near_cap,
            near_grow_chunk: budget.near_grow_chunk,
            near_layers,
            near_writes: vec![0; near_layers as usize],
            blur: None,
            blur_pipeline: None,
            blur_mask: [0; 2],
            far_layers,
            instances,
            instance_capacity,
            instance_count: 0,
            old_instances,
            old_capacity,
            old_count: 0,
            format,
            targets: None,
            trans_pipeline: None,
            trans_layout,
            trans_uniform,
            sandy_layout,
            sandy_uniform,
            sandy_pipeline: None,
            sandy_bind: None,
            sandy_target: None,
            blit_layout,
            sandy_blit_pipeline: None,
            sandy_blit_bind: None,
            trans_bind: None,
            last_main: None,
            last_old: None,
            embedded_origin: [0.0, 0.0],
            view: [0.0, 0.0, 0.0, 0.0],
        }
    }
}

impl Pipeline for BrowserScenePipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self(ScenePipeline::create(device, format, ThumbFormat::Rgba))
    }
}
