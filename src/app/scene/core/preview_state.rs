use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::contracts::preview::{Upload, UploadQueue};
use crate::frontend::scene::layout::Mode;

use super::footage_state::{Stream, Streams};
use super::model::{RebuildCtx, SceneCore};

const CARD_STREAMS: usize = 1;
const PLANES_KEPT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Keep {
    Idle,
    Playing,
    Until(Instant),
}

pub(super) struct PreviewState {
    pub(super) pending_preview: Option<(usize, Instant)>,
    pub(super) preview_enabled: bool,
    pub(super) preview_delay_ms: u64,
    pub(super) live_fps: u32,
    pub(super) live_target: Option<usize>,
    pub(super) live_injected: Option<usize>,
    pub(super) refused: Option<usize>,
    pub(super) out_store: Option<usize>,
    pub(super) sandy_out_pending: bool,
    pub(super) streams: Streams,
    pub(super) outgoing: Option<Stream>,
    pub(super) keep: Keep,
}

impl PreviewState {
    pub(super) fn new() -> Self {
        Self {
            pending_preview: None,
            preview_enabled: true,
            preview_delay_ms: 250,
            live_fps: 30,
            live_target: None,
            live_injected: None,
            refused: None,
            out_store: None,
            sandy_out_pending: false,
            streams: Streams::default(),
            outgoing: None,
            keep: Keep::Idle,
        }
    }
}

impl SceneCore {
    pub fn preview_config(&self) -> (bool, u64, u32) {
        (
            self.preview_state.preview_enabled,
            self.preview_state.preview_delay_ms,
            self.preview_state.live_fps,
        )
    }

    pub fn preview_deadline(&self) -> Option<Instant> {
        self.preview_state.pending_preview.map(|(_, at)| at)
    }

    pub fn preview_deadline_due(&self, now: Instant) -> bool {
        self.preview_deadline().is_some_and(|at| now >= at)
    }

    pub fn planes_deadline(&self) -> Option<Instant> {
        match self.preview_state.keep {
            Keep::Until(until) => Some(until),
            Keep::Idle | Keep::Playing => None,
        }
    }

    pub(super) fn keep_planes(&mut self) -> bool {
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        self.preview_state.keep = match self.preview_state.keep {
            _ if self.footage_playing() => Keep::Playing,
            Keep::Playing => Keep::Until(now + PLANES_KEPT),
            Keep::Until(until) if until > now => Keep::Until(until),
            Keep::Until(_) | Keep::Idle => Keep::Idle,
        };
        self.preview_state.keep != Keep::Idle
    }

    pub fn set_preview_config(&mut self, enabled: bool, delay_ms: u64, live_fps: u32) {
        log::info!("preview config: enabled={enabled} delay={delay_ms}ms fps={live_fps}");
        let disable = self.preview_state.preview_enabled && !enabled;
        self.preview_state.preview_enabled = enabled;
        self.preview_state.preview_delay_ms = delay_ms;
        self.set_live_preview_fps(live_fps);
        if disable {
            self.teardown_previews();
        }
    }

    pub fn set_live_preview_fps(&mut self, live_fps: u32) {
        self.preview_state.live_fps = live_fps;
    }

    pub(super) fn teardown_previews(&mut self) {
        self.preview_state.pending_preview = None;
        self.preview_state.live_target = None;
        self.preview_state.live_injected = None;
        self.preview_state.refused = None;
        self.preview_state.out_store = None;
        self.preview_state.sandy_out_pending = false;
        self.preview_state.outgoing = None;
        self.preview_state.keep = Keep::Idle;
        if self.render.keep_planes {
            Arc::make_mut(&mut self.render).keep_planes = false;
        }
    }

    pub(crate) fn release_while_hidden(&mut self) {
        self.teardown_previews();
        self.release_sharp();
        self.reset_exit();
    }

    pub(super) fn preview_hover(&self) -> Option<usize> {
        match self.mode {
            Mode::Sandy | Mode::Collection => None,
            _ => self.hover,
        }
    }

    fn focused_footage(&self, ctx: &RebuildCtx<'_>) -> Option<usize> {
        if self.sharpening().is_some() {
            return None;
        }
        preview_candidates(self.preview_hover(), self.current, self.user_engaged).find_map(
            |filtered_index| {
                let store_index = *ctx.filtered.get(filtered_index)? as usize;
                ctx.catalog.items.get(store_index)?.footage().is_some().then_some(store_index)
            },
        )
    }

    pub(super) fn preview_delay(&self) -> Duration {
        Duration::from_millis(self.preview_state.preview_delay_ms)
    }

