use std::ffi::{CString, c_void};
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Once};
use std::time::{Duration, Instant};

use ff::ffi;
use ffmpeg_the_third as ff;
use paper_geom::Turn;
use paper_swscale::set_colourspace;

use super::clip::{Clip, Frame, Opened, Source};
use super::direct::{self, Direct, Session, Surface};
use super::pace::Cap;
use super::still::{STREAM, coding, colour};
use super::turned;
use crate::contracts::rendering::{CONVERTED, Colour, Pixels, Plane, Planes, VideoDevice};

const HARDWARE: [(ffi::AVHWDeviceType, ffi::AVPixelFormat); 3] = [
    (ffi::AVHWDeviceType::VULKAN, ffi::AVPixelFormat::VULKAN),
    (ffi::AVHWDeviceType::CUDA, ffi::AVPixelFormat::CUDA),
    (ffi::AVHWDeviceType::VAAPI, ffi::AVPixelFormat::VAAPI),
];
const HARDWARE_THREADS: i32 = 1;
const SOFTWARE_THREADS: i32 = 2;
const NATIVE_AV1: &str = "av1";
pub(super) const START_TOLERANCE: Duration = Duration::from_millis(10);
const FALLBACK_PERIOD: Duration = Duration::from_nanos(33_333_333);
const FRAME_FLOOR: usize = 16;
const NV12_COMPONENTS: usize = 3;
const RGBA_CHANNELS: usize = 4;
const STILL_SCALING: ff::software::scaling::Flags = ff::software::scaling::Flags::BILINEAR
    .union(ff::software::scaling::Flags::FULL_CHR_H_INT)
    .union(ff::software::scaling::Flags::ACCURATE_RND);

static INIT: Once = Once::new();

struct Device(*mut ffi::AVBufferRef);

unsafe impl Send for Device {}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe { ffi::av_buffer_unref(&raw mut self.0) };
    }
}

#[derive(Clone, Copy)]
pub(super) enum Hardware<'a> {
    Device(*mut ffi::AVBufferRef, ffi::AVPixelFormat),
    Picker(&'a Direct),
}

#[derive(Default)]
pub struct Devices {
    held: Vec<(ffi::AVHWDeviceType, Option<Device>)>,
    picker: Option<Arc<VideoDevice>>,
    direct: Option<Direct>,
}

impl Devices {
    pub fn new(picker: Option<Arc<VideoDevice>>) -> Self {
        Self { picker, ..Self::default() }
    }

    #[cfg(test)]
    pub fn second_vulkan(&self) -> bool {
        self.held.iter().any(|(kind, _)| *kind == ffi::AVHWDeviceType::VULKAN)
    }

    fn direct(&mut self) -> Option<&Direct> {
        if self.direct.is_none()
            && let Some(picker) = self.picker.take()
        {
            match Direct::open(&picker) {
                Ok(direct) => self.direct = Some(direct),
                Err(error) => {
                    log::warn!("footage: copy route, picker device refused by ffmpeg: {error}");
                }
            }
        }
        self.direct.as_ref()
    }

    fn get(&mut self, kind: ffi::AVHWDeviceType) -> Option<*mut ffi::AVBufferRef> {
        if kind == ffi::AVHWDeviceType::VULKAN {
            return self.direct.as_ref().map(Direct::device);
        }
        let pinned = paper_control::gpu::pinned();
        let foreign = pinned.as_ref().is_some_and(|gpu| gpu.vendor != paper_control::gpu::NVIDIA);
        if kind == ffi::AVHWDeviceType::CUDA && foreign {
            return None;
        }
        if let Some((_, held)) = self.held.iter().find(|(seen, _)| *seen == kind) {
            return held.as_ref().map(|device| device.0);
        }
        let node = match &pinned {
            Some(gpu) if kind == ffi::AVHWDeviceType::VAAPI => {
                Some(CString::new(gpu.render_node()?.into_os_string().into_vec()).ok()?)
            }
            _ => None,
        };
        let mut raw = std::ptr::null_mut();
        let code = unsafe {
            ffi::av_hwdevice_ctx_create(
                &raw mut raw,
                kind,
                node.as_ref().map_or(std::ptr::null(), |node| node.as_ptr()),
                std::ptr::null_mut(),
                0,
            )
        };
        let device = (code >= 0).then_some(Device(raw));
        if device.is_none() {
            log::debug!("footage: no {kind:?} device ({code})");
        }
        self.held.push((kind, device));
        self.held.last().and_then(|(_, held)| held.as_ref()).map(|device| device.0)
    }
}

