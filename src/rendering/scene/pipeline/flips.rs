use std::sync::{Arc, OnceLock};

use super::bindings::SCENE_SLOTS;
use super::model::ScenePipeline;
use super::shaders::{FLIP_WGSL, ITEM_WGSL};
use crate::contracts::rendering::{FlipGate, INSTANCE_FLAGS, InstanceRaw, RendererSnapshot};
use crate::rendering::programs::{Blueprint, FS_MAIN, Program};

const FLIP_FLOOR: f32 = 0.001;
const TILTED: u32 = 32;
const INSTANCES: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<InstanceRaw>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![
        0 => Float32x4,
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
        4 => Float32x4,
        5 => Float32x4,
        6 => Float32x4,
        7 => Float32x4,
        8 => Uint32x4,
        9 => Float32x4,
        10 => Float32x4,
        11 => Float32x4,
        12 => Float32x4,
        13 => Float32x4,
        14 => Float32x4,
    ],
}];
pub(in crate::rendering) const CARDS: Blueprint = Blueprint {
    label: "skwd item",
    source: ITEM_WGSL,
    entry: FS_MAIN,
    vertices: INSTANCES,
    slots: &SCENE_SLOTS,
    format: None,
    blend: wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
};
pub(in crate::rendering) const FLIPS: Blueprint =
    Blueprint { label: "skwd flip", source: FLIP_WGSL, ..CARDS };

pub(super) enum Flips {
    Idle,
    Due,
    Building(Arc<OnceLock<wgpu::RenderPipeline>>),
    Ready(wgpu::RenderPipeline),
}

impl Flips {
    fn advance(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, gate: &FlipGate) {
        match self {
            Self::Idle => *self = Self::Due,
            Self::Due => {
                log::info!("scene: first frame drawn");
                *self = Self::start(device, format, gate);
            }
            Self::Building(built) => {
                let stopped = Arc::strong_count(built) == 1;
                if stopped || built.get().is_some() {
                    self.finish(device, format);
                }
            }
            Self::Ready(_) => {}
        }
    }

    fn start(device: &wgpu::Device, format: wgpu::TextureFormat, gate: &FlipGate) -> Self {
        let built = Arc::new(OnceLock::new());
        let (device, slot) = (device.clone(), built.clone());
        gate.run(Box::new(move || {
            slot.get_or_init(|| Program::Flips.create(&device, format));
        }));
        Self::Building(built)
    }

    fn finish(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        let create = || Program::Flips.create(device, format);
        *self = match self {
            Self::Idle | Self::Due => Self::Ready(create()),
            Self::Building(built) => Self::Ready(built.get_or_init(create).clone()),
            Self::Ready(_) => return,
        };
    }
}

fn flips(instance: &InstanceRaw) -> bool {
    instance.flip[0] > FLIP_FLOOR
        && instance.misc[0] > 0
        && instance.misc[INSTANCE_FLAGS] & TILTED == 0
}

impl ScenePipeline {
    pub(super) fn sync_flips(
        &mut self,
        device: &wgpu::Device,
        gate: Option<&FlipGate>,
        render: &RendererSnapshot,
    ) {
        if self.cards.ready().is_some() {
            let old = render.transition.iter().flat_map(|trans| trans.old.iter());
            self.flipping = render.instances.iter().chain(old).any(flips);
            if let Some(gate) = gate {
                self.flips.advance(device, self.format, gate);
            }
            if self.flipping {
                self.flips.finish(device, self.format);
            }
        }
        if let Some(gate) = gate {
            gate.hold(!matches!(self.flips, Flips::Ready(_)));
        }
    }

    pub(super) fn card_program(&self) -> Option<&wgpu::RenderPipeline> {
        let cards = self.cards.ready()?;
        Some(match &self.flips {
            Flips::Ready(flips) if self.flipping => flips,
            _ => cards,
        })
    }
}
