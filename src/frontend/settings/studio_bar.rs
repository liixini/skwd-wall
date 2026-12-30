use crate::contracts::picker::Mode;
use crate::contracts::settings::{
    FilterBarVisibility, SHOW_SORT_PREFIX, SHOW_TYPE_PREFIX, SettingsSource, keys,
};
use crate::frontend::ui::{BarShow, SORTS, TYPES, edit_id, sort_label_key};
use crate::i18n::{tr, tr_args};

use super::bar::{BAND_FROM, BAND_LABEL, BAND_ORIENTATION, BAND_TO, band_names, unused_bands};
use super::places::{LIST_KEY, PlaceSource, indexed, listed};
use super::studio::{
    Card, Face, Gate, MOVED_ACROSS, MOVED_DOWN, Plan, Setting, card, described, gated, pooled, row,
};
use super::tabs::{BAR_STYLE_INHERIT, mode_label_key, type_chip_label};
use super::{ActionId, Control, Row, Shift};

use keys::filter_bar as bar;
use keys::general;
use keys::selector as sel;
use keys::semantic;
use keys::tagging;

const LISTED: char = ',';
const FREE: Gate = Gate::On(bar::POSITION_ENABLED, "studio-reason-bar-free");
const PANEL_FREE: Gate = Gate::On(sel::TAG_CLOUD_POSITION_ENABLED, "studio-reason-panel-free");
const BAR_MODE: &str = "studio-row-bar-mode";
const BAR_PINNED: &str = "studio-note-bar-mode";
const DESCRIBED: Gate = Gate::On(semantic::ENABLED, "studio-reason-describe");

const LOOK: Plan = Plan {
    title: "studio-card-bar-look",
    hint: "studio-card-bar-look-hint",
    lines: &[
        row("studio-row-bar-style", bar::VISUAL_STYLE),
        row("studio-row-bar-direction", bar::ORIENTATION),
        row("studio-row-bar-shows", general::FILTER_BAR_VISIBILITY),
    ],
};

const BAR_PLACEMENT: Plan = Plan {
    title: super::studio::PLACEMENT_CARD,
    hint: "studio-card-bar-placement-hint",
    lines: &[
        row(MOVED_ACROSS, bar::OFFSET_X),
        row(MOVED_DOWN, bar::OFFSET_Y),
        row("studio-row-bar-free", bar::POSITION_ENABLED),
        gated("studio-row-bar-left", bar::POSITION_X, FREE),
        gated("studio-row-bar-top", bar::POSITION_Y, FREE),
    ],
};

const PANEL: Plan = Plan {
    title: "studio-card-search-panel",
    hint: "studio-card-search-panel-hint",
    lines: &[
        row("studio-row-panel-width", sel::TAG_CLOUD_WIDTH),
        row("studio-row-tag-rows", sel::TAG_CLOUD_ROWS),
        row("studio-row-opens-with", tagging::DEFAULT_SEARCH_MODE),
        row("studio-row-keep-search", general::SEARCH_ALWAYS_VISIBLE),
    ],
};

const SEARCH_PLACEMENT: Plan = Plan {
    title: super::studio::PLACEMENT_CARD,
    hint: "studio-card-search-placement-hint",
    lines: &[
        row(MOVED_ACROSS, sel::TAG_CLOUD_OFFSET_X),
        row(MOVED_DOWN, sel::TAG_CLOUD_OFFSET_Y),
        described(row("studio-row-panel-free", sel::TAG_CLOUD_POSITION_ENABLED)),
        described(gated("studio-row-panel-left", sel::TAG_CLOUD_POSITION_X, PANEL_FREE)),
        described(gated("studio-row-panel-top", sel::TAG_CLOUD_POSITION_Y, PANEL_FREE)),
    ],
};

const DESCRIBE: Plan = Plan {
    title: "studio-card-describe",
    hint: "studio-card-describe-hint",
    lines: &[
        row("studio-row-describe", semantic::ENABLED),
        gated("studio-row-looks-at", semantic::INDEX_PROFILE, DESCRIBED),
    ],
};

