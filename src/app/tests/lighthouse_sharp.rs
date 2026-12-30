use futures_channel::mpsc::UnboundedReceiver;
use image::{Rgba, RgbaImage};
use paper_geom::FillMode;

use super::crescents::nest_app;
use super::*;
use crate::app::helpers::sharp::Target;
use crate::contracts::rendering::{BLUR, Span};
use crate::infrastructure::footage::{TURNED, TURNING, encode};
use crate::infrastructure::runtime::Wake;
use crate::infrastructure::still_blocks::tests::packed;

const OUTPUT: &str = "DP-1";

fn sharp_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>) {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    let path = dir.path().join("a.png");
    RgbaImage::from_pixel(16, 8, Rgba([200, 100, 50, 255])).save(&path).unwrap();
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.path = path.to_string_lossy().into_owned();
        }
    });
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    app.runtime_state.picker_output = Some(OUTPUT.into());
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: OUTPUT.into(),
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        ..Default::default()
    }];
    let (tx, rx) = futures_channel::mpsc::unbounded();
    app.runtime_state.wake_tx = tx;
    (app, rx)
}

#[test]
fn rest_loads_sharp() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 30);
    for _ in 0..2 {
        let wake = sharp_wake(&mut rx);
        let _ = update(&mut app, Message::Daemon(wake));
    }
    tick_frames(&mut app, &mut now, 2);
    let picture = app.scene.sharp_loaded().expect("sharp");
    assert_eq!(picture.size, [8, 4]);
    assert!(near(&picture.rgba().unwrap()[..3], TAN), "{:?}", &picture.rgba().unwrap()[..4]);
    tick_frames(&mut app, &mut now, 80);
    assert!(!app.scene.render.renderer.sharp.is_empty());
    assert!(!app.scene.is_animating());
    assert!(app.scene.exit_deadline().is_none());
}

fn shelved(app: &App, path: &std::path::Path) -> bool {
    let target = crate::app::helpers::sharp::target(app).expect("target");
    app.runtime_state.shelf.holds(path, &crate::app::helpers::sharp::layout(app, &target))
}

fn land(app: &mut App, rx: &mut UnboundedReceiver<Wake>, now: &mut Instant) {
    tick_frames(app, now, 30);
    while app.scene.sharp_in_flight() {
        let wake = sharp_wake(rx);
        let _ = update(app, Message::Daemon(wake));
    }
    tick_frames(app, now, 2);
}

#[test]
fn resize_reasks() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.sharp_loaded().expect("sharp").size, [8, 4]);
    let status = &mut app.daemon.output_statuses[0];
    (status.width, status.height, status.logical_width, status.logical_height) = (16, 8, 16, 8);
    tick_frames(&mut app, &mut now, 1);
    assert!(app.scene.sharp_loaded().is_none());
    assert!(app.scene.render.renderer.sharp.is_empty());
    land(&mut app, &mut rx, &mut now);
    assert_eq!(app.scene.sharp_loaded().expect("resized").size, [16, 8]);
    let held = &app.scene.render.renderer.sharp;
    assert!(!held.is_empty() && held.iter().all(|(_, picture)| picture.size == [16, 8]));
}

#[test]
fn leaving_releases_sharp() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let source = dir.path().join("a.png");
    assert!(shelved(&app, &source));
    assert!(app.runtime_state.sharp.is_some());
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    tick_frames(&mut app, &mut now, 1);
    assert!(!shelved(&app, &source));
    assert!(app.runtime_state.sharp.is_none());
    assert!(app.scene.sharp_loaded().is_none());
}

