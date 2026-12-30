use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::ManuallyDrop;
use std::sync::{Arc, Mutex, PoisonError};

use ash::vk;
use ash::vk::Handle;
use ff::ffi;
use ffmpeg_the_third as ff;
use paper_ffvk::{DeviceQueue, LegacyQueues, LockedFrame};

use crate::contracts::rendering::{
    Colour, DeviceFrame, ImageState, MAINTENANCE2_FEATURES, Pixels, Planes, RawImage,
    VIDEO_DECODE_VP9, VIDEO_MAINTENANCE2, VP9_FEATURES, VideoDevice, VideoFeature, VideoQueue,
    Wrapped, Wrapper,
};

const NV12: vk::Format = vk::Format::G8_B8R8_2PLANE_420_UNORM;
const PLANAR: usize = 1;
const PLANE: usize = 0;
const NO_QUEUE: i32 = -1;
const NO_QUEUE_LOCK: usize = 0;

type WrapFn = unsafe extern "C" fn(*mut c_void, *const ffi::AVFrame, c_int, c_int) -> c_int;
type ReleaseFn = unsafe extern "C" fn(*mut c_void);

unsafe extern "C" {
    fn skwd_footage_sampled(frames: *mut ffi::AVBufferRef);
    fn skwd_footage_borrow(
        frames: *mut ffi::AVBufferRef,
        wrap: WrapFn,
        release: ReleaseFn,
        opaque: *mut c_void,
    ) -> c_int;
    fn skwd_footage_format(frames: *const ffi::AVBufferRef) -> i32;
    fn skwd_footage_owner(frame: *const ffi::AVFrame) -> *mut c_void;
}

fn state(frame: &LockedFrame<'_>) -> ImageState {
    ImageState {
        layout: frame.layout(PLANE),
        access: frame.access(PLANE),
        semaphore: frame.semaphore(PLANE),
        value: frame.semaphore_value(PLANE),
    }
}

fn commit(frame: LockedFrame<'_>, state: &ImageState) {
    frame.commit(PLANE, state.layout, state.access, state.value);
}

struct Features {
    root: vk::PhysicalDeviceFeatures2<'static>,
    v11: vk::PhysicalDeviceVulkan11Features<'static>,
    v12: vk::PhysicalDeviceVulkan12Features<'static>,
    v13: vk::PhysicalDeviceVulkan13Features<'static>,
    first: vk::PhysicalDeviceVideoMaintenance1FeaturesKHR<'static>,
    second: VideoFeature,
    vp9: VideoFeature,
    instance: Vec<*const c_char>,
    device: Vec<*const c_char>,
}

impl Features {
    fn enabled(video: &VideoDevice) -> Box<Self> {
        let names = |list: &[&CStr]| list.iter().map(|name| name.as_ptr()).collect();
        let mut owned = Box::new(Self {
            root: vk::PhysicalDeviceFeatures2::default(),
            v11: vk::PhysicalDeviceVulkan11Features::default().sampler_ycbcr_conversion(true),
            v12: vk::PhysicalDeviceVulkan12Features::default().timeline_semaphore(true),
            v13: vk::PhysicalDeviceVulkan13Features::default().synchronization2(true),
            first: vk::PhysicalDeviceVideoMaintenance1FeaturesKHR::default()
                .video_maintenance1(true),
            second: VideoFeature::new(MAINTENANCE2_FEATURES, true),
            vp9: VideoFeature::new(VP9_FEATURES, true),
            instance: names(&video.instance_extensions),
            device: names(&video.device_extensions),
        });
        let on = |name: &CStr| video.device_extensions.contains(&name);
        let mut tail = std::ptr::null_mut();
        if on(VIDEO_DECODE_VP9) {
            tail = (&raw mut owned.vp9).cast();
        }
        if on(VIDEO_MAINTENANCE2) {
            owned.second.p_next = tail;
            tail = (&raw mut owned.second).cast();
        }
        if on(ash::khr::video_maintenance1::NAME) {
            owned.first.p_next = tail;
            tail = (&raw mut owned.first).cast();
        }
        owned.v13.p_next = tail;
        owned.v12.p_next = (&raw mut owned.v13).cast();
        owned.v11.p_next = (&raw mut owned.v12).cast();
        owned.root.p_next = (&raw mut owned.v11).cast();
        owned
    }
}