    pub(super) fn manage_preview(&mut self, ctx: &mut RebuildCtx<'_>) -> bool {
        let before = self.preview_slot_idx();
        let now = self.motion.last_tick.unwrap_or_else(Instant::now);
        let target = if self.preview_state.preview_enabled
            && !self.hidden()
            && !self.input_idle
            && !self.hand_tall_in_use()
        {
            self.focused_footage(ctx)
        } else {
            None
        };
        self.out_capture(ctx);
        if !self.sandy_flying() {
            self.preview_state.outgoing = None;
        }
        self.live_arm(now, target);
        self.preview_slot_idx() != before
    }

    fn out_capture(&mut self, ctx: &mut RebuildCtx<'_>) {
        if !std::mem::take(&mut self.preview_state.sandy_out_pending) {
            return;
        }
        let from_store =
            self.sandy.from.and_then(|index| ctx.filtered.get(index).map(|&store| store as usize));
        if let Some(store_index) =
            from_store.filter(|&store_index| self.preview_slot_idx() == Some(store_index))
        {
            push_out_freeze(ctx.uploads);
            self.preview_state.out_store = Some(store_index);
            if self.xp.sandy.video_out_live {
                self.preview_state.outgoing = self.preview_state.streams.detach_play();
                self.restore_live();
            }
        } else {
            self.preview_state.out_store = None;
        }
    }

    fn live_arm(&mut self, now: Instant, target: Option<usize>) {
        let pending_matches =
            matches!(self.preview_state.pending_preview, Some((index, _)) if Some(index) == target);
        if self.preview_state.live_target != target && !pending_matches {
            self.restore_live();
            self.preview_state.pending_preview =
                target.map(|index| (index, now + self.preview_delay()));
        }
        if let Some((index, at)) = self.preview_state.pending_preview {
            if Some(index) != target {
                self.preview_state.pending_preview = None;
            } else if now >= at {
                self.preview_state.pending_preview = None;
                self.preview_state.live_target = Some(index);
                log::info!("preview live: target idx {index}");
            }
        }
    }

    fn restore_live(&mut self) {
        self.preview_state.live_target = None;
        self.preview_state.live_injected = None;
        self.preview_state.refused = None;
    }

    pub(super) fn preview_slot_idx(&self) -> Option<usize> {
        self.preview_state.live_injected
    }

    fn sandy_flying(&self) -> bool {
        self.mode == Mode::Sandy && !self.sandy.prog.settled() && self.sandy_ring_quiet()
    }

    pub fn outgoing_token(&self) -> Option<u64> {
        self.preview_state.outgoing.map(|stream| stream.token)
    }

    pub fn play_token(&self, store: u32) -> Option<u64> {
        self.preview_state.streams.play_of(store)
    }

    fn card_rests(&self) -> bool {
        if self.mode == Mode::Sandy {
            return self.sandy.edge_pan == 0.0 && self.sandy_ring_quiet();
        }
        self.camera_settled()
    }

    pub fn plan_card(&mut self) -> Vec<Stream> {
        let rests = self.card_rests();
        let refused = self.preview_state.refused;
        let picked = self
            .preview_state
            .live_target
            .filter(|store| rests && refused != Some(*store))
            .map(|store| store as u32);
        self.preview_state.streams.plan(picked, &[], CARD_STREAMS)
    }

    pub fn card_open(&self, token: u64) -> bool {
        self.preview_state.streams.find(token).is_some()
    }

    pub fn card_shown(&mut self, token: u64) -> bool {
        let Some(stream) = self.preview_state.streams.find(token) else { return false };
        let store = stream.store as usize;
        if self.preview_state.live_injected == Some(store) {
            return false;
        }
        log::info!("preview live: first frame for idx {store}");
        self.preview_state.live_injected = Some(store);
        self.motion.needs_frame = true;
        true
    }

    pub fn card_ended(&mut self, token: u64) {
        if self.outgoing_token() == Some(token) {
            self.preview_state.outgoing = None;
        }
        if let Some(stream) = self.preview_state.streams.ended(token) {
            self.preview_state.refused = Some(stream.store as usize);
        }
    }
}

pub(super) fn preview_candidates(
    hover: Option<usize>,
    current: usize,
    engaged: bool,
) -> impl Iterator<Item = usize> {
    hover.into_iter().chain(engaged.then_some(current))
}

fn push_out_freeze(uploads: &UploadQueue) {
    uploads.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(Upload {
        tier: 5,
        layer: 0,
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        compressed: false,
        data: Vec::new(),
        recycle: None,
    });
}

mod tests;
