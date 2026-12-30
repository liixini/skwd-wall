use std::collections::VecDeque;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use crate::infrastructure::runtime::{
    AUDITION_PANEL, HIDE_VERB, MIXER_FLAG, MIXER_PANEL, OPEN_FLAG, OPEN_VERB, PROFILE_COMMAND,
    PROFILE_FLAG, SHOW_VERB, START_ENV, TOGGLE_VERB, WIDGETS_VERB, Wake,
};

static HANDOVER: Mutex<Handover> =
    Mutex::new(Handover { closing: false, queued: VecDeque::new(), next: None });

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Plain,
    Mixer,
    Audition,
    Panel(String),
    Profile(String),
}

impl Launch {
    pub(super) fn aim(&self, command: &mut Command) {
        command.env_remove(START_ENV);
        match self {
            Self::Plain => {}
            Self::Mixer => {
                command.arg(MIXER_FLAG);
            }
            Self::Audition => {
                command.env(START_ENV, AUDITION_PANEL);
            }
            Self::Panel(line) => {
                command.args([OPEN_FLAG, line]);
            }
            Self::Profile(id) => {
                command.args([PROFILE_FLAG, id]);
            }
        }
    }
}

struct Handover {
    closing: bool,
    queued: VecDeque<Wake>,
    next: Option<Launch>,
}

impl Handover {
    fn hold(&mut self, wake: &Wake) -> bool {
        if self.closing {
            self.note(wake);
            return true;
        }
        if matches!(wake, Wake::Toggle | Wake::Command(_)) {
            self.queued.push_back(wake.clone());
        }
        false
    }

    fn handled(&mut self) {
        self.queued.pop_front();
    }

    fn close(&mut self) {
        self.closing = true;
        for wake in std::mem::take(&mut self.queued) {
            self.note(&wake);
        }
    }

    fn note(&mut self, wake: &Wake) {
        match wake {
            Wake::Toggle => self.open(),
            Wake::Command(line) => self.command(line),
            _ => {}
        }
    }

    fn command(&mut self, line: &str) {
        let (verb, arg) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match (verb, arg.trim()) {
            (HIDE_VERB, _) => self.next = None,
            (PROFILE_COMMAND, id) => self.next = Some(Launch::Profile(id.into())),
            (OPEN_VERB, MIXER_PANEL) => self.next = Some(Launch::Mixer),
            (OPEN_VERB, AUDITION_PANEL) => self.next = Some(Launch::Audition),
            (OPEN_VERB | WIDGETS_VERB, _) => self.next = Some(Launch::Panel(line.into())),
            (TOGGLE_VERB | SHOW_VERB, _) => self.open(),
            _ => {}
        }
    }

    fn open(&mut self) {
        self.next.get_or_insert(Launch::Plain);
    }
}

fn handover() -> std::sync::MutexGuard<'static, Handover> {
    HANDOVER.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn begin_closing() {
    handover().close();
}

pub fn request_handled() {
    handover().handled();
}

pub(super) fn closing() -> bool {
    handover().closing
}

pub(super) fn hold(wake: &Wake) -> bool {
    handover().hold(wake)
}

pub(super) fn take() -> Option<Launch> {
    super::launch::stop_single_instance();
    handover().next.take()
}

#[cfg(test)]
mod tests;
