use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use paper_control::TransitionAnalysis;
use paper_control::transitions::{TRANSITION_COLOURS_ENV, TransitionColours};

pub(crate) const PREVIEW_W: u32 = 640;
pub(crate) const PREVIEW_H: u32 = 360;
const ONCE: &str = "--preview-once";
const REAPER: &str = "preview-reaper";

#[cfg(test)]
static WAITERS: Mutex<Vec<(u32, Option<String>)>> = Mutex::new(Vec::new());

#[derive(Default)]
struct PreviewFrame {
    generation: u64,
    pixels: Option<Vec<u8>>,
    ended: bool,
}

type Shared = Arc<Mutex<PreviewFrame>>;

pub(crate) struct PreviewRun<'a> {
    pub(crate) from: &'a str,
    pub(crate) to: &'a str,
    pub(crate) shader: &'a str,
    pub(crate) fill_mode: &'a str,
    pub(crate) duration_ms: u64,
    pub(crate) frame_ms: u64,
    pub(crate) colours: &'a TransitionColours,
    pub(crate) size: [u32; 2],
    pub(crate) once: bool,
    pub(crate) analysis: Option<&'a TransitionAnalysis>,
}

pub(crate) struct TransitionPreviewWorker {
    child: Option<Child>,
    latest: Shared,
    key: String,
    seen: usize,
    size: [u32; 2],
}

impl Default for TransitionPreviewWorker {
    fn default() -> Self {
        Self {
            child: None,
            latest: Arc::new(Mutex::new(PreviewFrame::default())),
            key: String::new(),
            seen: 0,
            size: [PREVIEW_W, PREVIEW_H],
        }
    }
}

impl TransitionPreviewWorker {
    pub(crate) fn stop(&mut self) {
        {
            let mut latest = self.latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            latest.generation = latest.generation.wrapping_add(1);
            latest.pixels = None;
            latest.ended = false;
        }
        if let Some(child) = self.child.take() {
            reap(child);
        }
        self.key.clear();
        self.seen = 0;
    }

    pub(crate) fn ensure(&mut self, run: &PreviewRun<'_>) {
        let PreviewRun { from, to, shader, duration_ms, size, .. } = *run;
        let colours = colours_json(run.colours);
        let key = restart_key(run, &colours);
        if self.key == key && self.child.is_some() {
            return;
        }
        self.stop();
        if from.is_empty()
            || to.is_empty()
            || crate::infrastructure::handoff::intercepted(
                crate::infrastructure::handoff::Handoff::TransitionPreview,
            )
        {
            return;
        }
        let bin = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("skwd-wall-vk")))
            .filter(|path| path.exists())
            .unwrap_or_else(|| PathBuf::from("skwd-wall-vk"));
        let Ok(mut child) = command(bin, run, &colours).and_then(|mut command| command.spawn())
        else {
            log::warn!("transition preview: could not start the renderer");
            return;
        };
        log::info!(
            "transition preview: spawned pid {} shader={shader} {duration_ms}ms from={from} to={to}",
            child.id()
        );
        let Some(mut out) = child.stdout.take() else {
            reap(child);
            return;
        };
        let latest = Arc::clone(&self.latest);
        let generation =
            latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).generation;
        let reader = std::thread::Builder::new().name("preview-stream".into()).spawn(move || {
            let mut header = [0u8; 12];
            if out.read_exact(&mut header).is_err() || &header[0..4] != b"SKWP" {
                return;
            }
            let w = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
            let h = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
            if [w, h] != size {
                log::warn!("transition preview: rejected unexpected stream dimensions {w}x{h}");
                return;
            }
            log::info!("transition preview: stream header {w}x{h}");
            let mut buf = vec![0u8; w as usize * h as usize * 4];
            let mut got = 0u64;
            while out.read_exact(&mut buf).is_ok() {
                got += 1;
                if got.is_multiple_of(120) {
                    log::debug!("transition preview: {got} frames read");
                }
                if !publish_frame(&latest, generation, &buf) {
                    break;
                }
            }
            log::info!("transition preview: stream ended after {got} frames");
            end_stream(&latest, generation);
        });
        if let Err(error) = reader {
            log::warn!("transition preview: could not start stream reader: {error}");
            reap(child);
            return;
        }
        self.child = Some(child);
        self.key = key;
        self.size = size;
    }

    pub(crate) fn size(&self) -> [u32; 2] {
        self.size
    }

    pub(crate) fn ended(&self) -> bool {
        self.child.is_none() || drained(&self.latest)
    }

    pub(crate) fn take_frame(&mut self) -> Option<Vec<u8>> {
        let frame =
            self.latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).pixels.take();
        let pixels = frame?;
        self.seen = self.seen.wrapping_add(1);
        if self.seen % 120 == 1 {
            log::info!("transition preview: {} frames delivered", self.seen);
        }
        Some(pixels)
    }
}