unsafe extern "C" fn device_free(context: *mut ffi::AVHWDeviceContext) {
    drop(unsafe { Box::from_raw((*context).user_opaque.cast::<Features>()) });
}

fn legacy(queues: &[VideoQueue]) -> LegacyQueues {
    let family = |flag: vk::QueueFlags| {
        queues
            .iter()
            .find(|queue| queue.flags.contains(flag))
            .map_or(NO_QUEUE, |queue| queue.family as i32)
    };
    LegacyQueues {
        graphics: family(vk::QueueFlags::GRAPHICS),
        transfer: family(vk::QueueFlags::TRANSFER),
        compute: family(vk::QueueFlags::COMPUTE),
        encode: NO_QUEUE,
        decode: family(vk::QueueFlags::VIDEO_DECODE_KHR),
    }
}

pub struct Direct {
    device: *mut ffi::AVBufferRef,
    wrapper: Arc<dyn Wrapper>,
}

unsafe impl Send for Direct {}

impl Drop for Direct {
    fn drop(&mut self) {
        unsafe { ffi::av_buffer_unref(&raw mut self.device) };
    }
}

impl Direct {
    pub fn open(video: &VideoDevice) -> Result<Self, ff::Error> {
        let device = unsafe { ffi::av_hwdevice_ctx_alloc(ffi::AVHWDeviceType::VULKAN) };
        if device.is_null() {
            return Err(ff::Error::Other { errno: libc::ENOMEM });
        }
        let direct = Self { device, wrapper: Arc::clone(&video.wrapper) };
        let queues: Vec<DeviceQueue> = video
            .queues
            .iter()
            .map(|queue| DeviceQueue {
                index: queue.family,
                flags: queue.flags,
                video_caps: queue.video,
            })
            .collect();
        let features = Box::into_raw(Features::enabled(video));
        let configured = unsafe {
            let context = (*device).data.cast::<c_void>().cast::<ffi::AVHWDeviceContext>();
            (*context).user_opaque = features.cast();
            (*context).free = Some(device_free);
            paper_ffvk::configure_device(
                (*context).hwctx,
                video.entry as usize,
                video.instance,
                video.physical,
                video.device,
                &(*features).root,
                &(*features).instance,
                &(*features).device,
                &queues,
                &legacy(&video.queues),
                NO_QUEUE_LOCK,
                NO_QUEUE_LOCK,
            )
        };
        if configured.is_none() {
            return Err(ff::Error::Other { errno: libc::EINVAL });
        }
        let code = unsafe { ffi::av_hwdevice_ctx_init(device) };
        if code < 0 {
            return Err(ff::Error::from(code));
        }
        unsafe { paper_ffvk::guard_nvidia_h264(device) };
        Ok(direct)
    }

    pub(super) fn device(&self) -> *mut ffi::AVBufferRef {
        self.device
    }

    pub(super) fn session(&self) -> Session {
        Session { wrapper: Arc::clone(&self.wrapper) }
    }
}

pub(super) struct Session {
    wrapper: Arc<dyn Wrapper>,
}

struct Pool {
    wrapper: Arc<dyn Wrapper>,
    wraps: Mutex<HashMap<u64, Arc<Wrapped>>>,
}

unsafe extern "C" fn wrap(
    opaque: *mut c_void,
    frame: *const ffi::AVFrame,
    width: c_int,
    height: c_int,
) -> c_int {
    let pool = unsafe { &*opaque.cast::<Pool>() };
    let video = ManuallyDrop::new(unsafe { ff::frame::Video::wrap(frame.cast_mut()) });
    let Some(frame) = paper_ffvk::Frame::from_video(&video) else { return 0 };
    let images = frame.image_count();
    if images != PLANAR {
        log::warn!("footage: decoder image has {images} images, wanted one");
        return 0;
    }
    let frame = frame.lock();
    let image = frame.image(PLANE);
    let raw = RawImage {
        image,
        size: [width.unsigned_abs(), height.unsigned_abs()],
        state: state(&frame),
    };
    match pool.wrapper.wrap(&raw) {
        Ok((wrapped, next)) => {
            commit(frame, &next);
            let mut wraps = pool.wraps.lock().unwrap_or_else(PoisonError::into_inner);
            wraps.insert(image.as_raw(), Arc::from(wrapped));
            1
        }
        Err(error) => {
            log::warn!("footage: decoder image not shared: {error}");
            0
        }
    }
}

