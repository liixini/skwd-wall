use std::sync::Arc;

const BT601: [f32; 2] = [0.299, 0.114];
const BT709: [f32; 2] = [0.2126, 0.0722];
const LUMA_FLOOR: f32 = 16.0;
const LUMA_SPAN: f32 = 219.0;
const CHROMA_MID: f32 = 128.0;
const CHROMA_SPAN: f32 = 224.0;
const LEVELS: f32 = 255.0;
const CHROMA_CHANNELS: usize = 2;
const RGBA_CHANNELS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Bt601Limited,
    Bt601Full,
    Bt709Limited,
    Bt709Full,
}

pub const CONVERTED: Colour = Colour::Bt601Full;

impl Colour {
    pub fn new(bt709: bool, full: bool) -> Self {
        match (bt709, full) {
            (false, false) => Self::Bt601Limited,
            (false, true) => Self::Bt601Full,
            (true, false) => Self::Bt709Limited,
            (true, true) => Self::Bt709Full,
        }
    }

    pub fn id(self) -> u32 {
        self as u32
    }

    pub fn full(self) -> bool {
        matches!(self, Self::Bt601Full | Self::Bt709Full)
    }

    pub fn bt709(self) -> bool {
        matches!(self, Self::Bt709Limited | Self::Bt709Full)
    }

    fn weights(self) -> [f32; 2] {
        if self.bt709() { BT709 } else { BT601 }
    }

    pub fn rgb(self, [luma, blue, red]: [u8; 3]) -> [u8; 3] {
        let [kr, kb] = self.weights();
        let (y, u, v) = if self.full() {
            let chroma = |value: u8| (f32::from(value) - CHROMA_MID) / LEVELS;
            (f32::from(luma) / LEVELS, chroma(blue), chroma(red))
        } else {
            let chroma = |value: u8| (f32::from(value) - CHROMA_MID) / CHROMA_SPAN;
            ((f32::from(luma) - LUMA_FLOOR) / LUMA_SPAN, chroma(blue), chroma(red))
        };
        let r = y + 2.0 * (1.0 - kr) * v;
        let b = y + 2.0 * (1.0 - kb) * u;
        let g = (y - kr * r - kb * b) / (1.0 - kr - kb);
        [r, g, b].map(|channel| (channel.clamp(0.0, 1.0) * LEVELS).round() as u8)
    }

    #[cfg(test)]
    pub fn yuv(self, rgb: [u8; 3]) -> [u8; 3] {
        let [kr, kb] = self.weights();
        let [r, g, b] = rgb.map(|channel| f32::from(channel) / LEVELS);
        let y = kr * r + (1.0 - kr - kb) * g + kb * b;
        let (u, v) = ((b - y) / (2.0 * (1.0 - kb)), (r - y) / (2.0 * (1.0 - kr)));
        let coded = if self.full() {
            [y * LEVELS, u * LEVELS + CHROMA_MID, v * LEVELS + CHROMA_MID]
        } else {
            [y * LUMA_SPAN + LUMA_FLOOR, u * CHROMA_SPAN + CHROMA_MID, v * CHROMA_SPAN + CHROMA_MID]
        };
        coded.map(|value| value.round().clamp(0.0, LEVELS) as u8)
    }
}

#[derive(Debug, Clone)]
pub struct Yuv {
    pub size: [u32; 2],
    pub colour: Colour,
    pub planes: Arc<Vec<u8>>,
}

impl Yuv {
    pub fn chroma([width, height]: [u32; 2]) -> [u32; 2] {
        [width.div_ceil(2), height.div_ceil(2)]
    }

    pub fn luma_bytes([width, height]: [u32; 2]) -> usize {
        width as usize * height as usize
    }

    pub fn bytes(size: [u32; 2]) -> usize {
        Self::luma_bytes(size) + Self::luma_bytes(Self::chroma(size)) * CHROMA_CHANNELS
    }

    pub fn rgba(size: [u32; 2], colour: Colour, planes: &[u8]) -> Vec<u8> {
        let [width, height] = size;
        let (luma, chroma) = planes.split_at(Self::luma_bytes(size));
        let row = Self::chroma(size)[0] as usize * CHROMA_CHANNELS;
        let mut rgba = Vec::with_capacity(Self::luma_bytes(size) * RGBA_CHANNELS);
        for y in 0..height as usize {
            for x in 0..width as usize {
                let at = y / 2 * row + x / 2 * CHROMA_CHANNELS;
                let [r, g, b] =
                    colour.rgb([luma[y * width as usize + x], chroma[at], chroma[at + 1]]);
                rgba.extend_from_slice(&[r, g, b, u8::MAX]);
            }
        }
        rgba
    }
}

#[cfg(test)]
#[path = "yuv_tests.rs"]
mod tests;
