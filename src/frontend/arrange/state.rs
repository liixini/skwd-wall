use std::collections::HashMap;

use paper_widgets::Tones;

use super::model::{Board, Target};
use super::studio::Studio;
use crate::domain::strand::{Guide, Rect};
use crate::frontend::strand::motion::Motor;
use crate::frontend::strand::selection::Selection;
use crate::frontend::strand::tokens::{DRAG, FRAME, SCRIM, SIZE, TIMING};

const SETTLED: f32 = 0.001;

pub(crate) struct Body {
    pub(crate) x: Motor,
    pub(crate) y: Motor,
    pub(crate) w: Motor,
    pub(crate) h: Motor,
}

impl Body {
    fn new(rect: Rect) -> Self {
        Self {
            x: Motor::new(rect.x, DRAG),
            y: Motor::new(rect.y, DRAG),
            w: Motor::new(rect.w, SIZE),
            h: Motor::new(rect.h, SIZE),
        }
    }

    pub(crate) fn shown(&self) -> Rect {
        Rect::new(self.x.value(), self.y.value(), self.w.value(), self.h.value())
    }

    pub(crate) fn target(&self) -> Rect {
        Rect::new(self.x.target(), self.y.target(), self.w.target(), self.h.target())
    }

    pub(crate) fn aim(&mut self, rect: Rect) {
        self.x.aim(rect.x);
        self.y.aim(rect.y);
        self.w.aim(rect.w);
        self.h.aim(rect.h);
    }

    fn jump(&mut self, rect: Rect) {
        self.x.jump(rect.x);
        self.y.jump(rect.y);
        self.w.jump(rect.w);
        self.h.jump(rect.h);
    }

    fn motors(&self) -> [&Motor; 4] {
        [&self.x, &self.y, &self.w, &self.h]
    }

    fn tick(&mut self, dt: f32) {
        for motor in [&mut self.x, &mut self.y, &mut self.w, &mut self.h] {
            motor.tick(dt);
        }
    }