#[test]
fn shelf_relands_without_decode() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let source = dir.path().join("a.png");
    let target = crate::app::helpers::sharp::target(&app).expect("target");
    let layout = crate::app::helpers::sharp::layout(&app, &target);
    let shelved = app.runtime_state.shelf.claim(&source, &layout).expect("shelved");
    let loader = app.runtime_state.sharp.as_ref().expect("loader");
    while loader.depth() != (0, 0) {
        std::thread::yield_now();
    }
    while rx.try_recv().is_ok() {}
    app.scene.release_sharp();
    tick_frames(&mut app, &mut now, 30);
    let picture = app.scene.sharp_loaded().expect("relanded");
    assert!(std::sync::Arc::ptr_eq(&picture.planes(), &shelved.picture.pixels));
    let decoded = std::iter::from_fn(|| rx.try_recv().ok());
    assert!(!decoded.into_iter().any(|wake| matches!(wake, Wake::Sharp(..))));
}

#[test]
fn leaving_trims_heap() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = sharp_app(&dir);
    let before = crate::shell::TRIMS.with(std::cell::Cell::get);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    assert_eq!(crate::shell::TRIMS.with(std::cell::Cell::get), before + 1);
}

#[test]
fn late_decode_stays_released() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 30);
    let wake = sharp_wake(&mut rx);
    crate::app::helpers::sharp::release(&mut app);
    let _ = update(&mut app, Message::Daemon(wake));
    assert!(!shelved(&app, &dir.path().join("a.png")));
}

fn span(app: &mut App) {
    let local = format!("{}.{OUTPUT}", skwd_config::keys::display::FILL_MODES);
    app.config.save_key(&local, json!("span"));
}

#[test]
fn lone_span_sharpens() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    span(&mut app);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let picture = app.scene.sharp_loaded().expect("sharp");
    assert!(near(&picture.rgba().unwrap()[..3], TAN), "{:?}", &picture.rgba().unwrap()[..4]);
}

#[test]
fn shared_span_waits() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _rx) = sharp_app(&dir);
    span(&mut app);
    let second = crate::contracts::daemon::OutputStatus {
        name: String::from("DP-2"),
        ..app.daemon.output_statuses[0].clone()
    };
    app.daemon.output_statuses.push(second);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 30);
    assert!(app.runtime_state.sharp.is_none());
    assert!(app.scene.sharp_loaded().is_none());
    let blurred = app.scene.render.instances.iter().filter(|inst| inst.flip[BLUR] > 0.0);
    assert_eq!(blurred.count(), 0);
}

#[test]
fn sharp_rule() {
    let span = Span { bounds: (0, 0, 16, 4), output: (8, 0, 8, 4) };
    for (fill, span, want) in [
        (FillMode::Fill, None, true),
        (FillMode::Fit, None, true),
        (FillMode::Span, None, false),
        (FillMode::Span, Some(span), true),
    ] {
        let target = Target { output: OUTPUT.into(), fill, size: [8, 4], span };
        assert_eq!(target.placed(), want, "{fill:?} {span:?}");
    }
}

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const TAN: [u8; 3] = [200, 100, 50];
const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);
const CLOSE: u8 = 8;

fn near(pixel: &[u8], want: [u8; 3]) -> bool {
    pixel.iter().zip(want).all(|(got, want)| got.abs_diff(want) < CLOSE)
}

#[test]
fn stills_follow_footage() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let clip = encode(dir.path(), "turns.mp4", TURNING, &["-c:v", "libx264"]);
    let clip = clip.to_string_lossy().into_owned();
    let poster = Some(TURNED.as_millis() as u64);
    edit_catalog(&mut app, |catalog| {
        let video = &mut catalog.items[0];
        (video.kind, video.path, video.poster_ms) = (WallpaperKind::Video, clip.clone(), poster);
        let scene = &mut catalog.items[1];
        (scene.kind, scene.scene_clip, scene.we_id) = (WallpaperKind::We, clip, "7".into());
    });
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let firsts: Vec<Vec<u8>> = app
        .scene
        .render
        .renderer
        .sharp
        .iter()
        .map(|(_, picture)| picture.rgba().unwrap()[..3].to_vec())
        .collect();
    assert_eq!(firsts.len(), 2);
    assert!(firsts.iter().any(|pixel| near(pixel, BLUE)), "{firsts:?}");
    assert!(firsts.iter().any(|pixel| near(pixel, RED)), "{firsts:?}");
}

