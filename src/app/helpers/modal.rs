use std::collections::VecDeque;
use std::time::Instant;

use iced::Element;
use iced::keyboard::{Key, key::Named};

use crate::app::{App, Message};
use crate::frontend::components::modal::{Choice, Modal, Motion, Passage, Spec};

pub(crate) struct Answer {
    pub(crate) label: String,
    pub(crate) then: Option<Message>,
}

impl Answer {
    pub(crate) fn of(key: &'static str, then: Option<Message>) -> Self {
        Self { label: crate::i18n::tr(key).to_owned(), then }
    }
}

pub(crate) struct Paragraph {
    pub(crate) lead: String,
    pub(crate) body: String,
}

impl From<String> for Paragraph {
    fn from(body: String) -> Self {
        Self { lead: String::new(), body }
    }
}

pub(crate) struct Ask {
    pub(crate) topic: String,
    pub(crate) title: String,
    pub(crate) text: Vec<Paragraph>,
    pub(crate) dismiss: Option<Answer>,
    pub(crate) alternative: Option<Answer>,
    pub(crate) confirm: Answer,
}

impl Ask {
    #[cfg(test)]
    pub(crate) fn prose(&self) -> String {
        let joined = self.text.iter().map(|paragraph| match paragraph.lead.as_str() {
            "" => paragraph.body.clone(),
            lead => format!("{lead} {}", paragraph.body),
        });
        joined.collect::<Vec<_>>().join("\n")
    }

    fn answer(self, choice: Choice) -> Option<Message> {
        match choice {
            Choice::Dismiss => self.dismiss.and_then(|answer| answer.then),
            Choice::Alternative => self.alternative.and_then(|answer| answer.then),
            Choice::Confirm => self.confirm.then,
        }
    }
}

struct Shown {
    ask: Ask,
    motion: Motion,
}

#[derive(Default)]
pub(crate) struct Modals {
    shown: Option<Shown>,
    waiting: VecDeque<Ask>,
    answered: Option<Message>,
}

pub(crate) fn ask(app: &mut App, ask: Ask) {
    app.panels.settings.pop = None;
    let now = app.runtime_state.clock.now();
    let modals = &mut app.runtime_state.modals;
    if modals.shown.is_some() {
        modals.waiting.push_back(ask);
    } else {
        modals.shown = Some(Shown { ask, motion: Motion::open(now) });
    }
    app.retick();
}

pub(crate) fn choose(app: &mut App, choice: Choice) {
    let now = app.runtime_state.clock.now();
    let Some(shown) = app.runtime_state.modals.shown.as_mut() else { return };
    if choice == Choice::Alternative && shown.ask.alternative.is_none() {
        return;
    }
    let choice = match choice {
        Choice::Dismiss if shown.ask.dismiss.is_none() => Choice::Confirm,
        choice => choice,
    };
    shown.motion.close(now, choice);
    app.retick();
}

pub(crate) fn key(app: &mut App, key: &Key) {
    match key {
        Key::Named(Named::Escape) => choose(app, Choice::Dismiss),
        Key::Named(Named::Enter) => choose(app, Choice::Confirm),
        _ => {}
    }
}

pub(crate) fn settle(app: &mut App, now: Instant) {
    let modals = &mut app.runtime_state.modals;
    let Some(choice) = modals.shown.as_ref().and_then(|shown| shown.motion.finished(now)) else {
        return;
    };
    let done = modals.shown.take().expect("shown modal");
    modals.answered = done.ask.answer(choice);
    modals.shown = modals.waiting.pop_front().map(|ask| Shown { ask, motion: Motion::open(now) });
}

pub(crate) fn answered(app: &mut App) -> Option<Message> {
    app.runtime_state.modals.answered.take()
}

pub(crate) fn moving(app: &App, now: Instant) -> bool {
    app.runtime_state.modals.shown.as_ref().is_some_and(|shown| shown.motion.moving(now))
}

pub(crate) fn blocks(app: &App) -> bool {
    app.runtime_state.modals.shown.is_some()
}

#[cfg(test)]
pub(crate) fn shown(app: &App) -> Option<&Ask> {
    app.runtime_state.modals.shown.as_ref().map(|shown| &shown.ask)
}

#[cfg(test)]
pub(crate) fn chosen(app: &App) -> Option<Choice> {
    let shown = app.runtime_state.modals.shown.as_ref()?;
    shown.motion.pose(app.runtime_state.clock.now()).chosen
}

pub(crate) fn layer(app: &App) -> Option<Element<'_, Message>> {
    let Shown { ask, motion } = app.runtime_state.modals.shown.as_ref()?;
    let spec = Spec {
        topic: &ask.topic,
        title: &ask.title,
        text: ask
            .text
            .iter()
            .map(|paragraph| Passage { lead: &paragraph.lead, body: &paragraph.body })
            .collect(),
        dismiss: ask.dismiss.as_ref().map(|answer| answer.label.as_str()),
        alternative: ask.alternative.as_ref().map(|answer| answer.label.as_str()),
        confirm: &ask.confirm.label,
        on_choice: Message::Modal,
    };
    let pose = motion.pose(app.runtime_state.clock.now());
    let modal = Modal { spec, pose, palette: &app.theme.palette, scale: app.config.ui_scale() };
    Some(modal.view())
}
