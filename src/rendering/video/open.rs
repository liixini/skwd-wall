use std::ffi::CStr;
use std::sync::{Arc, Mutex, PoisonError};

use ash::vk;
use wgpu::hal::api::Vulkan;

use super::bind::Binder;
use crate::contracts::rendering::{
    DECODE_VP9, MAINTENANCE2_FEATURES, VIDEO_DECODE_VP9, VIDEO_MAINTENANCE2, VP9_FEATURES,
    VideoDevice, VideoFeature, VideoQueue,
};

const GRAPHICS_FAMILY: u32 = 0;
const PRIORITY: [f32; 1] = [1.0];
const API: u32 = vk::API_VERSION_1_3;
const VIDEO: [&CStr; 2] = [ash::khr::video_queue::NAME, ash::khr::video_decode_queue::NAME];
const CODECS: [(&CStr, vk::VideoCodecOperationFlagsKHR); 4] = [
    (ash::khr::video_decode_av1::NAME, vk::VideoCodecOperationFlagsKHR::DECODE_AV1),
    (ash::khr::video_decode_h265::NAME, vk::VideoCodecOperationFlagsKHR::DECODE_H265),
    (ash::khr::video_decode_h264::NAME, vk::VideoCodecOperationFlagsKHR::DECODE_H264),
    (VIDEO_DECODE_VP9, DECODE_VP9),
];
const SIDE_QUEUES: vk::QueueFlags = vk::QueueFlags::from_raw(
    vk::QueueFlags::GRAPHICS.as_raw()
        | vk::QueueFlags::COMPUTE.as_raw()
        | vk::QueueFlags::VIDEO_DECODE_KHR.as_raw()
        | vk::QueueFlags::VIDEO_ENCODE_KHR.as_raw(),
);

static OPENED: Mutex<Option<Arc<VideoDevice>>> = Mutex::new(None);

pub fn shared() -> Option<Arc<VideoDevice>> {
    OPENED.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn open(
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
) -> Option<(wgpu::Device, wgpu::Queue)> {
    let plan = match plan(adapter) {
        Ok(plan) => plan,
        Err(reason) => {
            log::info!("footage: copy route, {reason}");
            return None;
        }
    };
    match create(adapter, descriptor, plan) {
        Ok(opened) => {
            log::info!("footage: copy-free route, decoding on the picker device");
            Some(opened)
        }
        Err(error) => {
            log::warn!("footage: copy route, picker device with video queues failed: {error}");
            None
        }
    }
}

struct Plan {
    extensions: Vec<&'static CStr>,
    queues: Vec<VideoQueue>,
    maintenance: [bool; 2],
    vp9: bool,
}

fn plan(adapter: &wgpu::Adapter) -> Result<Plan, &'static str> {
    if !adapter.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12) {
        return Err("no NV12 textures");
    }
    let hal = unsafe { adapter.as_hal::<Vulkan>() }.ok_or("not a Vulkan adapter")?;
    let instance = hal.shared_instance();
    let caps = hal.physical_device_capabilities();
    if instance.instance_api_version() < API || caps.properties().api_version < API {
        return Err("no Vulkan 1.3");
    }
    if !VIDEO.iter().all(|name| caps.supports_extension(name)) {
        return Err("no video decode queue extension");
    }
    let mut v12 = vk::PhysicalDeviceVulkan12Features::default();
    let mut v13 = vk::PhysicalDeviceVulkan13Features::default();
    let mut first = vk::PhysicalDeviceVideoMaintenance1FeaturesKHR::default();
    let mut second = VideoFeature::new(MAINTENANCE2_FEATURES, false);
    let mut vp9 = VideoFeature::new(VP9_FEATURES, false);
    let mut features = vk::PhysicalDeviceFeatures2::default()
        .push_next(&mut v12)
        .push_next(&mut v13)
        .push_next(&mut first)
        .push_next(&mut second)
        .push_next(&mut vp9);
    let raw = instance.raw_instance();
    let physical = hal.raw_physical_device();
    unsafe { raw.get_physical_device_features2(physical, &mut features) };
    let codecs: Vec<_> = CODECS
        .iter()
        .filter(|(name, op)| {
            caps.supports_extension(name) && (*op != DECODE_VP9 || vp9.enabled == vk::TRUE)
        })
        .collect();
    let ops =
        codecs.iter().fold(vk::VideoCodecOperationFlagsKHR::empty(), |ops, codec| ops | codec.1);
    let maintenance = [
        caps.supports_extension(ash::khr::video_maintenance1::NAME)
            && first.video_maintenance1 == vk::TRUE,
        caps.supports_extension(VIDEO_MAINTENANCE2) && second.enabled == vk::TRUE,
    ];
    if v12.timeline_semaphore == vk::FALSE || v13.synchronization2 == vk::FALSE {
        return Err("no timeline semaphores or synchronization2");
    }
    let families = families(raw, physical);
    if !families.first().is_some_and(|first| first.flags.contains(vk::QueueFlags::GRAPHICS)) {
        return Err("first queue family is not graphics");
    }
    let decode = families
        .iter()
        .find(|family| {
            family.family != GRAPHICS_FAMILY
                && family.flags.contains(vk::QueueFlags::VIDEO_DECODE_KHR)
                && family.video.intersects(ops)
        })
        .ok_or("no video decode queue for a supported codec")?;
    let compute = families
        .iter()
        .find(|family| {
            family.family != GRAPHICS_FAMILY && family.flags.contains(vk::QueueFlags::COMPUTE)
        })
        .ok_or("no compute queue beside the graphics queue")?;
    let transfer = families.iter().find(|family| {
        family.flags.contains(vk::QueueFlags::TRANSFER) && !family.flags.intersects(SIDE_QUEUES)
    });
    let mut queues = vec![
        VideoQueue { video: decode.video & ops, ..*decode },
        VideoQueue { flags: vk::QueueFlags::COMPUTE | vk::QueueFlags::TRANSFER, ..*compute },
    ];
    queues.extend(
        transfer.map(|transfer| VideoQueue { flags: vk::QueueFlags::TRANSFER, ..*transfer }),
    );
    queues.push(VideoQueue {
        family: GRAPHICS_FAMILY,
        flags: vk::QueueFlags::GRAPHICS,
        video: vk::VideoCodecOperationFlagsKHR::empty(),
    });
    let optional = [ash::khr::video_maintenance1::NAME, VIDEO_MAINTENANCE2];
    let enabled = optional.into_iter().zip(maintenance).filter_map(|(name, on)| on.then_some(name));
    let extensions =
        VIDEO.into_iter().chain(codecs.iter().map(|codec| codec.0)).chain(enabled).collect();
    Ok(Plan { extensions, queues, maintenance, vp9: ops.contains(DECODE_VP9) })
}

