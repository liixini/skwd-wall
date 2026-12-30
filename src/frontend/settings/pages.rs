#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;

use crate::contracts::settings::keys;
use crate::frontend::display_control::DisplayControl;
use crate::i18n::tr;

use super::category;
use super::place;
use super::places::{PlaceSource, SUMMARY_JOINER, checks, note, pointed};
use super::tabs::{library_watch_message, selection_reason};
use super::{
    ActionId, Cell, Control, Group, GroupKind, Look, Note, Opens, Place, Row, Say, Section,
    SectionId, Span,
};

pub(super) use super::pages_table::CATEGORIES;

pub(super) const POINTER: &str = "settings-page-pointer";
const NIRI_ROWS: &str = "niri.";
const SUMMARY: &str = "settings-page-summary";
const FOLD_DONE: &str = "settings-page-fold-done";
const STILLS_OFF: &str = "settings-performance-still-size-unused";
const STATUS: &str = "settings-control-status";

type Shape = fn(&PlaceSource<'_>, &mut Vec<Section>);

const SHAPES: [(&str, Shape); 1] =
    [(super::page_key::WALLPAPERS_DISPLAYS, super::displays_page::shape)];

pub(super) struct Category {
    pub key: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub pages: &'static [Page],
}

impl Category {
    pub(super) fn shown<'c>(&'c self, hidden: &'c [&'static str]) -> Vec<&'c Page> {
        self.pages.iter().filter(|page| !hidden.contains(&page.key)).collect()
    }
}

pub(super) struct Page {
    pub key: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub say: &'static str,
    pub from: &'static [&'static str],
    pub pointer: Option<Pointer>,
    pub groups: &'static [Heading],
}

pub(super) struct Heading {
    pub title: &'static str,
    pub keep: Option<SectionId>,
    pub picks: &'static [Pick],
    pub fold: bool,
    pub noted: Option<&'static str>,
}

pub(super) struct Pick {
    pub find: Find,
    pub label: Option<&'static str>,
    pub desc: Option<&'static str>,
    pub reason: Option<fn(&PlaceSource<'_>) -> Option<String>>,
    pub with: &'static [&'static str],
    pub caption: Option<&'static str>,
    pub menu: Option<fn(&PlaceSource<'_>) -> String>,
}

impl Heading {
    pub(super) const fn of(title: &'static str, picks: &'static [Pick]) -> Self {
        Self { title, keep: None, picks, fold: false, noted: None }
    }

    pub(super) const fn kept(self, keep: SectionId) -> Self {
        Self { keep: Some(keep), ..self }
    }

    pub(super) const fn folded(self) -> Self {
        Self { fold: true, ..self }
    }

    pub(super) const fn noted(self, section: &'static str) -> Self {
        Self { noted: Some(section), ..self }
    }
}

impl Pick {
    pub(super) const fn of(find: Find) -> Self {
        Self { find, label: None, desc: None, reason: None, with: &[], caption: None, menu: None }
    }

    pub(super) const fn label(self, label: &'static str) -> Self {
        Self { label: Some(label), ..self }
    }

    pub(super) const fn desc(self, desc: &'static str) -> Self {
        Self { desc: Some(desc), ..self }
    }

    pub(super) const fn reason(self, reason: fn(&PlaceSource<'_>) -> Option<String>) -> Self {
        Self { reason: Some(reason), ..self }
    }

    pub(super) const fn with(self, with: &'static [&'static str]) -> Self {
        Self { with, ..self }
    }

    pub(super) const fn caption(self, caption: &'static str) -> Self {
        Self { caption: Some(caption), ..self }
    }

