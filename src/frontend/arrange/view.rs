use iced::widget::{Space, canvas, column, container, scrollable, text_input};
use iced::{Alignment, Background, Color, Element, Length, Padding};

use super::icons;
use super::model::ArrangeMsg;
use super::program::{ArrangeCanvas, EditBarCanvas};
use super::state::Arrange;
use super::studio::{
    OBJECT_SWITCH, Object, STAGE, Studio, StudioMsg, TOPIC_SWITCH, Zoom, matching,
};
use crate::app::Message;
use crate::frontend::components::touch::Touched;
use crate::frontend::settings::control_id::SURFACE;
use crate::frontend::settings::{Ink, StudioCard, mode_label_key, studio_hits, studio_rows};
use crate::frontend::strand::labels::DONE;
use crate::frontend::theme::Palette;
use crate::frontend::ui::calm::{PLAIN_LEADING, worded};
use crate::frontend::ui::icon::{Glyph, icon};
use crate::frontend::ui::probe::{ControlTag, tagged};
use crate::frontend::ui::studio_kit::{
    Choice, Face as KitFace, Framed, KIT, LEADING, Plate, Segments, TYPE, Tones, boxed, framed,
    gem, hairline, plate, segments, words,
};
use crate::frontend::ui::{
    EditBar, UI_FONT, legible_type_scale, outline_scroll, row, thin_vbar, workbench_input_style,
};
use crate::i18n::{tr, tr_args};

pub(super) const TITLE: &str = "arrange-title";
pub(super) const CANCEL: &str = "strand-cancel-count";
pub(super) const PLAY: &str = "studio-play";
pub(super) const ZOOM: &str = "studio-zoom";
pub(super) const FIT: &str = "studio-zoom-fit";
pub(super) const FULL: &str = "studio-zoom-full";
pub(super) const HIDE: &str = "studio-panel-hide";
pub(super) const SHOW: &str = "studio-panel-show";
pub(super) const PLAYS: [Option<&str>; 4] =
    [Some("studio-play-opening"), None, None, Some("studio-play-effect")];
pub(super) const FINDS: [&str; 4] =
    ["studio-search", "studio-search-bar", "studio-search-panel", "studio-search-transitions"];
const LIVE: &str = "studio-live";
const NONE: &str = "studio-search-none";
const COUNT: &str = "studio-search-count";
const FROM: &str = "studio-search-from";
const RESET_ALL: &str = "studio-reset-all";
const RESET_TOPIC: &str = "studio-reset-topic";
const CLEAR: &str = "×";
const SEARCH: &str = "studio-search-field";
const SHOWN_OBJECT: &str = "shown";

pub(super) struct ColumnSpec {
    pub(super) side: f32,
    pub(super) title: [f32; 2],
    pub(super) title_gap: f32,
    pub(super) switch: [f32; 2],
    pub(super) head: [f32; 2],
    pub(super) play: [f32; 4],
    pub(super) play_icon: f32,
    pub(super) hide_icon: f32,
    pub(super) gap: f32,
    pub(super) field: [f32; 2],
    pub(super) field_drop: f32,
    pub(super) glass: f32,
    pub(super) list: f32,
    pub(super) list_top: f32,
    pub(super) item: [f32; 4],
    pub(super) icon: f32,
    pub(super) item_gap: f32,
    pub(super) foot: [f32; 3],
    pub(super) pane: [f32; 3],
    pub(super) pane_head: f32,
    pub(super) pane_rule: [f32; 2],
    pub(super) reset_top: f32,
    pub(super) footer: [f32; 2],
    pub(super) footer_gap: f32,
    pub(super) zoom: [f32; 2],
    pub(super) plate: [f32; 2],
    pub(super) rail_pad: f32,
    pub(super) rail_cell: f32,
    pub(super) rail_gap: f32,
    pub(super) rail_icon: f32,
    pub(super) rail_small: f32,
    pub(super) revert: f32,
    pub(super) revert_gap: f32,
}

