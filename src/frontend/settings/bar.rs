#[cfg(test)]
#[path = "bar_tests.rs"]
mod tests;

use crate::contracts::settings::{ModelTask, ModelWork, SettingsSource, keys};
use crate::i18n::{text, tr, tr_args};

use super::category::PICKER;
use super::places::{
    Bind, Choice, PlaceSource, bind, column, heads, indexed, looked, noted, pointed, rows, spoken,
    take, unfold, warned,
};
use super::tabs::{MODEL_STATUS, take_card, take_control_paths};
use super::{ActionId, Cell, Control, Note, Row, Say, Section, SectionId};

use keys::filter_bar as bar;
use keys::semantic;

pub(super) const FILTER: &str = "settings-bar-filter";
pub(super) const START: &str = "settings-bar-start";
pub(super) const SEARCH: &str = "settings-tagging-search-card";
pub(super) const CARDS: [&str; 8] = [
    "settings-section-tag-panel",
    "settings-section-appearance",
    "settings-section-buttons",
    "settings-section-resolution-presets",
    "settings-section-defaults",
    "settings-section-visibility",
    "settings-section-search-tagging",
    "settings-section-semantic-models",
];

const STUDIO_SAY: &str = "settings-bar-studio-say";
const UNNAMED: &str = "settings-bar-unnamed";
const START_SAY: &str = "settings-bar-start-say";
const STICKY_HINT: &str = "settings-bar-sticky-hint";
const SEARCH_SAY: &str = "settings-bar-search-kept";
const IMPORT_FAILED: &str = "settings-tagging-model-import-failed";
const DELETE_FAILED: &str = "settings-semantic-delete-failed";
const SEARCHING: &str = "settings-bar-searching";
const ACTIVE: &str = "settings-tagging-model-active-label";
const UNUSED: &str = "settings-bar-unused";
const NUMBERED: &str = "settings-tagging-model-numbered";
const NAME_HINT: &str = "settings-bar-name-hint";
const MANUAL_HINT: &str = "settings-bar-manual-hint";
const FORGET: &str = "settings-tagging-model-forget-action";
const FORGET_HINT: &str = "settings-bar-forget-hint";
const DELETE_NAMED: &str = "settings-bar-delete-named";
const FORGET_NAMED: &str = "settings-bar-forget-named";
const DELETE_HINT: &str = "settings-bar-delete-hint";
const INDEX_NOTES: [&str; 2] =
    ["settings-tagging-describe-info-desc", "settings-tagging-model-index-desc"];

const CUSTOM_BAND: &str = "custom";
pub(super) const BAND_LABEL: &str = "label";
pub(super) const BAND_FROM: &str = "from";
pub(super) const BAND_TO: &str = "to";
pub(super) const BAND_ORIENTATION: &str = "orientation";
const MODEL_NAME: &str = "name";
const MODEL_MANIFEST: &str = "manifest";

const FOLDER_SLOT: Bind<'_> = Bind::new("folder", bar::DEFAULT_FOLDER);
const MODEL_SLOT: Bind<'_> = Bind::new("model", semantic::MANIFEST);
const STICKY: Choice = Choice { arg: "sticky", values: ["no", "yes"] };
const DESCRIBING: Choice = Choice { arg: "on", values: ["no", "yes"] };

pub(super) fn compose(source: &PlaceSource<'_>) -> Vec<Section> {
    let cfg = source.cfg;
    let mut cards = source.cards(PICKER);
    let mut pool = Vec::new();
    for card in CARDS {
        pool.extend(take_card(&mut cards, text(card)));
    }
    let mut pool = unfold(unfold(pool, |_| true), |_| true);
    vec![filter(), start(cfg, &mut pool), search(source, &mut pool)]
}

fn action(pool: &mut Vec<Row>, wanted: impl Fn(&ActionId) -> bool) -> Vec<Row> {
    take(pool, |control| matches!(control, Control::ActionBtn { id, .. } if wanted(id)))
}

fn filter() -> Section {
    let section = Section {
        head: vec![pointed(bar::VISUAL_STYLE)],
        ..Section::new(SectionId::new(PICKER, FILTER), tr(FILTER), tr("settings-bar-filter-desc"))
    };
    spoken(section, |_| Some(Say { text: tr(STUDIO_SAY).to_string(), ..Say::default() }))
}

pub(super) fn band_names(cfg: &dyn SettingsSource) -> Vec<String> {
    (0..cfg.array_len(bar::RESOLUTION_PRESETS))
        .map(|at| cfg.text(&indexed(bar::RESOLUTION_PRESETS, at, BAND_LABEL)))
        .map(|name| if name.trim().is_empty() { tr(UNNAMED).to_string() } else { name })
        .collect()
}