unsafe extern "C" fn release(opaque: *mut c_void) {
    let pool = unsafe { Box::from_raw(opaque.cast::<Pool>()) };
    let wraps = pool.wraps.into_inner().unwrap_or_else(PoisonError::into_inner);
    pool.wrapper.release(wraps.into_values().collect());
}

pub(super) unsafe extern "C" fn pick(
    context: *mut ffi::AVCodecContext,
    mut offered: *const ffi::AVPixelFormat,
) -> ffi::AVPixelFormat {
    unsafe {
        while *offered != ffi::AVPixelFormat::VULKAN {
            if *offered == ffi::AVPixelFormat::NONE {
                return ffi::AVPixelFormat::NONE;
            }
            offered = offered.add(1);
        }
        let session = &*(*context).opaque.cast::<Session>();
        let Some(mut frames) = parameters(context) else {
            return ffi::AVPixelFormat::NONE;
        };
        let pool = Box::into_raw(Box::new(Pool {
            wrapper: Arc::clone(&session.wrapper),
            wraps: Mutex::default(),
        }));
        if skwd_footage_borrow(frames, wrap, release, pool.cast()) < 0 {
            drop(Box::from_raw(pool));
            ffi::av_buffer_unref(&raw mut frames);
            return ffi::AVPixelFormat::NONE;
        }
        if ffi::av_hwframe_ctx_init(frames) < 0 || skwd_footage_format(frames) != NV12.as_raw() {
            ffi::av_buffer_unref(&raw mut frames);
            return ffi::AVPixelFormat::NONE;
        }
        (*context).hw_frames_ctx = frames;
        ffi::AVPixelFormat::VULKAN
    }
}

unsafe fn parameters(context: *mut ffi::AVCodecContext) -> Option<*mut ffi::AVBufferRef> {
    let mut frames = std::ptr::null_mut();
    let code = unsafe {
        ffi::avcodec_get_hw_frames_parameters(
            context,
            (*context).hw_device_ctx,
            ffi::AVPixelFormat::VULKAN,
            &raw mut frames,
        )
    };
    (code >= 0).then_some(frames)
}

pub(super) unsafe fn sampled(context: *mut ffi::AVCodecContext) -> bool {
    unsafe {
        let Some(mut frames) = parameters(context) else { return false };
        skwd_footage_sampled(frames);
        if ffi::av_hwframe_ctx_init(frames) < 0 {
            ffi::av_buffer_unref(&raw mut frames);
            return false;
        }
        (*context).hw_frames_ctx = frames;
        true
    }
}

pub struct Surface {
    wrap: Arc<Wrapped>,
    video: ff::frame::Video,
    colour: Colour,
}

unsafe impl Send for Surface {}
unsafe impl Sync for Surface {}

pub(super) fn shared(video: &ff::frame::Video) -> bool {
    !unsafe { skwd_footage_owner(video.as_ptr()) }.is_null()
}

impl Surface {
    pub(super) fn new(video: ff::frame::Video, colour: Colour) -> Result<Self, ff::Error> {
        let owner = unsafe { skwd_footage_owner(video.as_ptr()) };
        if owner.is_null() {
            return Err(ff::Error::Bug);
        }
        let pool = unsafe { &*owner.cast::<Pool>() };
        let image = paper_ffvk::Frame::from_video(&video).ok_or(ff::Error::Bug)?.image(PLANE);
        let wraps = pool.wraps.lock().unwrap_or_else(PoisonError::into_inner);
        let wrap = wraps.get(&image.as_raw()).cloned().ok_or(ff::Error::Bug)?;
        drop(wraps);
        Ok(Self { wrap, video, colour })
    }

    fn locked(&self) -> LockedFrame<'_> {
        paper_ffvk::Frame::from_video(&self.video).expect("decoded vulkan frame").lock()
    }
}

impl Planes for Surface {
    fn size(&self) -> [u32; 2] {
        [self.video.width(), self.video.height()]
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Device(self)
    }

    fn colour(&self) -> Colour {
        self.colour
    }
}

impl DeviceFrame for Surface {
    fn wrap(&self) -> &Wrapped {
        &*self.wrap
    }

    fn submit(&self, draw: &mut dyn FnMut(ImageState) -> Option<ImageState>) {
        let frame = self.locked();
        if let Some(next) = draw(state(&frame)) {
            commit(frame, &next);
        }
    }
}