    pub(super) const fn menu(self, shown: fn(&PlaceSource<'_>) -> String) -> Self {
        Self { menu: Some(shown), ..self }
    }
}

pub(super) struct Pointer {
    pub title: &'static str,
    pub desc: &'static str,
    pub opens: &'static str,
    pub path: &'static str,
}

pub(super) enum Find {
    Path(&'static str),
    Either(&'static str, &'static str),
    Prefix(&'static str),
    Act(fn(&ActionId) -> bool),
    Kind(fn(&Control) -> bool),
    Title(&'static str),
    Bar(&'static str),
    Checks(&'static [&'static str]),
    Rest(&'static str, fn(&Control) -> bool),
    Info(&'static str),
    Told(&'static str, usize),
    Summed(&'static str),
    Ledger,
    Made(fn(&PlaceSource<'_>) -> Vec<Row>),
    Fold(&'static str, Opens, fn(&PlaceSource<'_>) -> String),
}

impl Find {
    const fn later(&self) -> bool {
        matches!(self, Self::Rest(..))
    }

    const fn dressed(&self) -> bool {
        !matches!(self, Self::Prefix(_) | Self::Kind(_) | Self::Rest(..) | Self::Ledger)
    }
}

pub(super) fn everything(_: &Control) -> bool {
    true
}

pub(super) fn colours_display(control: &Control) -> bool {
    matches!(control, Control::Display(DisplayControl::Colours { .. }))
}

pub(super) fn own_output(control: &Control) -> bool {
    control.path() != Some(keys::features::MATUGEN)
}

pub(super) fn app_theme(control: &Control) -> bool {
    matches!(control, Control::AppTheme { .. })
}

struct Unit {
    rows: Vec<Row>,
    kind: GroupKind,
    from: &'static str,
    asleep: bool,
}

impl Unit {
    fn lead(&self) -> &Row {
        &self.rows[0]
    }

    fn holds(&self, path: &str) -> Option<usize> {
        self.rows.iter().position(|row| row.control.path() == Some(path))
    }
}

fn partner(row: &Row) -> bool {
    matches!(row.look.cell, Cell::Joined | Cell::Beside)
}

fn units(rows: Vec<Row>, kind: GroupKind, from: &'static str, asleep: bool) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::new();
    for row in rows {
        match out.last_mut() {
            Some(unit) if partner(&row) && unit.kind == kind => unit.rows.push(row),
            _ => out.push(Unit { rows: vec![row], kind, from, asleep }),
        }
    }
    out
}

pub(super) struct Old {
    key: &'static str,
    sections: Vec<Section>,
    asleep: Vec<Row>,
}

pub(super) fn olds<'k>(
    source: &PlaceSource<'_>,
    keys: impl IntoIterator<Item = &'k &'static str>,
) -> Vec<Old> {
    let off_niri = |row: &Row| {
        !source.cfg.is_niri() && row.control.path().is_some_and(|path| path.starts_with(NIRI_ROWS))
    };
    let mut olds: Vec<Old> = Vec::new();
    for key in keys {
        if olds.iter().any(|old| old.key == *key) {
            continue;
        }
        let sections = source.old_place(key).sections;
        let asleep = source
            .asleep(key, &sections)
            .into_iter()
            .map(|asleep| asleep.row)
            .filter(|row| !off_niri(row))
            .collect();
        olds.push(Old { key, sections, asleep });
    }
    olds
}

fn feeding<'o>(olds: &'o [Old], page: &Page) -> impl Iterator<Item = &'o Old> {
    page.from.iter().filter_map(|key| olds.iter().find(|old| old.key == *key))
}

fn warning<'o>(olds: &'o [Old], page: &Page) -> Option<&'o Section> {
    feeding(olds, page)
        .flat_map(|old| &old.sections)
        .find(|section| section.say.warns && homes(section.id.key).any(|key| key == page.key))
}

fn old_section<'o>(olds: &'o [Old], key: &str) -> Option<&'o Section> {
    olds.iter().flat_map(|old| &old.sections).find(|section| section.id.key == key)
}

fn calm_say<'o>(olds: &'o [Old], key: &str) -> Option<&'o Say> {
    old_section(olds, key).map(|section| &section.say).filter(|say| !say.warns)
}

fn status_row(line: String) -> Row {
    Row::of(tr(STATUS).to_string(), line, Control::Static)
}

fn told(olds: &[Old], key: &str, nth: usize) -> Option<Row> {
    let say = calm_say(olds, key)?;
    say.notes.iter().chain(&say.aside).nth(nth).cloned().map(status_row)
}

fn summed(olds: &[Old], key: &str) -> Option<Row> {
    let say = calm_say(olds, key)?;
    let lines: Vec<&str> =
        std::iter::once(&say.text).chain(&say.notes).map(String::as_str).collect();
    Some(status_row(lines.join(SUMMARY_JOINER)))
}

fn group_note(olds: &[Old], key: &str) -> Option<String> {
    old_section(olds, key)?.groups.iter().find_map(|group| group.note.clone())
}

fn pool(olds: &[Old], page: &Page) -> Vec<Unit> {
    let mut pool = Vec::new();
    for old in feeding(olds, page) {
        for section in &old.sections {
            let head = section.master.iter().chain(&section.head).cloned().collect();
            pool.extend(units(head, GroupKind::Column, section.id.key, false));
            for group in &section.groups {
                pool.extend(units(group.rows.clone(), group.kind, section.id.key, false));
            }
        }
        pool.extend(units(old.asleep.clone(), GroupKind::Column, "", true));
    }
    pool
}

fn action(control: &Control) -> Option<&ActionId> {
    match control {
        Control::ActionBtn { id, .. } | Control::ToggleAction { id, .. } => Some(id),
        Control::ActionChips { items } => items.first().map(|(id, _)| id),
        _ => None,
    }
}

fn split(pool: &mut Vec<Unit>, path: &str, prefer_awake: bool) -> Option<Row> {
    let found = |awake: bool| {
        pool.iter().position(|unit| (!awake || !unit.asleep) && unit.holds(path).is_some())
    };
    let at = found(prefer_awake).or_else(|| found(false))?;
    let unit = &mut pool[at];
    let index = unit.holds(path)?;
    let row = unit.rows.remove(index);
    if unit.rows.is_empty() {
        pool.remove(at);
    } else if index == 0 {
        unit.rows[0].look.cell = Cell::Value;
    }
    Some(row)
}

fn drain(pool: &mut Vec<Unit>, wanted: impl Fn(&Unit) -> bool) -> Vec<Unit> {
    let (taken, kept) = std::mem::take(pool).into_iter().partition(|unit| wanted(unit));
    *pool = kept;
    taken
}

fn dress(mut row: Row, pick: &Pick) -> Row {
    row.look = Look { blank: row.look.blank.take(), ..Look::default() };
    if let Some(label) = pick.label {
        row.title = tr(label).to_string();
    }
    if let Some(desc) = pick.desc {
        row.desc = tr(desc).to_string();
    }
    if let (Some(caption), Control::ActionBtn { label, .. }) = (pick.caption, &mut row.control) {
        *label = tr(caption).to_string();
    }
    row
}

fn beside(row: Row) -> Row {
    Row { look: Look { cell: Cell::Beside, note: Note::Quiet, ..Look::default() }, ..row }
}

pub(super) fn watch_row(source: &PlaceSource<'_>) -> Vec<Row> {
    let (title, desc, state) = library_watch_message(source.runtime.library_watch);
    vec![Row { title, desc, ..shown_row(tr(state)) }]
}

pub(super) fn selected_reason(source: &PlaceSource<'_>) -> Option<String> {
    selection_reason(source.runtime.drawing?, source.runtime.drawing_selection?)
}

pub(super) fn stills_off(source: &PlaceSource<'_>) -> Option<String> {
    let off = !source.cfg.flag(keys::performance::STILL_BLOCKS);
    off.then(|| tr(STILLS_OFF).to_string())
}

pub(super) fn shown_row(value: &str) -> Row {
    let row = Row::of(String::new(), String::new(), Control::Static);
    Row { look: Look { blank: Some(value.to_string()), ..row.look }, ..row }
}

fn found(pool: &mut Vec<Unit>, pick: &Pick, source: &PlaceSource<'_>, olds: &[Old]) -> Vec<Unit> {
    let lone = |row: Option<Row>| -> Vec<Unit> {
        row.map(|row| Unit { rows: vec![row], kind: GroupKind::Column, from: "", asleep: false })
            .into_iter()
            .collect()
    };
    match &pick.find {
        Find::Path(path) => lone(split(pool, path, false)),
        Find::Either(first, second) => {
            let awake =
                |path: &str| pool.iter().any(|unit| !unit.asleep && unit.holds(path).is_some());
            let (shown, hidden) =
                if awake(second) && !awake(first) { (second, first) } else { (first, second) };
            let row = split(pool, shown, true);
            split(pool, hidden, false);
            lone(row)
        }
        Find::Prefix(prefix) => drain(pool, |unit| {
            unit.rows
                .iter()
                .any(|row| row.control.path().is_some_and(|path| path.starts_with(prefix)))
        }),
        Find::Act(wanted) => drain(pool, |unit| action(&unit.lead().control).is_some_and(wanted)),
        Find::Kind(wanted) => drain(pool, |unit| wanted(&unit.lead().control)),
        Find::Title(key) | Find::Info(key) => {
            let title = tr(key);
            let Some(at) = pool.iter().position(|unit| unit.lead().title == title) else {
                return Vec::new();
            };
            let mut unit = pool.remove(at);
            if matches!(pick.find, Find::Info(_)) {
                let value = std::mem::take(&mut unit.rows[0].desc);
                unit.rows[0].look.blank = Some(value);
            }
            vec![unit]
        }
        Find::Bar(id) => {
            drain(pool, |unit| unit.lead().control.compact_bar_id().as_deref() == Some(id))
        }
        Find::Checks(paths) => {
            let members: Vec<Row> =
                paths.iter().filter_map(|path| split(pool, path, false)).collect();
            if members.is_empty() {
                return Vec::new();
            }
            let title = pick.label.map_or_else(String::new, |key| tr(key).to_string());
            let mut rows = checks(&title, String::new(), members);
            rows[0].look.note = pick.desc.map_or(Note::Quiet, |key| Note::Own(tr(key).to_string()));
            vec![Unit { rows, kind: GroupKind::Column, from: "", asleep: false }]
        }
        Find::Rest(section, wanted) => {
            drain(pool, |unit| unit.from == *section && wanted(&unit.lead().control))
        }
        Find::Told(section, nth) => lone(told(olds, section, *nth)),
        Find::Summed(section) => lone(summed(olds, section)),
        Find::Ledger => Vec::new(),
        Find::Made(make) => make(source)
            .into_iter()
            .map(|row| Unit { rows: vec![row], kind: GroupKind::Column, from: "", asleep: false })
            .collect(),
        Find::Fold(target, opens, shown) => {
            let control = Control::Fold { at: 0, target, shown: shown(source), opens: *opens };
            lone(Some(Row::of(String::new(), String::new(), control)))
        }
    }
}

fn picked(pool: &mut Vec<Unit>, pick: &Pick, source: &PlaceSource<'_>, olds: &[Old]) -> Vec<Unit> {
    let mut taken = found(pool, pick, source, olds);
    if !pick.find.dressed() || matches!(pick.find, Find::Checks(_)) {
        return taken;
    }
    let lone = taken.len() == 1;
    for unit in &mut taken {
        if lone && pick.label.is_some() && unit.kind == GroupKind::Lines && unit.rows.len() == 1 {
            unit.kind = GroupKind::Column;
        }
        let mut lead = dress(unit.rows.remove(0), pick);
        if let Some(reason) = pick.reason.and_then(|reason| reason(source)) {
            lead.desc = reason;
        }
        if let Some(shown) = pick.menu {
            lead.look = Look { cell: Cell::Menu, blank: Some(shown(source)), ..lead.look };
        }
        let partners = std::mem::take(&mut unit.rows);
        unit.rows = std::iter::once(lead).chain(partners).collect();
    }
    if let Some(unit) = taken.first_mut() {
        unit.rows.extend(pick.with.iter().filter_map(|path| split(pool, path, false)).map(beside));
    }
    taken
}

fn grouped(units: Vec<Unit>, heading: Option<String>) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for unit in units {
        let kind = match unit.kind {
            GroupKind::Spread | GroupKind::Displays => GroupKind::Column,
            kind => kind,
        };
        match groups.last_mut() {
            Some(group) if group.kind == kind => group.rows.extend(unit.rows),
            _ => {
                let title = if groups.is_empty() { heading.clone() } else { None };
                groups.push(Group::new(kind, title, unit.rows));
            }
        }
    }
    if groups.is_empty() {
        groups.push(Group::new(GroupKind::Column, heading, Vec::new()));
    }
    groups
}