pub struct Copied {
    pub(super) video: ff::frame::Video,
    back: Sender<ff::frame::Video>,
    pub(super) colour: Colour,
}

impl Drop for Copied {
    fn drop(&mut self) {
        let _ = self.back.send(std::mem::replace(&mut self.video, ff::frame::Video::empty()));
    }
}

pub enum Picture {
    Copied(Copied),
    Shared(Surface),
}

impl Planes for Picture {
    fn size(&self) -> [u32; 2] {
        match self {
            Self::Copied(copied) => [copied.video.width(), copied.video.height()],
            Self::Shared(surface) => surface.size(),
        }
    }

    fn pixels(&self) -> Pixels<'_> {
        match self {
            Self::Copied(Copied { video, .. }) => Pixels::Memory {
                luma: Plane { bytes: video.data(0), stride: video.stride(0) as u32 },
                chroma: Plane { bytes: video.data(1), stride: video.stride(1) as u32 },
            },
            Self::Shared(surface) => surface.pixels(),
        }
    }

    fn colour(&self) -> Colour {
        match self {
            Self::Copied(copied) => copied.colour,
            Self::Shared(surface) => surface.colour(),
        }
    }
}

impl Source for Devices {
    type Clip = Decoder;

    fn open(&mut self, path: &Path, start: Duration) -> Result<Opened<Decoder>, ff::Error> {
        init();
        let first = ff::format::input(path)?;
        let upright = turned::of(&first) == Turn::Upright;
        let mut input = Some(first);
        if let Some(direct) = self.direct()
            && upright
        {
            let opened = input.take().map_or_else(|| ff::format::input(path), Ok)?;
            match Decoder::first(opened, start, Some(Hardware::Picker(direct))) {
                Ok(opened) => return Ok(opened),
                Err(error) => {
                    log::debug!("footage: picker device refused {}: {error}", path.display());
                }
            }
        }
        for (kind, format) in HARDWARE {
            let Some(device) = self.get(kind) else { continue };
            let opened = input.take().map_or_else(|| ff::format::input(path), Ok)?;
            match Decoder::first(opened, start, Some(Hardware::Device(device, format))) {
                Ok(opened) => return Ok(opened),
                Err(error) => log::debug!("footage: {kind:?} refused {}: {error}", path.display()),
            }
        }
        let opened = input.take().map_or_else(|| ff::format::input(path), Ok)?;
        Decoder::first(opened, start, None)
    }

    fn demote(&mut self) {
        if self.direct.take().is_some() {
            log::warn!("footage: copy route from now on, a picker device session failed");
        }
    }
}

pub(super) fn init() {
    INIT.call_once(|| {
        if let Err(error) = ff::init() {
            log::warn!("footage: ffmpeg init failed: {error}");
        }
        ff::util::log::set_level(ff::util::log::Level::Fatal);
    });
}

fn nv12_bytes(width: u32, height: u32) -> usize {
    (width as usize * height as usize * NV12_COMPONENTS).div_ceil(2)
}

pub fn still(path: &Path, start: Duration) -> Option<image::RgbaImage> {
    match first_rgba(path, start) {
        Ok(picture) => picture,
        Err(error) => {
            log::warn!("footage: {} has no still: {error}", path.display());
            None
        }
    }
}

fn first_rgba(path: &Path, start: Duration) -> Result<Option<image::RgbaImage>, ff::Error> {
    init();
    let (_, frame) = Decoder::first(ff::format::input(path)?, start, None)?;
    let Picture::Copied(Copied { video, colour, .. }) = &frame.picture else { return Ok(None) };
    let (width, height) = (video.width(), video.height());
    let mut scaler = ff::software::scaling::Context::get(
        video.format(),
        width,
        height,
        ff::format::Pixel::RGBA,
        width,
        height,
        STILL_SCALING,
    )?;
    set_colourspace(&mut scaler, coding(*colour), coding(CONVERTED));
    let mut rgba = ff::frame::Video::empty();
    scaler.run(video, &mut rgba)?;
    let row = width as usize * RGBA_CHANNELS;
    let mut pixels = Vec::with_capacity(row * height as usize);
    for line in rgba.data(0).chunks(rgba.stride(0)).take(height as usize) {
        pixels.extend_from_slice(&line[..row]);
    }
    Ok(image::RgbaImage::from_raw(width, height, pixels))
}

