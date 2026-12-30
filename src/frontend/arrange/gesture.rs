use super::model::{ArrangeMsg, Effect, MIN_FRAME, MIN_WIDTH, Pointer, Step, Target};
use super::state::{Arrange, Choice, Hit, Press};
use super::studio::Object;
use crate::domain::strand::{CORNERS, Rect, cells, snap, stretch};
use crate::frontend::strand::draw::selection::corner;
use crate::frontend::strand::tokens::{DRAG_START, FRAME, KICKS, SIZE, TIMING};

fn distance(one: [f32; 2], other: [f32; 2]) -> f32 {
    (one[0] - other[0]).hypot(one[1] - other[1])
}

impl Arrange {
    pub fn update(&mut self, pointer: Pointer) -> Vec<Effect> {
        match pointer {
            Pointer::Press(at) => self.press_at(at),
            Pointer::Move(at) => self.move_to(at),
            Pointer::Release(at) => self.release(at),
            Pointer::Leave => self.abandon(),
        }
    }

    fn on_screen(&self, at: [f32; 2]) -> [f32; 2] {
        at.map(|value| value * self.zoom)
    }

    fn slop(&self, at: [f32; 2], start: [f32; 2]) -> bool {
        distance(at, start) * self.zoom > DRAG_START
    }

    pub(crate) fn object_at(&self, at: [f32; 2]) -> Option<Target> {
        let mut found: Vec<Target> = self
            .targets()
            .into_iter()
            .filter(|target| {
                let pad =
                    if self.selection.id == Some(*target) { FRAME.pad } else { FRAME.widget_pad };
                self.rect(*target).padded(pad / self.zoom).contains(at)
            })
            .collect();
        found.sort_by(|one, other| self.rect(*one).area().total_cmp(&self.rect(*other).area()));
        found.first().copied()
    }

    pub(crate) fn hit(&self, at: [f32; 2]) -> Option<Hit> {
        let seen = self.on_screen(at);
        if let Some(slot) = self.panel().into_iter().find(|slot| slot.rect.contains(seen)) {
            return slot.choice.map(Hit::Choice);
        }
        if self.selection.id == Some(Target::Picker)
            && self.board.resizable
            && let Some(frame) = self.framed()
        {
            let reach = 2.0 * FRAME.gem_hit / self.zoom;
            for index in 0..CORNERS.len() {
                if Rect::centred(corner(frame, index), [reach; 2]).contains(at) {
                    return Some(Hit::Gem(index));
                }
            }
        }
        if !self.hits_ready() {
            return None;
        }
        if self.selection.id == Some(Target::Bar)
            && let Some(index) =
                self.board.buttons.iter().position(|button| button.rect.contains(at))
        {
            return Some(Hit::Button(index));
        }
        self.object_at(at).map(Hit::Object)
    }

    fn live(target: Target) -> bool {
        matches!(target, Target::Picker | Target::Bar | Target::Search)
    }

    pub(crate) fn grips(&self, at: [f32; 2]) -> bool {
        match self.hit(at) {
            Some(Hit::Object(Target::Picker)) if !self.board.movable => false,
            Some(Hit::Object(target)) if Self::live(target) => {
                let band = FRAME.pad / self.zoom;
                !self.rect(target).padded(-band).contains(at)
            }
            Some(_) => true,
            None => false,
        }
    }