pub(super) fn find(key: &str) -> Option<(&'static Category, &'static Page)> {
    CATEGORIES.iter().find_map(|category| {
        category.pages.iter().find(|page| page.key == key).map(|page| (category, page))
    })
}

pub fn page_keys() -> impl Iterator<Item = &'static str> {
    CATEGORIES.iter().flat_map(|category| category.pages.iter().map(|page| page.key))
}

pub fn category_of(key: &str) -> Option<&'static str> {
    find(key).map(|(category, _)| category.key)
}

pub fn empty_pages(source: &PlaceSource<'_>) -> Vec<&'static str> {
    all(source)
        .into_iter()
        .filter(|place| place.sections.is_empty())
        .map(|place| place.key)
        .collect()
}

pub fn shown_page(tab: &'static str, empty: &[&'static str]) -> &'static str {
    if !empty.contains(&tab) {
        return tab;
    }
    let pages = find(tab).map_or(&[][..], |(category, _)| category.pages);
    pages.iter().map(|page| page.key).find(|key| !empty.contains(key)).unwrap_or(place::HOME)
}

pub(super) fn first_page(category: &str) -> Option<&'static str> {
    let category = CATEGORIES.iter().find(|candidate| candidate.key == category)?;
    category.pages.first().map(|page| page.key)
}

