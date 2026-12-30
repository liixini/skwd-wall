#[cfg(test)]
#[path = "pseudo_tests.rs"]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

const SHARE: f32 = 0.35;
const FILLER: [char; 4] = [' ', 'ẋ', 'ǻ', 'ŀ'];

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static LONG: RefCell<HashMap<&'static str, &'static str>> = RefCell::new(HashMap::new());
}

pub fn with_pseudo<T>(body: impl FnOnce() -> T) -> T {
    ON.set(true);
    let out = body();
    ON.set(false);
    out
}

pub fn stretch(mut value: String) -> String {
    if !ON.get() || value.trim().is_empty() {
        return value;
    }
    let extra = (value.trim().chars().count() as f32 * SHARE).ceil() as usize;
    value.extend(FILLER.iter().cycle().take(extra));
    value
}

pub fn stretch_static(value: &'static str) -> &'static str {
    if !ON.get() {
        return value;
    }
    LONG.with_borrow_mut(|long| {
        *long.entry(value).or_insert_with(|| Box::leak(stretch(value.to_owned()).into_boxed_str()))
    })
}