    fn press_at(&mut self, at: [f32; 2]) -> Vec<Effect> {
        self.pointer = at;
        self.studio.focus = false;
        if self.reverting || self.leaving {
            return Vec::new();
        }
        self.press = Some(match self.hit(at) {
            Some(Hit::Gem(index)) => {
                let rect = self.objects[Target::Picker.index()].target();
                self.selection.fold_now(self.now);
                self.hold(TIMING.fold);
                let [x, y] = corner(rect, index);
                let anchor = corner(rect, (index + 2) % 4);
                Press::Gem { corner: index, anchor, offset: [at[0] - x, at[1] - y], snapped: false }
            }
            Some(hit @ Hit::Choice(_)) => Press::Plate(hit),
            Some(Hit::Button(index)) => {
                let id = self.board.buttons[index].id.clone();
                Press::Button { id, start: at, moved: false }
            }
            Some(Hit::Object(target)) => {
                if self.selection.id != Some(target) {
                    self.select(target);
                }
                if !self.grips(at) {
                    self.studio.object = Object::of(target).unwrap_or(self.studio.object);
                    self.studio.focus = target == Target::Picker;
                    return Vec::new();
                }
                let centre = self.rect(target).centre();
                let grab = [centre[0] - at[0], centre[1] - at[1]];
                Press::Object { target, grab, start: at, moved: false }
            }
            None => {
                self.deselect();
                self.studio.object = Object::Transitions;
                Press::Empty
            }
        });
        Vec::new()
    }

    fn move_to(&mut self, at: [f32; 2]) -> Vec<Effect> {
        self.pointer = at;
        let Some(press) = self.press.take() else {
            self.hover_at(at);
            return Vec::new();
        };
        let mut effects = Vec::new();
        let press = match press {
            Press::Object { target, grab, start, moved } => {
                let moved = moved || self.slop(at, start);
                if moved {
                    if self.selection.fold.is_none() {
                        self.selection.fold_now(self.now);
                        self.hold(TIMING.fold);
                    }
                    let rect = self.drag(target, [at[0] + grab[0], at[1] + grab[1]]);
                    effects.push(Effect::Place(target, rect));
                }
                Press::Object { target, grab, start, moved }
            }
            Press::Gem { corner: index, anchor, offset, snapped } => {
                let held = [at[0] - offset[0], at[1] - offset[1]];
                let (effect, snapped) = self.resize(index, anchor, held, snapped);
                effects.push(effect);
                Press::Gem { corner: index, anchor, offset, snapped }
            }
            Press::Button { id, start, moved } => {
                let moved = moved || self.slop(at, start);
                if moved {
                    effects.push(Effect::Reorder { id: id.clone(), grab: start, at });
                }
                Press::Button { id, start, moved }
            }
            other => other,
        };
        self.press = Some(press);
        effects
    }

    fn hover_at(&mut self, at: [f32; 2]) {
        let hit = self.hit(at);
        if self.hover.map(|(current, _)| current) != hit {
            self.hover = hit.map(|hit| (hit, self.now));
            self.hold(TIMING.label);
        }
    }

    fn others(&self, target: Target) -> Vec<Rect> {
        self.targets()
            .into_iter()
            .filter(|other| *other != target)
            .filter(|other| target.edit_id().is_some() || other.edit_id().is_none())
            .filter(|other| target != Target::Picker || !self.board.attached[other.index()])
            .map(|other| self.objects[other.index()].target())
            .collect()
    }

    fn guided(&mut self, guides: Vec<crate::domain::strand::Guide>) {
        for guide in &guides {
            self.guide_seen.entry(guide.key()).or_insert(self.now);
        }
        let keys: Vec<(bool, i32)> = guides.iter().map(crate::domain::strand::Guide::key).collect();
        self.guide_seen.retain(|key, _| keys.contains(key));
        self.guides = guides;
        self.hold(TIMING.guide);
    }

    fn drag(&mut self, target: Target, wanted: [f32; 2]) -> Rect {
        let bounds = self.objects[target.index()].target();
        let others = self.others(target);
        let snapped = snap([bounds.w, bounds.h], wanted, &others, self.output);
        self.guided(snapped.guides);
        let rect = Rect::centred(snapped.centre, [bounds.w, bounds.h]);
        self.objects[target.index()].aim(rect);
        rect
    }

