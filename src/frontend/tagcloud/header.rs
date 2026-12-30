use iced::widget::{Space, column, mouse_area, text};
use iced::{Alignment, Element, Font, Length};

use crate::app::SearchMode;
use crate::frontend::theme::Palette;
use crate::frontend::ui::probe::{Gesture, pressable};
use crate::frontend::ui::{
    Flow, NERD_FONT, UI_FONT, cached_line_width, has_rtl, row, with_alpha, wrap_text,
};
use crate::i18n::tr;

use super::cloud::{CloudView, SEARCH_GLYPH, TagIntent as Message, TagMsg, tag_control_chip};

const SEARCHING: &str = "tags-semantic-searching";
const UNAVAILABLE: &str = "tags-semantic-unavailable";
const TAGS_HINT: &str = "tags-search-tags-placeholder";
const DESCRIBE_HINT: &str = "tags-search-describe-placeholder";
const MODE_TAGS: &str = "tags-search-mode-tags";
const MODE_DESCRIBE: &str = "tags-search-mode-describe";
const MATCH: &str = "tags-match";
const MATCH_ALL: &str = "tags-match-all";
const MATCH_ANY: &str = "tags-match-any";
const ORDER: &str = "tags-order";
const ORDER_POPULAR: &str = "tags-order-popular";
const ORDER_AZ: &str = "tags-order-alphabetical";
const CLEAR: &str = "tags-clear-count";
const RANGE_HELP: &str = "tags-search-range-help";
const PREDICATES: &str = "tags-search-predicates";
pub(super) const PANEL_PAD_X: f32 = 18.0;
pub(super) const CHIP_TEXT: f32 = 9.5;
pub(super) const CHIP_PAD_X: f32 = 10.0;
pub(super) const HELP_SIZE: f32 = 8.5;
pub(super) const FIELD_PAD_START: f32 = 12.0;
pub(super) const FIELD_PAD_END: f32 = 5.0;
pub(super) const FIELD_ICON: f32 = 16.0;
pub(super) const INPUT_FONT: Font = UI_FONT;
pub(super) const INPUT_TEXT: f32 = 13.0;
pub(super) const INPUT_PAD_X: f32 = 10.0;
pub(super) const INPUT_PAD_Y: f32 = 7.0;
const MODEL_SIZE: f32 = 9.5;
const CHIP_H: f32 = 26.0;
const FIELD_H: f32 = 46.0;
const HELP_LINE: f32 = 1.3;
pub(super) const HELP_GAP: f32 = 6.0;
const LINE_BREAK: &str = "\n";
const RTL_BREAK: &str = "\n\u{200f}";
pub(super) const GAP: f32 = 7.0;
const SECTION_GAP: f32 = 8.0;
const STATUS_SIZE: f32 = 10.5;
const CAPTION_SIZE: f32 = 9.0;
const CLOSE_SIZE: f32 = 10.0;
const TITLE_ALPHA: f32 = 0.82;
const COUNT_ALPHA: f32 = 0.78;
const CLOSE_ALPHA: f32 = 0.68;
const QUIET_ALPHA: f32 = 0.62;
const TITLE: &str = "tags-filter-title";
const TOGGLE_OPEN: &str = "tags-toggle-open";
const TOGGLE_CLOSE: &str = "tags-toggle-close";
const SHORTCUT: &str = "tags-close-shortcut";
const READY: &str = "tags-semantic-ready";
const TIMED: &str = "tags-semantic-ms";

pub(super) fn chip_height(scale: f32) -> f32 {
    CHIP_H * scale.max(1.0)
}

pub(super) fn field_height(scale: f32) -> f32 {
    (FIELD_H * scale).max(chip_height(scale))
}

pub(super) fn help_block(filtered: bool, inner: f32, scale: f32) -> String {
    let help = tr(if filtered { PREDICATES } else { RANGE_HELP });
    let line_break = if has_rtl(help) { RTL_BREAK } else { LINE_BREAK };
    let measure = |line: &str| cached_line_width(line, HELP_SIZE * scale, Font::MONOSPACE);
    wrap_text(help, inner - HELP_GAP * scale, measure).join(line_break)
}

struct Word {
    label: String,
    font: Font,
    size: f32,
    ink: iced::Color,
}

impl Word {
    fn width(&self, scale: f32) -> f32 {
        cached_line_width(&self.label, self.size * scale, self.font)
    }

    fn view<'a>(self, scale: f32) -> Element<'a, Message> {
        text(self.label).font(self.font).size(self.size * scale).color(self.ink).into()
    }
}

enum Part {
    Text(Word),
    Chip { label: String, active: bool, destructive: bool, message: Message },
    Close(Word),
}

impl Part {
    fn width(&self, scale: f32) -> f32 {
        match self {
            Self::Text(word) | Self::Close(word) => word.width(scale),
            Self::Chip { label, .. } => {
                cached_line_width(label, CHIP_TEXT * scale, Font::MONOSPACE)
                    + CHIP_PAD_X * 2.0 * scale
            }
        }
    }

