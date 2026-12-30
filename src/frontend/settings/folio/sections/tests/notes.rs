use std::collections::{BTreeSet, HashMap};

use crate::contracts::settings::keys::transition;
use crate::frontend::settings::places::{PlaceSource, SUMMARY_JOINER, note};
use crate::frontend::settings::wallpapers::PREPARATION;
use crate::frontend::settings::{Group, Place, Row, Say, Section, pages_table};

use super::{FITTED, fit_states, live_source, weathered};

fn told(say: &Say) -> impl Iterator<Item = &String> {
    say.notes.iter().chain(&say.aside)
}

fn holds(rows: &[Row], path: &str) -> bool {
    rows.iter().any(|row| row.control.path() == Some(path))
}

fn owed<'s>(section: &'s Section, pages: &[Place]) -> Vec<&'s String> {
    let sections = pages.iter().flat_map(|page| &page.sections);
    let drawn: Vec<Row> = sections.flat_map(Section::rows).cloned().collect();
    let unshown = |group: &&Group| {
        holds(&group.rows, transition::PREVIEW) && !holds(&drawn, transition::PREVIEW)
    };
    let say = &section.say;
    let counted = (section.id.key == PREPARATION && !say.warns).then_some(&say.text);
    let grouped = section.groups.iter().filter(|group| !unshown(group));
    let grouped = grouped.filter_map(|group| group.note.as_ref());
    counted.into_iter().chain(told(say)).chain(grouped).collect()
}

fn carries(shown: &str, line: &str) -> bool {
    shown == line
        || shown.strip_prefix(line).is_some_and(|rest| rest.starts_with(SUMMARY_JOINER))
        || shown.strip_suffix(line).is_some_and(|rest| rest.ends_with(SUMMARY_JOINER))
}

fn shows(page: &Place, line: &str) -> bool {
    let lead = page.lead.iter().flat_map(|lead| told(&lead.say));
    let feet = page.sections.iter().filter_map(|section| section.foot.as_ref());
    let rows = page.sections.iter().flat_map(Section::rows);
    lead.chain(feet)
        .cloned()
        .chain(rows.flat_map(|row| [row.hint().to_string(), note(row)]))
        .any(|text| text.lines().any(|part| carries(part, line)))
}

#[test]
fn section_notes_drawn() {
    let mut lost = BTreeSet::new();
    let mut seen = BTreeSet::new();
    crate::i18n::with_language("en-US", || {
        for place in FITTED {
            for fit in fit_states(place) {
                let empty = HashMap::new();
                let live = fit.live();
                let ctx = weathered(live_source(&fit.cfg, &empty, &live), fit.weather.as_ref());
                let source = PlaceSource {
                    cfg: ctx.config,
                    themes: ctx.themes,
                    folders: ctx.folders,
                    model_task: &ctx.model_task,
                    backends: ctx.backends,
                    runtime: ctx.runtime,
                };
                for section in source.old_place(place).sections {
                    let homes =
                        || pages_table::SECTIONS.iter().filter(|(key, _)| *key == section.id.key);
                    let pages: Vec<Place> = homes().map(|(_, page)| source.place(page)).collect();
                    for line in owed(&section, &pages) {
                        seen.insert(section.id.key);
                        if !pages.iter().any(|page| shows(page, line)) {
                            lost.insert(format!("{} {}: {line}", section.id.key, fit.name));
                        }
                    }
                }
            }
        }
    });
    assert!(!seen.is_empty());
    assert!(lost.is_empty(), "{lost:#?}");
}