fn families(raw: &ash::Instance, physical: vk::PhysicalDevice) -> Vec<VideoQueue> {
    let count = unsafe { raw.get_physical_device_queue_family_properties2_len(physical) };
    let mut video = vec![vk::QueueFamilyVideoPropertiesKHR::default(); count];
    let mut properties: Vec<_> = video
        .iter_mut()
        .map(|video| vk::QueueFamilyProperties2::default().push_next(video))
        .collect();
    unsafe { raw.get_physical_device_queue_family_properties2(physical, &mut properties) };
    let flags: Vec<_> =
        properties.iter().map(|family| family.queue_family_properties.queue_flags).collect();
    drop(properties);
    (0u32..)
        .zip(flags)
        .zip(video)
        .map(|((family, flags), video)| VideoQueue {
            family,
            flags,
            video: video.video_codec_operations,
        })
        .collect()
}

fn create(
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
    plan: Plan,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let features = descriptor.required_features | wgpu::Features::TEXTURE_FORMAT_NV12;
    let mut sync2 = vk::PhysicalDeviceSynchronization2Features::default().synchronization2(true);
    let [first, second] = plan.maintenance;
    let mut first =
        vk::PhysicalDeviceVideoMaintenance1FeaturesKHR::default().video_maintenance1(first);
    let mut second = VideoFeature::new(MAINTENANCE2_FEATURES, second);
    let mut vp9 = VideoFeature::new(VP9_FEATURES, plan.vp9);
    let mut side: Vec<u32> = plan
        .queues
        .iter()
        .map(|queue| queue.family)
        .filter(|family| *family != GRAPHICS_FAMILY)
        .collect();
    side.sort_unstable();
    side.dedup();
    let extensions = plan.extensions.clone();
    let callback: Box<wgpu::hal::vulkan::CreateDeviceCallback<'_>> = Box::new(|args| {
        for name in extensions {
            if !args.extensions.contains(&name) {
                args.extensions.push(name);
            }
        }
        for family in side {
            let queue = vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&PRIORITY);
            args.queue_create_infos.push(queue);
        }
        let mut info = std::mem::take(args.create_info).push_next(&mut sync2);
        if first.video_maintenance1 == vk::TRUE {
            info = info.push_next(&mut first);
        }
        if second.enabled == vk::TRUE {
            info = info.push_next(&mut second);
        }
        if vp9.enabled == vk::TRUE {
            info = info.push_next(&mut vp9);
        }
        *args.create_info = info;
    });
    let hal = unsafe { adapter.as_hal::<Vulkan>() }.ok_or("not a Vulkan adapter")?;
    let opened =
        unsafe { hal.open_with_callback(features, &descriptor.memory_hints, Some(callback)) }
            .map_err(|error| error.to_string())?;
    drop(hal);
    let descriptor = wgpu::DeviceDescriptor { required_features: features, ..descriptor.clone() };
    let (device, queue) = unsafe { adapter.create_device_from_hal::<Vulkan>(opened, &descriptor) }
        .map_err(|error| error.to_string())?;
    let video = publish(&device, &queue, plan.queues).ok_or("no Vulkan device behind wgpu")?;
    *OPENED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(video));
    Ok((device, queue))
}

fn publish(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    queues: Vec<VideoQueue>,
) -> Option<VideoDevice> {
    let hal = unsafe { device.as_hal::<Vulkan>() }?;
    if hal.queue_family_index() != GRAPHICS_FAMILY {
        return None;
    }
    let instance = hal.shared_instance();
    let raw = hal.raw_device().clone();
    Some(VideoDevice {
        entry: instance.entry().static_fn().get_instance_proc_addr,
        instance: instance.raw_instance().handle(),
        physical: hal.raw_physical_device(),
        device: raw.handle(),
        instance_extensions: instance.extensions().to_vec(),
        device_extensions: hal.enabled_device_extensions().to_vec(),
        queues,
        wrapper: Arc::new(Binder::new(device.clone(), queue.clone(), raw)),
    })
}