#[test]
fn span_crops_desktop() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let path = dir.path().join("a.png");
    RgbaImage::from_fn(16, 8, |x, y| match (x, y) {
        (_, 0..2) => GREEN,
        (0..8, _) => Rgba([RED[0], RED[1], RED[2], u8::MAX]),
        _ => Rgba([BLUE[0], BLUE[1], BLUE[2], u8::MAX]),
    })
    .save(&path)
    .unwrap();
    span(&mut app);
    app.daemon.output_statuses[0].position = Some((8, 0));
    let left = crate::contracts::daemon::OutputStatus {
        name: String::from("DP-2"),
        position: Some((0, 0)),
        ..app.daemon.output_statuses[0].clone()
    };
    app.daemon.output_statuses.push(left);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let picture = app.scene.sharp_loaded().expect("sharp");
    assert_eq!(picture.size, [8, 4]);
    let rgba = picture.rgba().unwrap();
    assert!(rgba.chunks_exact(4).all(|pixel| near(pixel, BLUE)), "{:?}", &rgba[..4]);
}

#[test]
fn output_fill_wins() {
    let mut app = test_app();
    app.config.save_key(skwd_config::keys::display::FILL_MODE, json!("fit"));
    assert_eq!(app.output_fill(OUTPUT), FillMode::Fit);
    let local = format!("{}.{OUTPUT}", skwd_config::keys::display::FILL_MODES);
    app.config.save_key(&local, json!("span"));
    assert_eq!(app.output_fill(OUTPUT), FillMode::Span);
}

#[test]
fn huge_source_fits_frame() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let land_budget = crate::frontend::scene::lighthouse::SHARPEN.land;
    let side = ((land_budget / 4).isqrt() + 1) as u32;
    let path = dir.path().join("huge.png");
    RgbaImage::from_pixel(side, side, Rgba([200, 100, 50, 255])).save(&path).unwrap();
    edit_catalog(&mut app, |catalog| catalog.items[0].path = path.to_string_lossy().into_owned());
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    let held = &app.scene.render.renderer.sharp;
    assert!(!held.is_empty());
    assert!(held.iter().all(|(_, picture)| picture.bytes() <= land_budget));
}

#[test]
fn studio_mode_lands_sharp() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let _ = update(&mut app, Message::Arrange(crate::frontend::arrange::ArrangeMsg::Begin));
    let mode = skwd_config::keys::selector::DISPLAY_MODE.to_owned();
    let pick = crate::frontend::settings::SettingsMsg::Pick(mode, String::from("bias"));
    let _ = update(&mut app, Message::Settings(pick));
    assert_eq!(app.scene.mode, crate::frontend::scene::layout::Mode::Bias);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    assert!(app.panels.arrange.is_some());
    assert!(app.scene.sharp_loaded().is_some());
}

const GROWN: usize = 8;
const SETTLE_FRAMES: usize = 80;
const SPIN_FRAMES: usize = 600;
const FULLSCREEN: [&str; 3] = ["lighthouse", "crescents", "bias"];

fn grow(app: &mut App, path: &std::path::Path) {
    for index in 0..GROWN {
        let mut item = static_wall(&format!("new-{index}.png"), 0);
        item["path"] = json!(path);
        app.on_event(wall_proto::ev::CACHED, &item);
    }
}

#[test]
fn grown_library_sharpens() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    land(&mut app, &mut rx, &mut now);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    let before = app.scene.render.renderer.sharp.len();
    grow(&mut app, &dir.path().join("a.png"));
    land(&mut app, &mut rx, &mut now);
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!(app.scene.render.renderer.sharp.len() > before);
    assert!(!app.animating());
}