pub(super) fn unused_bands(row: &mut Row, names: &[String]) {
    if let Control::ActionChips { items } = &mut row.control {
        items.retain(|(id, label)| {
            !matches!(id, ActionId::CreateResolutionPresetBand(band) if *band != CUSTOM_BAND)
                || !names.contains(label)
        });
    }
}

fn start(cfg: &dyn SettingsSource, pool: &mut Vec<Row>) -> Section {
    let section = Section {
        head: heads(pool, &[FOLDER_SLOT]),
        groups: vec![column(None, rows(pool, &[(bar::STICKY, Some(STICKY_HINT))]))],
        ..Section::new(SectionId::new(PICKER, START), tr(START), tr("settings-bar-start-desc"))
    };
    let sticky = STICKY.pick(cfg.flag(bar::STICKY));
    spoken(section, |section| bind(section, START_SAY, &[FOLDER_SLOT], &[sticky]))
}

fn model_rows(pool: &mut Vec<Row>, at: usize) -> Vec<Row> {
    let path = |leaf: &str| indexed(semantic::MODELS, at, leaf);
    take_control_paths(pool, &[&path(MODEL_NAME), &path(MODEL_MANIFEST)])
}

fn named(mut rows: Vec<Row>, key: &'static str, model: &str) -> Vec<Row> {
    for row in &mut rows {
        if let Control::ActionBtn { label, .. } = &mut row.control {
            *label = tr_args!(key, name => model);
        }
    }
    rows
}

fn active(cfg: &dyn SettingsSource, pool: &mut Vec<Row>) -> Vec<Row> {
    let selected = cfg.text(semantic::MANIFEST);
    let manifest = |at: usize| cfg.text(&indexed(semantic::MODELS, at, MODEL_MANIFEST));
    let count = cfg.array_len(semantic::MODELS);
    let current = (0..count).find(|at| !selected.is_empty() && manifest(*at) == selected);
    let mut chosen = Vec::new();
    let mut others = Vec::new();
    let name = |at: usize| {
        let name = cfg.text(&indexed(semantic::MODELS, at, MODEL_NAME));
        if name.trim().is_empty() { tr_args!(NUMBERED, index => at + 1) } else { name }
    };
    for at in 0..count {
        let index = at as u16;
        let mut entry = noted(model_rows(pool, at), None);
        if Some(at) == current {
            if let Some(field) = entry.first_mut() {
                field.look.note = Note::Own(tr(NAME_HINT).to_string());
            }
            chosen.extend(entry);
            action(pool, |id| *id == ActionId::DeleteSemanticModel(index));
            for mut forget in action(pool, |id| *id == ActionId::RemoveSemanticModel(index)) {
                forget.title = tr(FORGET).to_string();
                forget.look.note = Note::Own(tr(FORGET_HINT).to_string());
                chosen.push(forget);
            }
        } else {
            let model = name(at);
            let delete = action(pool, |id| *id == ActionId::DeleteSemanticModel(index));
            let mut removal = named(delete, DELETE_NAMED, &model);
            let forget = action(pool, |id| *id == ActionId::RemoveSemanticModel(index));
            removal.extend(looked(named(forget, FORGET_NAMED, &model), Cell::Joined));
            if let Some(lead) = removal.first_mut() {
                lead.title = model;
            }
            others.extend(noted(removal, Some(UNUSED)));
        }
    }
    let delete = action(pool, |id| *id == ActionId::DeleteActiveSemanticModel);
    chosen.extend(noted(delete, Some(DELETE_HINT)));
    chosen.extend(others);
    chosen
}

fn search(source: &PlaceSource<'_>, pool: &mut Vec<Row>) -> Section {
    let cfg = source.cfg;
    let head = heads(pool, &[MODEL_SLOT]);
    let status = pool.iter().position(|row| row.title == tr(MODEL_STATUS));
    let mut searching: Vec<Row> = status.map(|at| pool.remove(at)).into_iter().collect();
    searching.extend(noted(action(pool, |id| *id == ActionId::ImportSemanticModel), None));
    searching
        .extend(noted(action(pool, |id| *id == ActionId::AddSemanticModel), Some(MANUAL_HINT)));
    let chosen = active(cfg, pool);
    let section = Section {
        head,
        groups: vec![column(Some(SEARCHING), searching), column(Some(ACTIVE), chosen)],
        foot: Some(INDEX_NOTES.map(tr).join(" ")),
        ..Section::new(SectionId::new(PICKER, SEARCH), tr(SEARCH), tr("settings-bar-search-desc"))
    };
    let on = DESCRIBING.pick(cfg.flag(semantic::ENABLED));
    if let ModelTask::Failed(work, error) = source.model_task {
        let say = match work {
            ModelWork::Import => IMPORT_FAILED,
            ModelWork::Delete => DELETE_FAILED,
        };
        return warned(section, tr(say).to_string(), vec![error.clone()]);
    }
    spoken(section, |section| bind(section, SEARCH_SAY, &[MODEL_SLOT], &[on]))
}
