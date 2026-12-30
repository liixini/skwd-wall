use std::sync::{Arc, Mutex, PoisonError};

use super::blocks::Blocks;
use super::footage::{FrameLayout, FramePicture};
use super::yuv::{Colour, Yuv};

pub const SECTOR: u32 = 4;
pub const SECTOR_BARE_START: u32 = 8;
pub const SECTOR_BARE_END: u32 = 16;
pub const SECTOR_RIB: u32 = 1_048_576;
pub const SECTOR_SQUEEZE: u32 = 2_097_152;
pub const SECTOR_LINE: u32 = 4_194_304;
pub const SECTOR_LAP_START: u32 = 33_554_432;
pub const SECTOR_LAP_END: u32 = 67_108_864;
pub const SQUEEZE_AXIS: usize = 2;
pub const SQUEEZE_SCALE: usize = 3;
pub const SECTOR_INNER: usize = 0;
pub const SECTOR_HUB_X: usize = 1;
pub const SECTOR_HUB_Y: usize = 2;
pub const SECTOR_REACH: usize = 3;
pub const SECTOR_SPAN: usize = 1;
pub const SECTOR_BEND: usize = 2;
pub const CHAMFER: u32 = 262_144;
pub const SHARP: u32 = 524_288;
pub const FOOTAGE: u32 = 4;
pub const NEAR: u32 = 1;
pub const FAR: u32 = 2;
pub const STAND_IN: u32 = 8_388_608;
pub const HOLE: u32 = 16_777_216;
pub const HOLE_RADIUS: usize = 2;
pub const SHARP_LAYER: usize = 1;
pub const SHARP_LAYER_LIMIT: u32 = 24;
pub const INSTANCE_FLAGS: usize = 3;
pub const BORDER_WIDTH: usize = 1;
pub const OPACITY: usize = 2;
pub const BLUR: usize = 3;
const YUV_NAME: &str = "yuv";
const RGBA_NAME: &str = "rgba";
const BLOCKS_NAME: &str = "blocks";

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct InstanceRaw {
    pub(crate) rect: [f32; 4],
    pub(crate) radii: [f32; 4],
    pub(crate) fill: [f32; 4],
    pub(crate) tint: [f32; 4],
    pub(crate) border: [f32; 4],
    pub(crate) params: [f32; 4],
    pub(crate) uv: [f32; 4],
    pub(crate) crop: [f32; 4],
    pub(crate) misc: [u32; 4],
    pub(crate) flip: [f32; 4],
    pub(crate) shape: [f32; 4],
    pub(crate) quad_a: [f32; 4],
    pub(crate) quad_b: [f32; 4],
    pub(crate) quad_w: [f32; 4],
    pub(crate) quad_l: [f32; 4],
}

impl Default for InstanceRaw {
    fn default() -> Self {
        Self {
            rect: [0.0; 4],
            radii: [0.0; 4],
            fill: [0.0; 4],
            tint: [0.0; 4],
            border: [0.0; 4],
            params: [0.0; 4],
            uv: [0.0, 0.0, 1.0, 1.0],
            crop: [0.0, 0.0, 1.0, 1.0],
            misc: [0; 4],
            flip: [0.0; 4],
            shape: [0.0; 4],
            quad_a: [0.0; 4],
            quad_b: [0.0; 4],
            quad_w: [1.0; 4],
            quad_l: [0.0; 4],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Texels {
    Yuv(Colour),
    Rgba,
    Blocks(Blocks),
}

impl Texels {
    pub fn name(self) -> &'static str {
        match self {
            Self::Yuv(_) => YUV_NAME,
            Self::Rgba => RGBA_NAME,
            Self::Blocks(_) => BLOCKS_NAME,
        }
    }

    pub fn baked(self) -> bool {
        matches!(self, Self::Blocks(_))
    }
}

#[derive(Debug, Clone)]
pub struct SharpStill {
    pub size: [u32; 2],
    pub texels: Texels,
    pub pixels: Arc<Vec<u8>>,
}

impl SharpStill {
    pub fn rgba(size: [u32; 2], pixels: Vec<u8>) -> Self {
        Self { size, texels: Texels::Rgba, pixels: Arc::new(pixels) }
    }

    pub fn blocks(size: [u32; 2], blocks: Blocks, pixels: Vec<u8>) -> Self {
        Self { size, texels: Texels::Blocks(blocks), pixels: Arc::new(pixels) }
    }
}

impl From<Yuv> for SharpStill {
    fn from(Yuv { size, colour, planes }: Yuv) -> Self {
        Self { size, texels: Texels::Yuv(colour), pixels: planes }
    }
}

#[derive(Debug)]
pub struct SharpPicture {
    pub id: u64,
    pub size: [u32; 2],
    pub texels: Texels,
    planes: Mutex<Arc<Vec<u8>>>,
    keep: bool,
}

impl SharpPicture {
    pub fn new(id: u64, still: impl Into<SharpStill>, keep: bool) -> Self {
        let SharpStill { size, texels, pixels } = still.into();
        Self { id, size, texels, planes: Mutex::new(pixels), keep: keep && !texels.baked() }
    }

    pub fn planes(&self) -> Arc<Vec<u8>> {
        self.planes.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn bytes(&self) -> u64 {
        self.planes.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    pub fn rgba(&self) -> Option<Vec<u8>> {
        let pixels = self.planes();
        match self.texels {
            Texels::Yuv(colour) => Some(Yuv::rgba(self.size, colour, &pixels)),
            Texels::Rgba => Some(pixels.as_ref().clone()),
            Texels::Blocks(_) => None,
        }
    }

    pub fn release(&self) {
        if !self.keep {
            *self.planes.lock().unwrap_or_else(PoisonError::into_inner) = Arc::default();
        }
    }
}

#[derive(Debug, Clone)]
pub struct TransSnap {
    pub old: Arc<Vec<InstanceRaw>>,
    pub progress: f32,
    pub kind: u32,
    pub origin: [f32; 2],
    pub accent: [f32; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct SandySnap {
    pub layer_a: u32,
    pub layer_b: u32,
    pub progress: f32,
    pub center: [f32; 2],
    pub hero: [f32; 2],
    pub dir: f32,
    pub seed: f32,
    pub carry: f32,
    pub layer_b2: u32,
    pub layer_b3: u32,
    pub bcut: f32,
    pub bmix: f32,
    pub swirl: f32,
    pub wave: f32,
    pub ring: [f32; 4],
    pub grid: [f32; 2],
    pub res_scale: f32,
    pub video_in: f32,
    pub video_out: f32,
    pub knobs: [f32; 10],
}

#[derive(Debug, Default, Clone)]
pub struct RendererSnapshot {
    pub instances: Vec<InstanceRaw>,
    pub far_layers: u32,
    pub near_layers: u32,
    pub transition: Option<TransSnap>,
    pub clip: Option<[f32; 4]>,
    pub sandy: Option<SandySnap>,
    pub time: f32,
    pub vis: f32,
    pub sharp: Vec<(u32, Arc<SharpPicture>)>,
    pub sharp_layers: u32,
    pub frames: Vec<(u32, Arc<FramePicture>)>,
    pub frame_layout: Option<FrameLayout>,
    pub playing: bool,
    pub still: f32,
    pub keep_planes: bool,
}
