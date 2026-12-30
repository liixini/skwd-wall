use std::any::Any;
use std::ffi::{CStr, c_void};
use std::sync::Arc;

use ash::vk;

pub type Wrapped = dyn Any + Send + Sync;

pub const VIDEO_MAINTENANCE2: &CStr = c"VK_KHR_video_maintenance2";
pub const VIDEO_DECODE_VP9: &CStr = c"VK_KHR_video_decode_vp9";
pub const DECODE_VP9: vk::VideoCodecOperationFlagsKHR =
    vk::VideoCodecOperationFlagsKHR::from_raw(0x8);
pub const MAINTENANCE2_FEATURES: vk::StructureType = vk::StructureType::from_raw(1_000_586_000);
pub const VP9_FEATURES: vk::StructureType = vk::StructureType::from_raw(1_000_514_000);

#[repr(C)]
pub struct VideoFeature {
    pub s_type: vk::StructureType,
    pub p_next: *mut c_void,
    pub enabled: vk::Bool32,
}

unsafe impl vk::ExtendsPhysicalDeviceFeatures2 for VideoFeature {}
unsafe impl vk::ExtendsDeviceCreateInfo for VideoFeature {}

impl VideoFeature {
    pub fn new(s_type: vk::StructureType, enabled: bool) -> Self {
        Self { s_type, p_next: std::ptr::null_mut(), enabled: enabled.into() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageState {
    pub layout: vk::ImageLayout,
    pub access: vk::AccessFlags2,
    pub semaphore: vk::Semaphore,
    pub value: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct RawImage {
    pub image: vk::Image,
    pub size: [u32; 2],
    pub state: ImageState,
}

pub trait Wrapper: Send + Sync {
    fn wrap(&self, image: &RawImage) -> Result<(Box<Wrapped>, ImageState), String>;
    fn release(&self, wraps: Vec<Arc<Wrapped>>);
}

pub trait DeviceFrame: Send + Sync {
    fn wrap(&self) -> &Wrapped;
    fn submit(&self, draw: &mut dyn FnMut(ImageState) -> Option<ImageState>);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoQueue {
    pub family: u32,
    pub flags: vk::QueueFlags,
    pub video: vk::VideoCodecOperationFlagsKHR,
}

pub struct VideoDevice {
    pub entry: vk::PFN_vkGetInstanceProcAddr,
    pub instance: vk::Instance,
    pub physical: vk::PhysicalDevice,
    pub device: vk::Device,
    pub instance_extensions: Vec<&'static CStr>,
    pub device_extensions: Vec<&'static CStr>,
    pub queues: Vec<VideoQueue>,
    pub wrapper: Arc<dyn Wrapper>,
}
