use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ff::packet::Ref;

use super::{Decoder, Devices, FRAME_FLOOR, ff, ffi, still, still_cost};
use crate::contracts::rendering::{Pixels, Planes};
use crate::infrastructure::footage::{Clip, Source, TURNED, TURNING, encode};

const SMALL: &str = "testsrc2=s=32x32:r=12:d=1";
const SQUARE: &str = "testsrc2=s=256x256:r=12:d=1";
const PINNED_CLIP: &str = "SKWD_PINNED_CLIP";
const ABSENT_INTEL: &[paper_control::gpu::testing::Card] = &[paper_control::gpu::testing::Card {
    address: "0000:00:02.0",
    vendor: 0x8086,
    device: 1,
    nodes: &["card8", "renderD136"],
}];

fn opened(path: &Path) -> Decoder {
    ff::init().unwrap();
    let input = ff::format::input(path).unwrap();
    Decoder::first(input, Duration::ZERO, None).unwrap().0
}

#[test]
fn packet_references_return() {
    let dir = tempfile::tempdir().unwrap();
    let audio = ["-f", "lavfi", "-i", "anullsrc=r=8000:cl=mono", "-c:a", "aac"];
    let video = ["-c:v", "mpeg4", "-threads", "1"];
    let path = encode(dir.path(), "packets.mp4", SMALL, &[&audio[..], &video[..]].concat());
    let mut decoder = opened(&path);
    while let Some(frame) = decoder.next().unwrap() {
        drop(frame);
    }
    let packet = decoder.observed.take().unwrap();
    drop(decoder);
    let refs = unsafe { ffi::av_buffer_get_ref_count((*packet.as_ptr()).buf) };
    assert_eq!(refs, 1);
}

#[test]
fn software_estimate_floors() {
    let dir = tempfile::tempdir().unwrap();
    let cases = [
        ("eight.mp4", ["-c:v", "mpeg4", "-pix_fmt", "yuv420p"], 32 * 32 * 3 / 2),
        ("ten.mkv", ["-c:v", "ffv1", "-pix_fmt", "yuv420p10le"], 32 * 32 * 3),
    ];
    for (name, args, frame) in cases {
        let decoder = opened(&encode(dir.path(), name, SMALL, &args));
        assert!(!decoder.hardware(), "{name}");
        assert_eq!(decoder.estimated_bytes(), frame * FRAME_FLOOR, "{name}");
    }
}

#[test]
#[ignore = "requires a hardware video decoder"]
fn hardware_pool_estimate() {
    let dir = tempfile::tempdir().unwrap();
    let cases = [
        ("eight.mp4", ["-c:v", "libx264", "-pix_fmt", "yuv420p"], 256 * 256 * 3 / 2),
        ("ten.mp4", ["-c:v", "libx265", "-pix_fmt", "yuv420p10le"], 256 * 256 * 3),
    ];
    for (name, args, frame) in cases {
        let path = encode(dir.path(), name, SQUARE, &args);
        let (decoder, _) = Devices::new(None).open(&path, Duration::ZERO).unwrap();
        assert!(decoder.hardware(), "{name}");
        assert!(decoder.estimated_bytes() >= frame * FRAME_FLOOR, "{name}");
        assert_eq!(decoder.estimated_bytes() % frame, 0, "{name}");
    }
}

#[test]
fn pinned_open_skips_cuda() {
    if let Some(clip) = std::env::var_os(PINNED_CLIP) {
        drop(Devices::new(None).open(Path::new(&clip), Duration::ZERO).unwrap());
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        assert!(!maps.contains("libcuda"), "libcuda loaded");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = encode(dir.path(), "clip.mp4", SQUARE, &["-c:v", "libx264", "-pix_fmt", "yuv420p"]);
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "infrastructure::footage::decoder::tests::pinned_open_skips_cuda"])
        .env(PINNED_CLIP, &clip)
        .env(
            paper_control::gpu::SYSFS_ENV,
            paper_control::gpu::testing::sysfs(dir.path(), ABSENT_INTEL),
        )
        .env(paper_control::gpu::DEVICE_ENV, "pci:0000:00:02.0")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
}

