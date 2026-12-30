#[cfg(test)]
#[path = "studio_motion_tests.rs"]
mod tests;

use crate::contracts::settings::{SettingsSource, colour_key, keys, transitions};
use crate::i18n::{tr, tr_args};

use super::category::{APP, TRANSITIONS};
use super::layout_place::gathered;
use super::places::{PlaceSource, SUMMARY_JOINER};
use super::studio::{
    ADVANCED, Card, Gate, Plan, Setting, Shape, card, described, gated, row, shaped,
};
use super::tables::{
    SHADER_FAMILY_KEY, played_transition, shader_family, shaders_in_family, transition_name,
};
use super::tabs::{RuntimeStatus, slot_label, unfollowed};
use super::wallpapers::{PRIMARY_BLANK, blanked, memory_hint};
use super::{Control, Row};
use paper_control::transitions::{COLOURABLE_TRANSITIONS, colourable};

use keys::drawing;
use keys::transition;

const CHANGE: Plan = Plan {
    title: "studio-card-change",
    hint: "studio-card-change-hint",
    lines: &[
        row("studio-row-effect", SHADER_FAMILY_KEY),
        gated(EXACT, transition::SHADER, Gate::Exact(RANDOM_REASON)),
        row("studio-row-effect-time", transition::DURATION_MS),
        row("studio-row-own-timing", transition::PRESET_TIMING),
        shaped(Shape::Menu, row("studio-row-frame-rate", transition::FPS)),
    ],
};

const READY: Plan = Plan {
    title: "studio-card-ready",
    hint: "studio-card-ready-hint",
    lines: &[
        row("studio-row-waiting", transition::OTHERWISE),
        shaped(Shape::Menu, row("studio-row-ahead", drawing::SCOPE)),
        row("studio-row-battery", drawing::ON_BATTERY),
        row("studio-row-by-themselves", drawing::AUTO_PREPARE),
    ],
};

const RARE: Plan = Plan {
    lines: &[
        row("studio-row-main-display", transition::SAND_PRIMARY),
        shaped(Shape::Menu, row("studio-row-sand-quality", transition::SAND_QUALITY)),
        described(row("settings-transitions-sharp-label", transition::SAND_SHARP)),
        row("studio-row-memory", drawing::MEMORY_LIMIT_MIB),
    ],
    ..ADVANCED
};

const DRAWING: Plan = Plan {
    title: "studio-card-drawing",
    hint: "studio-card-drawing-hint",
    lines: &[
        described(row("settings-drawing-paper-label", drawing::PAPER_COLOR)),
        described(row("settings-drawing-ink-label", drawing::INK_COLOR)),
        described(row("settings-drawing-ink-style-label", drawing::INK)),
        described(row("studio-row-drawing-time", drawing::DURATION_MS)),
    ],
};

const EVERY: &str = "studio-card-every-colours";
const EVERY_HINT: &str = "settings-wallpapers-colours-every-hint";
const SLOT_HINT: &str = "studio-hint-slot";
const SCREENS: &str = "studio-card-screens";
const SCREENS_HINT: &str = "studio-card-screens-hint";
const SCOPE_NOTE: &str = "studio-note-scope";
const CUSTOM_FOLD: &str = "studio-folded-custom";

const EXACT: &str = "studio-row-exact-effect";
const RANDOM_REASON: &str = "studio-reason-family";
const COLOURS: &str = "studio-row-effect-colours";
const COLOURLESS: &str = "studio-reason-colours";
const UNCUSTOM: &str = "studio-reason-custom";
const COLOURS_HINT: &str = "settings-wallpapers-colours-hint";
const COLOURS_FOR: &str = "settings-wallpapers-colours-for";
const UNFOLLOWED: &str = "settings-wallpapers-colours-unfollowed";
const SCOPE_VIEW: &str = "settings-wallpapers-scope-view";

fn setting(row: Row, reason: Option<&'static str>) -> Setting {
    Setting { reason: reason.map(|key| tr(key).to_string()), ..Setting::plain(row) }
}

fn colours_hint(source: &PlaceSource<'_>, played: &str) -> String {
    let cfg = source.cfg;
    let needy = transitions::needs_of(&cfg.text(transition::SHADER)) != transitions::Needs::Nothing;
    let hint = if needy {
        tr_args!(COLOURS_FOR, transition => transition_name(played))
    } else {
        tr(COLOURS_HINT).to_string()
    };
    let resolved = cfg.transition_colours(source.runtime.palette);
    if unfollowed(cfg, &resolved, &colour_key(played, transition::COLOR_SOURCE)) {
        return [hint.as_str(), tr(UNFOLLOWED)].join(SUMMARY_JOINER);
    }
    hint
}

fn scoped(mut row: Row, runtime: RuntimeStatus<'_>) -> Row {
    if row.control.path() != Some(drawing::SCOPE) {
        return row;
    }
    if let Control::Dropdown { options, .. } = &mut row.control {
        for (_, label) in options.iter_mut().filter(|(value, _)| value == drawing::SCOPE_VIEW) {
            *label = tr_args!(SCOPE_VIEW, count => runtime.drawing_view_count);
        }
    }
    row
}

fn found(pool: &[Row], path: &str, title: String) -> Option<Setting> {
    let row = pool.iter().find(|row| row.control.path() == Some(path))?;
    Some(setting(Row { title, ..row.clone() }, None))
}