pub(super) const COLUMN: ColumnSpec = ColumnSpec {
    side: 16.0,
    title: [12.0, 10.0],
    title_gap: 10.0,
    switch: [7.0, 2.0],
    head: [12.0, 10.0],
    play: [5.0, 10.0, 5.0, 8.0],
    play_icon: 12.0,
    hide_icon: 14.0,
    gap: 6.0,
    field: [7.0, 10.0],
    field_drop: 10.0,
    glass: 13.0,
    list: 150.0,
    list_top: 6.0,
    item: [8.0, 10.0, 8.0, 12.0],
    icon: 16.0,
    item_gap: 8.0,
    foot: [16.5, 8.5, 12.0],
    pane: [12.0, 16.0, 16.0],
    pane_head: 2.0,
    pane_rule: [8.0, 4.0],
    reset_top: 10.0,
    footer: [10.0, 16.0],
    footer_gap: 8.0,
    zoom: [7.0, 10.0],
    plate: [8.0, 16.0],
    rail_pad: 6.0,
    rail_cell: 9.0,
    rail_gap: 4.0,
    rail_icon: 16.0,
    rail_small: 14.0,
    revert: 10.0,
    revert_gap: 3.0,
};

#[cfg(test)]
pub(crate) fn pane_inset() -> f32 {
    COLUMN.pane[1]
}

pub(crate) fn pane_width(scale: f32) -> f32 {
    (STAGE.column - COLUMN.list - KIT.edge - 2.0 * COLUMN.pane[1]) * scale
}

pub(crate) fn desk(palette: &Palette) -> Color {
    Tones::of(palette).ground
}

pub(crate) fn rule(palette: &Palette) -> Color {
    Tones::of(palette).rule
}

fn studio(message: StudioMsg) -> Message {
    Message::Arrange(ArrangeMsg::Studio(message))
}

impl Arrange {
    pub fn canvas(&self, menu: bool) -> Element<'_, ArrangeMsg> {
        let program = Touched::drags(ArrangeCanvas { arrange: self, menu });
        canvas(program).width(Length::Fill).height(Length::Fill).into()
    }
}

pub fn edit_bar(bar: EditBar, palette: &Palette) -> Element<'_, ArrangeMsg> {
    canvas(EditBarCanvas { bar, palette }).width(Length::Fill).height(Length::Fill).into()
}

pub(super) fn object_label(object: Object) -> &'static str {
    tr(match object {
        Object::Picker => "studio-object-picker",
        Object::Bar => "studio-object-bar",
        Object::Search => "studio-object-search",
        Object::Transitions => "studio-object-transitions",
    })
}

pub(super) fn object_title(object: Object, mode: crate::contracts::picker::Mode) -> &'static str {
    if object == Object::Picker { tr(mode_label_key(mode)) } else { object_label(object) }
}

#[derive(Clone, Copy)]
pub(crate) struct Column<'a> {
    pub(crate) studio: &'a Studio,
    pub(crate) mode: crate::contracts::picker::Mode,
    pub(crate) changes: usize,
    pub(crate) ink: Ink<'a>,
}

fn padded<'a>(
    content: impl Into<Element<'a, Message>>,
    [top, bottom]: [f32; 2],
    scale: f32,
) -> Element<'a, Message> {
    let side = COLUMN.side * scale;
    container(content)
        .padding(Padding { top: top * scale, right: side, bottom: bottom * scale, left: side })
        .width(Length::Fill)
        .into()
}

fn glyph<'a>(mark: Glyph, size: f32, color: Color, scale: f32) -> Element<'a, Message> {
    icon(mark, size * scale, color)
}

fn title_row<'a>(scale: f32, tones: Tones) -> Element<'a, Message> {
    let mark = words(crate::i18n::capitals(tr(TITLE)), TYPE.mark, LEADING.title, scale, tones.text);
    let live = container(words(tr(LIVE), TYPE.small, LEADING.normal, scale, tones.dim))
        .width(Length::Fill);
    let hide = row![
        glyph(icons::HIDE, COLUMN.hide_icon, tones.dim, scale),
        words(tr(HIDE), TYPE.control, LEADING.normal, scale, tones.dim)
    ]
    .spacing(COLUMN.gap * scale)
    .align_y(Alignment::Center);
    let hide = framed(Framed {
        content: hide.into(),
        face: KitFace::bare(tones.dim),
        hover: tones.accent,
        padding: Padding::ZERO,
        width: Length::Shrink,
        message: Some(studio(StudioMsg::Panel)),
        scale,
    });
    let line = row![mark, live, hide].spacing(COLUMN.title_gap * scale).align_y(Alignment::Center);
    padded(line, COLUMN.title, scale)
}

