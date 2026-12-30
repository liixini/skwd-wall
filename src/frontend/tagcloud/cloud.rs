use iced::widget::{canvas, column, container, mouse_area, text, text_input};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{SearchMode, tag_query_id};
use crate::domain::library::search::{
    EXCLUDE, QueryChip, TagEntry, lowercase_starts_with, suggest_completion,
};
use crate::frontend::theme::Palette;
use crate::frontend::ui::probe::{Gesture, Pressable, pressable};
use crate::frontend::ui::{
    Flow, NERD_FONT, TagChips, control_background, control_border, control_text, logical_padding,
    row, start, with_alpha,
};
use crate::i18n::tr;

use super::ghost::{Ghost, SeenRoom, over_ghost};
use super::header::{
    CHIP_PAD_X, CHIP_TEXT, FIELD_ICON, FIELD_PAD_END, FIELD_PAD_START, GAP, HELP_GAP, HELP_SIZE,
    INPUT_FONT, INPUT_PAD_X, INPUT_PAD_Y, INPUT_TEXT, PANEL_PAD_X, chip_height, field_height,
    header_block, header_growth, help_block, placeholder, search_bar, toolbar,
};

pub const MAX_VISIBLE: usize = 400;
pub const SEARCH_GLYPH: &str = "\u{f0349}";

#[derive(Debug, Clone)]
pub enum TagMsg {
    InputChanged(String),
    Submit,
    Remove(usize),
    ToggleCardDrawer,
    CloseCardDrawer,
    QueryInput(String),
    SearchMode(SearchMode),
    CycleSearchMode,
    CloudClick(String, bool),
    CloudScroll(f32),
    Autocomplete,
    MatchMode(bool),
    SortAz(bool),
    ToggleMatchingTags,
}

#[derive(Debug, Clone)]
pub enum TagIntent {
    Update(TagMsg),
    Clear,
    ToggleCloud,
}

use self::TagIntent as Message;
use crate::frontend::components::touch::Touched;

pub fn ghost_tag(
    search_text: &str,
    entries: &[TagEntry],
    partial: &str,
    excluding: bool,
) -> Option<(usize, String)> {
    if partial.is_empty() {
        return None;
    }
    let typed = partial.to_lowercase();
    let start = search_text
        .char_indices()
        .map(|(idx, _)| idx)
        .rev()
        .find(|&idx| lowercase_starts_with(&search_text[idx..], &typed))?;
    let mark = if excluding { EXCLUDE } else { "" };
    let suggest = suggest_completion(entries, &format!("{mark}{}", &search_text[start..]));
    let tag = suggest.strip_prefix(EXCLUDE).unwrap_or(&suggest);
    (tag.chars().count() > typed.chars().count()).then(|| (start, tag.to_string()))
}

pub fn ghost_text(
    search_text: &str,
    entries: &[TagEntry],
    partial: &str,
    excluding: bool,
) -> String {
    ghost_tag(search_text, entries, partial, excluding).map_or_else(String::new, |(start, tag)| {
        let typed = search_text[start..].to_lowercase();
        if lowercase_starts_with(&tag, &typed) {
            let rest: String = tag.chars().skip(typed.chars().count()).collect();
            format!("{search_text}{rest}")
        } else {
            format!("{}{tag}", &search_text[..start])
        }
    })
}

pub struct CloudView<'a> {
    pub entries: std::rc::Rc<Vec<TagEntry>>,
    pub db_empty: bool,
    pub selected: &'a [String],
    pub query_chips: Vec<QueryChip>,
    pub match_any: bool,
    pub search_mode: SearchMode,
    pub semantic_model: String,
    pub semantic_enabled: bool,
    pub search_text: &'a str,
    pub partial: &'a str,
    pub excluding: bool,
    pub semantic_pending: bool,
    pub semantic_error: Option<&'a str>,
    pub semantic_ms: f64,
    pub filtered_count: usize,
    pub sort_az: bool,
    pub matching_tags_open: bool,
    pub entrance: f32,
    pub scroll: f32,
    pub scroll_target: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub pal: &'a Palette,
    pub ghost_room: SeenRoom,
}

pub(super) struct TypedField<'a> {
    pub value: &'a str,
    pub ghost: String,
    pub mode: SearchMode,
    pub scale: f32,
    pub pal: &'a Palette,
    pub seen: SeenRoom,
}

