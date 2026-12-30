use std::borrow::Cow;

use super::{Bar, BarPlate};
use crate::domain::strand::Rect;
use crate::frontend::strand::draw::selection::{clamp_plate, under};
use crate::frontend::strand::state::Strand;
use crate::frontend::strand::tokens::{FRAME, PLATE};

const NARROW: [f32; 2] = [320.0, 600.0];
const WIDE: [f32; 2] = [1600.0, 900.0];
const PLATES: usize = 3;
const PLATE_WIDTH: f32 = 220.0;
const TICK: f32 = 1.0 / 60.0;
const TOAST_NOW: f32 = 1.0;

fn plates() -> Vec<BarPlate<usize>> {
    (0..PLATES)
        .map(|tool| BarPlate {
            tool,
            label: Cow::Borrowed("tool"),
            rect: Rect::new(tool as f32 * PLATE_WIDTH, 0.0, PLATE_WIDTH, PLATE.height),
            on: false,
            dim: false,
            rank: 0,
        })
        .collect()
}

#[test]
fn narrow_bar_centres() {
    let frame = Rect::new(250.0, 300.0, 60.0, 60.0);
    let bar = Bar::place(plates(), frame, NARROW);
    assert_eq!(bar.centre, NARROW[0] / 2.0);
}

#[test]
fn wide_bar_follows() {
    let frame = Rect::new(700.0, 400.0, 100.0, 60.0);
    let bar = Bar::place(plates(), frame, WIDE);
    assert_eq!(bar.centre, 750.0);
}

#[test]
fn wide_bar_keeps_edge() {
    let frame = Rect::new(0.0, 400.0, 20.0, 60.0);
    let bar = Bar::place(plates(), frame, WIDE);
    assert_eq!(bar.centre, bar.total / 2.0 + FRAME.edge);
}

#[test]
fn wide_plate_centres() {
    let rect = clamp_plate([100.0, 100.0], 400.0, NARROW);
    assert_eq!(rect.x, (NARROW[0] - 400.0) / 2.0);
}

#[test]
fn wide_readout_centres() {
    let rect = under(Rect::new(10.0, 100.0, 40.0, 40.0), 400.0, NARROW);
    assert_eq!(rect.x, (NARROW[0] - 400.0) / 2.0);
}

#[test]
fn short_plate_inside() {
    let rect = clamp_plate([10.0, 500.0], 100.0, [800.0, 30.0]);
    assert_eq!(rect.y, (30.0 - PLATE.height) / 2.0);
}

#[test]
fn narrow_toast_centres() {
    let mut strand = Strand::new(NARROW, 1.0, None);
    strand.spool.toast(0.0, (0, 0), "a long toast label".repeat(4));
    for _ in 0..60 {
        strand.tick(TICK);
    }
    let toast = strand.spool.toast_plates(TOAST_NOW).expect("toast");
    let total = toast.label_width + PLATE.gap + toast.undo_width;
    assert_eq!(toast.x, (NARROW[0] - total) / 2.0);
}
