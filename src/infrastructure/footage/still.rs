use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ff::ffi;
use ff::format::Pixel;
use ff::software::scaling::{Context, Flags};
use ffmpeg_the_third as ff;
use paper_swscale::{Coding, Matrix, set_colourspace};

use super::decoder::{Copied, Decoder, Picture, init};
use crate::contracts::rendering::{CONVERTED, Colour, FrameLayout, Yuv};

pub(super) const STREAM: Colour = Colour::Bt709Limited;
const LOSSY: Colour = Colour::Bt601Limited;
const JPEG: Colour = Colour::Bt601Full;
const NATIVE: [Pixel; 4] = [Pixel::YUV420P, Pixel::YUVJ420P, Pixel::YUVA420P, Pixel::NV12];
const RGB_FLAGS: u64 = (ffi::AV_PIX_FMT_FLAG_RGB | ffi::AV_PIX_FMT_FLAG_PAL) as u64;
const PLACING: Flags = Flags::AREA.union(Flags::ACCURATE_RND).union(Flags::FULL_CHR_H_INP);
const EVEN: u32 = !1;
const RGBA_CHANNELS: usize = 4;

pub(super) fn colour(space: ff::color::Space, range: ff::color::Range, fallback: Colour) -> Colour {
    use ff::color::{Range, Space};
    let bt709 = match space {
        Space::BT709 => true,
        Space::BT470BG | Space::SMPTE170M | Space::SMPTE240M | Space::FCC => false,
        _ => fallback.bt709(),
    };
    let full = match range {
        Range::JPEG => true,
        Range::MPEG => false,
        Range::Unspecified => fallback.full(),
    };
    Colour::new(bt709, full)
}

pub(super) fn coding(colour: Colour) -> Coding {
    let matrix = if colour.bt709() { Matrix::Bt709 } else { Matrix::Bt601 };
    Coding { matrix, full: colour.full() }
}