pub(super) fn typed_field<'a, Renderer>(
    field: TypedField<'a>,
) -> Element<'a, Message, iced::Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    let TypedField { value, ghost, mode, scale, pal, seen } = field;
    let input = text_input(placeholder(mode), value)
        .id(tag_query_id())
        .on_input(|value| Message::Update(TagMsg::QueryInput(value)))
        .on_submit(Message::Update(TagMsg::Autocomplete))
        .padding(Padding::from([INPUT_PAD_Y, INPUT_PAD_X]))
        .font(INPUT_FONT)
        .size(INPUT_TEXT * scale)
        .width(Length::Fill)
        .style(move |_t, _s| text_input::Style {
            background: iced::Color::TRANSPARENT.into(),
            border: iced::Border { radius: 0.0.into(), ..Default::default() },
            icon: pal.surface_text,
            placeholder: with_alpha(pal.surface_text, 0.52),
            value: pal.surface_text,
            selection: with_alpha(pal.primary, 0.4),
        });
    let input =
        pressable(input, &Message::Update(TagMsg::QueryInput(String::new())), Gesture::Type);
    let ghost = Ghost {
        text: ghost,
        size: INPUT_TEXT * scale,
        inset: INPUT_PAD_X,
        color: with_alpha(pal.surface_text, 0.3),
        seen,
    };
    container(over_ghost(input, ghost))
        .width(Length::Fill)
        .center_y(Length::Fixed(field_height(scale)))
        .into()
}

pub fn view(cloud: CloudView<'_>) -> Element<'_, Message> {
    let header = toolbar(&cloud);
    let search = search_bar(&cloud);
    let growth = header_growth(&cloud);
    let CloudView {
        entries,
        db_empty,
        selected: _,
        query_chips,
        match_any: _,
        search_mode,
        semantic_model: _,
        semantic_enabled: _,
        search_text,
        partial,
        excluding,
        semantic_pending: _,
        semantic_error: _,
        semantic_ms: _,
        filtered_count: _,
        sort_az,
        matching_tags_open,
        entrance,
        scroll,
        scroll_target,
        width,
        height,
        scale,
        pal,
        ghost_room,
    } = cloud;
    let inner_w = (width - 2.0 * (crate::frontend::ui::PANEL_SKEW + 10.0) * scale).max(120.0);

    let entries = ordered(entries, sort_az);

    let icon = text(SEARCH_GLYPH)
        .font(NERD_FONT)
        .size(FIELD_ICON * scale)
        .color(with_alpha(pal.surface_text, 0.82));

    let ghost_str = if search_mode == SearchMode::Tags {
        ghost_text(search_text, &entries, partial, excluding)
    } else {
        String::new()
    };

    let field_bg = with_alpha(pal.surface_variant, 0.94);
    let field_border = with_alpha(pal.primary, 0.5);
    let field_h = field_height(scale);
    let input_stack = typed_field(TypedField {
        value: search_text,
        ghost: ghost_str,
        mode: search_mode,
        scale,
        pal,
        seen: ghost_room,
    });
    let inner = width - PANEL_PAD_X * 2.0 * scale;
    let wraps = search.wraps(inner, scale);
    let modes = Flow::new(search.modes(scale, pal)).spacing(GAP * scale).align_y(Alignment::Center);
    let (mode_line, mut search_controls) =
        if wraps { (Some(modes), row![]) } else { (None, modes) };
    search_controls = search_controls.push(icon).push(input_stack);
    let search_row = container(search_controls.spacing(GAP * scale).align_y(Alignment::Center))
        .width(Length::Fill)
        .height(Length::Fixed(field_h))
        .padding(logical_padding(0.0, FIELD_PAD_END * scale, 0.0, FIELD_PAD_START * scale))
        .style(move |_theme| crate::frontend::ui::box_style(field_bg, field_border));
    let mut sections = vec![header_block(header, inner, scale, pal)];
    if let Some(modes) = mode_line {
        let line = container(modes)
            .width(Length::Fill)
            .height(Length::Fixed(chip_height(scale)))
            .align_x(start());
        sections.push(line.into());
    }
    sections.push(search_row.into());
    if search_mode == SearchMode::Tags {
        let help = help_block(!query_chips.is_empty(), inner, scale);
        let mut query_help = row![
            text(help)
                .font(iced::Font::MONOSPACE)
                .size(HELP_SIZE * scale)
                .color(with_alpha(pal.surface_text, 0.62)),
            iced::widget::Space::new().width(Length::Fill),
        ]
        .spacing(HELP_GAP * scale)
        .align_y(Alignment::Center);
        for chip in query_chips.iter().take(2) {
            query_help = query_help.push(query_chip(chip, scale, pal));
        }
        if query_chips.len() > 2 {
            query_help = query_help.push(
                text(format!("+{}", query_chips.len() - 2))
                    .font(iced::Font::MONOSPACE)
                    .size(8.5 * scale)
                    .color(with_alpha(pal.surface_text, 0.68)),
            );
        }
        sections.push(query_help.into());
    }
    if matching_tags_open {
        let chrome_h = 134.0;
        let chips_max_h = (height - chrome_h * scale - growth).max(27.0 * scale);
        let body_inner = chips_body(
            TagChips {
                entries,
                pal,
                width: inner_w,
                max_h: chips_max_h,
                scale,
                entrance,
                scroll,
                scroll_target,
            },
            db_empty,
        );
        sections.push(
            container(body_inner)
                .width(Length::Fill)
                .height(Length::Fixed(chips_max_h))
                .align_y(Alignment::Start)
                .into(),
        );
    }

    let h_pad = PANEL_PAD_X * scale;
    let content = container(column(sections).spacing(8.0 * scale))
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .padding(Padding { top: 10.0 * scale, bottom: 10.0 * scale, left: h_pad, right: h_pad })
        .style(move |_theme| {
            crate::frontend::ui::box_style(
                with_alpha(pal.surface, 0.97),
                with_alpha(pal.primary, 0.48),
            )
        });
    content.into()
}

fn query_chip<'a>(chip: &QueryChip, scale: f32, pal: &'a Palette) -> Element<'a, Message> {
    let foreground = if chip.invalid { pal.destructive() } else { pal.surface_text };
    let border = if chip.invalid {
        with_alpha(pal.destructive(), 0.72)
    } else {
        with_alpha(pal.primary, 0.42)
    };
    container(
        text(chip.label.clone()).font(iced::Font::MONOSPACE).size(8.5 * scale).color(foreground),
    )
    .padding([2.0 * scale, 6.0 * scale])
    .style(move |_theme| {
        crate::frontend::ui::box_style(with_alpha(pal.surface_variant, 0.7), border)
    })
    .into()
}

