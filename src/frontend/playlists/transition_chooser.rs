use iced::Element;
use iced::widget::text;

use crate::app::Message;
use crate::contracts::settings::transitions::{self, Family};
use crate::frontend::settings::{family_label, needs_preparation, transition_name};
use crate::frontend::theme::Palette;
use crate::i18n::tr;

use super::card_picker::{METRICS, SELECTED_MARK, framed, header};
use super::widgets::{hint_line, row_chip};

const TITLE: &str = "card-back-transition-title";
const DEFAULT_LABEL: &str = "card-back-transition-default";
const DEFAULT_HINT: &str = "card-back-transition-default-hint";
const NONE_HINT: &str = "card-back-transition-none-hint";
const SCROLL_ID: &str = "transition-chooser";

#[cfg_attr(test, derive(Debug))]
pub struct TransitionChooser {
    pub key: String,
    pub name: String,
    pub current: Option<String>,
    pub unscrolled: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum TransitionChooserMsg {
    Close,
    Pin(Option<&'static str>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Heading(Family),
    Entry(Option<&'static str>),
}

fn lines() -> Vec<Line> {
    let mut out = vec![Line::Entry(None), Line::Entry(Some(transitions::RANDOM))];
    for family in transitions::FAMILIES.into_iter().filter(|family| *family != Family::Random) {
        out.push(Line::Heading(family));
        out.extend(transitions::keys_in_family(family).map(|key| Line::Entry(Some(key))));
    }
    out.push(Line::Entry(Some(transitions::NONE)));
    out
}

pub fn chooser_scroll_id() -> iced::widget::Id {
    iced::widget::Id::new(SCROLL_ID)
}

impl TransitionChooser {
    pub fn ticks(&self, value: Option<&str>) -> bool {
        self.current.as_deref() == value
    }

    pub fn pinned_fraction(&self) -> Option<f32> {
        let current = self.current.as_deref()?;
        let entries: Vec<Option<&str>> = lines()
            .into_iter()
            .filter_map(|line| match line {
                Line::Entry(value) => Some(value),
                Line::Heading(_) => None,
            })
            .collect();
        let at = entries.iter().position(|value| *value == Some(current))?;
        Some(at as f32 / entries.len().saturating_sub(1).max(1) as f32)
    }
}

pub fn transition_chooser_view<'a>(
    chooser: &'a TransitionChooser,
    viewport: (f32, f32),
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let close = Message::TransitionChooser(TransitionChooserMsg::Close);
    let mut column = header(tr(TITLE), &chooser.name, close.clone(), scale, palette);
    for line in lines() {
        column = match line {
            Line::Heading(family) => column.push(
                text(family_label(family.key()))
                    .font(crate::frontend::ui::UI_FONT)
                    .size(METRICS.caption * scale)
                    .color(crate::frontend::ui::with_alpha(
                        palette.surface_text,
                        METRICS.caption_alpha,
                    )),
            ),
            Line::Entry(value) => {
                let on = chooser.ticks(value);
                let label = value.map_or_else(|| tr(DEFAULT_LABEL).to_string(), transition_name);
                let label = if on { format!("{SELECTED_MARK}{label}") } else { label };
                let pin = Message::TransitionChooser(TransitionChooserMsg::Pin(value));
                let column = column.push(row_chip(label, on, pin, scale, palette));
                let hint = match value {
                    None => Some(tr(DEFAULT_HINT)),
                    Some(transitions::NONE) => Some(tr(NONE_HINT)),
                    Some(key) => needs_preparation(key),
                };
                match hint {
                    Some(hint) => column.push(hint_line(hint, scale, palette)),
                    None => column,
                }
            }
        };
    }
    framed(column, Some(chooser_scroll_id()), close, viewport, scale, palette)
}

#[cfg(test)]
#[path = "transition_chooser_tests.rs"]
mod tests;