fn colours(pool: &[Row], played: &str, hint: String) -> Vec<Setting> {
    let title = tr(COLOURS).to_string();
    let key = colour_key(played, transition::COLOR_SOURCE);
    let Some(lead) = found(pool, &key, title.clone()) else {
        return vec![setting(Row::of(title, String::new(), Control::Static), Some(COLOURLESS))];
    };
    let mut settings = vec![Setting { hint: Some(hint), ..lead }];
    let name = transition_name(played);
    for slot in colourable(played).into_iter().flat_map(|transition| transition.slots) {
        let label = slot_label(slot.key).to_string();
        let picker = found(pool, &colour_key(played, slot.key), label.clone());
        let picker = picker.unwrap_or_else(|| {
            setting(Row::of(label.clone(), String::new(), Control::Static), Some(UNCUSTOM))
        });
        let hint = tr_args!(SLOT_HINT, slot => label.as_str(), transition => name.as_str());
        settings.push(Setting { hint: Some(hint), ..picker });
    }
    settings
}

fn every(pool: &[Row], source: &PlaceSource<'_>, played: &str) -> Card {
    let cfg = source.cfg;
    let resolved = cfg.transition_colours(source.runtime.palette);
    let others = COLOURABLE_TRANSITIONS.iter().filter(|transition| transition.id != played);
    let settings = others.flat_map(|transition| {
        let lead = colour_key(transition.id, transition::COLOR_SOURCE);
        let missing = unfollowed(cfg, &resolved, &lead)
            .then(|| [tr(COLOURS_HINT), tr(UNFOLLOWED)].join(SUMMARY_JOINER));
        let mut settings = colours(pool, transition.id, String::new());
        if let Some(first) = settings.first_mut() {
            first.row.title = transition_name(transition.id);
            first.hint = missing;
        }
        for slot in settings.iter_mut().filter(|setting| setting.reason.is_some()) {
            slot.fold = Some(tr(CUSTOM_FOLD).to_string());
        }
        settings
    });
    Card::new(EVERY, EVERY_HINT, settings.collect())
}

fn switch(pool: &[Row]) -> Option<Setting> {
    let row = pool.iter().find(|row| row.control.path() == Some(transition::ENABLED))?;
    Some(Setting { hint: Some(row.desc.clone()), ..Setting::plain(row.clone()) })
}

fn scope_path(shader: &str) -> String {
    format!("{}.{shader}", transition::SHADER_SCOPES)
}

fn screens(pool: &[Row], cfg: &dyn SettingsSource) -> Option<Card> {
    let shader = cfg.text(transition::SHADER);
    let plain = |shader: &&str| transitions::needs_of(shader) == transitions::Needs::Nothing;
    let mut settings: Vec<Setting> = shaders_in_family(shader_family(&shader))
        .into_iter()
        .filter(plain)
        .filter_map(|shader| {
            let picked = pool.iter().find(|row| row.control.path() == Some(&scope_path(shader)))?;
            Some(Setting { shape: Shape::Menu, ..Setting::plain(picked.clone()) })
        })
        .collect();
    if settings.is_empty() {
        return None;
    }
    settings.push(Setting::note(tr(SCOPE_NOTE).to_string()));
    Some(Card::new(SCREENS, SCREENS_HINT, settings))
}

pub(super) fn owns(path: &str) -> bool {
    path == transition::SHADER
        || [CHANGE, READY, DRAWING, RARE]
            .iter()
            .flat_map(|plan| plan.lines)
            .any(|line| line.path == path)
        || path.starts_with(&format!("{}.", transition::COLORS))
        || path.starts_with(&scope_path(""))
}

pub(super) fn plays(cfg: &dyn SettingsSource, path: &str) -> bool {
    path.starts_with(&colour_key(&played_transition(cfg), ""))
}

pub(crate) fn motion_cards(source: &PlaceSource<'_>) -> Vec<Card> {
    let cfg = source.cfg;
    let mut pool = gathered(source.all_cards(TRANSITIONS), source.all_cards(APP));
    pool.extend(super::tabs::asleep_rows(cfg, source.themes));
    let pool = pool.into_iter().map(|row| scoped(row, source.runtime));
    let (primary, mut pool): (Vec<Row>, Vec<Row>) =
        pool.partition(|row| row.control.path() == Some(transition::SAND_PRIMARY));
    pool.extend(blanked(primary, PRIMARY_BLANK));
    let played = played_transition(cfg);
    let card = |plan: Plan| card(plan, plan.lines, &pool, cfg);
    let mut cards: Vec<Card> = [CHANGE, READY, DRAWING].into_iter().filter_map(card).collect();
    cards.push(every(&pool, source, &played));
    cards.extend(screens(&pool, cfg));
    cards.extend(card(RARE));
    if let Some(change) = cards.first_mut() {
        let timed = change.setting_at(transition::DURATION_MS);
        let after = timed.map_or(0, |at| at + 1);
        change.settings.splice(after..after, switch(&pool));
        change.settings.extend(colours(&pool, &played, colours_hint(source, &played)));
    }
    if let Some(memory) = cards.iter_mut().find_map(|card| card.setting(drawing::MEMORY_LIMIT_MIB))
    {
        memory.hint = Some(memory_hint(source));
    }
    cards
}
