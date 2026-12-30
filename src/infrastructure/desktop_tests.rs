use image::{Rgba, RgbaImage};
use paper_control::Background;
use paper_geom::FillMode;

use super::{
    Crop, Request, compose, composed, crop_apart, decode, fill_mode, load, physical_size, sampled,
};

fn request(path: &std::path::Path, fill: FillMode) -> Request {
    Request {
        wallpaper: Some(path.to_path_buf()),
        fill,
        background: Background { color: [1, 2, 3], blur: false },
        size: [4, 2],
        outlines: Vec::new(),
        font: None,
    }
}

fn picture(dir: &tempfile::TempDir) -> std::path::PathBuf {
    let path = dir.path().join("wall.png");
    RgbaImage::from_pixel(2, 2, Rgba([200, 200, 200, 255])).save(&path).unwrap();
    path
}

#[test]
fn parses_fill() {
    assert_eq!(fill_mode("fit"), FillMode::Fit);
    assert_eq!(fill_mode(""), FillMode::Fill);
}

#[test]
fn letterboxes_fit() {
    let dir = tempfile::tempdir().unwrap();
    let backdrop = load(&request(&picture(&dir), FillMode::Fit)).backdrop.expect("backdrop");
    assert_eq!(backdrop.size, [4, 2]);
    assert_eq!(&backdrop.rgba[..4], [1, 2, 3, 255]);
    assert_eq!(&backdrop.rgba[4..8], [200, 200, 200, 255]);
    assert!(backdrop.matte.is_none());
}

#[test]
fn span_has_no_backdrop() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load(&request(&picture(&dir), FillMode::Span)).backdrop.is_none());
}

#[test]
fn embedded_font_default() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load(&request(&picture(&dir), FillMode::Fill)).font, paper_widgets::FONT);
}

fn gradient(dir: &tempfile::TempDir, name: &str) -> std::path::PathBuf {
    let path = dir.path().join(name);
    let picture = RgbaImage::from_fn(7, 3, |x, y| Rgba([x as u8 * 30, y as u8 * 80, 9, 255]));
    picture.save_with_format(&path, image::ImageFormat::Png).unwrap();
    path
}

#[test]
fn sniffs_mislabelled() {
    let dir = tempfile::tempdir().unwrap();
    let path = gradient(&dir, "photo.jpg");
    let composed = compose(&path, [4, 2], FillMode::Fill, Background::default()).expect("sniffed");
    assert_eq!(composed.source, [7, 3]);
    assert_eq!(composed.size, [4, 2]);
}

#[test]
fn matches_paper_geom() {
    let dir = tempfile::tempdir().unwrap();
    let path = gradient(&dir, "wall.png");
    let source = image::open(&path).unwrap().into_rgba8();
    let background = Background { color: [1, 2, 3], blur: false };
    for fill in [FillMode::Fit, FillMode::Fill, FillMode::Center, FillMode::Stretch] {
        let raster = paper_geom::Raster { width: 7, height: 3, pixels: source.as_raw() };
        let (width, height, rgba) = paper_geom::compose(raster, [10, 6], fill, background);
        let composed = compose(&path, [10, 6], fill, background).expect("composed");
        assert_eq!(composed.size, [width, height], "{fill:?}");
        assert!(composed.rgba == rgba, "{fill:?}");
    }
}

#[test]
fn refuses_span() {
    let dir = tempfile::tempdir().unwrap();
    assert!(
        compose(&gradient(&dir, "wall.png"), [4, 2], FillMode::Span, Background::default())
            .is_none()
    );
}

#[test]
fn samples_like_renderer() {
    let picture = RgbaImage::from_fn(4, 2, |x, y| Rgba([x as u8 * 50, y as u8 * 100, 9, 128]));
    let texel = |x: u32, y: u32| {
        let Rgba([r, g, b, _]) = *picture.get_pixel(x, y);
        [r, g, b, u8::MAX]
    };
    let row = |y: u32| (0..4).map(move |x| texel(x, y));
    let black = [[0, 0, 0, u8::MAX]; 4];
    let cases: [(FillMode, [u32; 2], Vec<[u8; 4]>); 4] = [
        (FillMode::Stretch, [2, 1], vec![[25, 50, 9, u8::MAX], [125, 50, 9, u8::MAX]]),
        (FillMode::Fill, [2, 2], vec![texel(1, 0), texel(2, 0), texel(1, 1), texel(2, 1)]),
        (
            FillMode::Fit,
            [4, 4],
            [black.to_vec(), row(0).collect(), row(1).collect(), black.to_vec()].concat(),
        ),
        (FillMode::Tile, [8, 2], row(0).chain(row(0)).chain(row(1)).chain(row(1)).collect()),
    ];
    for (fill, size, want) in cases {
        let frame = sampled(&picture, size, fill);
        assert_eq!(frame.size, size, "{fill:?}");
        assert_eq!(frame.rgba, want.concat(), "{fill:?}");
    }
}

#[test]
fn crop_skips_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.png");
    std::fs::write(&notes, "not a picture").unwrap();
    for (path, want) in [(picture(&dir), Some([4, 2])), (notes, None)] {
        let (sent, got) = std::sync::mpsc::channel();
        let crop = Crop::Sampled(FillMode::Fill);
        crop_apart("still-test", path.display().to_string(), [4, 2], crop, move |_, shown| {
            sent.send(shown.size).unwrap();
        });
        assert_eq!(got.recv().ok(), want, "{}", path.display());
    }
}

#[test]
fn physical_sizes() {
    for (logical, mode, want) in [
        ([1920, 1080], [1920, 1080], Some([1920, 1080])),
        ([1707, 960], [2560, 1440], Some([2560, 1440])),
        ([1440, 2560], [3840, 2160], Some([2160, 3840])),
        ([0, 0], [3840, 2160], None),
    ] {
        assert_eq!(physical_size(logical, mode), want, "{logical:?}");
    }
}

#[test]
#[ignore = "timing probe"]
fn compose_cost() {
    let dir = tempfile::tempdir().unwrap();
    let source = RgbaImage::from_fn(3840, 2160, |x, y| {
        Rgba([(x * 7 + y) as u8, (y * 3) as u8, ((x ^ y) * 5) as u8, 255])
    });
    for format in [image::ImageFormat::Jpeg, image::ImageFormat::Png] {
        let path = dir.path().join(format!("source.{}", format.extensions_str()[0]));
        image::DynamicImage::ImageRgba8(source.clone())
            .into_rgb8()
            .save_with_format(&path, format)
            .unwrap();
        for size in [[1920, 1080], [2560, 1440], [2160, 3840]] {
            for round in 0..3 {
                let started = std::time::Instant::now();
                let picture = decode(&path).unwrap();
                let decoded = started.elapsed();
                let placed = std::time::Instant::now();
                let composed =
                    composed(&picture, size, FillMode::Fill, Background::default(), None);
                eprintln!(
                    "{format:?} 3840x2160 -> {size:?} round {round}: decode {decoded:?}, compose {:?}, {} bytes",
                    placed.elapsed(),
                    composed.rgba.len()
                );
            }
        }
    }
}