pub(crate) fn run_key(run: &PreviewRun<'_>) -> String {
    restart_key(run, &colours_json(run.colours))
}

fn restart_key(run: &PreviewRun<'_>, colours: &str) -> String {
    let PreviewRun { from, to, shader, fill_mode, duration_ms, frame_ms, size, once, .. } = *run;
    let [width, height] = size;
    format!(
        "{shader}\u{0}{fill_mode}\u{0}{duration_ms}\u{0}{frame_ms}\u{0}{from}\u{0}{to}\u{0}{colours}\u{0}{width}x{height}\u{0}{once}"
    )
}

fn colours_json(colours: &TransitionColours) -> String {
    serde_json::to_string(colours).expect("colour map json")
}

fn command(bin: PathBuf, run: &PreviewRun<'_>, colours: &str) -> std::io::Result<Command> {
    let mut command = Command::new(bin);
    command
        .arg("*")
        .arg(run.to)
        .arg("--transition-from")
        .arg(run.from)
        .arg("--shader")
        .arg(run.shader)
        .arg("--fill-mode")
        .arg(run.fill_mode)
        .arg("--preview-stream")
        .arg("--preview-size")
        .arg(format!("{}x{}", run.size[0], run.size[1]))
        .arg("--duration-ms")
        .arg(run.duration_ms.max(300).to_string())
        .arg("--preview-frame-ms")
        .arg(run.frame_ms.to_string())
        .env(TRANSITION_COLOURS_ENV, colours)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if run.once {
        command.arg(ONCE);
    }
    if paper_control::transitions::needs_analysis(run.shader) {
        let analysis = match run.analysis {
            Some(analysis) => analysis.clone(),
            None => super::stock::analysis(
                std::path::Path::new(run.from),
                std::path::Path::new(run.to),
            )?,
        };
        command.env(
            paper_control::ANALYSIS_ENV,
            serde_json::to_string(&analysis).map_err(std::io::Error::other)?,
        );
    }
    Ok(command)
}

fn end_stream(latest: &Shared, generation: u64) {
    let mut slot = latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if slot.generation == generation {
        slot.ended = true;
    }
}

fn drained(latest: &Shared) -> bool {
    let slot = latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    slot.ended && slot.pixels.is_none()
}

fn publish_frame(latest: &Shared, generation: u64, pixels: &[u8]) -> bool {
    let mut slot = latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if slot.generation != generation {
        return false;
    }
    match slot.pixels.as_mut() {
        Some(previous) => previous.copy_from_slice(pixels),
        None => slot.pixels = Some(pixels.to_vec()),
    }
    true
}

fn reap(mut child: Child) {
    let _ = child.kill();
    let spawned = std::thread::Builder::new().name(String::from(REAPER)).spawn(move || {
        let _ = child.wait();
        #[cfg(test)]
        WAITERS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((child.id(), std::thread::current().name().map(String::from)));
    });
    if let Err(error) = spawned {
        log::warn!("transition preview: reaper thread failed: {error}");
    }
}

impl Drop for TransitionPreviewWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

mod tests;
