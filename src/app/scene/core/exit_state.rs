use std::time::{Duration, Instant};

use crate::contracts::picker::{BiasExit, CrescentsExit, Handover, LighthouseExit};
use crate::frontend::animation::{MS_PER_SECOND, MotionProfile, Tween, ease_in_cubic};
use crate::frontend::scene::handover::HANDOVER;
use crate::frontend::scene::layout::Mode;

use super::model::SceneCore;

pub(crate) const APPLY_GIVE_UP: Duration = Duration::from_secs(25);
const WINDUP_REASON: &str = "exit_windup";
const REVEAL_REASON: &str = "exit_reveal";
const WAIT_REASON: &str = "exit_wait";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Idle,
    Windup,
    Hold,
    Reveal,
    Unwind,
    Stranded,
    Due,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Waiting,
    Ready,
    Missed,
}

#[derive(Clone, Copy)]
pub(super) struct Answer {
    applied: bool,
    shot: Shot,
}

impl Answer {
    const WAITING: Self = Self { applied: false, shot: Shot::Waiting };

    fn ready(self) -> bool {
        self.applied && self.shot != Shot::Waiting
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Portrait {
    Unasked,
    Owed,
    Taken,
}

pub(super) struct ExitState {
    pub(super) phase: Exit,
    pub(super) windup: Tween,
    pub(super) reveal: Tween,
    pub(super) hold: Option<Instant>,
    pub(super) ticked: Option<Instant>,
    pub(super) held_since: Option<Instant>,
    pub(super) wait: f32,
    pub(super) answer: Answer,
    pub(super) gave_up: bool,
    offer: Handover,
    before: f32,
    portrait: Portrait,
}

impl ExitState {
    pub(super) fn new() -> Self {
        let motion = MotionProfile::default();
        Self {
            phase: Exit::Idle,
            windup: motion.override_tween(0.0, MS_PER_SECOND),
            reveal: motion.override_tween(0.0, MS_PER_SECOND),
            hold: None,
            ticked: None,
            held_since: None,
            wait: 0.0,
            answer: Answer::WAITING,
            gave_up: false,
            offer: Handover::Picker,
            before: 0.0,
            portrait: Portrait::Unasked,
        }
    }
}

impl SceneCore {
    pub fn offer_handover(&mut self, offer: Handover) {
        if !self.exiting() {
            self.exit.offer = offer;
        }
    }

    pub fn hands_over(&self) -> bool {
        let wanted = match self.mode {
            Mode::Lighthouse => self.xp.lighthouse.exit.handover(),
            Mode::Crescents => self.xp.crescents.exit.handover(),
            Mode::Bias => self.xp.bias.exit.handover(),
            _ => Handover::Cover,
        };
        wanted != Handover::Cover
    }

    pub(super) fn lighthouse_take(&self) -> LighthouseExit {
        self.xp.lighthouse.exit.playing(self.exit.offer)
    }

    pub(super) fn crescents_take(&self) -> CrescentsExit {
        self.xp.crescents.exit.playing(self.exit.offer)
    }

    pub(super) fn bias_take(&self) -> BiasExit {
        self.xp.bias.exit.playing(self.exit.offer)
    }

    pub fn handover(&self) -> Handover {
        match self.mode {
            Mode::Lighthouse => self.lighthouse_take().handover(),
            Mode::Crescents => self.crescents_take().handover(),
            Mode::Bias => self.bias_take().handover(),
            _ => Handover::Cover,
        }
    }

    pub fn stilled(&self) -> bool {
        self.handover() == Handover::Picker && !matches!(self.exit.phase, Exit::Idle | Exit::Unwind)
    }

    pub fn take_portrait(&mut self) -> bool {
        let due = self.exit.portrait == Portrait::Owed && self.card.flipped.is_none();
        if due {
            self.exit.portrait = Portrait::Taken;
        }
        due
    }

    pub fn closing_left(&self, now: Instant) -> Duration {
        let Some(stance) = self.stance() else { return Duration::ZERO };
        let left = (1.0 - self.exit.windup.x) * stance.exit.windup * self.motion.scale;
        let since = self.exit.ticked.map_or(Duration::ZERO, |at| now.saturating_duration_since(at));
        Duration::from_secs_f32(left).saturating_sub(since)
    }

    pub fn begin_exit(&mut self, now: Instant) -> bool {
        let Some(stance) = self.stance() else { return false };
        if self.exiting() {
            return false;
        }
        if let Some(brace) = stance.brace {
            brace(self);
        }
        self.exit.windup = self.exit_tween(stance.exit.windup);
        self.exit.windup.retarget(1.0);
        self.exit.reveal = self.exit_tween(stance.exit.reveal);
        self.set_exit(Exit::Windup);
        self.exit.ticked = Some(now);
        self.exit.answer = Answer::WAITING;
        if self.stilled() {
            self.hold_still();
        }
        self.motion.needs_frame = true;
        true
    }

    pub fn leave_home(&mut self, now: Instant) {
        if !self.stilled() || !self.waiting_exit() {
            return;
        }
        self.exit.before = self.closing_since();
        self.exit.offer = Handover::Home;
        let Some(stance) = self.stance() else { return };
        self.exit.windup = self.exit_tween(stance.exit.windup);
        self.exit.windup.retarget(1.0);
        self.set_exit(Exit::Windup);
        self.exit.ticked = Some(now);
        self.motion.needs_frame = true;
    }

    fn hold_still(&mut self) {
        self.exit.portrait = Portrait::Owed;
        self.motion.entrance.snap(1.0);
        self.motion.visibility.snap(1.0);
        self.close_flip();
        self.card.flip.hurry(HANDOVER.chrome * self.motion.scale);
    }

    pub fn exit_applied(&mut self, now: Instant) -> bool {
        if !self.waiting_exit() || self.exit.answer.applied {
            return false;
        }
        self.exit.answer.applied = true;
        self.advance_exit(now);
        true
    }

    pub fn exit_failed(&mut self, now: Instant) {
        if !matches!(self.exit.phase, Exit::Windup | Exit::Hold | Exit::Reveal) {
            return;
        }
        if self.exit_bare() {
            self.set_exit(Exit::Stranded);
            return;
        }
        self.set_exit(Exit::Unwind);
        self.exit.ticked = Some(now);
        self.exit.before = 0.0;
        self.exit.answer.shot = Shot::Waiting;
        self.exit.windup.retarget(0.0);
        self.exit.reveal.retarget(0.0);
        self.motion.needs_frame = true;
    }

    pub fn exit_shot(&mut self, shot: Shot, now: Instant) {
        if self.waiting_exit() && self.exit.answer.shot == Shot::Waiting {
            self.exit.answer.shot = shot;
            self.advance_exit(now);
        }
    }

    pub fn exit_state(&self) -> Exit {
        self.exit.phase
    }

    pub fn exiting(&self) -> bool {
        self.sharpening().is_some() && self.exit.phase != Exit::Idle
    }

    pub fn exit_bare(&self) -> bool {
        self.sharpening().is_some()
            && match self.exit.phase {
                Exit::Stranded | Exit::Due | Exit::Done => true,
                Exit::Hold | Exit::Reveal => self.handover() == Handover::Home,
                Exit::Idle | Exit::Windup | Exit::Unwind => false,
            }
    }

    pub fn exit_deadline(&self) -> Option<Instant> {
        let delay = self.stance().and_then(|stance| stance.wait).filter(|&at| self.exit.wait < at);
        let arc =
            self.exit.held_since.zip(delay).map(|(since, at)| since + Duration::from_secs_f32(at));
        self.exit.hold.into_iter().chain(arc).min()
    }

    pub fn take_exit_give_up(&mut self) -> bool {
        std::mem::take(&mut self.exit.gave_up)
    }

    pub fn end_stranded(&mut self) {
        if self.exit.phase == Exit::Stranded {
            self.set_exit(Exit::Due);
        }
    }

    pub fn take_exit_hide(&mut self) -> bool {
        if self.exit.phase != Exit::Due {
            return false;
        }
        self.set_exit(Exit::Done);
        true
    }

    pub fn exit_clears(&self) -> bool {
        self.exit.phase == Exit::Done && self.handover() == Handover::Picker
    }

    pub(super) fn chrome_shut(&self, time: f32) -> f32 {
        (self.closing_since() / time).min(1.0)
    }

    fn closing_since(&self) -> f32 {
        let windup = self.stance().map_or(0.0, |stance| stance.exit.windup);
        self.exit.before + self.exit.windup.x * windup
    }

    pub(super) fn hub_sunk(&self) -> f32 {
        ease_in_cubic((self.exit.before / HANDOVER.picker.windup).min(1.0))
    }

    pub(super) fn reset_exit(&mut self) {
        self.set_exit(Exit::Idle);
        self.exit.windup.snap(0.0);
        self.exit.reveal.snap(0.0);
        self.exit.answer = Answer::WAITING;
        self.exit.gave_up = false;
        self.exit.before = 0.0;
        self.exit.portrait = Portrait::Unasked;
    }

    pub(super) fn exit_reason(&self) -> Option<&'static str> {
        if !self.exit.windup.settled() {
            Some(WINDUP_REASON)
        } else if !self.exit.reveal.settled() {
            Some(REVEAL_REASON)
        } else if self.exit.phase == Exit::Hold
            && self.stance().and_then(|stance| stance.wait).is_some_and(|at| self.exit.wait >= at)
        {
            Some(WAIT_REASON)
        } else {
            None
        }
    }

    pub(super) fn tick_exit(&mut self, now: Instant, dt: f32) {
        let dt = self
            .exit
            .ticked
            .replace(now)
            .map_or(dt, |since| now.saturating_duration_since(since).as_secs_f32());
        self.exit.windup.advance(dt);
        self.exit.reveal.advance(dt);
        self.step_exit(now);
    }

    fn exit_tween(&self, seconds: f32) -> Tween {
        self.motion.profile.override_tween(0.0, seconds * MS_PER_SECOND * self.motion.scale)
    }

    fn waiting_exit(&self) -> bool {
        matches!(self.exit.phase, Exit::Windup | Exit::Hold)
    }

    fn advance_exit(&mut self, now: Instant) {
        if self.exit.phase == Exit::Hold && self.exit.answer.ready() {
            self.start_reveal(now);
        }
    }

    fn start_reveal(&mut self, now: Instant) {
        if self.handover() != Handover::Cover {
            self.set_exit(Exit::Due);
            self.motion.needs_frame = true;
            return;
        }
        log::info!("scene: exit reveal");
        self.exit.reveal.retarget(1.0);
        self.set_exit(Exit::Reveal);
        self.exit.ticked = Some(now);
        self.motion.needs_frame = true;
    }

    fn set_exit(&mut self, phase: Exit) {
        if self.exit.phase != phase {
            log::debug!("scene: exit {:?} -> {phase:?}", self.exit.phase);
        }
        self.exit.hold = None;
        self.exit.ticked = None;
        self.exit.held_since = None;
        self.exit.wait = 0.0;
        self.exit.phase = phase;
    }

    fn step_exit(&mut self, now: Instant) {
        let state = &self.exit;
        match state.phase {
            Exit::Windup if state.windup.settled() => {
                self.set_exit(Exit::Hold);
                self.exit.hold = Some(now + APPLY_GIVE_UP);
                self.exit.held_since = Some(now);
                self.advance_exit(now);
            }
            Exit::Hold if state.hold.is_some_and(|at| now >= at) => {
                log::info!("scene: no apply answer after {}s", APPLY_GIVE_UP.as_secs());
                self.exit.gave_up = true;
                self.exit_failed(now);
            }
            Exit::Hold => {
                let since = state.held_since.unwrap_or(now);
                self.exit.wait = now.saturating_duration_since(since).as_secs_f32();
                self.advance_exit(now);
            }
            Exit::Reveal if state.reveal.settled() => self.set_exit(Exit::Due),
            Exit::Unwind if state.windup.settled() && state.reveal.settled() => {
                self.exit.answer.shot = Shot::Waiting;
                self.set_exit(Exit::Idle);
                self.sharp_resume();
            }
            _ => {}
        }
    }
}