const FILTERS: [(&str, &str); 5] = [
    (bar::SHOW_FOLDER, "studio-row-folder-filter"),
    (bar::SHOW_FAVOURITES, "studio-row-favourites"),
    (bar::SHOW_COLORS, "studio-row-colour-filters"),
    (bar::SHOW_RESOLUTION, "studio-row-size-filter"),
    (bar::SHOW_ORIENT, "studio-row-shape-filter"),
];
const ACTIONS: [(&str, &str); 6] = [
    (bar::SHOW_RANDOM, "studio-row-random"),
    (bar::SHOW_TAG_CLOUD, "studio-row-search-button"),
    (bar::SHOW_PLAYLISTS, "studio-row-playlists"),
    (bar::SHOW_DOWNLOAD, "studio-row-download"),
    (bar::SHOW_COLOUR_STUDIO, "studio-row-colour-studio"),
    (bar::SHOW_WIDGETS, "studio-row-widgets"),
];
const DISPLAY: [(&str, &str); 3] = [
    (bar::SHOW_THEME, "studio-row-theme-toggle"),
    (bar::SHOW_SWATCH, "studio-row-colour-strip"),
    (bar::SHOW_ARRANGE, "studio-row-studio-button"),
];
const TYPE_ORDER: [usize; 4] = [1, 2, 3, 0];
const BUTTONS: &str = "studio-card-buttons";
const BUTTONS_HINT: &str = "studio-card-buttons-hint";
const GROUP_FILTERS: &str = "studio-group-filters";
const GROUP_SORT: &str = "studio-group-sort";
const GROUP_ACTIONS: &str = "studio-group-actions";
const GROUP_DISPLAY: &str = "studio-group-display";
const ORDER: &str = "studio-group-order";
const SORTED: &str = "studio-row-sort";
const ORDER_HINT: &str = "studio-card-order-hint";
const EARLIER: &str = "studio-order-earlier";
const LATER: &str = "studio-order-later";

const SIZES: &str = "studio-card-sizes";
const SIZES_HINT: &str = "studio-card-sizes-hint";
const SIZES_SAY: &str = "studio-say-sizes";
const SIZES_NONE: &str = "studio-say-sizes-none";
const BAND_ROWS: [(&str, &str); 4] = [
    (BAND_LABEL, "studio-row-band-name"),
    (BAND_ORIENTATION, "studio-row-band-orientation"),
    (BAND_FROM, "studio-row-band-from"),
    (BAND_TO, "studio-row-band-to"),
];
const BAND_REMOVE: &str = "studio-row-band-remove";
const BAND_ADD: &str = "studio-row-band-add";

fn hidden(cfg: &dyn SettingsSource, path: &str) -> bool {
    cfg.text(bar::HIDDEN_BUTTONS)
        .split(LISTED)
        .map(str::trim)
        .any(|id| edit_id::visibility_key(id).as_deref() == Some(path))
}

fn switch(pool: &[Row], cfg: &dyn SettingsSource, path: &str, title: String) -> Option<Setting> {
    let mut row = pool.iter().find(|row| row.control.path() == Some(path))?.clone();
    row.title = title;
    if let Control::Toggle { value, .. } = &mut row.control {
        *value = *value && !hidden(cfg, path);
    }
    Some(Setting::plain(row))
}

fn group(head: &'static str, settings: impl Iterator<Item = Setting>) -> Vec<Setting> {
    let mut settings: Vec<Setting> = settings.collect();
    if let Some(first) = settings.first_mut() {
        first.head = Some(tr(head).to_string());
    }
    settings
}

fn named<'a>(
    pool: &'a [Row],
    cfg: &'a dyn SettingsSource,
    rows: &'a [(&'static str, &'static str)],
) -> impl Iterator<Item = Setting> + 'a {
    rows.iter().filter_map(move |(path, name)| switch(pool, cfg, path, tr(name).to_string()))
}