    fn view<'a>(self, scale: f32, pal: &Palette) -> Element<'a, Message> {
        match self {
            Self::Text(word) => word.view(scale),
            Self::Chip { label, active, destructive, message } => {
                tag_control_chip(label, active, destructive, message, scale, pal)
            }
            Self::Close(word) => pressable(
                mouse_area(word.view(scale)).on_press(Message::ToggleCloud),
                &Message::ToggleCloud,
                Gesture::Press,
            ),
        }
    }
}

type Unit = Vec<Part>;

pub(super) struct Toolbar {
    status: Vec<Unit>,
    controls: Vec<Unit>,
}

pub(super) fn toolbar(cloud: &CloudView<'_>) -> Toolbar {
    let pal = cloud.pal;
    let word = |label: String, font: Font, size: f32, ink: iced::Color| {
        Part::Text(Word { label, font, size, ink })
    };
    let status_word =
        |label: String, ink: iced::Color| word(label, Font::MONOSPACE, STATUS_SIZE, ink);
    let caption = |key| {
        word(tr(key).to_string(), UI_FONT, CAPTION_SIZE, with_alpha(pal.surface_text, QUIET_ALPHA))
    };
    let chip = |label: &str, active: bool, message: TagMsg| Part::Chip {
        label: label.to_string(),
        active,
        destructive: false,
        message: Message::Update(message),
    };

    let mut status = vec![
        vec![status_word(tr(TITLE).to_string(), with_alpha(pal.surface_text, TITLE_ALPHA))],
        vec![status_word(
            crate::i18n::tags_wall_count(cloud.filtered_count),
            with_alpha(pal.surface_text, COUNT_ALPHA),
        )],
    ];
    if cloud.search_mode != SearchMode::Tags {
        status.push(vec![semantic_status(cloud)]);
    }

    let mut controls = vec![
        vec![
            caption(MATCH),
            chip(tr(MATCH_ALL), !cloud.match_any, TagMsg::MatchMode(false)),
            chip(tr(MATCH_ANY), cloud.match_any, TagMsg::MatchMode(true)),
        ],
        vec![
            caption(ORDER),
            chip(tr(ORDER_POPULAR), !cloud.sort_az, TagMsg::SortAz(false)),
            chip(tr(ORDER_AZ), cloud.sort_az, TagMsg::SortAz(true)),
        ],
    ];
    let selected =
        cloud.selected.iter().filter(|sel| !sel.is_empty()).count() + cloud.query_chips.len();
    if selected > 0 {
        controls.push(vec![Part::Chip {
            label: crate::i18n::tr_args!(CLEAR, count => selected),
            active: false,
            destructive: true,
            message: Message::Clear,
        }]);
    }
    let toggle = if cloud.matching_tags_open { TOGGLE_CLOSE } else { TOGGLE_OPEN };
    controls.push(vec![chip(tr(toggle), cloud.matching_tags_open, TagMsg::ToggleMatchingTags)]);
    controls.push(vec![Part::Close(Word {
        label: tr(SHORTCUT).to_string(),
        font: Font::MONOSPACE,
        size: CLOSE_SIZE,
        ink: with_alpha(pal.surface_text, CLOSE_ALPHA),
    })]);
    Toolbar { status, controls }
}

fn semantic_status(cloud: &CloudView<'_>) -> Part {
    let pal = cloud.pal;
    let label = if cloud.search_text.trim().is_empty() {
        tr(READY).to_string()
    } else if cloud.semantic_pending {
        tr(SEARCHING).to_string()
    } else if cloud.semantic_error.is_some() {
        tr(UNAVAILABLE).to_string()
    } else {
        crate::i18n::tr_args!(TIMED, ms => format!("{:.1}", cloud.semantic_ms))
    };
    let ink = if cloud.semantic_error.is_some() {
        pal.destructive()
    } else if cloud.semantic_pending {
        pal.primary
    } else {
        with_alpha(pal.surface_text, QUIET_ALPHA)
    };
    Part::Text(Word { label, font: Font::MONOSPACE, size: STATUS_SIZE, ink })
}

fn unit_width(unit: &Unit, scale: f32) -> f32 {
    let gaps = unit.len().saturating_sub(1) as f32 * GAP * scale;
    unit.iter().map(|part| part.width(scale)).sum::<f32>() + gaps
}

pub(super) fn placeholder(mode: SearchMode) -> &'static str {
    tr(match mode {
        SearchMode::Tags => TAGS_HINT,
        SearchMode::Describe => DESCRIBE_HINT,
    })
}

pub(super) struct SearchBar {
    modes: Unit,
    field: f32,
}