fn switcher<'a>(object: Object, scale: f32, tones: Tones) -> Element<'a, Message> {
    let choices = Object::ALL
        .into_iter()
        .map(|each| {
            let on = each == object;
            Choice {
                caption: object_label(each).to_owned(),
                on,
                message: Some(studio(StudioMsg::Object(each))),
                tag: Some(
                    ControlTag::new(SURFACE, OBJECT_SWITCH)
                        .instance(each.key())
                        .blocked(on.then_some(SHOWN_OBJECT)),
                ),
            }
        })
        .collect();
    let cells = segments(Segments { choices, padding: COLUMN.switch, even: true, scale, tones });
    column![padded(cells, [0.0, COLUMN.head[0]], scale), hairline(tones.rule, scale, true)].into()
}

fn play_button<'a>(
    caption: &'static str,
    on: bool,
    scale: f32,
    tones: Tones,
) -> Element<'a, Message> {
    let face = KitFace::picked(on, &tones);
    let body = row![
        glyph(icons::PLAY, COLUMN.play_icon, face.text, scale),
        words(tr(caption), TYPE.control, LEADING.normal, scale, face.text)
    ]
    .spacing(COLUMN.gap * scale)
    .align_y(Alignment::Center);
    let [top, right, bottom, left] = COLUMN.play.map(|px| px * scale);
    framed(Framed {
        content: body.into(),
        face,
        hover: tones.accent,
        padding: Padding { top, right, bottom, left },
        width: Length::Shrink,
        message: Some(studio(StudioMsg::Play)),
        scale,
    })
}

fn head_row<'a>(
    object: Object,
    on: bool,
    name: &str,
    scale: f32,
    tones: Tones,
) -> Element<'a, Message> {
    let title = container(words(name.to_owned(), TYPE.object, LEADING.object, scale, tones.text))
        .width(Length::Fill);
    let mut line = row![title].spacing(COLUMN.title_gap * scale).align_y(Alignment::Center);
    if let Some(caption) = PLAYS[object.page()] {
        line = line.push(play_button(caption, on, scale, tones));
    }
    padded(line, COLUMN.head, scale)
}

fn field<'a>(object: Object, query: &str, scale: f32, tones: Tones) -> Element<'a, Message> {
    let size = TYPE.control * legible_type_scale(scale);
    let (text, accent, dim) = (tones.text, tones.accent, tones.dim);
    let input = text_input(tr(FINDS[object.page()]), query)
        .id(iced::widget::Id::new(SEARCH))
        .font(UI_FONT)
        .on_input(|value| studio(StudioMsg::Search(value)))
        .size(size)
        .line_height(iced::widget::text::LineHeight::Relative(LEADING.normal))
        .padding(0.0)
        .width(Length::Fill)
        .style(move |_, _| {
            let mut style = workbench_input_style(text, accent);
            style.background = Background::Color(Color::TRANSPARENT);
            style.border.width = 0.0;
            style.placeholder = dim;
            style
        });
    let mut line = row![glyph(icons::GLASS, COLUMN.glass, tones.dim, scale), input]
        .spacing(COLUMN.item_gap * scale)
        .align_y(Alignment::Center);
    let searching = !query.is_empty();
    if searching {
        line = line.push(framed(Framed {
            content: words(CLEAR, TYPE.control, LEADING.normal, scale, tones.dim).into(),
            face: KitFace::bare(tones.dim),
            hover: tones.accent,
            padding: Padding::ZERO,
            width: Length::Shrink,
            message: Some(studio(StudioMsg::Search(String::new()))),
            scale,
        }));
    }
    let edge = if searching { tones.accent } else { tones.edge };
    let face = KitFace { fill: tones.field, edge, text: tones.text };
    let [vertical, horizontal] = COLUMN.field.map(|px| px * scale);
    let boxed = boxed(line, face, Padding::from([vertical, horizontal]), scale);
    padded(boxed, [0.0, COLUMN.field_drop], scale)
}

#[derive(Clone, Copy)]
struct Topic<'a> {
    object: Object,
    at: usize,
    card: &'a StudioCard,
    open: bool,
    count: Option<usize>,
}

