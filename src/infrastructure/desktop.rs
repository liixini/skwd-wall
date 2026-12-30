use std::path::{Path, PathBuf};
use std::time::Duration;

use paper_control::{Background, DrawingManifest};
use paper_geom::{FillMode, Raster};
use paper_widgets::{Frame, Moment, Outline};

use crate::contracts::rendering::Span;

const SECONDS_PER_MINUTE: u64 = 60;

pub struct Request {
    pub wallpaper: Option<PathBuf>,
    pub fill: FillMode,
    pub background: Background,
    pub size: [u32; 2],
    pub outlines: Vec<PathBuf>,
    pub font: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Backdrop {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    pub matte: Option<Vec<u8>>,
}

#[derive(Debug)]
pub struct Desktop {
    pub backdrop: Option<Backdrop>,
    pub font: Vec<u8>,
}

pub fn load(request: &Request) -> Desktop {
    let backdrop = request.wallpaper.as_deref().and_then(|path| backdrop(request, path));
    let font = request.font.as_deref().map_or_else(
        || paper_widgets::FONT.to_vec(),
        |path| {
            paper_widgets::read_font(path).unwrap_or_else(|error| {
                log::warn!("widgets: font {} unreadable: {error}", path.display());
                paper_widgets::FONT.to_vec()
            })
        },
    );
    Desktop { backdrop, font }
}

#[derive(Debug, Clone)]
pub struct Composed {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    pub source: [u32; 2],
}

pub fn compose(
    path: &Path,
    size: [u32; 2],
    fill: FillMode,
    background: Background,
) -> Option<Composed> {
    if fill == FillMode::Span || size.contains(&0) {
        return None;
    }
    let picture = decode(path)?;
    Some(composed(&picture, size, fill, background, None))
}

#[derive(Clone, Copy)]
pub enum Crop {
    Cover,
    Sampled(FillMode),
}

pub fn crop_apart(
    thread: &str,
    path: String,
    size: [u32; 2],
    crop: Crop,
    done: impl FnOnce(String, Composed) + Send + 'static,
) {
    let spawned = std::thread::Builder::new().name(thread.to_owned()).spawn(move || {
        let shown = match crop {
            Crop::Cover => compose(Path::new(&path), size, FillMode::Fill, Background::default()),
            Crop::Sampled(fill) => {
                decode(Path::new(&path)).map(|picture| sampled(&picture, size, fill))
            }
        };
        if let Some(shown) = shown {
            done(path, shown);
        }
    });
    if let Err(error) = spawned {
        log::warn!("desktop: {thread} decode failed to start: {error}");
    }
}

pub fn composed(
    picture: &image::RgbaImage,
    size: [u32; 2],
    fill: FillMode,
    background: Background,
    span: Option<Span>,
) -> Composed {
    let (width, height) = picture.dimensions();
    let pixels = picture.as_raw();
    let (screen, high, rgba) = match span {
        Some(Span { bounds, output }) => {
            paper_geom::span_pixels(width, height, pixels, bounds, output, size[0], size[1])
        }
        None => paper_geom::compose(Raster { width, height, pixels }, size, fill, background),
    };
    Composed { size: [screen, high], rgba, source: [width, height] }
}

pub fn sampled(picture: &image::RgbaImage, size: [u32; 2], fill: FillMode) -> Composed {
    let (width, height) = picture.dimensions();
    let [wide, high] = size;
    let ([span_x, span_y], [left, top]) =
        paper_geom::fill_uv_remap(width, height, wide, high, fill);
    let flag = paper_geom::fill_flag(fill);
    let backdrop = image::Rgba(Background::default().rgba());
    let frame = image::RgbaImage::from_fn(wide, high, |x, y| {
        let u = (x as f32 + 0.5) / wide as f32 * span_x + left;
        let v = (y as f32 + 0.5) / high as f32 * span_y + top;
        let (u, v) = match flag {
            paper_geom::FILL_TILE => (u.rem_euclid(1.0), v.rem_euclid(1.0)),
            paper_geom::FILL_LETTERBOX => (u, v),
            _ => (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)),
        };
        image::imageops::sample_bilinear(picture, u, v)
            .map_or(backdrop, |image::Rgba([r, g, b, _])| image::Rgba([r, g, b, u8::MAX]))
    });
    Composed { size, rgba: frame.into_raw(), source: [width, height] }
}

pub fn image_header(path: &Path) -> Option<([u32; 2], u8)> {
    use image::ImageDecoder as _;

    let decoder = image::ImageReader::open(path)
        .and_then(image::ImageReader::with_guessed_format)
        .map_err(image::ImageError::from)
        .and_then(image::ImageReader::into_decoder)
        .ok()?;
    let (width, height) = decoder.dimensions();
    Some(([width, height], decoder.color_type().bytes_per_pixel()))
}

pub fn decode(path: &Path) -> Option<image::RgbaImage> {
    let decoded = image::ImageReader::open(path)
        .and_then(image::ImageReader::with_guessed_format)
        .map_err(image::ImageError::from)
        .and_then(image::ImageReader::decode);
    match decoded {
        Ok(picture) => Some(picture.into_rgba8()),
        Err(error) => {
            log::warn!("desktop: {} unreadable: {error}", path.display());
            None
        }
    }
}

pub fn physical_size(logical: [i32; 2], mode: [i32; 2]) -> Option<[u32; 2]> {
    let [mode_w, mode_h] = mode;
    let rotated = (mode_w > mode_h) != (logical[0] > logical[1]);
    let pixels = if rotated { [mode_h, mode_w] } else { mode };
    if [logical, pixels].iter().flatten().any(|side| *side <= 0) {
        return None;
    }
    Some(pixels.map(|side| side as u32))
}

fn backdrop(request: &Request, path: &Path) -> Option<Backdrop> {
    let composed = compose(path, request.size, request.fill, request.background)?;
    let Composed { size, rgba, source: [width, height], .. } = composed;
    let matte = request
        .outlines
        .iter()
        .find(|manifest| DrawingManifest::describes(manifest, path))
        .and_then(|manifest| {
            Outline::load(manifest, path)
                .inspect_err(|error| {
                    log::warn!("widgets: no outline for {}: {error}", path.display());
                })
                .ok()
        })
        .and_then(|outline| {
            let frame = Frame { image: [width, height], buffer: size, mode: request.fill };
            outline.crop(frame, [0, 0], size.map(|side| side as usize))
        });
    Some(Backdrop { size, rgba, matte })
}

pub fn fill_mode(name: &str) -> FillMode {
    name.parse().unwrap_or_default()
}

pub fn moment() -> (Moment, Duration) {
    let elapsed =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let seconds = elapsed.as_secs();
    let local = skwd_log::local_time(seconds as i64);
    let moment =
        Moment::civil(local.tm_hour, local.tm_min, local.tm_wday, local.tm_mday, local.tm_mon + 1);
    let wait = Duration::from_secs(SECONDS_PER_MINUTE - seconds % SECONDS_PER_MINUTE);
    (moment, wait)
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
