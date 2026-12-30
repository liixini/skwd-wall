use super::labels;
use super::model::{Anchor, Target};
use super::state::{Arrange, Choice};
use crate::domain::strand::{CORNERS, Rect, anchor};
use crate::frontend::strand::draw::selection::corner;
use crate::frontend::strand::labels::plate_width;
use crate::frontend::strand::tokens::{FRAME, PLATE};
use crate::i18n::tr;

pub(crate) struct Slot {
    pub(crate) choice: Option<Choice>,
    pub(crate) label: String,
    pub(crate) rect: Rect,
    pub(crate) on: bool,
}

impl Arrange {
    pub(crate) fn framed(&self) -> Option<Rect> {
        let [screen, high] = self.output;
        let frame = self.selection.frame_rect()?;
        let x = frame.x.max(FRAME.edge);
        let y = frame.y.max(FRAME.edge);
        let right = frame.right().min(screen - FRAME.edge);
        let bottom = frame.bottom().min(high - FRAME.edge);
        Some(Rect::new(x, y, right - x, bottom - y))
    }

    pub(crate) fn whole(&self) -> Rect {
        Rect::new(0.0, 0.0, self.output[0], self.output[1])
    }

    pub(crate) fn anchor_of(&self, target: Target, rect: Rect) -> Anchor {
        let picker = self.objects[Target::Picker.index()].target();
        let attached =
            target != Target::Picker && self.guides.iter().any(|guide| guide.with == Some(picker));
        if attached {
            Anchor::Picker(anchor(rect, picker))
        } else {
            Anchor::Screen(anchor(rect, self.whole()))
        }
    }

    pub(crate) fn kept_anchor(&self, target: Target, rect: Rect) -> Anchor {
        let picker = self.objects[Target::Picker.index()].target();
        if self.board.attached[target.index()] {
            Anchor::Picker(anchor(rect, picker))
        } else {
            Anchor::Screen(anchor(rect, self.whole()))
        }
    }

    pub(crate) fn anchor_text(&self, target: Target, rect: Rect) -> String {
        let (picker, cell, frame) = match self.anchor_of(target, rect) {
            Anchor::Picker(cell) => (true, cell, self.objects[Target::Picker.index()].target()),
            Anchor::Screen(cell) => (false, cell, self.whole()),
        };
        let [cx, cy] = rect.centre();
        let [fx, fy] = frame.centre();
        let dx = [rect.x - frame.x, cx - fx, frame.right() - rect.right()][cell[0]];
        let dy = [rect.y - frame.y, cy - fy, frame.bottom() - rect.bottom()][cell[1]];
        labels::anchor(picker, cell, [dx, dy])
    }

    fn row(&self, entries: Vec<(Option<Choice>, String, bool)>, y: f32) -> Vec<Slot> {
        let widths: Vec<f32> = entries.iter().map(|(_, label, _)| plate_width(label)).collect();
        let total = widths.iter().sum::<f32>() + PLATE.gap * widths.len().saturating_sub(1) as f32;
        let mut x = (self.screen_size()[0] / 2.0 - total / 2.0).max(FRAME.edge);
        entries
            .into_iter()
            .zip(widths)
            .map(|((choice, label, on), width)| {
                let rect = Rect::new(x, y, width, PLATE.height);
                x += width + PLATE.gap;
                Slot { choice, label, rect, on }
            })
            .collect()
    }

    fn base(&self) -> f32 {
        self.screen_size()[1] - FRAME.edge - PLATE.height
    }

    pub(crate) fn panel(&self) -> Vec<Slot> {
        let base = self.base();
        if self.board.conflict {
            let entries = vec![
                (None, tr("arrange-conflict-label").to_owned(), false),
                (Some(Choice::Keep), tr("arrange-conflict-keep").to_owned(), true),
                (Some(Choice::Saved), tr("arrange-conflict-saved").to_owned(), true),
            ];
            return self.row(entries, base);
        }
        Vec::new()
    }

    pub(crate) fn plates(&self) -> Vec<(String, Rect)> {
        let [left, top] = self.origin;
        let mut plates = Vec::new();
        if let (Some(Target::Picker), Some(frame)) = (self.selection.id, self.framed())
            && self.board.resizable
        {
            let reach = 2.0 * FRAME.gem_hit;
            for index in 0..CORNERS.len() {
                let at = self.screen_point(corner(frame, index));
                plates.push((format!("gem:{index}"), Rect::centred(at, [reach; 2])));
            }
        }
        for slot in self.panel() {
            if let Some(choice) = slot.choice {
                let rect = Rect { x: slot.rect.x + left, y: slot.rect.y + top, ..slot.rect };
                plates.push((format!("choice:{choice:?}"), rect));
            }
        }
        plates
    }
}