fn topic<'a>(topic: Topic<'_>, scale: f32, tones: Tones) -> Element<'a, Message> {
    let Topic { object, at, card, open, count } = topic;
    let searching = count.is_some();
    let lit = open && !searching;
    let ink = match (lit, count) {
        (true, _) => tones.ink,
        (false, Some(0)) => tones.dim,
        _ => tones.text,
    };
    let titled = container(words(card.title.clone(), TYPE.row, LEADING.topic, scale, ink))
        .width(Length::Fill);
    let mut line = row![glyph(icons::topic(card.key), COLUMN.icon, ink, scale), titled]
        .spacing(COLUMN.item_gap * scale)
        .align_y(Alignment::Center);
    match count {
        Some(0) => {}
        Some(count) => {
            let shown = words(count.to_string(), TYPE.small, LEADING.normal, scale, tones.accent);
            line = line.push(shown);
        }
        None if card.settings.iter().any(|setting| setting.was.is_some()) => {
            let mark = tones.mark(lit);
            line = line.push(gem(Some(mark), mark, scale));
        }
        None => {}
    }
    let [top, right, bottom, left] = COLUMN.item.map(|px| px * scale);
    let fill = if lit { tones.accent } else { Color::TRANSPARENT };
    let item = framed(Framed {
        content: line.into(),
        face: KitFace { fill, edge: Color::TRANSPARENT, text: ink },
        hover: tones.accent,
        padding: Padding { top, right, bottom, left },
        width: Length::Fill,
        message: Some(studio(StudioMsg::Topic(at))),
        scale,
    });
    let tag = ControlTag::new(SURFACE, TOPIC_SWITCH)
        .instance(format!("{}.{}", object.key(), card.key))
        .blocked(lit.then_some(SHOWN_OBJECT));
    tagged(item, &tag)
}

fn link<'a>(caption: String, message: Message, scale: f32, tones: Tones) -> Element<'a, Message> {
    let content = row![
        worded(caption, TYPE.small, scale, tones.dim, PLAIN_LEADING),
        glyph(crate::frontend::ui::icon::REVERT, COLUMN.revert, tones.dim, scale),
    ]
    .spacing(COLUMN.revert_gap * scale)
    .align_y(Alignment::Center);
    framed(Framed {
        content: content.into(),
        face: KitFace::bare(tones.dim),
        hover: tones.accent,
        padding: Padding::ZERO,
        width: Length::Shrink,
        message: Some(message),
        scale,
    })
}

fn topics<'a>(
    object: Object,
    cards: &[StudioCard],
    hits: Option<&[StudioCard]>,
    open: usize,
    name: &str,
    scale: f32,
    tones: Tones,
) -> Element<'a, Message> {
    let mut list = column![Space::new().height(Length::Fixed(COLUMN.list_top * scale))];
    for (at, card) in cards.iter().enumerate() {
        let count = hits.map(|hits| {
            hits.iter().find(|hit| hit.key == card.key).map_or(0, |hit| hit.settings.len())
        });
        list = list.push(topic(Topic { object, at, card, open: at == open, count }, scale, tones));
    }
    let reset = link(tr_args!(RESET_ALL, object => name), studio(StudioMsg::Reset), scale, tones);
    let [top, bottom, side] = COLUMN.foot.map(|px| px * scale);
    let listed = scrollable(list).direction(thin_vbar()).style(outline_scroll(tones.edge));
    let shelf = column![
        listed.height(Length::Fill),
        hairline(tones.rule, scale, true),
        container(reset)
            .padding(Padding { top, right: side, bottom, left: side })
            .width(Length::Fill),
    ];
    container(shelf).width(Length::Fixed(COLUMN.list * scale)).height(Length::Fill).into()
}

fn pane<'a>(
    body: Vec<Element<'a, Message>>,
    scale: f32,
    palette: &Palette,
) -> Element<'a, Message> {
    let [top, side, bottom] = COLUMN.pane.map(|px| px * scale);
    let content = container(iced::widget::Column::with_children(body).width(Length::Fill))
        .padding(Padding { top, right: side, bottom, left: side })
        .width(Length::Fill);
    scrollable(content)
        .direction(thin_vbar())
        .style(outline_scroll(palette.outline))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn pane_head<'a>(head: String, hint: String, scale: f32, tones: Tones) -> Element<'a, Message> {
    let [below, after] = COLUMN.pane_rule.map(|px| px * scale);
    column![
        column![
            words(head, TYPE.topic, LEADING.normal, scale, tones.text),
            worded(hint, TYPE.hint, scale, tones.dim, PLAIN_LEADING),
        ]
        .spacing(COLUMN.pane_head * scale),
        Space::new().height(Length::Fixed(below)),
        hairline(tones.rule, scale, true),
        Space::new().height(Length::Fixed(after)),
    ]
    .into()
}

