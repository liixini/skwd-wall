#[cfg(test)]
#[path = "displays_page_tests.rs"]
mod tests;

use crate::contracts::daemon::OutputStatus;
use crate::frontend::display_control::DisplayControl;
use crate::i18n::{tr, tr_args};

use super::places::{LINE_BREAK, PlaceSource};
use super::tabs::{display_row, sound_controls};
use super::{Control, Group, GroupKind, Row, Section, SectionId, Span, category};

const SELECTED: &str = "settings-displays-selected-heading";
const SOUND: &str = "settings-displays-sound-heading";
const PICK_NOTE: &str = "settings-displays-pick-note";
const SELECTED_KEY: &str = "settings-displays-selected";
const SOUND_KEY: &str = "settings-displays-sound";
const PLACEMENT_DESC: &str = "settings-row-displays-placement-desc";
const LOCK_DESC: &str = "settings-row-displays-lock-desc";
const AUDIO_DESC: &str = "settings-row-displays-audio-desc";
const WALLPAPER_DESC: &str = "settings-row-displays-wallpaper-desc";
const STILL_NOTE: &str = "settings-displays-still-note";

struct Output {
    frame: Vec<Row>,
    controls: Vec<Row>,
    name: String,
    at: (bool, (i32, i32)),
}

fn outputs(rows: Vec<Row>) -> (Vec<Output>, Vec<Row>) {
    let mut found = Vec::new();
    let mut waiting = Vec::new();
    for row in rows {
        match row.control {
            Control::StackBar { rows, .. } => {
                let (screens, controls): (Vec<Row>, Vec<Row>) =
                    rows.into_iter().partition(|row| matches!(row.control, Control::Screen(_)));
                let Some(Control::Screen(screen)) = screens.first().map(|row| &row.control) else {
                    continue;
                };
                let (name, at) =
                    (screen.name.clone(), (!screen.connected, screen.at.unwrap_or_default()));
                let (frame, controls) = if screen.connected {
                    (screens, controls)
                } else {
                    (screens.into_iter().chain(controls).collect(), Vec::new())
                };
                found.push(Output { frame, controls, name, at });
            }
            Control::Static => waiting.push(row),
            _ => {}
        }
    }
    found.sort_by_key(|output| output.at);
    (found, waiting)
}

fn chosen(found: &[Output], wanted: Option<&str>) -> Option<usize> {
    let live = |output: &&Output| !output.controls.is_empty();
    found
        .iter()
        .position(|output| live(&output) && Some(output.name.as_str()) == wanted)
        .or_else(|| found.iter().position(|output| live(&output)))
}

fn described(rows: Vec<Row>) -> Vec<Row> {
    rows.into_iter()
        .map(|row| {
            let desc = match &row.control {
                Control::Chips { .. } => PLACEMENT_DESC,
                Control::Toggle { .. } => LOCK_DESC,
                Control::Display(DisplayControl::Audio { .. }) => AUDIO_DESC,
                Control::Display(DisplayControl::Playback { .. }) => WALLPAPER_DESC,
                _ => return row,
            };
            Row { desc: tr(desc).to_string(), ..row }
        })
        .collect()
}

fn titled(key: &'static str, title: &str, rows: Vec<Row>) -> Section {
    Section {
        groups: vec![Group::new(GroupKind::Column, Some(title.to_string()), described(rows))],
        ..Section::new(SectionId::new(category::DISPLAYS, key), title, "")
    }
}

fn split(output: Output, status: Option<&OutputStatus>) -> Vec<Section> {
    let name = output.name.as_str();
    let sounding = |row: &Row| {
        matches!(
            row.control,
            Control::Display(DisplayControl::Audio { .. } | DisplayControl::Playback { .. })
        )
    };
    let (sound, own): (Vec<Row>, Vec<Row>) = output
        .controls
        .into_iter()
        .filter(|row| !matches!(row.control, Control::Display(DisplayControl::Colours { .. })))
        .partition(sounding);
    let mut sections = vec![titled(SELECTED_KEY, &tr_args!(SELECTED, name => name), own)];
    let still = sound.is_empty();
    let sound = match status {
        Some(status) if still => sound_controls(status).into_iter().map(display_row).collect(),
        _ => sound,
    };
    if !sound.is_empty() {
        let mut section = titled(SOUND_KEY, &tr_args!(SOUND, name => name), sound);
        section.groups[0].greyed = still;
        sections.push(section);
    }
    if let Some(last) = sections.last_mut() {
        let pick = tr(PICK_NOTE);
        last.foot =
            Some(if still { format!("{}\n{pick}", tr(STILL_NOTE)) } else { pick.to_string() });
    }
    sections
}

pub(super) fn shape(source: &PlaceSource<'_>, sections: &mut Vec<Section>) {
    let rows = source.cards(category::DISPLAYS).into_iter().flat_map(|(_, rows)| rows).collect();
    let (mut found, waiting) = outputs(rows);
    let wanted = source.runtime.display.and_then(|at| source.runtime.statuses.get(usize::from(at)));
    let pick = chosen(&found, wanted.map(|status| status.name.as_str()));
    let mut frames = waiting;
    for (at, output) in found.iter_mut().enumerate() {
        for row in &mut output.frame {
            if let Control::Screen(screen) = &mut row.control {
                screen.selected = pick == Some(at);
            }
        }
        frames.append(&mut output.frame);
    }
    let picture = Section {
        groups: vec![Group::new(GroupKind::Displays, None, frames)],
        span: Span::Full,
        ..Section::new(super::pages::display_list(), "", "")
    };
    sections.insert(0, picture);
    if let Some(at) = pick {
        let output = found.swap_remove(at);
        let status = source.runtime.statuses.iter().find(|status| status.name == output.name);
        sections.extend(split(output, status));
    }
    sink_foot(sections);
}

fn sink_foot(sections: &mut [Section]) {
    let noted = sections.iter_mut().find_map(|section| section.foot.take());
    if let Some(last) = sections.last_mut() {
        let feet: Vec<String> = last.foot.take().into_iter().chain(noted).collect();
        last.foot = Some(feet.join(LINE_BREAK)).filter(|foot| !foot.is_empty());
    }
}