fn pointer(page: &Page, spec: &Pointer) -> Section {
    let row = Row {
        title: tr(spec.title).to_string(),
        desc: tr(spec.desc).to_string(),
        look: Look::default(),
        ..pointed(spec.path)
    };
    Section {
        head: vec![row],
        ..Section::new(SectionId::new(page.key, POINTER), "", tr(spec.opens))
    }
}

fn done_row(page: &Page, target: &'static str) -> Option<Row> {
    let pick = page
        .groups
        .iter()
        .flat_map(|heading| heading.picks)
        .find(|pick| matches!(pick.find, Find::Fold(aim, ..) if aim == target))?;
    let control =
        Control::Fold { at: 0, target, shown: tr(FOLD_DONE).to_string(), opens: Opens::Button };
    Some(dress(Row::of(String::new(), String::new(), control), pick))
}

fn aim(sections: &mut [Section]) {
    let folds: Vec<(&'static str, usize)> = sections
        .iter()
        .enumerate()
        .filter(|(_, section)| section.fold)
        .filter_map(|(index, section)| match section.head.first().map(|row| &row.control) {
            Some(Control::Fold { target, .. }) => Some((*target, index)),
            _ => None,
        })
        .collect();
    for row in sections.iter_mut().flat_map(|section| {
        section.head.iter_mut().chain(section.groups.iter_mut().flat_map(|group| &mut group.rows))
    }) {
        if let Control::Fold { at, target, .. } = &mut row.control
            && let Some((_, index)) = folds.iter().find(|(key, _)| key == target)
        {
            *at = *index;
        }
    }
}

pub(super) fn all(source: &PlaceSource<'_>) -> Vec<Place> {
    let pages = || {
        CATEGORIES
            .iter()
            .flat_map(|category| category.pages.iter().map(move |page| (category, page)))
    };
    let olds = olds(source, pages().flat_map(|(_, page)| page.from));
    pages().map(|(category, page)| compose(source, &olds, category, page)).collect()
}

pub(super) fn compose(
    source: &PlaceSource<'_>,
    olds: &[Old],
    category: &Category,
    page: &Page,
) -> Place {
    let mut pool = pool(olds, page);
    let mut taken: Vec<Vec<Vec<Unit>>> = page
        .groups
        .iter()
        .map(|heading| heading.picks.iter().map(|_| Vec::new()).collect())
        .collect();
    for later in [false, true] {
        for (at, heading) in page.groups.iter().enumerate() {
            for (nth, pick) in heading.picks.iter().enumerate() {
                if pick.find.later() == later {
                    taken[at][nth] = picked(&mut pool, pick, source, olds);
                }
            }
        }
    }
    let mut sections: Vec<Section> = page.pointer.iter().map(|spec| pointer(page, spec)).collect();
    for (heading, units) in page.groups.iter().zip(taken) {
        let title = tr(heading.title);
        let id = heading.keep.unwrap_or(SectionId::new(page.key, heading.title));
        let groups = grouped(units.into_iter().flatten().collect(), Some(title.to_string()));
        let full = heading.fold
            || groups.iter().any(|group| group.kind == GroupKind::Displays)
            || id == super::KEYS_SHEET;
        if heading.keep.is_none() && !heading.fold && groups.iter().all(Group::is_empty) {
            continue;
        }
        let head = if heading.fold {
            done_row(page, heading.title).into_iter().collect()
        } else {
            Vec::new()
        };
        sections.push(Section {
            head,
            groups,
            span: if full { Span::Full } else { Span::Column },
            fold: heading.fold,
            foot: heading.noted.and_then(|section| group_note(olds, section)),
            ..Section::new(id, title, "")
        });
    }
    if let Some((_, shape)) = SHAPES.iter().find(|(key, _)| *key == page.key) {
        shape(source, &mut sections);
    }
    aim(&mut sections);
    let led = |rows| Section {
        groups: vec![Group::new(GroupKind::Column, None, rows)],
        ..Section::new(SectionId::new(page.key, SUMMARY), "", "")
    };
    let lead = if let Some(section) = warning(olds, page) {
        let shown: Vec<String> = sections.iter().flat_map(Section::rows).map(note).collect();
        let mut say = section.say.clone();
        say.notes.retain(|line| !shown.contains(line));
        Section { say, ..led(section.rows().cloned().collect()) }
    } else {
        let leftover = pool.into_iter().flat_map(|unit| unit.rows);
        let lead = led(sections.iter().flat_map(Section::rows).cloned().chain(leftover).collect());
        Section { say: super::pages_say::speak(page, &lead, source), ..lead }
    };
    Place {
        key: page.key,
        title: tr(page.title),
        note: tr(page.desc),
        index_note: tr(category.desc),
        strip: false,
        crumb: Some(tr(category.title)),
        lead: Some(lead),
        sections,
    }
}

pub(super) fn landing(tab: &str) -> Option<&'static str> {
    if let Some((_, page)) = find(tab) {
        return Some(page.key);
    }
    if tab == place::HOME {
        return Some(place::HOME);
    }
    if let Some(first) = first_page(tab) {
        return Some(first);
    }
    super::pages_table::LEGACY.iter().find(|(old, _)| *old == tab).map(|(_, page)| *page)
}

fn homes(key: &str) -> impl Iterator<Item = &'static str> {
    super::pages_table::SECTIONS.iter().filter(move |(old, _)| *old == key).map(|(_, page)| *page)
}

pub fn section_page(key: &str) -> Option<&'static str> {
    homes(key).next()
}

pub(super) const fn display_list() -> SectionId {
    SectionId::new(category::DISPLAYS, super::wallpapers::DISPLAY_LIST)
}