fn webp(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    if reader.format() != Some(image::ImageFormat::WebP) {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    reader.into_inner().read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

fn decoded_webp(bytes: &[u8]) -> Result<ff::frame::Video, ff::Error> {
    let codec = ff::codec::decoder::find(ff::codec::Id::WEBP).ok_or(ff::Error::DecoderNotFound)?;
    let context = ff::codec::context::Context::new_with_codec(codec);
    let mut decoder = context.decoder().open_as(codec)?.video()?;
    decoder.send_packet(&ff::Packet::copy(bytes))?;
    decoder.send_eof()?;
    let mut video = ff::frame::Video::empty();
    decoder.receive_frame(&mut video)?;
    Ok(video)
}

fn probed(path: &Path) -> Result<(ff::frame::Video, Colour), ff::Error> {
    let mut decoder = Decoder::with(ff::format::input(path)?, None)?;
    let (video, _) = decoder.decoded()?.ok_or(ff::Error::Eof)?;
    Ok((video, if decoder.jpeg() { JPEG } else { LOSSY }))
}

pub fn picture(path: &Path, layout: &FrameLayout) -> Result<Yuv, ff::Error> {
    init();
    let (video, fallback) = match webp(path) {
        Ok(Some(bytes)) => (decoded_webp(&bytes)?, LOSSY),
        _ => probed(path)?,
    };
    let colour = colour(video.color_space(), video.color_range(), fallback);
    placed(&video, colour, layout.crop([video.width(), video.height()]), layout.size)
}

pub fn footage(path: &Path, start: Duration, layout: &FrameLayout) -> Result<Yuv, ff::Error> {
    init();
    let (_, frame) = Decoder::first(ff::format::input(path)?, start, None)?;
    let Picture::Copied(Copied { video, colour, .. }) = &frame.picture else {
        return Err(ff::Error::Bug);
    };
    placed(video, *colour, layout.crop([video.width(), video.height()]), layout.size)
}

pub fn converted(
    size: [u32; 2],
    rgba: &[u8],
    rect: [u32; 4],
    target: [u32; 2],
) -> Result<Yuv, ff::Error> {
    placed(&rgba_frame(size, rgba), CONVERTED, rect, target)
}

pub fn scale_rgba(
    size: [u32; 2],
    rgba: &[u8],
    rect: [u32; 4],
    target: [u32; 2],
) -> Result<Vec<u8>, ff::Error> {
    let input = cropped(&rgba_frame(size, rgba), rect)?;
    let [width, height] = target;
    let mut scaler = Context::get(
        Pixel::RGBA,
        input.width(),
        input.height(),
        Pixel::RGBA,
        width,
        height,
        PLACING,
    )?;
    let mut frame = ff::frame::Video::empty();
    scaler.run(&input, &mut frame)?;
    let row = width as usize * RGBA_CHANNELS;
    let mut pixels = Vec::with_capacity(row * height as usize);
    for line in frame.data(0).chunks(frame.stride(0)).take(height as usize) {
        pixels.extend_from_slice(&line[..row]);
    }
    Ok(pixels)
}

fn rgba_frame([width, height]: [u32; 2], rgba: &[u8]) -> ff::frame::Video {
    let mut video = ff::frame::Video::new(Pixel::RGBA, width, height);
    let row = width as usize * RGBA_CHANNELS;
    let stride = video.stride(0);
    for (line, pixels) in video.data_mut(0).chunks_mut(stride).zip(rgba.chunks_exact(row)) {
        line[..row].copy_from_slice(pixels);
    }
    video
}

fn placed(
    video: &ff::frame::Video,
    colour: Colour,
    rect: [u32; 4],
    target: [u32; 2],
) -> Result<Yuv, ff::Error> {
    let format = video.format();
    let native = NATIVE.contains(&format);
    let [x, y, width, height] = rect;
    let [x, y] = if native { [x & EVEN, y & EVEN] } else { [x, y] };
    let size = [width.min(target[0]).max(1), height.min(target[1]).max(1)];
    if native && size == [width, height] {
        return Ok(Yuv { size, colour, planes: Arc::new(copied(video, [x, y], size)) });
    }
    let out = if rgb(format) { CONVERTED } else { colour };
    let cropped = cropped(video, [x, y, width, height])?;
    let mut scaler = Context::get(format, width, height, Pixel::NV12, size[0], size[1], PLACING)?;
    set_colourspace(&mut scaler, coding(colour), coding(out));
    let mut scaled = ff::frame::Video::empty();
    scaler.run(&cropped, &mut scaled)?;
    Ok(Yuv { size, colour: out, planes: Arc::new(copied(&scaled, [0, 0], size)) })
}

fn rgb(format: Pixel) -> bool {
    let flags = format.descriptor().map_or(0, |described| unsafe { (*described.as_ptr()).flags });
    flags & RGB_FLAGS != 0
}

fn cropped(
    video: &ff::frame::Video,
    [x, y, width, height]: [u32; 4],
) -> Result<ff::frame::Video, ff::Error> {
    let mut cropped = ff::frame::Video::empty();
    let code = unsafe {
        let frame = cropped.as_mut_ptr();
        let referenced = ffi::av_frame_ref(frame, video.as_ptr());
        if referenced < 0 {
            return Err(ff::Error::from(referenced));
        }
        (*frame).crop_left = x as usize;
        (*frame).crop_top = y as usize;
        (*frame).crop_right = (video.width() - x - width) as usize;
        (*frame).crop_bottom = (video.height() - y - height) as usize;
        ffi::av_frame_apply_cropping(frame, ffi::AV_FRAME_CROP_UNALIGNED.0 as i32)
    };
    if code < 0 {
        return Err(ff::Error::from(code));
    }
    Ok(cropped)
}

fn copied(video: &ff::frame::Video, [x, y]: [u32; 2], size: [u32; 2]) -> Vec<u8> {
    let mut planes = Vec::with_capacity(Yuv::bytes(size));
    let [width, height] = size.map(|side| side as usize);
    let [x, y] = [x, y].map(|side| side as usize);
    for row in video.data(0).chunks(video.stride(0)).skip(y).take(height) {
        planes.extend_from_slice(&row[x..x + width]);
    }
    let [columns, rows] = Yuv::chroma(size).map(|side| side as usize);
    let (left, top) = (x / 2, y / 2);
    if video.format() == Pixel::NV12 {
        for row in video.data(1).chunks(video.stride(1)).skip(top).take(rows) {
            planes.extend_from_slice(&row[left * 2..(left + columns) * 2]);
        }
        return planes;
    }
    let blue = video.data(1).chunks(video.stride(1));
    let red = video.data(2).chunks(video.stride(2));
    for (blue, red) in blue.zip(red).skip(top).take(rows) {
        let pairs = blue[left..left + columns].iter().zip(&red[left..left + columns]);
        planes.extend(pairs.flat_map(|(u, v)| [*u, *v]));
    }
    planes
}

#[cfg(test)]
#[path = "still_tests.rs"]
mod tests;