pub fn still_cost(path: &Path) -> Option<([u32; 2], u64)> {
    init();
    let input = ff::format::input(path).ok()?;
    let stream = input.streams().best(ff::media::Type::Video)?;
    let context = ff::codec::context::Context::from_parameters(stream.parameters()).ok()?;
    let video = context.decoder().video().ok()?;
    let (width, height) = (video.width(), video.height());
    let decoding = nv12_bytes(width, height) * FRAME_FLOOR;
    Some(([width, height], decoding as u64))
}

struct Turned {
    turn: Turn,
    back: Sender<ff::frame::Video>,
    spare: Receiver<ff::frame::Video>,
}

pub struct Decoder {
    input: ff::format::context::Input,
    stream: usize,
    tick: f64,
    origin: i64,
    period: Duration,
    codec: ff::decoder::Video,
    scaler: Option<ff::software::scaling::Context>,
    staging: ff::frame::Video,
    spare: Receiver<ff::frame::Video>,
    back: Sender<ff::frame::Video>,
    skip: Duration,
    cap: Cap,
    ended: bool,
    moved: Duration,
    hardware: bool,
    in_place: bool,
    turned: Option<Turned>,
    pub(super) colour: Colour,
    session: Option<Box<Session>>,
    #[cfg(test)]
    observed: Option<ff::Packet>,
}

impl Decoder {
    pub(super) fn first(
        input: ff::format::context::Input,
        start: Duration,
        hardware: Option<Hardware<'_>>,
    ) -> Result<Opened<Self>, ff::Error> {
        let mut decoder = Self::with(input, hardware)?;
        let frame = decoder.restart(start)?;
        Ok((decoder, frame))
    }

    pub(super) fn with(
        input: ff::format::context::Input,
        hardware: Option<Hardware<'_>>,
    ) -> Result<Self, ff::Error> {
        let stream =
            input.streams().best(ff::media::Type::Video).ok_or(ff::Error::StreamNotFound)?;
        let index = stream.index();
        let base = stream.time_base();
        let tick = f64::from(base.numerator()) / f64::from(base.denominator().max(1));
        let origin = Some(stream.start_time()).filter(|&at| at != ffi::AV_NOPTS_VALUE).unwrap_or(0);
        let rate = stream.avg_frame_rate();
        let period = if rate.numerator() > 0 && rate.denominator() > 0 {
            Duration::from_secs_f64(f64::from(rate.denominator()) / f64::from(rate.numerator()))
        } else {
            FALLBACK_PERIOD
        };
        let mut context = ff::codec::context::Context::from_parameters(stream.parameters())?;
        let id = context.id();
        let codec = if hardware.is_some() && id == ff::codec::Id::AV1 {
            ff::codec::decoder::find_by_name(NATIVE_AV1)
        } else {
            ff::codec::decoder::find(id)
        }
        .ok_or(ff::Error::DecoderNotFound)?;
        let mut session = None;
        match hardware {
            Some(Hardware::Device(device, format)) => unsafe {
                let raw = context.as_mut_ptr();
                (*raw).hw_device_ctx = ffi::av_buffer_ref(device);
                (*raw).get_format = Some(pick);
                (*raw).opaque = std::ptr::without_provenance_mut(format.0 as usize);
            },
            Some(Hardware::Picker(direct)) => unsafe {
                let raw = context.as_mut_ptr();
                let held: &Session = session.insert(Box::new(direct.session()));
                (*raw).hw_device_ctx = ffi::av_buffer_ref(direct.device());
                (*raw).get_format = Some(direct::pick);
                (*raw).opaque = std::ptr::from_ref(held).cast_mut().cast();
            },
            None => {}
        }
        let threads = if hardware.is_some() { HARDWARE_THREADS } else { SOFTWARE_THREADS };
        unsafe { (*context.as_mut_ptr()).thread_count = threads };
        let codec = context.decoder().open_as(codec)?.video()?;
        let colour = colour(codec.color_space(), codec.color_range(), STREAM);
        let (back, spare) = channel();
        let turned = Some(turned::of(&input)).filter(|&turn| turn != Turn::Upright).map(|turn| {
            let (back, spare) = channel();
            Turned { turn, back, spare }
        });
        Ok(Self {
            input,
            stream: index,
            tick,
            origin,
            period,
            codec,
            scaler: None,
            staging: ff::frame::Video::empty(),
            spare,
            back,
            skip: Duration::ZERO,
            cap: Cap::default(),
            ended: false,
            moved: Duration::ZERO,
            hardware: hardware.is_some(),
            in_place: false,
            turned,
            colour,
            session,
            #[cfg(test)]
            observed: None,
        })
    }