pub(super) fn tag_control_chip<'a>(
    label: impl Into<String>,
    active: bool,
    destructive: bool,
    message: Message,
    scale: f32,
    pal: &Palette,
) -> Element<'a, Message> {
    let tag = message.control();
    let fill = if destructive {
        with_alpha(pal.destructive(), 0.16)
    } else {
        control_background(pal, active, false)
    };
    let foreground = if destructive { pal.destructive() } else { control_text(pal, active, false) };
    let border = if destructive {
        with_alpha(pal.destructive(), 0.72)
    } else {
        control_border(pal, active, false)
    };
    let chip = mouse_area(
        container(
            text(label.into())
                .font(iced::Font::MONOSPACE)
                .size(CHIP_TEXT * scale)
                .color(foreground),
        )
        .height(Length::Fixed(chip_height(scale)))
        .padding([4.0 * scale, CHIP_PAD_X * scale])
        .center_y(Length::Fixed(chip_height(scale)))
        .style(move |_theme| crate::frontend::ui::box_style(fill, border)),
    )
    .on_press(message);
    crate::frontend::ui::probe::with_tag(chip, tag)
}

pub(super) fn ordered(
    entries: std::rc::Rc<Vec<TagEntry>>,
    sort_az: bool,
) -> std::rc::Rc<Vec<TagEntry>> {
    if !sort_az {
        return entries;
    }
    let mut sorted = (*entries).clone();
    sort_entries(&mut sorted);
    std::rc::Rc::new(sorted)
}

fn sort_entries(entries: &mut [TagEntry]) {
    entries.sort_by(|lhs, rhs| {
        let lhs_pin = lhs.selected || lhs.excluded;
        let rhs_pin = rhs.selected || rhs.excluded;
        if lhs_pin != rhs_pin {
            return if lhs_pin { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
        }
        lhs.tag.cmp(&rhs.tag)
    });
}

fn chips_body(chips: TagChips<'_>, db_empty: bool) -> Element<'_, Message> {
    let scale = chips.scale;
    if chips.entries.is_empty() {
        return container(
            text(if db_empty { tr("tags-empty") } else { tr("tags-no-matches") })
                .font(iced::Font::MONOSPACE)
                .size(13.0 * scale)
                .color(with_alpha(chips.pal.surface_text, 0.72)),
        )
        .padding(Padding::from([8.0, 2.0]))
        .into();
    }
    let (w, h) = (chips.width, chips.max_h);
    let marks = chips.marks();
    crate::frontend::ui::probe::marked(
        canvas(Touched::scrolls(chips)).width(Length::Fixed(w)).height(Length::Fixed(h)),
        marks,
    )
}