pub(super) fn search_bar(cloud: &CloudView<'_>) -> SearchBar {
    let chip = |key, mode: SearchMode| Part::Chip {
        label: tr(key).to_string(),
        active: cloud.search_mode == mode,
        destructive: false,
        message: Message::Update(TagMsg::SearchMode(mode)),
    };
    let mut modes = vec![chip(MODE_TAGS, SearchMode::Tags)];
    if cloud.semantic_enabled {
        modes.push(chip(MODE_DESCRIBE, SearchMode::Describe));
    }
    if cloud.search_mode == SearchMode::Describe {
        modes.push(Part::Text(Word {
            label: cloud.semantic_model.clone(),
            font: Font::MONOSPACE,
            size: MODEL_SIZE,
            ink: with_alpha(cloud.pal.surface_text, QUIET_ALPHA),
        }));
    }
    let scale = cloud.scale;
    let icon = cached_line_width(SEARCH_GLYPH, FIELD_ICON * scale, NERD_FONT);
    let hint = cached_line_width(placeholder(cloud.search_mode), INPUT_TEXT * scale, INPUT_FONT);
    SearchBar { modes, field: icon + GAP * scale + hint + INPUT_PAD_X * 2.0 }
}

fn field_room(inner: f32, scale: f32) -> f32 {
    inner - (FIELD_PAD_START + FIELD_PAD_END) * scale
}

impl SearchBar {
    pub(super) fn wraps(&self, inner: f32, scale: f32) -> bool {
        unit_width(&self.modes, scale) + GAP * scale + self.field > field_room(inner, scale)
    }

    pub(super) fn modes<'a>(self, scale: f32, pal: &Palette) -> Vec<Element<'a, Message>> {
        views(self.modes, scale, pal)
    }

    #[cfg(test)]
    pub(super) fn row_widths(&self, inner: f32, scale: f32) -> Vec<(f32, f32)> {
        let modes = unit_width(&self.modes, scale);
        let room = field_room(inner, scale);
        if self.wraps(inner, scale) {
            vec![(modes, inner), (self.field, room)]
        } else {
            vec![(modes + GAP * scale + self.field, room)]
        }
    }
}

fn views<'a>(unit: Unit, scale: f32, pal: &Palette) -> Vec<Element<'a, Message>> {
    unit.into_iter().map(|part| part.view(scale, pal)).collect()
}

fn pack(widths: &[f32], inner: f32, gap: f32) -> Vec<usize> {
    let mut rows = Vec::new();
    let mut used = 0.0;
    let mut held = 0;
    for &width in widths {
        if held > 0 && used + gap + width > inner {
            rows.push(held);
            used = 0.0;
            held = 0;
        }
        used += width + gap;
        held += 1;
    }
    rows.push(held);
    rows
}

impl Toolbar {
    fn rows(&self, inner: f32, scale: f32) -> Vec<usize> {
        let widths: Vec<f32> =
            self.status.iter().chain(&self.controls).map(|unit| unit_width(unit, scale)).collect();
        pack(&widths, inner, GAP * scale)
    }

    #[cfg(test)]
    pub(super) fn row_widths(&self, inner: f32, scale: f32) -> Vec<f32> {
        let mut units = self.status.iter().chain(&self.controls);
        self.rows(inner, scale)
            .into_iter()
            .map(|held| {
                let row: Vec<f32> =
                    units.by_ref().take(held).map(|unit| unit_width(unit, scale)).collect();
                row.iter().sum::<f32>() + held as f32 * GAP * scale
            })
            .collect()
    }
}

pub(super) fn header_block<'a>(
    toolbar: Toolbar,
    inner: f32,
    scale: f32,
    pal: &Palette,
) -> Element<'a, Message> {
    let rows = toolbar.rows(inner, scale);
    let mut status = toolbar.status.len();
    let mut units = toolbar.status.into_iter().chain(toolbar.controls);
    let line = |parts: Vec<Element<'a, Message>>| {
        Flow::new(parts).spacing(GAP * scale).align_y(Alignment::Center)
    };
    let group = |unit: Unit| -> Element<'a, Message> { line(views(unit, scale, pal)).into() };
    let lines = rows.into_iter().map(|held| {
        let leading = status.min(held);
        status -= leading;
        let mut row = row![];
        row = row.extend(units.by_ref().take(leading).map(group));
        row = row.push(Space::new().width(Length::Fill));
        row = row.extend(units.by_ref().take(held - leading).map(group));
        row.height(Length::Fixed(chip_height(scale)))
            .spacing(GAP * scale)
            .align_y(Alignment::Center)
            .into()
    });
    column(lines).spacing(SECTION_GAP * scale).into()
}

pub fn header_growth(cloud: &CloudView<'_>) -> f32 {
    let scale = cloud.scale;
    let inner = cloud.width - PANEL_PAD_X * 2.0 * scale;
    let rows = toolbar(cloud).rows(inner, scale).len();
    let toolbar_h =
        rows as f32 * chip_height(scale) + rows.saturating_sub(1) as f32 * SECTION_GAP * scale;
    let lines = if cloud.search_mode == SearchMode::Tags {
        help_block(!cloud.query_chips.is_empty(), inner, scale).lines().count()
    } else {
        1
    };
    let help_growth = lines.saturating_sub(1) as f32 * HELP_SIZE * HELP_LINE * scale;
    let mode_line = if search_bar(cloud).wraps(inner, scale) {
        chip_height(scale) + SECTION_GAP * scale
    } else {
        0.0
    };
    toolbar_h - CHIP_H * scale + field_height(scale) - FIELD_H * scale + mode_line + help_growth
}
