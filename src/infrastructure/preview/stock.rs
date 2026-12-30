use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use paper_control::{AnalysisManifest, TransitionAnalysis};

const STOCK_A: (&str, &[u8]) =
    ("Tori-Jade.webp", include_bytes!("../../../data/preview/Tori-Jade.webp"));
const STOCK_B: (&str, &[u8]) =
    ("Flower-3.webp", include_bytes!("../../../data/preview/Flower-3.webp"));

pub(crate) fn stock_pair(cache_dir: &str) -> Option<(String, String)> {
    let dir = std::path::Path::new(cache_dir).join("transition-preview");
    let mut out = Vec::with_capacity(2);
    for (name, bytes) in [STOCK_A, STOCK_B] {
        let path = dir.join(name);
        if path.metadata().map(|meta| meta.len()).ok() != Some(bytes.len() as u64) {
            std::fs::create_dir_all(&dir).ok()?;
            std::fs::write(&path, bytes).ok()?;
        }
        out.push(path.to_string_lossy().into_owned());
    }
    Some((out[0].clone(), out[1].clone()))
}

struct Stock {
    image: &'static [u8],
    manifest: &'static [u8],
    maps: &'static [u8],
}

const ANALYSIS_EXTENSION: &str = "analysis";
const TORI: Stock = Stock {
    image: STOCK_A.1,
    manifest: include_bytes!("../../../data/preview/Tori-Jade/analysis.json"),
    maps: include_bytes!("../../../data/preview/Tori-Jade/maps.skm"),
};
const FLOWER: Stock = Stock {
    image: STOCK_B.1,
    manifest: include_bytes!("../../../data/preview/Flower-3/analysis.json"),
    maps: include_bytes!("../../../data/preview/Flower-3/maps.skm"),
};

fn write_asset(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if !std::fs::read(path).is_ok_and(|saved| saved == bytes) {
        std::fs::write(path, bytes)?;
    }
    Ok(())
}

fn prepare(source: &Path) -> io::Result<PathBuf> {
    let stock = match source.file_name().and_then(|name| name.to_str()) {
        Some(name) if name == STOCK_A.0 => &TORI,
        Some(name) if name == STOCK_B.0 => &FLOWER,
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown preview image")),
    };
    write_asset(source, stock.image)?;
    let directory = source.with_extension(ANALYSIS_EXTENSION);
    std::fs::create_dir_all(&directory)?;
    let mut manifest: AnalysisManifest =
        serde_json::from_slice(stock.manifest).map_err(io::Error::other)?;
    write_asset(&directory.join(&manifest.maps), stock.maps)?;
    let metadata = source.metadata()?;
    manifest.source.path = source.canonicalize()?;
    manifest.source.size = metadata.len();
    manifest.source.mtime_ns =
        metadata.modified()?.duration_since(UNIX_EPOCH).map_err(io::Error::other)?.as_nanos();
    let path = directory.join(paper_control::ANALYSIS_MANIFEST);
    write_asset(&path, &serde_json::to_vec(&manifest).map_err(io::Error::other)?)?;
    Ok(path)
}

pub(super) fn analysis(from: &Path, to: &Path) -> io::Result<TransitionAnalysis> {
    Ok(TransitionAnalysis {
        from: Some(prepare(from)?),
        to: prepare(to)?,
        from_source: None,
        to_source: None,
    })
}

#[cfg(test)]
#[path = "stock_tests.rs"]
mod tests;
