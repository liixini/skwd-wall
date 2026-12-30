use std::collections::HashMap;
use std::sync::LazyLock;

use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::contracts::settings::drawing::Phase;
use crate::contracts::settings::keys;
use crate::frontend::settings::Art;
use crate::frontend::settings::test_source::FakeSettingsSource;

use super::{FitState, OUT, wallpaper_state};

pub(super) const OWNER: &str = "owner";
pub(super) const REMEMBERED_STATE: &str = "owner-remembered";
const SCENE: &str = "3339375188";
const RECORD: &str = "AOC 2590G4 @ DP-3";
const PORTRAIT: &str = "/home/user/wallpaper/wallhaven-k8d2x6.jpg";
const REMEMBERED: &str = "/home/user/wallpaper/wallhaven-72pqze.webp";

fn outputs() -> Vec<OutputStatus> {
    let scene = |name: &str, [width, height]: [i32; 2]| OutputStatus {
        name: name.to_string(),
        kind: MediaKind::WallpaperEngine,
        we_id: SCENE.to_string(),
        current: SCENE.to_string(),
        width,
        height,
        logical_width: width,
        logical_height: height,
        mute: true,
        volume: 0,
        ..Default::default()
    };
    vec![
        scene("DP-3", [1920, 1080]),
        scene("DP-1", [2560, 1440]),
        OutputStatus {
            name: String::from("DP-2"),
            kind: MediaKind::Static,
            path: PORTRAIT.to_string(),
            current: PORTRAIT.to_string(),
            width: 3840,
            height: 2160,
            logical_width: 1440,
            logical_height: 2560,
            ..Default::default()
        },
        OutputStatus {
            name: String::from("DP-3"),
            monitor: RECORD.to_string(),
            target: format!("@monitor:{RECORD}"),
            connected: false,
            kind: MediaKind::Static,
            path: REMEMBERED.to_string(),
            current: REMEMBERED.to_string(),
            width: 1920,
            height: 1080,
            ..Default::default()
        },
    ]
}

pub(super) fn owner() -> FitState {
    let lock = format!("{}.DP-2", keys::display::OUTPUT_LOCKS);
    let cfg = FakeSettingsSource::default().with_niri(true).with_flag(&lock, true);
    FitState { statuses: outputs(), ..wallpaper_state(OWNER, cfg, 0, Some(Phase::Ready)) }
}

pub(super) fn remembered() -> FitState {
    let lock = format!("{}.DP-2", keys::display::OUTPUT_LOCKS);
    let cfg = FakeSettingsSource::default().with_flag(&lock, true);
    let statuses = outputs().split_off(2);
    FitState { statuses, ..wallpaper_state(REMEMBERED_STATE, cfg, 0, Some(Phase::Ready)) }
}

fn picture([width, height]: [u32; 2], tint: [u8; 2]) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, y| {
        let across = x as f32 / width as f32;
        let down = y as f32 / height as f32;
        let band = if (x + y) / 24 % 2 == 0 { 1.0 } else { 0.7 };
        let shade = |channel: u8| (f32::from(channel) * (0.35 + 0.65 * across) * band) as u8;
        image::Rgba([shade(tint[0]), shade(tint[1]), (255.0 * down) as u8, 255])
    })
}

fn fixture(name: &str, size: [u32; 2], tint: [u8; 2]) -> Option<String> {
    let out = std::env::var(OUT).ok()?;
    let dir = format!("{out}/fixtures");
    std::fs::create_dir_all(&dir).ok()?;
    let path = format!("{dir}/{name}.png");
    picture(size, tint).save(&path).ok()?;
    Some(path)
}

fn art(image: Option<String>, title: Option<&str>, folder: Option<&str>) -> Art {
    Art { image, title: title.map(str::to_string), folder: folder.map(str::to_string) }
}

static OWNER_ART: LazyLock<HashMap<String, Art>> = LazyLock::new(|| {
    let scene =
        || art(fixture("scene", [384, 216], [220, 120]), Some("Kazemi Flowers | Black"), None);
    let remembered = art(fixture("remembered", [384, 216], [90, 200]), None, Some("~/wallpaper"));
    HashMap::from([
        (String::from("DP-3"), scene()),
        (String::from("DP-1"), scene()),
        (
            String::from("DP-2"),
            art(fixture("portrait", [216, 384], [240, 200]), None, Some("~/wallpaper")),
        ),
        (format!("@monitor:{RECORD}"), remembered),
    ])
});

static BOARD_ART: LazyLock<HashMap<String, Art>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("DP-1"), art(fixture("aurora", [384, 216], [60, 220]), None, Some("/walls"))),
        (
            String::from("DP-3"),
            art(fixture("harbour", [384, 216], [230, 150]), None, Some("/walls")),
        ),
        (
            String::from("HDMI-A-1"),
            art(fixture("lantern", [384, 216], [200, 80]), Some("Lantern Harbour"), None),
        ),
        (String::from("DP-2"), art(fixture("moss", [430, 180], [80, 160]), None, Some("/walls"))),
    ])
});

pub(super) fn previews(name: &str) -> &'static HashMap<String, Art> {
    if name.starts_with(OWNER) { &OWNER_ART } else { &BOARD_ART }
}