    fn seek(&mut self, start: Duration) -> Result<(), ff::Error> {
        let stamp = self.stamp(start);
        self.input.seek(stamp, ..=stamp)?;
        self.codec.flush();
        self.cap.reset();
        self.ended = false;
        self.skip = start.saturating_sub(START_TOLERANCE);
        Ok(())
    }

    fn stamp(&self, at: Duration) -> i64 {
        let origin = self.origin as f64 * self.tick;
        ((at.as_secs_f64() + origin) * f64::from(ffi::AV_TIME_BASE)) as i64
    }

    fn feed(&mut self) -> Result<(), ff::Error> {
        loop {
            let mut packet = ff::Packet::empty();
            let read = packet.read(&mut self.input);
            #[cfg(test)]
            if read.is_ok() {
                self.observe(&packet);
            }
            match read {
                Ok(()) if packet.stream() == self.stream => {
                    return self.codec.send_packet(&packet);
                }
                Ok(()) => {}
                Err(ff::Error::Eof) if !self.ended => {
                    self.ended = true;
                    return self.codec.send_eof();
                }
                Err(error) => return Err(error),
            }
        }
    }

    #[cfg(test)]
    fn observe(&mut self, packet: &ff::Packet) {
        if self.observed.is_some() {
            return;
        }
        let mut observed = ff::Packet::empty();
        let code = unsafe {
            ffi::av_packet_ref(
                ff::packet::Mut::as_mut_ptr(&mut observed),
                ff::packet::Ref::as_ptr(packet),
            )
        };
        assert_eq!(code, 0);
        self.observed = Some(observed);
    }

    fn at(&self, decoded: &ff::frame::Video) -> Duration {
        let stamp = decoded.timestamp().or(decoded.pts()).unwrap_or(self.origin);
        Duration::from_secs_f64(((stamp - self.origin) as f64 * self.tick).max(0.0))
    }

    fn planar(
        &mut self,
        decoded: ff::frame::Video,
        at: Duration,
    ) -> Result<Frame<Picture>, ff::Error> {
        if direct::shared(&decoded) {
            let picture = Picture::Shared(Surface::new(decoded, self.colour)?);
            return Ok(Frame { picture, at, blend: 1.0 });
        }
        let mut picture = self.spare.try_recv().unwrap_or_else(|_| ff::frame::Video::empty());
        let raw = unsafe { (*decoded.as_ptr()).hw_frames_ctx };
        let source = if raw.is_null() {
            if decoded.format() == ff::format::Pixel::NV12 {
                return Ok(self.frame(decoded, at));
            }
            &decoded
        } else {
            let started = Instant::now();
            let target = if self.in_place { &mut picture } else { &mut self.staging };
            let code =
                unsafe { ffi::av_hwframe_transfer_data(target.as_mut_ptr(), decoded.as_ptr(), 0) };
            if code < 0 {
                return Err(ff::Error::from(code));
            }
            self.moved = started.elapsed();
            if self.in_place {
                return Ok(self.frame(picture, at));
            }
            if self.staging.format() == ff::format::Pixel::NV12 {
                self.in_place = true;
                let landed = std::mem::replace(&mut self.staging, ff::frame::Video::empty());
                return Ok(self.frame(landed, at));
            }
            &self.staging
        };
        let scaler = match &mut self.scaler {
            Some(scaler) => scaler,
            empty => {
                let mut scaler = ff::software::scaling::Context::get(
                    source.format(),
                    source.width(),
                    source.height(),
                    ff::format::Pixel::NV12,
                    source.width(),
                    source.height(),
                    ff::software::scaling::Flags::POINT,
                )?;
                set_colourspace(&mut scaler, coding(self.colour), coding(self.colour));
                empty.insert(scaler)
            }
        };
        scaler.run(source, &mut picture)?;
        Ok(self.frame(picture, at))
    }

