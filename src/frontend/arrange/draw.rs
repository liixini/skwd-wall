use paper_widgets::Tones;

use super::labels;
use super::model::Target;
use super::state::{Arrange, Hit, Press};
use crate::domain::strand::{Guide, Rect};
use crate::frontend::animation::eased;
use crate::frontend::components::Pen;
use crate::frontend::strand::draw::selection::{
    beside, brackets, clamp_plate, gems, lines, retired, rule, tick_shown, under,
};
use crate::frontend::strand::draw::shapes::{PLAIN, PlateLook, color, plate};
use crate::frontend::strand::labels::plate_width;
use crate::frontend::strand::tokens::{FRAME, TIMING};

const VISIBLE: f32 = 0.002;
const SHOWN: f32 = 0.01;

pub fn chrome(pen: &mut Pen<'_>, arrange: &Arrange) {
    let tones = arrange.tones;
    guides(pen, arrange, &tones);
    ticks(pen, arrange, &tones);
    let fade = arrange.fade();
    if fade > VISIBLE {
        pen.faded(fade, |pen| frame(pen, arrange, &tones));
    }
    panel(pen, arrange, &tones);
}

fn guides(pen: &mut Pen<'_>, arrange: &Arrange, tones: &Tones) {
    let Some(target) = arrange.dragged() else { return };
    let me = arrange.screen(arrange.rect(target));
    for guide in &arrange.guides {
        let seen = arrange.guide_seen.get(&guide.key()).copied().unwrap_or(arrange.now);
        let grow = eased(arrange.now, seen, TIMING.guide);
        let shown = Guide {
            vertical: guide.vertical,
            at: guide.at * arrange.zoom,
            with: guide.with.map(|rect| arrange.screen(rect)),
        };
        rule(pen, &shown, (me, grow), arrange.screen_size(), tones);
    }
}

fn ticks(pen: &mut Pen<'_>, arrange: &Arrange, tones: &Tones) {
    for (order, target) in arrange.targets().into_iter().enumerate() {
        if arrange.selection.id == Some(target) {
            continue;
        }
        let shown = if arrange.leaving {
            arrange.amount.value()
        } else {
            tick_shown(arrange.now, 0.0, order as f32)
        };
        if shown <= SHOWN {
            continue;
        }
        let rect = arrange.screen(arrange.rect(target)).padded(FRAME.tick_pad);
        brackets(pen, rect, color(tones.accent.fade(FRAME.tick_alpha * shown)));
    }
}

fn frame(pen: &mut Pen<'_>, arrange: &Arrange, tones: &Tones) {
    let now = arrange.now;
    retired(pen, &arrange.selection, now);
    let (Some(target), Some(framed)) = (arrange.selection.id, arrange.framed()) else {
        return;
    };
    let rect = arrange.screen(framed);
    lines(pen, rect, eased(now, arrange.selection.at, TIMING.select), tones);
    if target == Target::Picker && arrange.board.resizable {
        let gripping = match &arrange.press {
            Some(Press::Gem { corner, .. }) => Some(*corner),
            _ => None,
        };
        let hovered = match arrange.hover {
            Some((Hit::Gem(corner), _)) => Some(corner),
            _ => None,
        };
        gems(pen, rect, (arrange.selection.at, now), (gripping, hovered), tones);
    }
    readout(pen, arrange, (target, rect), tones);
}

fn readout(pen: &mut Pen<'_>, arrange: &Arrange, framed: (Target, Rect), tones: &Tones) {
    let (target, rect) = framed;
    let output = arrange.screen_size();
    let shown = arrange.objects[target.index()].target();
    match &arrange.press {
        Some(Press::Object { target: dragged, moved: true, .. }) if *dragged == target => {
            let text = arrange.anchor_text(target, shown);
            plate(pen, under(rect, plate_width(&text), output), &text, &PLAIN, tones);
        }
        Some(Press::Gem { corner, snapped, .. }) if target == Target::Picker => {
            let text = arrange
                .board
                .grid
                .map_or_else(|| labels::size(shown), |grid| labels::cells(cells_of(shown, grid)));
            let width = plate_width(&text) + FRAME.readout_pad;
            let look = PlateLook { on: *snapped, ..PLAIN };
            plate(pen, beside(rect, *corner, width, output), &text, &look, tones);
        }
        None if target == Target::Picker => {
            let Some(at) = arrange.flash else { return };
            let text = labels::size(shown);
            let width = plate_width(&text) + FRAME.readout_pad;
            let fade = 1.0 - eased(arrange.now, at + TIMING.readout - TIMING.label, TIMING.label);
            let spot = [rect.right() + FRAME.readout_side, rect.bottom() + FRAME.readout_drop];
            let look = PlateLook { on: true, ..PLAIN };
            pen.faded(fade, |pen| {
                plate(pen, clamp_plate(spot, width, output), &text, &look, tones);
            });
        }
        _ => {}
    }
}

fn cells_of(rect: Rect, grid: super::model::Grid) -> [usize; 2] {
    let count = |span: f32, axis: usize| {
        crate::domain::strand::cells(span, grid.cell[axis], grid.gap[axis], super::model::MAX_CELLS)
    };
    [count(rect.w, 0), count(rect.h, 1)]
}

fn panel(pen: &mut Pen<'_>, arrange: &Arrange, tones: &Tones) {
    let shown = if arrange.leaving { arrange.amount.value() } else { 1.0 };
    if shown <= VISIBLE {
        return;
    }
    pen.faded(shown, |pen| {
        for slot in arrange.panel() {
            let hover = slot.choice.is_some()
                && arrange.hover.is_some_and(|(hit, _)| slot.choice.map(Hit::Choice) == Some(hit));
            let look = PlateLook { on: slot.on, hover, open: 1.0 };
            plate(pen, slot.rect, &slot.label, &look, tones);
        }
    });
}
