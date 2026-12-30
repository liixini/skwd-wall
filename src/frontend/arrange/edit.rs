use super::model::{ArrangeMsg, Effect, MIN_FRAME, MIN_WIDTH, Target};
use super::state::{Arrange, Job};
use super::studio::Object;
use crate::domain::strand::{Command, Rect, detent, fit};
use crate::frontend::strand::tokens::{KICKS, SIZE, TIMING};

impl Arrange {
    pub(crate) fn select(&mut self, target: Target) {
        if self.selection.id.is_some_and(|current| current != target) {
            self.frame_out();
        }
        self.selection.pick(target, self.now);
        if let Some(object) = Object::of(target) {
            self.studio.object = object;
        }
        self.hold(TIMING.select + TIMING.unfurl);
    }

    fn frame_out(&mut self) {
        if self.selection.retire(Some(self.tones), self.now) {
            self.hold(TIMING.deselect);
        }
    }

    pub(crate) fn deselect(&mut self) {
        if self.selection.id.is_some() {
            self.frame_out();
        }
        self.selection.clear();
    }

    fn tab(&mut self, forward: bool) {
        let targets = self.targets();
        let count = targets.len();
        let current = self.selection.id.and_then(|id| targets.iter().position(|one| *one == id));
        let next = match current {
            None => 0,
            Some(at) if forward => (at + 1) % count,
            Some(at) => (at + count - 1) % count,
        };
        let target = targets[next];
        if self.selection.id.is_none() {
            self.select(target);
            return;
        }
        let at = self.now - TIMING.select - TIMING.gem_pop;
        self.selection.pick(target, at);
        if let Some(object) = Object::of(target) {
            self.studio.object = object;
        }
        self.selection.unfurl(self.now);
        self.hold(TIMING.unfurl);
    }

    fn nudge(&mut self, offset: [f32; 2]) -> Vec<Effect> {
        let Some(target) = self.selection.id else { return Vec::new() };
        if target == Target::Picker && !self.board.movable {
            self.shake = Some(self.now);
            self.hold(TIMING.shake);
            return Vec::new();
        }
        let output = self.output;
        let bounds = self.objects[target.index()].target();
        let centre: [f32; 2] = std::array::from_fn(|axis| {
            let size = if axis == 0 { bounds.w } else { bounds.h };
            fit(bounds.centre()[axis] + offset[axis], size / 2.0, output[axis])
        });
        let rect = Rect::centred(centre, [bounds.w, bounds.h]);
        self.objects[target.index()].aim(rect);
        let recent =
            self.nudged.is_some_and(|(last, at)| last == target && self.now - at < TIMING.nudge);
        self.nudged = Some((target, self.now));
        let anchor = self.kept_anchor(target, rect);
        vec![Effect::Nudge(target, rect, anchor, recent && self.board.steps > 0)]
    }

    fn detent(&mut self, up: bool) -> Vec<Effect> {
        if self.selection.id != Some(Target::Picker)
            || !self.board.resizable
            || self.board.grid.is_some()
        {
            self.shake = Some(self.now);
            self.hold(TIMING.shake);
            return Vec::new();
        }
        let output = self.output;
        let bounds = self.objects[Target::Picker.index()].target();
        let ratio = bounds.w / bounds.h.max(1.0);
        let tallest = output[1].min(output[0] / ratio) / output[1];
        let least = MIN_FRAME.max(MIN_WIDTH / ratio) / output[1];
        let Some(share) = detent(bounds.h / output[1], up, [least, tallest]) else {
            self.shake = Some(self.now);
            self.hold(TIMING.shake);
            return Vec::new();
        };
        let height = share * output[1];
        let width = height * ratio;
        let centre: [f32; 2] = std::array::from_fn(|axis| {
            let size = if axis == 0 { width } else { height };
            fit(bounds.centre()[axis], size / 2.0, output[axis])
        });
        let rect = Rect::centred(centre, [width, height]);
        let object = &mut self.objects[Target::Picker.index()];
        object.w.zeta(KICKS.click_zeta);
        object.h.zeta(KICKS.click_zeta);
        object.aim(rect);
        self.flash = Some(self.now);
        self.hold(TIMING.readout);
        let anchor = self.kept_anchor(Target::Picker, rect);
        vec![Effect::Nudge(Target::Picker, rect, anchor, false)]
    }

    pub fn command(&mut self, command: Command) -> Vec<Effect> {
        if !self.hits_ready() {
            return Vec::new();
        }
        let pressing = self.press.is_some();
        match command {
            Command::Undo if !pressing => self.step(true),
            Command::Redo if !pressing => self.step(false),
            Command::Deselect => {
                self.deselect();
                Vec::new()
            }
            Command::Cancel => self.revert(),
            Command::Tab(forward) if !pressing => {
                self.tab(forward);
                Vec::new()
            }
            Command::Nudge(offset) if !pressing => self.nudge(offset),
            Command::Detent(up) if !pressing => self.detent(up),
            Command::Style(forward) if self.selection.id == Some(Target::Picker) => {
                vec![Effect::Layout(forward)]
            }
            _ => Vec::new(),
        }
    }

    pub(crate) fn step(&mut self, undo: bool) -> Vec<Effect> {
        if self.press.is_some() || self.reverting {
            return Vec::new();
        }
        self.nudged = None;
        self.restoring = true;
        vec![Effect::Message(if undo { ArrangeMsg::Undo } else { ArrangeMsg::Redo })]
    }

    pub(crate) fn revert(&mut self) -> Vec<Effect> {
        if self.reverting || self.leaving {
            return Vec::new();
        }
        self.press = None;
        self.guides.clear();
        self.hover = None;
        self.deselect();
        self.nudged = None;
        self.reverting = true;
        self.later(TIMING.revert_hold, Job::Leave);
        vec![Effect::Message(ArrangeMsg::Cancel)]
    }

    pub fn leave(&mut self) {
        self.leaving = true;
        self.amount.aim(0.0);
        self.deselect();
        self.press = None;
        self.guides.clear();
        self.hold(TIMING.deselect);
        for object in &mut self.objects {
            object.w.zeta(SIZE.zeta);
            object.h.zeta(SIZE.zeta);
        }
    }
}
