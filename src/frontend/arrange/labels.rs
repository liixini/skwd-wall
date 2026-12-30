use crate::domain::strand::Rect;
use crate::i18n::{tr, tr_args};

const ROWS: [&str; 3] = ["strand-row-top", "strand-row-middle", "strand-row-bottom"];
const COLUMNS: [&str; 3] = ["strand-column-left", "strand-column-centre", "strand-column-right"];

pub(crate) fn size(rect: Rect) -> String {
    tr_args!(
        "arrange-size",
        width => (rect.w.round() as i32).to_string(),
        height => (rect.h.round() as i32).to_string()
    )
}

pub(crate) fn cells(cells: [usize; 2]) -> String {
    tr_args!("arrange-size", width => cells[0].to_string(), height => cells[1].to_string())
}

pub(crate) fn anchor(picker: bool, cell: [usize; 2], offset: [f32; 2]) -> String {
    let signed = |value: f32| format!("{:+}", value.round() as i32);
    let key = if picker { "arrange-anchor-picker" } else { "strand-anchor" };
    tr_args!(
        key,
        row => tr(ROWS[cell[1]]),
        column => tr(COLUMNS[cell[0]]),
        x => signed(offset[0]),
        y => signed(offset[1])
    )
}