    fn frame(&self, video: ff::frame::Video, at: Duration) -> Frame<Picture> {
        let colour = self.colour;
        let Some(turned) = &self.turned else {
            let picture = Picture::Copied(Copied { video, back: self.back.clone(), colour });
            return Frame { picture, at, blend: 1.0 };
        };
        let mut shown = turned.spare.try_recv().unwrap_or_else(|_| ff::frame::Video::empty());
        turned::nv12(turned.turn, &video, &mut shown);
        let _ = self.back.send(video);
        let picture = Picture::Copied(Copied { video: shown, back: turned.back.clone(), colour });
        Frame { picture, at, blend: 1.0 }
    }
}

impl Clip for Decoder {
    type Picture = Picture;
    type Error = ff::Error;

    fn estimated_bytes(&self) -> usize {
        let [width, height] = [self.codec.width(), self.codec.height()];
        let (pool, image) = unsafe {
            let codec = &*self.codec.as_ptr();
            let (pool, format) = match codec.hw_frames_ctx.as_ref() {
                Some(frames) => {
                    let frames = &*frames.data.cast::<c_void>().cast::<ffi::AVHWFramesContext>();
                    (Some(frames.initial_pool_size), frames.sw_format)
                }
                None => (None, codec.pix_fmt),
            };
            (pool, ffi::av_image_get_buffer_size(format, width as i32, height as i32, 1))
        };
        let nv12 = nv12_bytes(width, height);
        let frame = usize::try_from(image).map_or(nv12, |bytes| bytes.max(nv12));
        let decoded = self.codec.references() + self.codec.threading().count;
        let frames = pool.map_or(decoded, |size| size.max(0) as usize);
        frame.saturating_mul(frames.max(FRAME_FLOOR))
    }

    fn hardware(&self) -> bool {
        self.hardware
    }

    fn shared(&self) -> bool {
        self.session.is_some()
    }

    fn period(&self) -> Duration {
        self.period
    }

    fn transfer(&self) -> Duration {
        self.moved
    }

    fn limit(&mut self, fps: u32) {
        self.cap = Cap::new(fps);
    }

    fn rewind(&mut self) -> Result<(), ff::Error> {
        self.seek(Duration::ZERO)
    }

    fn restart(&mut self, start: Duration) -> Result<Frame<Picture>, ff::Error> {
        self.seek(start)?;
        if let Some(frame) = self.next()? {
            return Ok(frame);
        }
        self.rewind()?;
        self.next()?.ok_or(ff::Error::Eof)
    }

    fn next(&mut self) -> Result<Option<Frame<Picture>>, ff::Error> {
        let Some((decoded, at)) = self.decoded()? else { return Ok(None) };
        self.planar(decoded, at).map(Some)
    }
}

impl Decoder {
    pub(super) fn jpeg(&self) -> bool {
        self.codec.id() == ff::codec::Id::MJPEG
    }

    pub(super) fn decoded(&mut self) -> Result<Option<(ff::frame::Video, Duration)>, ff::Error> {
        let mut decoded = ff::frame::Video::empty();
        loop {
            match self.codec.receive_frame(&mut decoded) {
                Ok(()) => {
                    let at = self.at(&decoded);
                    if at < self.skip || !self.cap.admit(at, self.period) {
                        continue;
                    }
                    self.skip = Duration::ZERO;
                    return Ok(Some((decoded, at)));
                }
                Err(ff::Error::Eof) => return Ok(None),
                Err(ff::Error::Other { errno }) if errno == libc::EAGAIN => self.feed()?,
                Err(error) => return Err(error),
            }
        }
    }
}

unsafe extern "C" fn pick(
    context: *mut ffi::AVCodecContext,
    mut offered: *const ffi::AVPixelFormat,
) -> ffi::AVPixelFormat {
    unsafe {
        let wanted = ffi::AVPixelFormat((*context).opaque.addr() as i32);
        while *offered != ffi::AVPixelFormat::NONE {
            if *offered == wanted {
                let sampled = wanted != ffi::AVPixelFormat::VULKAN || direct::sampled(context);
                return if sampled { wanted } else { ffi::AVPixelFormat::NONE };
            }
            offered = offered.add(1);
        }
    }
    ffi::AVPixelFormat::NONE
}

#[cfg(test)]
#[path = "decoder_tests.rs"]
mod tests;