struct Phone {
    degrees: &'static str,
    size: [u32; 2],
    corner: [u32; 2],
}

const PHONES: [Phone; 3] = [
    Phone { degrees: "90", size: [90, 160], corner: [0, 1] },
    Phone { degrees: "180", size: [160, 90], corner: [1, 1] },
    Phone { degrees: "270", size: [90, 160], corner: [1, 0] },
];
const LUMA_RED_FLOOR: u8 = 55;
const PHONE_GRAPH: &str = "color=c=blue:s=160x90:d=1:r=12,drawbox=w=80:h=45:color=red:t=fill";

impl Phone {
    fn record(&self, dir: &Path, format: &str) -> PathBuf {
        let coded = encode(dir, "coded.mp4", PHONE_GRAPH, &["-c:v", "libx264", "-pix_fmt", format]);
        let input = coded.to_str().unwrap();
        let path = dir.join("phone.mp4");
        let status = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-display_rotation", self.degrees, "-i", input])
            .args(["-c", "copy"])
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success());
        path
    }

    fn assert_upright(&self, picture: &impl Planes) {
        assert_eq!(picture.size(), self.size, "{} size", self.degrees);
        let Pixels::Memory { luma, .. } = picture.pixels() else { panic!("memory frame") };
        let [width, height] = self.size;
        for corner in [[0, 0], [1, 0], [0, 1], [1, 1]] {
            let x = width / 8 + corner[0] * width * 3 / 4;
            let y = height / 8 + corner[1] * height * 3 / 4;
            let red = luma.bytes[(y * luma.stride + x) as usize] > LUMA_RED_FLOOR;
            assert_eq!(red, corner == self.corner, "{} {corner:?}", self.degrees);
        }
    }
}

#[test]
fn frames_follow_rotation() {
    for format in ["yuv420p", "nv12"] {
        for phone in &PHONES {
            let dir = tempfile::tempdir().unwrap();
            ff::init().unwrap();
            let input = ff::format::input(phone.record(dir.path(), format)).unwrap();
            let (mut decoder, first) = Decoder::first(input, Duration::ZERO, None).unwrap();
            phone.assert_upright(&first);
            drop(first);
            for _ in 0..3 {
                phone.assert_upright(&decoder.next().unwrap().unwrap());
            }
        }
    }
}

#[test]
fn still_starts_late() {
    let dir = tempfile::tempdir().unwrap();
    let path = encode(dir.path(), "turns.mp4", TURNING, &["-c:v", "libx264"]);
    for (start, want) in [(Duration::ZERO, [255, 0, 0]), (TURNED, [0, 0, 255])] {
        let picture = still(&path, start).expect("still");
        assert_eq!(picture.dimensions(), (32, 16));
        let [r, g, b, a] = picture.get_pixel(16, 8).0;
        let gap = [r, g, b].iter().zip(want).map(|(got, want)| got.abs_diff(want)).max();
        assert!(gap < Some(8) && a == u8::MAX, "{start:?} {:?}", [r, g, b]);
    }
}

#[test]
fn still_cost_floors() {
    let dir = tempfile::tempdir().unwrap();
    let path = encode(dir.path(), "cost.mp4", SMALL, &["-c:v", "mpeg4", "-pix_fmt", "yuv420p"]);
    let decoding = 32 * 32 * 3 / 2 * FRAME_FLOOR;
    assert_eq!(still_cost(&path), Some(([32, 32], decoding as u64)));
    assert_eq!(still_cost(&dir.path().join("none.mp4")), None);
}

#[test]
fn late_start_wraps() {
    let dir = tempfile::tempdir().unwrap();
    let path = encode(dir.path(), "short.mp4", SMALL, &["-c:v", "mpeg4"]);
    for start in [Duration::from_millis(960), Duration::from_secs(5)] {
        ff::init().unwrap();
        let input = ff::format::input(&path).unwrap();
        let (_, frame) =
            Decoder::first(input, start, None).unwrap_or_else(|err| panic!("{start:?}: {err}"));
        assert_eq!(frame.at, Duration::ZERO, "{start:?}");
    }
}
