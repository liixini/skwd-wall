use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use paper_geom::FillMode;
use wall_proto::TEXTURE_MAX_EDGE;
use wall_proto::blocks::{
    BC7_BLOCK_BYTES, BLOCK_EDGE, FMT_BC7_LZ4, Index, aligned, bc7_bytes, read_still_head,
};

use super::sharp::{Job, scaled};
use crate::contracts::rendering::{Blocks, FrameLayout, MAX_REDUCTION, Placement, SharpStill};

const STALE: &str = "older than its source";
const BAD_INDEX: &str = "bad index";
const NO_LEVEL: &str = "no level";
const DAMAGED: &str = "damaged blocks";
const UNPACKED_COPIES: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baked {
    pub path: PathBuf,
    pub thumb: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
struct Region {
    corner: [u32; 2],
    size: [u32; 2],
    blocks: Blocks,
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn index(baked: &Baked, source: &Path) -> io::Result<Index> {
    let file = File::open(&baked.path)?;
    let written = file.metadata()?.modified()?;
    for current in [Some(source), baked.thumb.as_deref()].into_iter().flatten() {
        if std::fs::metadata(current)?.modified()? > written {
            return Err(invalid(STALE));
        }
    }
    Ok(read_still_head(&file)?.index)
}

fn region(index: &Index, layout: &FrameLayout) -> Option<Region> {
    let size = index.size.map(u32::from);
    if size.contains(&0) || index.format != FMT_BC7_LZ4 {
        return None;
    }
    let plain = scaled(layout.fill);
    let [x, y, width, height] = if plain { layout.crop(size) } else { [0, 0, size[0], size[1]] };
    let placement = Placement::new(size, layout);
    let drawn = placement.drawn;
    let native = matches!(layout.fill, FillMode::Center | FillMode::Tile);
    if index.reduced && native {
        return None;
    }
    let corner = [x, y].map(|at| at - at % BLOCK_EDGE);
    let origin = [x - corner[0], y - corner[1]];
    let shape = [aligned(origin[0] + width), aligned(origin[1] + height)];
    let size = [width, height];
    let fits = |at: usize| size[at] <= drawn[at] * MAX_REDUCTION && shape[at] <= TEXTURE_MAX_EDGE;
    (fits(0) && fits(1)).then_some(Region {
        corner,
        size,
        blocks: Blocks { shape, origin, alpha: index.alpha, placement },
    })
}

fn cut(blocks: Vec<u8>, whole: [u32; 2], region: &Region) -> Vec<u8> {
    let shape = region.blocks.shape;
    if shape == whole.map(aligned) {
        return blocks;
    }
    let bytes = |texels: u32| (texels / BLOCK_EDGE) as usize * BC7_BLOCK_BYTES;
    let [left, row] = [region.corner[0], shape[0]].map(bytes);
    let rows = (shape[1] / BLOCK_EDGE) as usize;
    let mut out = Vec::with_capacity(row * rows);
    let top = (region.corner[1] / BLOCK_EDGE) as usize;
    for line in blocks.chunks_exact(bytes(aligned(whole[0]))).skip(top).take(rows) {
        out.extend_from_slice(&line[left..left + row]);
    }
    out
}

pub fn cost(job: &Job) -> Option<u64> {
    let index = index(job.baked.as_ref()?, &job.path).ok()?;
    region(&index, &job.layout)?;
    let packed = u64::from(index.levels.first()?.bytes);
    Some(packed + bc7_bytes(index.size.map(u32::from)) as u64 * UNPACKED_COPIES)
}

pub fn load(job: &Job) -> Option<SharpStill> {
    let baked = job.baked.as_ref()?;
    let still = index(baked, &job.path).and_then(|_| read(&baked.path, &job.layout));
    match still {
        Ok(still) => still,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            log::debug!("scene: still blocks {} unused: {error}", baked.path.display());
            None
        }
    }
}

fn read(path: &Path, layout: &FrameLayout) -> io::Result<Option<SharpStill>> {
    let bytes = std::fs::read(path)?;
    let index = Index::parse(&bytes).ok_or_else(|| invalid(BAD_INDEX))?;
    let Some(region) = region(&index, layout) else { return Ok(None) };
    let level = index.levels.first().ok_or_else(|| invalid(NO_LEVEL))?;
    let whole = index.size.map(u32::from);
    let packed = bytes.get(index.bytes()..).and_then(|rest| rest.get(..level.bytes as usize));
    let blocks = packed
        .and_then(|packed| lz4_flex::block::decompress(packed, bc7_bytes(whole)).ok())
        .filter(|blocks| level.size == index.size && blocks.len() == bc7_bytes(whole))
        .ok_or_else(|| invalid(DAMAGED))?;
    let pixels = cut(blocks, whole, &region);
    Ok(Some(SharpStill::blocks(region.size, region.blocks, pixels)))
}

#[cfg(test)]
#[path = "still_blocks_tests.rs"]
pub(crate) mod tests;
