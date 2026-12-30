use std::io::BufWriter;
use std::path::Path;

use image::codecs::tiff::TiffEncoder;
use image::{ExtendedColorType, ImageEncoder, ImageError};

use crate::contracts::rendering::Frame;

use super::runtime_file::{Kind, RuntimeFile};

const FILE: Kind = Kind { name: "skwd-wall-portrait", ext: "tiff" };
const TEXEL: usize = 4;
const CHANNELS: usize = 3;
const BUFFER: usize = 1 << 20;

#[derive(Debug)]
pub struct Portrait(RuntimeFile);

impl Portrait {
    pub fn save(dir: &Path, frame: &Frame<'_>) -> Result<Self, ImageError> {
        let portrait = Self(RuntimeFile::claim(dir, &FILE));
        let [width, height] = frame.size;
        let file = BufWriter::with_capacity(BUFFER, create(portrait.path())?);
        TiffEncoder::new(file).write_image(&rgb(frame), width, height, ExtendedColorType::Rgb8)?;
        Ok(portrait)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }
}

fn create(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    const OWNER: u32 = 0o600;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(OWNER).open(path)
}

fn rgb(frame: &Frame<'_>) -> Vec<u8> {
    let width = frame.size[0] as usize;
    let mut packed = vec![0; width * frame.size[1] as usize * CHANNELS];
    let rows = frame.texels.chunks_exact(frame.stride);
    for (out, row) in packed.chunks_exact_mut(width * CHANNELS).zip(rows) {
        for (out, texel) in out.chunks_exact_mut(CHANNELS).zip(row.chunks_exact(TEXEL)) {
            out.copy_from_slice(&texel[..CHANNELS]);
            if frame.bgra {
                out.reverse();
            }
        }
    }
    packed
}

#[cfg(test)]
#[path = "portrait_tests.rs"]
mod tests;
