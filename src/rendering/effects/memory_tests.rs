use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::GpuPreviewRenderer;
use crate::contracts::rendering::{PreviewRenderer, PreviewRequest};
use crate::domain::effects::ShaderSpec;
use crate::frontend::effects::next_source_version;
use crate::frontend::headless::{render, share};
use crate::frontend::ui::UI_FONT;

const FRAME: [u32; 2] = [2210, 1243];
const FRAMES: usize = 200;
const SETTLE: usize = 3;
const WARM: usize = 500;
const SCREEN: iced::Size = iced::Size::new(320.0, 180.0);
const PIXEL: [u8; 4] = [200, 30, 90, 255];
const NVIDIA: u32 = 0x10de;
const KEPT_KIB: u64 = 4 * 1024;
const FURTHER_CYCLES: usize = 40;
const FURTHER_KIB: u64 = 16 * 1024;
const STATUS: &str = "/proc/self/status";
const STAT: &str = "/proc/self/stat";
const CPU_TICKS: [usize; 2] = [11, 12];
const TICKS_PER_SECOND: u32 = 100;
const SMAPS: &str = "/proc/self/smaps";
const CONTROL: &str = "nvidiactl";
const RSS: &str = "Rss:";
const FIELDS: [&str; 5] = ["VmRSS:", "RssAnon:", "RssFile:", "RssShmem:", "VmHWM:"];

#[derive(Debug)]
struct Memory {
    status: [u64; 5],
    own: u64,
    control: u64,
}

fn kib(rest: &str) -> u64 {
    rest.split_whitespace().next().and_then(|value| value.parse().ok()).unwrap_or_default()
}

fn memory() -> Memory {
    let status = std::fs::read_to_string(STATUS).expect("status");
    let field = |name: &str| status.lines().find_map(|line| line.strip_prefix(name)).map_or(0, kib);
    let smaps = std::fs::read_to_string(SMAPS).expect("smaps");
    let mut inside = false;
    let (mut own, mut control) = (0, 0);
    for line in smaps.lines() {
        if let Some(rest) = line.strip_prefix(RSS) {
            *(if inside { &mut control } else { &mut own }) += kib(rest);
        } else if line.split_whitespace().next().is_some_and(|head| head.contains('-')) {
            inside = line.ends_with(CONTROL);
        }
    }
    Memory { status: FIELDS.map(field), own, control }
}

fn cpu() -> Duration {
    let stat = std::fs::read_to_string(STAT).expect("stat");
    let (_, fields) = stat.rsplit_once(')').expect("stat fields");
    let fields: Vec<&str> = fields.split_whitespace().collect();
    let ticks: u64 = CPU_TICKS.iter().map(|&idx| fields[idx].parse::<u64>().expect("ticks")).sum();
    Duration::from_secs(ticks) / TICKS_PER_SECOND
}

fn nvidia() -> bool {
    crate::frontend::headless::adapter().is_ok_and(|adapter| adapter.get_info().vendor == NVIDIA)
}

fn show(request: Option<&PreviewRequest>) {
    render(SCREEN, UI_FONT, (1, iced::mouse::Cursor::Unavailable), iced::Color::BLACK, || {
        match request {
            Some(request) => PreviewRenderer::<()>::view(&GpuPreviewRenderer, request.clone()),
            None => iced::widget::Space::new().into(),
        }
    });
}

fn frame(rgba: &Arc<Vec<u8>>, size: [u32; 2]) -> PreviewRequest {
    let [width, height] = size;
    PreviewRequest {
        rgba: rgba.clone(),
        width,
        height,
        version: next_source_version(),
        shader: ShaderSpec::default(),
    }
}

fn report(label: &str, memory: &Memory) {
    let fields = FIELDS.iter().zip(memory.status).map(|(name, value)| format!("{name} {value}"));
    let fields: Vec<String> = fields.collect();
    let Memory { own, control, .. } = memory;
    eprintln!("{label}: {} own Rss: {own} {CONTROL} Rss: {control}", fields.join(" "));
}

#[test]
#[ignore = "needs an NVIDIA adapter and a process of its own"]
fn preview_memory_returns() {
    if !nvidia() {
        writeln!(std::io::stderr(), "preview_memory_returns: not measured, no NVIDIA adapter")
            .expect("stderr");
        return;
    }
    let _renderer = share(UI_FONT);
    let [width, height] = FRAME;
    let rgba = Arc::new(PIXEL.repeat(width as usize * height as usize));
    let dot = Arc::new(PIXEL.to_vec());
    let play = || (0..FRAMES).for_each(|_| show(Some(&frame(&rgba, FRAME))));
    let stop = || (0..SETTLE).for_each(|_| show(None));
    (0..WARM).for_each(|_| show(None));
    let idle = memory();
    report("idle", &idle);
    show(Some(&frame(&dot, [1, 1])));
    stop();
    let before = memory();
    report("before", &before);
    let (started, used) = (Instant::now(), cpu());
    play();
    let (wall, used) = (started.elapsed().as_millis(), cpu().saturating_sub(used).as_millis());
    eprintln!("frames: {FRAMES} cpu {used} ms wall {wall} ms");
    report("playing", &memory());
    stop();
    let after = memory();
    report("after", &after);
    let kept = after.own.saturating_sub(before.own) + after.control.saturating_sub(idle.control);
    assert!(kept < KEPT_KIB, "kept {kept} KiB");
    (0..FURTHER_CYCLES).for_each(|_| {
        play();
        stop();
    });
    let further = memory();
    report("further", &further);
    let more = further.status[0].saturating_sub(after.status[0]);
    assert!(more < FURTHER_KIB, "further {more} KiB");
}