fn order(buttons: &[(String, String)]) -> Card {
    let count = buttons.len();
    let settings = buttons.iter().enumerate().map(|(at, (id, title))| {
        let shift = |shift, label: &'static str| {
            (ActionId::MoveBarButton(id.clone(), shift), tr(label).to_owned())
        };
        let mut items = Vec::new();
        if at > 0 {
            items.push(shift(Shift::Earlier, EARLIER));
        }
        if at + 1 < count {
            items.push(shift(Shift::Later, LATER));
        }
        let sorted =
            edit_id::visibility_key(id).is_some_and(|key| key.starts_with(SHOW_SORT_PREFIX));
        let title = if sorted { tr_args!(SORTED, sort => title.as_str()) } else { title.clone() };
        let row = Row::of(title, String::new(), Control::ActionChips { items });
        Setting { place: Some(at + 1), ..Setting::plain(row) }
    });
    Card::new(ORDER, ORDER_HINT, settings.collect())
}

fn buttons(pool: &[Row], cfg: &dyn SettingsSource) -> Card {
    let types = TYPE_ORDER.map(|at| TYPES[at]).into_iter().filter_map(|kind| {
        let path = format!("{SHOW_TYPE_PREFIX}{}", BarShow::type_key(kind));
        switch(pool, cfg, &path, type_chip_label(kind).to_string())
    });
    let sorts = SORTS.iter().filter_map(|(sort, _)| {
        let title = tr(sort_label_key(sort)).to_string();
        switch(pool, cfg, &format!("{SHOW_SORT_PREFIX}{sort}"), title)
    });
    let mut settings = group(GROUP_FILTERS, types.chain(named(pool, cfg, &FILTERS)));
    settings.extend(group(GROUP_SORT, sorts));
    settings.extend(group(GROUP_ACTIONS, named(pool, cfg, &ACTIONS)));
    settings.extend(group(GROUP_DISPLAY, named(pool, cfg, &DISPLAY)));
    Card { face: Face::Chips, ..Card::new(BUTTONS, BUTTONS_HINT, settings) }
}

fn band(pool: &[Row], at: usize, name: &str) -> Vec<Setting> {
    let titled = |row: &Row, title: &'static str| {
        Setting::plain(Row { title: tr(title).to_string(), ..row.clone() })
    };
    let mut settings: Vec<Setting> = BAND_ROWS
        .iter()
        .filter_map(|(leaf, title)| {
            let path = indexed(bar::RESOLUTION_PRESETS, at, leaf);
            let row = pool.iter().find(|row| row.control.path() == Some(path.as_str()))?;
            Some(titled(row, title))
        })
        .collect();
    let remove = ActionId::RemoveResolutionPreset(at as u16);
    let removal = pool
        .iter()
        .find(|row| matches!(&row.control, Control::ActionBtn { id, .. } if *id == remove));
    settings.extend(removal.map(|row| titled(row, BAND_REMOVE)));
    if let Some(first) = settings.first_mut() {
        first.head = Some(name.to_owned());
    }
    settings
}

fn sizes(pool: &[Row], cfg: &dyn SettingsSource) -> Card {
    let names = band_names(cfg);
    let listing: Vec<&str> = names.iter().map(String::as_str).collect();
    let offered = if listing.is_empty() {
        tr(SIZES_NONE).to_string()
    } else {
        tr_args!(SIZES_SAY, bands => listed(LIST_KEY, &listing))
    };
    let mut settings = vec![Setting::note(offered)];
    settings.extend(names.iter().enumerate().flat_map(|(at, name)| band(pool, at, name)));
    let adding = pool.iter().find(|row| matches!(row.control, Control::ActionChips { .. }));
    if let Some(row) = adding {
        let mut row = Row { title: tr(BAND_ADD).to_string(), ..row.clone() };
        unused_bands(&mut row, &names);
        settings.push(Setting::plain(row));
    }
    Card::new(SIZES, SIZES_HINT, settings)
}