    pub(crate) fn still(&self) -> bool {
        self.motors().iter().all(|motor| motor.still())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Keep,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hit {
    Gem(usize),
    Object(Target),
    Button(usize),
    Choice(Choice),
}

pub(crate) enum Press {
    Plate(Hit),
    Gem { corner: usize, anchor: [f32; 2], offset: [f32; 2], snapped: bool },
    Object { target: Target, grab: [f32; 2], start: [f32; 2], moved: bool },
    Button { id: String, start: [f32; 2], moved: bool },
    Empty,
}

pub(crate) enum Job {
    Leave,
}

pub struct Arrange {
    pub(crate) now: f32,
    pub(crate) busy: f32,
    pub(crate) output: [f32; 2],
    pub(crate) zoom: f32,
    pub(crate) origin: [f32; 2],
    pub(crate) board: Board,
    pub(crate) objects: [Body; Target::ALL.len()],
    pub(crate) tones: Tones,
    pub(crate) selection: Selection<Target>,
    pub(crate) studio: Studio,
    pub(crate) press: Option<Press>,
    pub(crate) hover: Option<(Hit, f32)>,
    pub(crate) guides: Vec<Guide>,
    pub(crate) guide_seen: HashMap<(bool, i32), f32>,
    pub(crate) shake: Option<f32>,
    pub(crate) flash: Option<f32>,
    pub(crate) jobs: Vec<(f32, Job)>,
    pub(crate) leaving: bool,
    pub(crate) reverting: bool,
    pub(crate) amount: Motor,
    pub(crate) nudged: Option<(Target, f32)>,
    pub(crate) pointer: [f32; 2],
    pub(crate) restoring: bool,
}

impl Arrange {
    pub fn new(output: [f32; 2], board: Board, tones: Tones) -> Self {
        let objects = board.rects.map(Body::new);
        let mut arrange = Self {
            now: 0.0,
            busy: 0.0,
            output,
            zoom: 1.0,
            origin: [0.0; 2],
            board,
            objects,
            tones,
            selection: Selection::new(),
            studio: Studio::default(),
            press: None,
            hover: None,
            guides: Vec::new(),
            guide_seen: HashMap::new(),
            shake: None,
            flash: None,
            jobs: Vec::new(),
            leaving: false,
            reverting: false,
            amount: Motor::new(0.0, SCRIM),
            nudged: None,
            pointer: [output[0] / 2.0, output[1] / 2.0],
            restoring: false,
        };
        arrange.amount.aim(1.0);
        arrange.select(Target::Picker);
        arrange
    }

    pub fn sync(&mut self, board: Board, tones: Tones) {
        let changed: Vec<Target> = Target::ALL
            .into_iter()
            .filter(|target| board.rects[target.index()] != self.board.rects[target.index()])
            .collect();
        let dragged = self.dragged();
        for target in Target::ALL {
            if Some(target) != dragged {
                self.objects[target.index()].aim(board.rects[target.index()]);
            }
        }
        if self.restoring
            && let Some(first) = changed.first()
        {
            self.select(*first);
        }
        self.restoring = false;
        self.board = board;
        self.tones = tones;
        if self.selection.id.is_some_and(|target| !self.board.present[target.index()]) {
            self.deselect();
        }
    }

    pub(crate) fn targets(&self) -> Vec<Target> {
        Target::ALL.into_iter().filter(|target| self.board.present[target.index()]).collect()
    }

    pub(crate) fn dragged(&self) -> Option<Target> {
        match &self.press {
            Some(Press::Object { target, moved: true, .. }) => Some(*target),
            Some(Press::Gem { .. }) => Some(Target::Picker),
            _ => None,
        }
    }

    pub(crate) fn shown(&self, target: Target) -> Option<Rect> {
        let object = &self.objects[target.index()];
        (!object.still()).then(|| object.shown())
    }

    pub(crate) fn rect(&self, target: Target) -> Rect {
        self.objects[target.index()].shown()
    }

    pub(crate) fn follow(&mut self, target: Target, rect: Rect) {
        let index = target.index();
        if self.dragged() == Some(target) || self.board.rects[index] == rect {
            return;
        }
        self.board.rects[index] = rect;
        self.objects[index].jump(rect);
        if self.selection.id == Some(target) {
            self.selection.jump(self.rect(target).padded(self.outline_pad()));
        }
    }

    fn outline_pad(&self) -> f32 {
        FRAME.pad / self.zoom - FRAME.pad
    }

    pub(crate) fn screen(&self, rect: Rect) -> Rect {
        Rect::new(rect.x * self.zoom, rect.y * self.zoom, rect.w * self.zoom, rect.h * self.zoom)
    }

    pub(crate) fn screen_size(&self) -> [f32; 2] {
        self.output.map(|side| side * self.zoom)
    }

    pub fn set_stage(&mut self, zoom: f32, origin: [f32; 2]) {
        self.zoom = zoom;
        self.origin = origin;
    }

    pub(crate) fn screen_point(&self, at: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|axis| self.origin[axis] + at[axis] * self.zoom)
    }

    #[cfg(test)]
    pub(crate) fn stage_point(&self, at: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|axis| (at[axis] - self.origin[axis]) / self.zoom)
    }

    pub fn hold(&mut self, span: f32) {
        self.busy = self.busy.max(self.now + span);
    }

    pub(crate) fn later(&mut self, delay: f32, job: Job) {
        let at = self.now + delay;
        self.busy = self.busy.max(at);
        self.jobs.push((at, job));
    }

    pub(crate) fn fade(&self) -> f32 {
        if self.leaving { self.amount.value() } else { 1.0 }
    }

    pub fn hits_ready(&self) -> bool {
        !self.leaving && !self.reverting
    }

    pub fn finished(&self) -> bool {
        self.leaving && self.amount.value() <= SETTLED && self.amount.still()
    }

    pub fn reverting(&self) -> bool {
        self.reverting
    }

    pub(crate) fn selected(&self) -> Option<Target> {
        self.selection.id
    }

    pub fn animating(&self) -> bool {
        self.now < self.busy || self.restless()
    }

    fn restless(&self) -> bool {
        let mut motors: Vec<&Motor> = self.objects.iter().flat_map(Body::motors).collect();
        motors.extend(self.selection.motors());
        motors.push(&self.amount);
        motors.iter().any(|motor| !motor.still())
    }

    pub fn tick(&mut self, dt: f32) {
        self.now += dt;
        let now = self.now;
        self.amount.tick(dt);
        let (due, rest): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.jobs).into_iter().partition(|(at, _)| *at <= now);
        self.jobs = rest;
        for (_, job) in due {
            match job {
                Job::Leave => self.leave(),
            }
        }
        for object in &mut self.objects {
            object.tick(dt);
        }
        self.selection.expire(now);
        self.shake = self.shake.filter(|at| now <= at + TIMING.shake);
        self.flash = self.flash.filter(|at| now <= at + TIMING.readout);
        let pad = self.outline_pad();
        let bounds = self.selection.id.map(|target| self.rect(target).padded(pad));
        self.selection.follow(bounds, dt);
    }
}
