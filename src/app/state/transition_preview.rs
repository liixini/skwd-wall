use std::time::{Duration, Instant};

use paper_control::transitions::TransitionColours;
use wall_proto::transitions::Pair;

use crate::contracts::rendering::PreviewRequest;
use crate::domain::effects::ShaderSpec;
use crate::frontend::effects::next_source_version;
use crate::infrastructure::preview::{PreviewRun, TransitionPreviewWorker};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameFor {
    Workbench,
    Studio,
}

const PAIR_WAIT: Duration = Duration::from_millis(500);

#[derive(Default)]
enum Asked {
    #[default]
    Idle,
    Waiting {
        keys: [String; 2],
        generation: u64,
        since: Instant,
    },
    Known {
        keys: [String; 2],
        pair: Option<Pair>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum PairStep {
    Ask(u64),
    Wait,
    Play(Option<Pair>),
}

#[derive(Default)]
pub(crate) struct PairAsk {
    asked: Asked,
    generation: u64,
}

impl PairAsk {
    pub(crate) fn step(&mut self, keys: &[String; 2], now: Instant) -> PairStep {
        match &self.asked {
            Asked::Known { keys: known, pair } if known == keys => {
                return PairStep::Play(pair.clone());
            }
            Asked::Waiting { keys: asked, since, .. } if asked == keys => {
                if now.duration_since(*since) < PAIR_WAIT {
                    return PairStep::Wait;
                }
                log::info!(
                    "transition preview: no pair answer in {}ms, playing stock",
                    PAIR_WAIT.as_millis()
                );
                self.asked = Asked::Known { keys: keys.clone(), pair: None };
                return PairStep::Play(None);
            }
            _ => {}
        }
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        self.asked = Asked::Waiting { keys: keys.clone(), generation, since: now };
        PairStep::Ask(generation)
    }

    pub(crate) fn adopt(&mut self, generation: u64, pair: Option<Pair>) {
        let Asked::Waiting { keys, generation: asked, .. } = &self.asked else { return };
        if *asked == generation {
            self.asked = Asked::Known { keys: keys.clone(), pair };
        }
    }

    fn forget(&mut self) {
        self.asked = Asked::Idle;
    }
}

#[derive(Default)]
struct Still {
    key: String,
    generation: u64,
    streamed: bool,
}

#[derive(Default)]
pub(crate) struct TransitionPreviewState {
    worker: TransitionPreviewWorker,
    pub(crate) pair: PairAsk,
    still: Still,
    pub(crate) handle: Option<iced::advanced::image::Handle>,
    pub(crate) frame: Option<PreviewRequest>,
    pub(crate) dragging: bool,
    held: TransitionColours,
    held_for: String,
}

impl TransitionPreviewState {
    pub(crate) fn stop(&mut self) {
        self.worker.stop();
        self.pair.forget();
        self.still.key.clear();
        self.handle = None;
        self.frame = None;
        self.dragging = false;
    }

    pub(crate) fn colours(
        &mut self,
        shader: &str,
        read: impl FnOnce() -> TransitionColours,
    ) -> TransitionColours {
        if self.dragging && self.held_for != shader {
            self.dragging = false;
        }
        if !self.dragging {
            self.held = read();
            self.held_for = shader.to_string();
        }
        self.held.clone()
    }

    pub(crate) fn ensure(&mut self, run: &PreviewRun<'_>) {
        self.worker.ensure(run);
    }

    pub(crate) fn still_for(&mut self, run: &PreviewRun<'_>) -> Option<u64> {
        let key = crate::infrastructure::preview::run_key(run);
        if self.still.key == key {
            return None;
        }
        let generation = self.still.generation.wrapping_add(1);
        self.still = Still { key, generation, streamed: false };
        Some(generation)
    }

    pub(crate) fn show_still(&mut self, generation: u64, rgba: Vec<u8>, size: [u32; 2]) -> bool {
        let Still { key, generation: wanted, streamed } = &self.still;
        if key.is_empty() || *wanted != generation || *streamed {
            return false;
        }
        self.frame = Some(studio_frame(rgba, size));
        true
    }

    pub(crate) fn take_frame(&mut self, target: FrameFor) {
        let Some(pixels) = self.worker.take_frame() else {
            return;
        };
        let [width, height] = self.worker.size();
        match target {
            FrameFor::Workbench => {
                self.handle = Some(iced::advanced::image::Handle::from_rgba(width, height, pixels));
            }
            FrameFor::Studio => {
                self.still.streamed = true;
                self.frame = Some(studio_frame(pixels, [width, height]));
            }
        }
    }

    pub(crate) fn ended(&self) -> bool {
        self.worker.ended()
    }
}

fn studio_frame(rgba: Vec<u8>, [width, height]: [u32; 2]) -> PreviewRequest {
    PreviewRequest {
        rgba: std::sync::Arc::new(rgba),
        width,
        height,
        version: next_source_version(),
        shader: ShaderSpec::default(),
    }
}

#[cfg(test)]
mod tests;