fn planned(plans: &[Plan], pool: &[Row], cfg: &dyn SettingsSource) -> Vec<Card> {
    plans.iter().filter_map(|plan| card(*plan, plan.lines, pool, cfg)).collect()
}

const PLANS: [Plan; 5] = [LOOK, BAR_PLACEMENT, PANEL, SEARCH_PLACEMENT, DESCRIBE];
const PREFIXES: [&str; 3] = [SHOW_TYPE_PREFIX, SHOW_SORT_PREFIX, bar::RESOLUTION_PRESETS];

pub(super) fn owns(path: &str) -> bool {
    path == bar::BUTTON_ORDER
        || path == bar::HIDDEN_BUTTONS
        || PLANS.iter().flat_map(|plan| plan.lines).any(|line| line.path == path)
        || FILTERS.iter().chain(&ACTIONS).chain(&DISPLAY).any(|(key, _)| *key == path)
        || PREFIXES.iter().any(|prefix| path.starts_with(prefix))
        || Mode::ALL.iter().any(|mode| mode.bar_style_key() == path)
}

pub(crate) fn topic_keys(card: &str) -> &'static [&'static str] {
    match card {
        BUTTONS => &[bar::HIDDEN_BUTTONS],
        ORDER => &[bar::BUTTON_ORDER],
        SIZES => &[bar::RESOLUTION_PRESETS],
        _ => &[],
    }
}

pub(crate) fn represented(path: &str) -> Option<&'static str> {
    match path {
        bar::BUTTON_ORDER => Some(ORDER),
        bar::HIDDEN_BUTTONS => Some(BUTTONS),
        _ => None,
    }
}

fn pinned(look: &mut Card, pool: &[Row], cfg: &dyn SettingsSource) {
    let mode = Mode::from_key(&cfg.display_mode());
    let name = tr(mode_label_key(mode));
    let Some(mut own) = switch(pool, cfg, mode.bar_style_key(), tr_args!(BAR_MODE, mode => name))
    else {
        return;
    };
    own.hint = Some(own.row.desc.clone());
    let chosen = match &own.row.control {
        Control::Dropdown { current, .. } if current != BAR_STYLE_INHERIT => {
            own.row.control.current_label().map(str::to_owned)
        }
        _ => None,
    };
    look.settings.push(own);
    if let (Some(style), Some(lead)) = (chosen, look.setting(bar::VISUAL_STYLE)) {
        lead.hint = Some(tr_args!(BAR_PINNED, mode => name, style => style));
    }
}

fn hidden_note(card: &mut Card, pool: &[Row], cfg: &dyn SettingsSource) {
    if cfg.text(general::FILTER_BAR_VISIBILITY) != FilterBarVisibility::Hidden.key() {
        return;
    }
    let shown = pool.iter().find(|row| row.control.path() == Some(general::FILTER_BAR_VISIBILITY));
    if let Some(row) = shown {
        card.settings.insert(0, Setting::note(row.hint().to_owned()));
    }
}

pub(crate) fn bar_cards(source: &PlaceSource<'_>) -> Vec<Card> {
    let pool = pooled(source);
    let mut cards = planned(&[LOOK, BAR_PLACEMENT], &pool, source.cfg);
    if let Some(look) = cards.first_mut() {
        hidden_note(look, &pool, source.cfg);
        pinned(look, &pool, source.cfg);
    }
    cards.push(buttons(&pool, source.cfg));
    cards.push(order(source.runtime.bar_buttons));
    cards.push(sizes(&pool, source.cfg));
    cards
}

pub(crate) fn search_cards(source: &PlaceSource<'_>) -> Vec<Card> {
    planned(&[PANEL, SEARCH_PLACEMENT, DESCRIBE], &pooled(source), source.cfg)
}
