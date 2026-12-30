use std::collections::HashSet;
use std::time::Instant;

use iced::keyboard::Key;

use crate::domain::input::{InputMap, Mods};

pub(crate) struct InputState {
    pub(crate) mods: Mods,
    pub(crate) last_activity: Instant,
    pub(crate) help_open: bool,
    pub(crate) bindings: InputMap,
    pub(crate) held: bool,
    pub(crate) down: HashSet<Key>,
    pub(crate) last: Option<Key>,
    pub(crate) steer: Option<Key>,
    pub(crate) quiet: Option<Key>,
    pub(crate) peek: Option<Key>,
    pub(crate) last_wheel: Option<Instant>,
    pub(crate) wheel_armed: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            mods: Mods::NONE,
            last_activity: Instant::now(),
            help_open: false,
            bindings: InputMap::default(),
            held: false,
            down: HashSet::new(),
            last: None,
            steer: None,
            quiet: None,
            peek: None,
            last_wheel: None,
            wheel_armed: false,
        }
    }
}

fn normal(key: &Key) -> Key {
    match key {
        Key::Character(text) => Key::Character(text.to_lowercase().into()),
        other => other.clone(),
    }
}

impl InputState {
    pub(crate) fn press(&mut self, key: &Key) -> bool {
        let key = normal(key);
        self.last = Some(key.clone());
        !self.down.insert(key)
    }

    pub(crate) fn release(&mut self, key: &Key) {
        let key = normal(key);
        self.down.remove(&key);
        if self.last.as_ref() == Some(&key) {
            self.last = None;
        }
    }

    pub(crate) fn peeks(&self, key: &Key) -> bool {
        self.peek.as_ref() == Some(&normal(key))
    }

    pub(crate) fn steers(&self, key: &Key) -> bool {
        self.steer.as_ref() == Some(&normal(key))
    }

    pub(crate) fn clear(&mut self) {
        self.down.clear();
        self.last = None;
    }
}