fn opened<'a>(card: &StudioCard, ink: Ink<'a>, tones: Tones) -> Element<'a, Message> {
    let scale = ink.scale;
    let mut body = vec![pane_head(card.title.clone(), card.hint.clone(), scale, tones)];
    body.extend(studio_rows(card, ink));
    let reset = link(
        tr_args!(RESET_TOPIC, topic => card.title.as_str()),
        studio(StudioMsg::ResetTopic),
        scale,
        tones,
    );
    body.push(
        container(reset)
            .padding(Padding { top: COLUMN.reset_top * scale, ..Padding::ZERO })
            .align_x(iced::alignment::Horizontal::Right)
            .width(Length::Fill)
            .into(),
    );
    pane(body, scale, ink.palette)
}

fn found<'a>(
    hits: &[StudioCard],
    query: &str,
    name: &str,
    ink: Ink<'a>,
    tones: Tones,
) -> Element<'a, Message> {
    let scale = ink.scale;
    if hits.is_empty() {
        return pane(
            vec![worded(tr(NONE), TYPE.row, scale, tones.text, PLAIN_LEADING)],
            scale,
            ink.palette,
        );
    }
    let count: usize = hits.iter().map(|hit| hit.settings.len()).sum();
    let head = tr_args!(COUNT, count => count, query => query.trim());
    let mut body = vec![pane_head(head, tr_args!(FROM, object => name), scale, tones)];
    body.extend(studio_hits(hits, ink));
    pane(body, scale, ink.palette)
}

fn zooms<'a>(zoom: Zoom, scale: f32, tones: Tones) -> Element<'a, Message> {
    let choices = [(Zoom::Fit, FIT), (Zoom::Full, FULL)]
        .into_iter()
        .map(|(each, key)| Choice {
            caption: tr(key).to_owned(),
            on: each == zoom,
            message: Some(studio(StudioMsg::Zoom(each))),
            tag: None,
        })
        .collect();
    segments(Segments { choices, padding: COLUMN.zoom, even: false, scale, tones })
}

fn footer_plate<'a>(
    caption: String,
    accent: bool,
    message: Message,
    scale: f32,
    tones: Tones,
) -> Element<'a, Message> {
    plate(Plate {
        caption,
        accent,
        size: TYPE.row,
        padding: COLUMN.plate,
        width: Length::Shrink,
        message: Some(message),
        tag: None,
        scale,
        tones,
    })
}

fn footer<'a>(
    studio_state: &Studio,
    changes: usize,
    scale: f32,
    tones: Tones,
) -> Element<'a, Message> {
    let line = row![
        words(tr(ZOOM), TYPE.control, LEADING.normal, scale, tones.dim),
        zooms(studio_state.zoom, scale, tones),
        Space::new().width(Length::Fill),
        footer_plate(
            tr_args!(CANCEL, count => changes.to_string()),
            false,
            studio(StudioMsg::Cancel),
            scale,
            tones
        ),
        footer_plate(tr(DONE).to_owned(), true, Message::Arrange(ArrangeMsg::Done), scale, tones),
    ]
    .spacing(COLUMN.footer_gap * scale)
    .align_y(Alignment::Center);
    let ground = tones.ground;
    let [vertical, horizontal] = COLUMN.footer.map(|px| px * scale);
    column![
        hairline(tones.rule, scale, true),
        container(line)
            .padding([vertical, horizontal])
            .width(Length::Fill)
            .style(move |_| crate::frontend::ui::bg_style(ground)),
    ]
    .into()
}

