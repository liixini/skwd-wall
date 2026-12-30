use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use iced::Font;

use super::typography::measured_line_width;

const CACHE_CAP: usize = 512;

type WidthKey = (u64, u32, Font);
type WrapShape = (u32, u32);

thread_local! {
    static WIDTHS: RefCell<HashMap<WidthKey, f32>> = RefCell::new(HashMap::new());
    static WRAPS: RefCell<HashMap<String, (WrapShape, usize)>> = RefCell::new(HashMap::new());
}

fn remember<K: std::hash::Hash + Eq, V: Copy>(
    cell: &RefCell<HashMap<K, V>>,
    key: K,
    make: impl FnOnce() -> V,
) -> V {
    if let Some(found) = cell.borrow().get(&key) {
        return *found;
    }
    let value = make();
    let mut map = cell.borrow_mut();
    if map.len() >= CACHE_CAP {
        map.clear();
    }
    map.insert(key, value);
    value
}

pub(crate) fn cached_line_width(content: &str, size: f32, font: Font) -> f32 {
    let text = BuildHasherDefault::<DefaultHasher>::default().hash_one(content);
    let key = (text, size.to_bits(), font);
    WIDTHS.with(|cell| remember(cell, key, || measured_line_width(content, size, font)))
}

pub(crate) fn wrapped_lines(label: &str, room: f32, size: f32) -> usize {
    let shape = (room.to_bits(), size.to_bits());
    let known = WRAPS.with_borrow(|wraps| {
        wraps.get(label).filter(|(seen, _)| *seen == shape).map(|(_, lines)| *lines)
    });
    if let Some(lines) = known {
        return lines;
    }
    let lines = count_lines(label, room, size);
    WRAPS.with_borrow_mut(|wraps| {
        if let Some(entry) = wraps.get_mut(label) {
            *entry = (shape, lines);
            return;
        }
        if wraps.len() >= CACHE_CAP {
            wraps.clear();
        }
        wraps.insert(label.to_owned(), (shape, lines));
    });
    lines
}

fn count_lines(label: &str, room: f32, size: f32) -> usize {
    let measure = |text: &str| cached_line_width(text, size, super::typography::UI_FONT);
    let space = measure(" ");
    let mut lines = 1;
    let mut line = 0.0;
    for word in label.split_whitespace() {
        let width = measure(word);
        if line > 0.0 && line + space + width <= room {
            line += space + width;
            continue;
        }
        if line > 0.0 {
            lines += 1;
        }
        let breaks = (width / room).ceil().max(1.0) as usize - 1;
        lines += breaks;
        line = width - breaks as f32 * room;
    }
    lines
}