    fn resize(
        &mut self,
        index: usize,
        anchor: [f32; 2],
        at: [f32; 2],
        was: bool,
    ) -> (Effect, bool) {
        let others = self.others(Target::Picker);
        let grip = [anchor, CORNERS[index]];
        let stretched = stretch(grip, at, [MIN_WIDTH, MIN_FRAME], &others, self.output);
        let snapped = !stretched.guides.is_empty();
        self.guided(stretched.guides);
        self.hold(TIMING.readout);
        let object = &mut self.objects[Target::Picker.index()];
        if snapped && !was {
            object.w.zeta(KICKS.click_zeta);
            object.h.zeta(KICKS.click_zeta);
        }
        let Some(grid) = self.board.grid else {
            object.aim(stretched.rect);
            return (Effect::Place(Target::Picker, stretched.rect), snapped);
        };
        let count = |span: f32, axis: usize| {
            cells(span, grid.cell[axis], grid.gap[axis], super::model::MAX_CELLS)
        };
        let found = [count(stretched.rect.w, 0), count(stretched.rect.h, 1)];
        let size: [f32; 2] = std::array::from_fn(|axis| {
            grid.cell[axis] * found[axis] as f32 + grid.gap[axis] * (found[axis] - 1) as f32
        });
        let sign = CORNERS[index];
        let x = if sign[0] > 0.0 { anchor[0] } else { anchor[0] - size[0] };
        let y = if sign[1] > 0.0 { anchor[1] } else { anchor[1] - size[1] };
        let rect = Rect::new(x, y, size[0], size[1]);
        let clicked = found != grid.cells;
        object.aim(rect);
        (Effect::Grid(rect, found), clicked || snapped)
    }

    fn off_bar(&self, at: [f32; 2]) -> bool {
        !self.rect(Target::Bar).padded(FRAME.pad / self.zoom).contains(at)
    }

    fn release(&mut self, at: [f32; 2]) -> Vec<Effect> {
        self.pointer = at;
        let Some(press) = self.press.take() else { return Vec::new() };
        let mut effects = Vec::new();
        match press {
            Press::Plate(hit) => {
                if self.hit(at) == Some(hit) {
                    effects = Self::press_plate(hit);
                }
            }
            Press::Object { target, moved: true, .. } => {
                let rect = self.objects[target.index()].target();
                effects.push(Effect::Commit(target, self.anchor_of(target, rect), Step::Move));
                self.unfurl();
            }
            Press::Gem { .. } => {
                let object = &mut self.objects[Target::Picker.index()];
                object.w.zeta(SIZE.zeta);
                object.h.zeta(SIZE.zeta);
                let rect = object.target();
                let step = if self.board.grid.is_some() { Step::Grid } else { Step::Size };
                effects.push(Effect::Commit(
                    Target::Picker,
                    self.anchor_of(Target::Picker, rect),
                    step,
                ));
                self.unfurl();
            }
            Press::Button { id, moved: true, .. } => {
                effects.push(if self.off_bar(at) { Effect::Hide(id) } else { Effect::Drop });
            }
            Press::Object { .. } | Press::Button { .. } | Press::Empty => {}
        }
        self.guides.clear();
        self.guide_seen.clear();
        effects
    }

    pub(crate) fn clicked(&self, pointer: Pointer) -> Option<[f32; 2]> {
        let Pointer::Release(at) = pointer else { return None };
        let still = matches!(
            self.press,
            Some(
                Press::Button { moved: false, .. }
                    | Press::Object { target: Target::Bar, moved: false, .. }
            )
        );
        still.then_some(at)
    }

    fn press_plate(hit: Hit) -> Vec<Effect> {
        let Hit::Choice(choice) = hit else { return Vec::new() };
        vec![Effect::Message(ArrangeMsg::ResolveConflict(choice == Choice::Keep))]
    }

    pub(crate) fn unfurl(&mut self) {
        self.selection.unfurl(self.now);
        self.hold(TIMING.unfurl);
    }

    fn abandon(&mut self) -> Vec<Effect> {
        let Some(press) = self.press.take() else {
            self.hover = None;
            return Vec::new();
        };
        self.guides.clear();
        match press {
            Press::Object { moved: true, .. }
            | Press::Gem { .. }
            | Press::Button { moved: true, .. } => {
                self.unfurl();
                vec![Effect::Abandon]
            }
            _ => Vec::new(),
        }
    }
}