pub(crate) fn studio_column<'a>(spec: &Column<'a>) -> Element<'a, Message> {
    let Column { studio: state, mode, changes, ink } = *spec;
    let scale = ink.scale;
    let tones = Tones::of(ink.palette);
    let object = state.object;
    let name = object_title(object, mode);
    let open = state.topic();
    let searching = !state.query.trim().is_empty();
    let hits = searching.then(|| matching(&state.cards, &state.query));
    let shown = match (&hits, state.cards.get(open)) {
        (Some(hits), _) => found(hits, &state.query, name, ink, tones),
        (None, Some(card)) => opened(card, ink, tones),
        (None, None) => pane(Vec::new(), scale, ink.palette),
    };
    let body = row![
        topics(object, &state.cards, hits.as_deref(), open, name, scale, tones),
        hairline(tones.rule, scale, false),
        shown,
    ]
    .height(Length::Fill);
    let panel = column![
        title_row(scale, tones),
        switcher(object, scale, tones),
        head_row(object, state.playing, name, scale, tones),
        field(object, &state.query, scale, tones),
        hairline(tones.rule, scale, true),
        body,
        footer(state, changes, scale, tones),
    ]
    .height(Length::Fill);
    sided(panel.into(), STAGE.column * scale, tones)
}

fn sided(panel: Element<'_, Message>, width: f32, tones: Tones) -> Element<'_, Message> {
    let plane = tones.panel;
    let filled = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| crate::frontend::ui::bg_style(plane));
    container(row![hairline(tones.rule, 1.0, false), filled])
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .into()
}

struct Cell {
    mark: Glyph,
    size: f32,
    caption: String,
    accent: bool,
    message: Message,
    scale: f32,
    tones: Tones,
}

fn cell<'a>(spec: Cell) -> Element<'a, Message> {
    let Cell { mark, size, caption, accent, message, scale, tones } = spec;
    let (fill, ink) =
        if accent { (tones.accent, tones.ink) } else { (Color::TRANSPARENT, tones.text) };
    let body = column![
        glyph(mark, size, ink, scale),
        words(caption, TYPE.small, LEADING.rail, scale, ink)
            .align_x(iced::alignment::Horizontal::Center),
    ]
    .spacing(COLUMN.rail_gap * scale)
    .align_x(Alignment::Center);
    framed(Framed {
        content: container(body).center_x(Length::Fill).into(),
        face: KitFace { fill, edge: Color::TRANSPARENT, text: ink },
        hover: tones.accent,
        padding: Padding::from([COLUMN.rail_cell * scale, 0.0]),
        width: Length::Fill,
        message: Some(message),
        scale,
    })
}

#[derive(Clone, Copy)]
pub(crate) struct Rail<'a> {
    pub(crate) studio: &'a Studio,
    pub(crate) changes: usize,
    pub(crate) scale: f32,
    pub(crate) palette: &'a Palette,
}

pub(crate) fn studio_rail(spec: Rail<'_>) -> Element<'_, Message> {
    let Rail { studio: state, changes, scale, palette } = spec;
    let tones = Tones::of(palette);
    let make = |mark, size, caption: String, accent, message| {
        cell(Cell { mark, size, caption, accent, message, scale, tones })
    };
    let mut cells = column![make(
        icons::SHOW,
        COLUMN.rail_icon,
        tr(SHOW).to_owned(),
        false,
        studio(StudioMsg::Panel)
    )];
    if state.object.plays() {
        cells = cells.push(make(
            icons::PLAY,
            COLUMN.rail_small,
            tr(PLAY).to_owned(),
            state.playing,
            studio(StudioMsg::Play),
        ));
    }
    for (each, key, mark) in [(Zoom::Fit, FIT, icons::SIZE), (Zoom::Full, FULL, icons::PLACEMENT)] {
        cells = cells.push(make(
            mark,
            COLUMN.rail_icon,
            tr(key).to_owned(),
            state.zoom == each,
            studio(StudioMsg::Zoom(each)),
        ));
    }
    let cancel = tr_args!(CANCEL, count => changes.to_string());
    cells = cells
        .push(Space::new().height(Length::Fill))
        .push(make(icons::CROSS, COLUMN.rail_small, cancel, false, studio(StudioMsg::Cancel)))
        .push(make(
            icons::TICK,
            COLUMN.rail_small,
            tr(DONE).to_owned(),
            true,
            Message::Arrange(ArrangeMsg::Done),
        ));
    let body = container(cells.height(Length::Fill))
        .padding([COLUMN.rail_pad * scale, 0.0])
        .height(Length::Fill);
    sided(body.into(), STAGE.rail * scale, tones)
}