#[test]
fn growth_settles_animating() {
    let stuck = FULLSCREEN.map(|mode| {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx) = nest_app(&dir, "static", mode, 2);
        let mut now = Instant::now();
        land(&mut app, &mut rx, &mut now);
        tick_frames(&mut app, &mut now, SETTLE_FRAMES);
        app.preview_resources.render_loop_active = true;
        grow(&mut app, &dir.path().join("0.png"));
        let settled = (0..SPIN_FRAMES).any(|_| {
            app.preview_resources.render_loop_active = true;
            if app.scene.sharp_in_flight() {
                let wake = sharp_wake(&mut rx);
                let _ = update(&mut app, Message::Daemon(wake));
            }
            tick_frames(&mut app, &mut now, 1);
            !app.animating() && !app.scene.sharp_in_flight()
        });
        (mode, settled, app.scene.sharp_all_ready())
    });
    assert_eq!(stuck, FULLSCREEN.map(|mode| (mode, true, true)));
}

#[test]
fn idle_delivery_draws() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = sharp_app(&dir);
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, SETTLE_FRAMES);
    assert!(!app.animating() && app.scene.render.renderer.sharp.is_empty());
    let wake = sharp_wake(&mut rx);
    let _ = update(&mut app, Message::Daemon(wake));
    assert_eq!(app.scene.render.renderer.sharp.len(), 1);
}

fn baked_app(dir: &tempfile::TempDir) -> (App, UnboundedReceiver<Wake>, std::path::PathBuf) {
    let (mut app, rx) = sharp_app(dir);
    let thumb = dir.path().join("thumbs/a.webp");
    let blocks = dir.path().join("blocks/a.bc7z");
    for (path, bytes) in [
        (&thumb, b"thumb".to_vec()),
        (&blocks, packed(&RgbaImage::from_pixel(16, 8, Rgba([200, 100, 50, 255])), false)),
    ] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.thumb = thumb.to_string_lossy().into_owned();
        }
    });
    (app, rx, blocks)
}

fn serves_blocks(app: &mut App, rx: &mut UnboundedReceiver<Wake>) -> bool {
    let mut now = Instant::now();
    land(app, rx, &mut now);
    app.scene.sharp_loaded().expect("sharp").texels.baked()
}

#[test]
fn still_blocks_serve() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("a.png");
    for (set, served) in [(None, true), (Some(false), false), (Some(true), true)] {
        let (mut app, mut rx, _) = baked_app(&dir);
        if let Some(enabled) = set {
            app.config.save_key(skwd_config::keys::performance::STILL_BLOCKS, json!(enabled));
        }
        assert_eq!(serves_blocks(&mut app, &mut rx), served, "{set:?}");
        assert_eq!(shelved(&app, &source), !served, "shelf copy {set:?}");
    }
}

#[test]
fn unbaked_still_decodes() {
    let spoils: [(&str, fn(&std::path::Path)); 2] = [
        ("missing", |blocks| std::fs::remove_file(blocks).unwrap()),
        ("stale", |blocks| {
            let file = std::fs::File::options().append(true).open(blocks).unwrap();
            file.set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
        }),
    ];
    for (name, spoil) in spoils {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, mut rx, blocks) = baked_app(&dir);
        assert!(app.config.still_blocks());
        spoil(&blocks);
        assert!(!serves_blocks(&mut app, &mut rx), "{name}");
    }
}

fn stamp(path: &std::path::Path, time: std::time::SystemTime) {
    let file = std::fs::File::options().append(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

#[test]
fn scene_still_ignores_thumb() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx, _) = baked_app(&dir);
    let clip = encode(dir.path(), "turns.mp4", TURNING, &["-c:v", "libx264"]);
    let now = std::time::SystemTime::now();
    let second = std::time::Duration::from_secs(1);
    stamp(&clip, now - second);
    stamp(&dir.path().join("thumbs/a.webp"), now + second);
    let block = dir.path().join("blocks/a.bc7z");
    stamp(&block, now);
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.kind = WallpaperKind::We;
            item.scene_clip = clip.to_string_lossy().into_owned();
        }
    });
    assert!(serves_blocks(&mut app, &mut rx));
}
