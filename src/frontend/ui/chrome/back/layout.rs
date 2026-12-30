use std::sync::Arc;

use iced::Alignment;

use crate::frontend::animation::{smoothstep, window};
use crate::frontend::scene::{BackPanel, CardPrepare, CardTransition};
use crate::frontend::ui::{UI_FONT, cached_line_width, mirror_x_for, rtl, start_for, wrap_text};
use crate::i18n::{capitals, tr};

#[derive(Debug, Clone, Copy)]
enum ActionKind {
    Playlist,
    Transition,
    Prepare,
    Effects,
    SceneProperties,
    ResetThumbnail,
    Reveal,
    CopyImage,
    CopyPath,
    Overview,
    Delete,
}

#[derive(Debug)]
pub struct BackLayout {
    pub rtl: bool,
    pub card: (f32, f32, f32, f32),
    pub masthead: (f32, f32, f32, f32),
    pub sheet: (f32, f32, f32, f32),
    pub action_deck: (f32, f32, f32, f32),
    pub content_left: f32,
    pub content_right: f32,
    pub title_left: f32,
    pub title_right: f32,
    pub action_left: f32,
    pub action_right: f32,
    pub kicker_cy: f32,
    pub fav: (f32, f32, f32),
    pub hide: (f32, f32, f32),
    pub title_cy: f32,
    pub title_size: f32,
    pub title_lines: Vec<String>,
    pub title_line_height: f32,
    pub text_lines: Vec<String>,
    pub overflow: f32,
    pub scale: f32,
    pub facts: Vec<(f32, f32, f32, f32)>,
    pub facts_rule_y: f32,
    pub tags_label_cy: f32,
    pub tags: Vec<(f32, f32, f32, f32)>,
    pub tag_overflow: Option<(f32, f32, f32, f32, usize)>,
    pub add: (f32, f32, f32, f32),
    pub actions_label_cy: f32,
    pub actions: ActionRects,
}

pub const TOGGLE_INSET: f32 = 8.0;
pub const TOGGLE_GAP: f32 = 6.0;
const ACTION_LABEL_PADDING: f32 = 22.0;
pub(super) const ACTION_TEXT: f32 = 9.0;
pub(super) const LABEL_TEXT: f32 = 8.5;
pub(super) const VALUE_TEXT: f32 = 12.0;
pub(super) const TEXT_INSET: f32 = 11.0;
pub(super) const TEXT_PAD: f32 = 6.0;
pub(super) const TEXT_LABEL_LINE: f32 = 13.0;
pub(super) const TEXT_VALUE_LINE: f32 = 16.0;
const TITLE_LINE_FACTOR: f32 = 1.2;
const TITLE_STEPPED_LINES: usize = 2;
const TITLE_SIZE_STEP: f32 = 1.0;
const TITLE_MIN_WIDTH: f32 = 48.0;
const TITLE_FLOOR: f32 = 15.0;
const MIN_FACT_WIDTH: f32 = 24.0;
const SCALE_FLOOR: f32 = 0.25;
const SCALE_PRECISION: f32 = 0.005;

#[derive(Clone, Copy)]
struct Pair<T> {
    tight: T,
    roomy: T,
}

impl<T: Copy> Pair<T> {
    fn pick(&self, tight: bool) -> T {
        if tight { self.tight } else { self.roomy }
    }
}

#[derive(Clone, Copy)]
struct Rows {
    height: f32,
    gap: f32,
}

#[derive(Clone, Copy)]
struct TitleSpec {
    scale: f32,
    range: (f32, f32),
}

struct WideSpec {
    rows: Rows,
    title: TitleSpec,
    tag_rows: usize,
    sheet_pad: f32,
    skew_share: f32,
}

struct StackedSpec {
    rows: Rows,
    title: Pair<TitleSpec>,
    tag_rows: Pair<usize>,
    fact_height: Pair<f32>,
    fact_gap: Pair<f32>,
    narrow: f32,
    label_gap: Pair<f32>,
    block_gap: Pair<f32>,
    bottom_pad: Pair<f32>,
}

struct ExternalSpec {
    rows: Rows,
    title: Pair<TitleSpec>,
    facts_drop: Pair<f32>,
    fact_height: Pair<f32>,
    bottom_pad: Pair<f32>,
    action_label: Pair<f32>,
}

const TIGHT_ROWS: Rows = Rows { height: 24.0, gap: 5.0 };

const WIDE: WideSpec = WideSpec {
    rows: Rows { height: 25.0, gap: 7.0 },
    title: TitleSpec { scale: 0.026, range: (21.0, 25.0) },
    tag_rows: 3,
    sheet_pad: 10.0,
    skew_share: 0.16,
};

const STACKED: StackedSpec = StackedSpec {
    rows: Rows { height: 27.0, gap: 7.0 },
    title: Pair {
        tight: TitleSpec { scale: 0.042, range: (20.0, 34.0) },
        roomy: TitleSpec { scale: 0.042, range: (23.0, 34.0) },
    },
    tag_rows: Pair { tight: 2, roomy: 4 },
    fact_height: Pair { tight: 28.0, roomy: 32.0 },
    fact_gap: Pair { tight: 5.0, roomy: 12.0 },
    narrow: 420.0,
    label_gap: Pair { tight: 12.0, roomy: 14.0 },
    block_gap: Pair { tight: 6.0, roomy: 8.0 },
    bottom_pad: Pair { tight: 10.0, roomy: 13.0 },
};

const EXTERNAL: ExternalSpec = ExternalSpec {
    rows: Rows { height: 28.0, gap: 7.0 },
    title: Pair {
        tight: TitleSpec { scale: 0.075, range: (19.0, 28.0) },
        roomy: TitleSpec { scale: 0.075, range: (21.0, 28.0) },
    },
    facts_drop: Pair { tight: 4.0, roomy: 8.0 },
    fact_height: Pair { tight: 35.0, roomy: 43.0 },
    bottom_pad: Pair { tight: 12.0, roomy: 18.0 },
    action_label: Pair { tight: 27.0, roomy: 31.0 },
};

struct TitleBlock {
    size: f32,
    lines: Vec<String>,
    line_height: f32,
}

impl TitleBlock {
    fn extra(&self) -> f32 {
        self.lines.len().saturating_sub(1) as f32 * self.line_height
    }
}

fn title_block(title: &str, size: f32, floor: f32, width: f32) -> TitleBlock {
    let width = width.max(TITLE_MIN_WIDTH);
    let fit = |size: f32| wrap_text(title, width, |text| cached_line_width(text, size, UI_FONT));
    let mut size = size;
    let mut lines = fit(size);
    while lines.len() > TITLE_STEPPED_LINES && size > floor {
        size = (size - TITLE_SIZE_STEP).max(floor);
        lines = fit(size);
    }
    TitleBlock { size, lines, line_height: size * TITLE_LINE_FACTOR }
}

fn fact_spill(panel: &BackPanel, facts: &[Rect]) -> f32 {
    let drawn = |text: &str, size: f32| cached_line_width(text, size, UI_FONT);
    panel
        .fields
        .iter()
        .zip(facts)
        .map(|((label, value), fact)| {
            (drawn(&capitals(label), LABEL_TEXT) - fact.2).max(drawn(value, VALUE_TEXT) - fact.2)
        })
        .fold(0.0, f32::max)
}

fn spilled(overflow: f32, spill: f32) -> f32 {
    if spill > 0.0 { overflow.max(0.0) + spill } else { overflow }
}

fn fact_grid(panel: &BackPanel, fit: Fit, width: f32, gap: f32, height: f32) -> Vec<Rect> {
    let count = fact_count(panel);
    let grid = |columns: usize| -> Vec<Rect> {
        let column_width =
            ((width - gap * (columns - 1) as f32) / columns as f32).max(MIN_FACT_WIDTH);
        (0..count)
            .map(|index| {
                let (column, row) = (index % columns, index / columns);
                (column as f32 * (column_width + gap), row as f32 * height, column_width, height)
            })
            .collect()
    };
    let widest = grid(count);
    if fit.squeeze < Squeeze::Facts {
        return widest;
    }
    (1..=count)
        .rev()
        .map(grid)
        .min_by(|a, b| fact_spill(panel, a).total_cmp(&fact_spill(panel, b)))
        .unwrap_or(widest)
}

fn rows_after_title(max_rows: usize, extra: f32, row_step: f32) -> usize {
    max_rows.saturating_sub((extra / row_step).ceil() as usize).max(1)
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Squeeze {
    Loose,
    Tags,
    Facts,
    Actions,
}

#[derive(Clone, Copy)]
struct Fit {
    title_size: Option<f32>,
    squeeze: Squeeze,
    scale: f32,
}

impl Fit {
    const LOOSE: Self = Self { title_size: None, squeeze: Squeeze::Loose, scale: 1.0 };

    fn card(self, panel: &BackPanel) -> Rect {
        let (width, height) = (panel.hw * 2.0 / self.scale, panel.hh * 2.0 / self.scale);
        (panel.cx - panel.hw, panel.cy - panel.hh, width, height)
    }

    fn title(self, title: &str, spec: TitleSpec, basis: f32, width: f32) -> TitleBlock {
        let (low, high) = spec.range;
        let natural = ((basis * spec.scale).clamp(low, high), low);
        let (size, floor) = self.title_size.map_or(natural, |size| (size, size));
        title_block(title, size, floor, width)
    }

    fn tags(self, rows: usize) -> usize {
        if self.squeeze >= Squeeze::Tags { 1 } else { rows }
    }

    fn facts(self, compact: bool) -> bool {
        compact || self.squeeze >= Squeeze::Facts
    }

    fn rows(self, compact: bool) -> bool {
        compact || self.squeeze >= Squeeze::Actions
    }

    fn tighter(self, layout: &BackLayout) -> Option<Self> {
        if layout.title_lines.len() > 1 && layout.title_size > TITLE_FLOOR {
            let size = (layout.title_size - TITLE_SIZE_STEP).max(TITLE_FLOOR);
            return Some(Self { title_size: Some(size), ..self });
        }
        let squeeze = match self.squeeze {
            Squeeze::Loose => Squeeze::Tags,
            Squeeze::Tags => Squeeze::Facts,
            Squeeze::Facts => Squeeze::Actions,
            Squeeze::Actions => return None,
        };
        Some(Self { squeeze, ..self })
    }
}

fn fitted(panel: &BackPanel, place: fn(&BackPanel, Fit) -> BackLayout) -> BackLayout {
    let mut fit = Fit::LOOSE;
    let mut layout = place(panel, fit);
    while layout.overflow > 0.0
        && let Some(tighter) = fit.tighter(&layout)
    {
        fit = tighter;
        layout = place(panel, fit);
    }
    if layout.overflow <= 0.0 {
        return layout;
    }
    let shrunk = |scale: f32| scaled(place(panel, Fit { scale, ..fit }), scale);
    let mut best = shrunk(SCALE_FLOOR);
    let (mut fits, mut spills) = (SCALE_FLOOR, Fit::LOOSE.scale);
    while best.overflow <= 0.0 && spills - fits > SCALE_PRECISION {
        let scale = (fits + spills) * 0.5;
        let candidate = shrunk(scale);
        if candidate.overflow > 0.0 {
            spills = scale;
        } else {
            (fits, best) = (scale, candidate);
        }
    }
    best
}

fn beside(fav: (f32, f32, f32), masthead_height: f32) -> (f32, f32, f32) {
    (fav.0 - (masthead_height - TOGGLE_INSET) - TOGGLE_GAP, fav.1, fav.2)
}

pub fn back_rise(progress: f32, slot: f32) -> (f32, f32) {
    let start = (slot * 0.095).min(0.58);
    let amount = window(progress, start, start + 0.42);
    (amount, (1.0 - amount) * 14.0)
}

fn label_width(text: &str, extra: f32) -> f32 {
    super::super::super::misc::text_width(text, 10.0, false) + extra
}

fn tag_width(text: &str) -> f32 {
    label_width(text, 34.0).clamp(58.0, 176.0)
}

fn action_width(text: &str) -> f32 {
    label_width(text, ACTION_LABEL_PADDING).clamp(64.0, 112.0)
}

fn add_width(open: f32, available: f32) -> f32 {
    let closed = label_width(tr("card-back-add-tag"), 28.0);
    closed + (available - closed).max(0.0) * smoothstep(open)
}

struct TagFlow {
    widths: Vec<f32>,
    rows: Vec<Vec<usize>>,
    visible_tags: usize,
    overflow: usize,
}

fn tag_flow(panel: &BackPanel, available: f32, gap: f32, max_rows: usize) -> TagFlow {
    let reach = available.min(250.0);
    let open = wrap_tags(panel, add_width(panel.add_open, reach), available, gap, max_rows);
    if open.overflow == 0 {
        return open;
    }
    let mut squeezed = wrap_tags(panel, add_width(0.0, reach), available, gap, max_rows);
    if squeezed.overflow >= open.overflow {
        return open;
    }
    let add = squeezed.widths.len() - 1;
    let row = squeezed.rows.last().expect("add-tag row");
    let used: f32 =
        row.iter().filter(|&&item| item != add).map(|&item| squeezed.widths[item] + gap).sum();
    squeezed.widths[add] = add_width(panel.add_open, (available - used).min(reach));
    squeezed
}

fn wrap_tags(panel: &BackPanel, add: f32, available: f32, gap: f32, max_rows: usize) -> TagFlow {
    let tag_widths: Vec<f32> = panel.tags.iter().map(|tag| tag_width(tag)).collect();
    let mut widths = tag_widths.clone();
    widths.push(add);
    let rows = wrap_indices(&widths, gap, available);
    if rows.len() <= max_rows {
        return TagFlow { widths, rows, visible_tags: panel.tags.len(), overflow: 0 };
    }

    for visible_tags in (0..panel.tags.len()).rev() {
        let overflow = panel.tags.len() - visible_tags;
        let overflow_width =
            label_width(&crate::i18n::tr_args!("card-back-more", count => overflow), 22.0)
                .clamp(74.0, 124.0);
        let mut widths = tag_widths[..visible_tags].to_vec();
        widths.extend([overflow_width, add]);
        let rows = wrap_indices(&widths, gap, available);
        if rows.len() <= max_rows {
            return TagFlow { widths, rows, visible_tags, overflow };
        }
    }

    let item_width = ((available - gap) * 0.5).max(24.0);
    let widths = vec![item_width, item_width];
    let rows = wrap_indices(&widths, gap, available);
    TagFlow { widths, rows, visible_tags: 0, overflow: panel.tags.len() }
}

fn place_tag_flow(
    flow: &TagFlow,
    left: f32,
    gap: f32,
    y: f32,
    height: f32,
    step: f32,
) -> (Vec<(f32, f32, f32, f32)>, Option<(f32, f32, f32, f32, usize)>, (f32, f32, f32, f32), f32) {
    let mut rectangles = vec![(0.0, 0.0, 0.0, 0.0); flow.widths.len()];
    let bottom = place_rows(&flow.rows, &flow.widths, &mut rectangles, left, gap, y, height, step);
    let tags = rectangles.drain(..flow.visible_tags).collect();
    let overflow = (flow.overflow > 0).then(|| {
        let rectangle = rectangles.remove(0);
        (rectangle.0, rectangle.1, rectangle.2, rectangle.3, flow.overflow)
    });
    let add = rectangles.pop().expect("add-tag row");
    (tags, overflow, add, bottom)
}

fn text_lines(panel: &BackPanel, width: f32) -> Vec<String> {
    let Some(text) = panel.text.as_ref() else {
        return Vec::new();
    };
    wrap_text(text.shown(), width - TEXT_INSET * 2.0, |line| {
        cached_line_width(line, VALUE_TEXT, UI_FONT)
    })
}

struct TextRoom {
    lines: Vec<String>,
    height: Option<f32>,
    width: f32,
    gap: f32,
}

impl TextRoom {
    fn new(panel: &BackPanel, width: f32, gap: f32) -> Self {
        let lines = text_lines(panel, width);
        let height = panel
            .text
            .as_ref()
            .map(|_| TEXT_PAD * 2.0 + TEXT_LABEL_LINE + lines.len() as f32 * TEXT_VALUE_LINE);
        Self { lines, height, width, gap }
    }

    fn extra(&self) -> f32 {
        self.height.map_or(0.0, |height| height + self.gap)
    }

    fn place(
        &self,
        specs: &[(ActionKind, f32)],
        rectangles: &mut [Rect],
        left: f32,
    ) -> Option<Rect> {
        let height = self.height?;
        let anchor = specs.iter().position(|(kind, _)| matches!(kind, ActionKind::Transition))?;
        let (_, row_y, _, row_height) = rectangles[anchor];
        for rectangle in rectangles.iter_mut().filter(|rectangle| rectangle.1 > row_y) {
            rectangle.1 += height + self.gap;
        }
        Some((left, row_y + row_height + self.gap, self.width, height))
    }
}

fn action_specs(panel: &BackPanel, max_width: f32) -> Vec<(ActionKind, f32)> {
    let mut specs = Vec::new();
    if panel.overview_available {
        let width = label_width(tr("card-back-overview"), 22.0)
            .max(label_width(tr("card-back-overview-set"), 42.0));
        specs.push((ActionKind::Overview, width.max(112.0)));
    }
    if panel.static_img {
        specs.push((ActionKind::Effects, action_width(tr("card-back-effects"))));
    }
    if let Some(transition) = &panel.transition {
        let width = CardTransition::STATES
            .iter()
            .chain([transition])
            .map(|state| {
                let label = state.label();
                action_width(&label).max(label_width(&label, ACTION_LABEL_PADDING))
            })
            .fold(0.0_f32, f32::max);
        specs.push((ActionKind::Transition, width));
    }
    if panel.prepare.is_some() {
        let width = CardPrepare::STATES
            .iter()
            .map(|state| {
                let label = state.label();
                let drawn = cached_line_width(label, ACTION_TEXT, UI_FONT) + ACTION_LABEL_PADDING;
                action_width(label).max(label_width(label, ACTION_LABEL_PADDING)).max(drawn)
            })
            .fold(0.0_f32, f32::max);
        specs.push((ActionKind::Prepare, width));
    }
    if panel.scene_properties {
        specs.push((ActionKind::SceneProperties, action_width(tr("card-back-scene-properties"))));
    }
    if panel.reset_thumbnail {
        specs.push((ActionKind::ResetThumbnail, action_width(tr("card-back-reset-thumbnail"))));
    }
    if panel.revealable {
        specs.push((ActionKind::Reveal, action_width(tr("card-back-reveal"))));
        if panel.static_img {
            specs.push((ActionKind::CopyImage, action_width(tr("card-back-copy-image"))));
        }
        specs.push((
            ActionKind::CopyPath,
            label_width(tr("card-back-copy-path"), ACTION_LABEL_PADDING),
        ));
    }
    specs.extend([
        (ActionKind::Playlist, action_width(tr("card-back-playlist"))),
        (ActionKind::Delete, action_width(panel.removal.label())),
    ]);
    for (_, width) in &mut specs {
        *width = width.min(max_width);
    }
    specs
}

impl BackLayout {
    pub fn px(&self, size: f32) -> f32 {
        size * self.scale
    }

    pub(super) fn lead(&self, left: f32, right: f32) -> f32 {
        if self.rtl { right } else { left }
    }

    pub(super) fn lead_edge(&self, rectangle: (f32, f32, f32, f32), inset: f32) -> f32 {
        if self.rtl { rectangle.0 + rectangle.2 - inset } else { rectangle.0 + inset }
    }

    pub(super) fn trail_edge(&self, rectangle: (f32, f32, f32, f32), inset: f32) -> f32 {
        if self.rtl { rectangle.0 + inset } else { rectangle.0 + rectangle.2 - inset }
    }

    pub(super) fn lead_align(&self) -> Alignment {
        start_for(self.rtl).into()
    }

    pub fn text_field(&self) -> Option<(Rect, f32)> {
        let (x, y, width, _) = self.actions.text?;
        let inset = self.px(TEXT_INSET);
        let field = (
            x + inset,
            y + self.px(TEXT_PAD + TEXT_LABEL_LINE),
            width - inset * 2.0,
            self.px(TEXT_VALUE_LINE),
        );
        Some((field, self.px(VALUE_TEXT)))
    }
}

pub fn back_layout(panel: &BackPanel) -> Arc<BackLayout> {
    panel.layout.clone().unwrap_or_else(|| Arc::new(back_layout_for(panel, rtl())))
}

pub fn fit_back(panel: &mut BackPanel, last: Option<&BackPanel>) {
    let kept = last
        .filter(|last| same_fit(panel, last))
        .and_then(|last| last.layout.clone())
        .filter(|layout| layout.rtl == rtl());
    panel.layout = Some(kept.unwrap_or_else(|| Arc::new(back_layout_for(panel, rtl()))));
}

fn same_fit(panel: &BackPanel, last: &BackPanel) -> bool {
    let BackPanel {
        cx,
        cy,
        hw,
        hh,
        skew,
        add_open,
        embedded,
        title,
        fields,
        tags,
        text,
        transition,
        prepare,
        overview_available,
        static_img,
        scene_properties,
        reset_thumbnail,
        revealable,
        removal,
        locale,
        edge_tilt: _,
        corners: _,
        progress: _,
        unfurled: _,
        layout: _,
        coordinated_flip: _,
        animate_flip_shader: _,
        animate_flip_back: _,
        kind_label: _,
        favourite: _,
        fav_fill: _,
        hidden: _,
        chip_pop: _,
        pop_idx: _,
        picture_behind: _,
    } = panel;
    let flags = [*embedded, *overview_available, *static_img, *scene_properties, *reset_thumbnail];
    [*cx, *cy, *hw, *hh, *skew, *add_open]
        == [last.cx, last.cy, last.hw, last.hh, last.skew, last.add_open]
        && flags
            == [
                last.embedded,
                last.overview_available,
                last.static_img,
                last.scene_properties,
                last.reset_thumbnail,
            ]
        && *revealable == last.revealable
        && (removal, locale, title, fields, tags, text, transition, prepare)
            == (
                &last.removal,
                &last.locale,
                &last.title,
                &last.fields,
                &last.tags,
                &last.text,
                &last.transition,
                &last.prepare,
            )
}

pub fn back_layout_for(panel: &BackPanel, rtl: bool) -> BackLayout {
    let layout =
        if panel.embedded { embedded_layout(panel) } else { fitted(panel, external_layout) };
    if rtl { mirrored(layout) } else { layout }
}

fn mirrored(layout: BackLayout) -> BackLayout {
    let (card_x, _, card_width, _) = layout.card;
    let flip = |x: f32, width: f32| card_x + mirror_x_for(true, x - card_x, width, card_width);
    remapped(layout, flip, |y| y, 1.0, true)
}

fn scaled(layout: BackLayout, scale: f32) -> BackLayout {
    let (left, top, _, _) = layout.card;
    let across = |x: f32, _: f32| left + (x - left) * scale;
    remapped(layout, across, |y| top + (y - top) * scale, scale, false)
}

fn remapped(
    layout: BackLayout,
    across: impl Fn(f32, f32) -> f32,
    down: impl Fn(f32) -> f32,
    scale: f32,
    mirror: bool,
) -> BackLayout {
    let rect = |area: Rect| (across(area.0, area.2), down(area.1), area.2 * scale, area.3 * scale);
    let rects = |areas: Vec<Rect>| areas.into_iter().map(rect).collect();
    let toggle = |spot: (f32, f32, f32)| (across(spot.0, 0.0), down(spot.1), spot.2 * scale);
    let span = |left: f32, right: f32| {
        let (left, right) = if mirror { (right, left) } else { (left, right) };
        (across(left, 0.0), across(right, 0.0))
    };
    let (content_left, content_right) = span(layout.content_left, layout.content_right);
    let (title_left, title_right) = span(layout.title_left, layout.title_right);
    let (action_left, action_right) = span(layout.action_left, layout.action_right);
    BackLayout {
        rtl: layout.rtl != mirror,
        card: rect(layout.card),
        masthead: rect(layout.masthead),
        sheet: rect(layout.sheet),
        action_deck: rect(layout.action_deck),
        content_left,
        content_right,
        title_left,
        title_right,
        action_left,
        action_right,
        kicker_cy: down(layout.kicker_cy),
        fav: toggle(layout.fav),
        hide: toggle(layout.hide),
        title_cy: down(layout.title_cy),
        title_size: layout.title_size * scale,
        title_lines: layout.title_lines,
        title_line_height: layout.title_line_height * scale,
        text_lines: layout.text_lines,
        overflow: layout.overflow * scale,
        scale: layout.scale * scale,
        facts: rects(layout.facts),
        facts_rule_y: down(layout.facts_rule_y),
        tags_label_cy: down(layout.tags_label_cy),
        tags: rects(layout.tags),
        tag_overflow: layout.tag_overflow.map(|chip| {
            let (left, top, width, height) = rect((chip.0, chip.1, chip.2, chip.3));
            (left, top, width, height, chip.4)
        }),
        add: rect(layout.add),
        actions_label_cy: down(layout.actions_label_cy),
        actions: layout.actions.map(rect),
    }
}

fn embedded_layout(panel: &BackPanel) -> BackLayout {
    let card_width = panel.hw * 2.0;
    let card_height = panel.hh * 2.0;
    if card_width >= 620.0 && card_height >= 320.0 {
        fitted(panel, embedded_wide_layout)
    } else {
        fitted(panel, embedded_stacked_layout)
    }
}

fn wide_facts(panel: &BackPanel, left: f32, y: f32, width: f32) -> Vec<Rect> {
    let count = fact_count(panel);
    let facts_height = 36.0;
    let fact_gap = 8.0;
    let fact_width = ((width - fact_gap * count.saturating_sub(1) as f32) / count as f32).max(24.0);
    (0..count)
        .map(|index| (left + index as f32 * (fact_width + fact_gap), y, fact_width, facts_height))
        .collect()
}

fn embedded_wide_layout(panel: &BackPanel, fit: Fit) -> BackLayout {
    let (card_left, card_top, card_width, card_height) = fit.card(panel);
    let card_bottom = card_top + card_height;
    let inset = (card_width.min(card_height) * 0.025).clamp(5.0, 12.0);
    let sheet_left = card_left + inset;
    let sheet_width = (card_width - inset * 2.0).max(80.0);
    let horizontal_pad = (sheet_width * 0.024).clamp(12.0, 22.0);
    let skew_guard = (panel.skew.abs() / fit.scale).min(sheet_width * WIDE.skew_share);
    let content_left = sheet_left + horizontal_pad + skew_guard;
    let content_right = sheet_left + sheet_width - horizontal_pad - skew_guard;
    let content_width = (content_right - content_left).max(180.0);
    let column_gap = (content_width * 0.035).clamp(16.0, 28.0);
    let split = content_left + content_width * 0.45;
    let tag_left = content_left;
    let tag_width_available = (split - column_gap * 0.5 - tag_left).max(80.0);
    let action_left = split + column_gap * 0.5;
    let action_width_available = (content_right - action_left).max(80.0);
    let Rows { height: row_height, gap } = if fit.rows(false) { TIGHT_ROWS } else { WIDE.rows };
    let row_step = row_height + gap;

    let title_left = content_left;
    let title_right = split - column_gap * 0.5;
    let title = fit.title(&panel.title, WIDE.title, card_width, title_right - title_left);
    let title_extra = title.extra();
    let tag_rows = fit.tags(rows_after_title(WIDE.tag_rows, title_extra, row_step));
    let tag_flow = tag_flow(panel, tag_width_available, gap, tag_rows);
    let specs = action_specs(panel, action_width_available);
    let action_widths: Vec<f32> = specs.iter().map(|(_, width)| *width).collect();
    let action_rows = wrap_indices(&action_widths, gap, action_width_available);

    let plate = TextRoom::new(panel, action_width_available, gap);
    let top_band = 50.0;
    let lower_label = 15.0;
    let lower_height = (tag_flow.rows.len() as f32 * row_step)
        .max(action_rows.len() as f32 * row_step + plate.extra())
        .max(row_step);
    let desired_sheet_height = top_band + title_extra + lower_label + lower_height + WIDE.sheet_pad;
    let sheet_height = desired_sheet_height.clamp(112.0, card_height - inset * 2.0);
    let sheet_top = card_bottom - inset - sheet_height;
    let masthead_height = 32.0;
    let room = card_height - inset * 2.0 - masthead_height;
    let masthead = (sheet_left, card_top + inset, sheet_width, masthead_height);
    let kicker_cy = masthead.1 + masthead_height * 0.5;
    let fav = (content_right - 1.0, kicker_cy, 18.0);

    let title_cy = sheet_top + 25.0;
    let facts_y = sheet_top + 7.0;
    let facts_left = split + column_gap * 0.5;
    let facts = wide_facts(panel, facts_left, facts_y, (content_right - facts_left).max(80.0));
    let facts_rule_y = sheet_top + top_band + title_extra;
    let tags_label_cy = facts_rule_y + lower_label * 0.5;
    let tags_y = facts_rule_y + lower_label;
    let (tags, tag_overflow, add, _) =
        place_tag_flow(&tag_flow, tag_left, gap, tags_y, row_height, row_step);
    let actions_label_cy = tags_label_cy;
    let actions_y = tags_y;
    let actions = action_rectangles(
        &plate,
        specs,
        &action_rows,
        &action_widths,
        action_left,
        actions_y,
        row_height,
        row_step,
    );

    BackLayout {
        rtl: false,
        card: (card_left, card_top, card_width, card_height),
        masthead,
        sheet: (sheet_left, sheet_top, sheet_width, sheet_height),
        action_deck: (sheet_left, sheet_top, sheet_width, sheet_height),
        content_left,
        content_right,
        title_left,
        title_right,
        action_left,
        action_right: content_right,
        kicker_cy,
        fav,
        hide: beside(fav, masthead.3),
        title_cy,
        title_size: title.size,
        title_lines: title.lines,
        title_line_height: title.line_height,
        text_lines: plate.lines,
        overflow: spilled(desired_sheet_height.max(sheet_height) - room, fact_spill(panel, &facts)),
        scale: 1.0,
        facts,
        facts_rule_y,
        tags_label_cy,
        tags,
        tag_overflow,
        add,
        actions_label_cy,
        actions,
    }
}

fn embedded_stacked_layout(panel: &BackPanel, fit: Fit) -> BackLayout {
    let (card_left, card_top, card_width, card_height) = fit.card(panel);
    let card_bottom = card_top + card_height;
    let inset = (card_width.min(card_height) * 0.025).clamp(5.0, 12.0);
    let sheet_left = card_left + inset;
    let sheet_width = (card_width - inset * 2.0).max(80.0);
    let horizontal_pad = (sheet_width * 0.032).clamp(11.0, 28.0);
    let content_left = sheet_left + horizontal_pad;
    let content_right = sheet_left + sheet_width - horizontal_pad;
    let content_width = (content_right - content_left).max(64.0);
    let compact = card_height < 360.0;
    let tight = fit.rows(compact);
    let Rows { height: row_height, gap } = if tight { TIGHT_ROWS } else { STACKED.rows };
    let row_step = row_height + gap;

    let title = fit.title(&panel.title, STACKED.title.pick(compact), content_width, content_width);
    let title_extra = title.extra();
    let max_tag_rows =
        fit.tags(rows_after_title(STACKED.tag_rows.pick(compact), title_extra, row_step));
    let tag_flow = tag_flow(panel, content_width, gap, max_tag_rows);
    let specs = action_specs(panel, content_width);
    let action_widths: Vec<f32> = specs.iter().map(|(_, width)| *width).collect();
    let action_rows = wrap_indices(&action_widths, gap, content_width);

    let plate = TextRoom::new(panel, content_width, gap);
    let top_pad = if compact { 11.0 } else { 14.0 };
    let title_height = if compact { 27.0 } else { 32.0 };
    let facts_height = STACKED.fact_height.pick(fit.facts(compact));
    let fact_gap = STACKED.fact_gap.pick(content_width < STACKED.narrow);
    let fact_cells = fact_grid(panel, fit, content_width, fact_gap, facts_height);
    let facts_block = fact_cells.last().map_or(0.0, |cell| cell.1 + cell.3);
    let label_gap = STACKED.label_gap.pick(tight);
    let block_gap = STACKED.block_gap.pick(tight);
    let bottom_pad = STACKED.bottom_pad.pick(tight);
    let desired_sheet_height = top_pad
        + title_height
        + title_extra
        + block_gap
        + facts_block
        + block_gap
        + label_gap
        + tag_flow.rows.len() as f32 * row_step
        + block_gap
        + label_gap
        + action_rows.len() as f32 * row_step
        + plate.extra()
        + bottom_pad;
    let sheet_height = desired_sheet_height.clamp(card_height * 0.40, card_height - inset * 2.0);
    let sheet_top = card_bottom - inset - sheet_height;
    let masthead_height = if compact { 29.0 } else { 34.0 };
    let room = card_height - inset * 2.0 - masthead_height;
    let masthead = (sheet_left, card_top + inset, sheet_width, masthead_height);
    let kicker_cy = masthead.1 + masthead_height * 0.5;
    let fav = (content_right - 1.0, kicker_cy, if compact { 17.0 } else { 19.0 });

    let title_cy = sheet_top + top_pad + title_height * 0.5;
    let facts_y = sheet_top + top_pad + title_height + title_extra + block_gap;
    let facts: Vec<Rect> = fact_cells
        .iter()
        .map(|cell| (content_left + cell.0, facts_y + cell.1, cell.2, cell.3))
        .collect();
    let facts_rule_y = facts_y + facts_block;
    let tags_label_cy = facts_rule_y + block_gap + label_gap * 0.5;
    let tags_y = tags_label_cy + label_gap * 0.5 + 3.0;
    let (tags, tag_overflow, add, tags_bottom) =
        place_tag_flow(&tag_flow, content_left, gap, tags_y, row_height, row_step);
    let actions_label_cy = tags_bottom + block_gap + label_gap * 0.5 - gap;
    let actions_y = actions_label_cy + label_gap * 0.5 + 3.0;
    let actions = action_rectangles(
        &plate,
        specs,
        &action_rows,
        &action_widths,
        content_left,
        actions_y,
        row_height,
        row_step,
    );

    BackLayout {
        rtl: false,
        card: (card_left, card_top, card_width, card_height),
        masthead,
        sheet: (sheet_left, sheet_top, sheet_width, sheet_height),
        action_deck: (sheet_left, sheet_top, sheet_width, sheet_height),
        content_left,
        content_right,
        title_left: content_left,
        title_right: content_right,
        action_left: content_left,
        action_right: content_right,
        kicker_cy,
        fav,
        hide: beside(fav, masthead.3),
        title_cy,
        title_size: title.size,
        title_lines: title.lines,
        title_line_height: title.line_height,
        text_lines: plate.lines,
        overflow: spilled(desired_sheet_height.max(sheet_height) - room, fact_spill(panel, &facts)),
        scale: 1.0,
        facts,
        facts_rule_y,
        tags_label_cy,
        tags,
        tag_overflow,
        add,
        actions_label_cy,
        actions,
    }
}

fn external_layout(panel: &BackPanel, fit: Fit) -> BackLayout {
    let (card_left, card_top, card_width, card_height) = fit.card(panel);
    let masthead_height = (card_height * 0.052).clamp(42.0, 56.0);
    let rail_width = (card_width * 0.245).clamp(292.0, 410.0).min(card_width * 0.42);
    let sheet = (card_left, card_top + masthead_height, rail_width, card_height - masthead_height);
    let pad = (rail_width * 0.065).clamp(18.0, 28.0);
    let content_left = sheet.0 + pad;
    let content_right = sheet.0 + sheet.2 - pad;
    let content_width = (content_right - content_left).max(80.0);
    let masthead = (card_left, card_top, rail_width, masthead_height);
    let kicker_cy = card_top + masthead_height * 0.5;
    let fav = (content_right - 12.0, kicker_cy, 19.0);

    let compact = card_height < 460.0;
    let title_height = if compact { 38.0 } else { 44.0 };
    let title_left = content_left;
    let title_right = content_right;
    let title_cy = sheet.1 + if compact { 18.0 } else { 22.0 } + title_height * 0.5;
    let title = fit.title(
        &panel.title,
        EXTERNAL.title.pick(compact),
        content_width,
        title_right - title_left,
    );

    let facts_y = title_cy + title_height * 0.5 + title.extra() + EXTERNAL.facts_drop.pick(compact);
    let compact_facts = fit.facts(compact);
    let facts_height = EXTERNAL.fact_height.pick(compact_facts);
    let facts: Vec<_> = if compact_facts {
        let fact_gap = 6.0;
        let fact_width = ((content_width - fact_gap) * 0.5).max(24.0);
        (0..fact_count(panel))
            .map(|index| {
                let column = index % 2;
                let row = index / 2;
                (
                    content_left + column as f32 * (fact_width + fact_gap),
                    facts_y + row as f32 * facts_height,
                    fact_width,
                    facts_height,
                )
            })
            .collect()
    } else {
        (0..fact_count(panel))
            .map(|index| {
                (content_left, facts_y + index as f32 * facts_height, content_width, facts_height)
            })
            .collect()
    };
    let facts_rule_y = facts.last().map_or(facts_y, |fact| fact.1 + fact.3);

    let tight = fit.rows(compact);
    let Rows { height: row_height, gap } = if tight { TIGHT_ROWS } else { EXTERNAL.rows };
    let row_step = row_height + gap;
    let action_left = content_left;
    let action_right = content_right;
    let specs = action_specs(panel, content_width);
    let action_widths: Vec<f32> = specs.iter().map(|(_, width)| *width).collect();
    let action_rows = wrap_indices(&action_widths, gap, content_width);
    let bottom_pad = EXTERNAL.bottom_pad.pick(tight);
    let action_label_height = EXTERNAL.action_label.pick(tight);
    let plate = TextRoom::new(panel, content_width, gap);
    let deck_height = bottom_pad
        + action_label_height
        + action_rows.len().max(1) as f32 * row_step
        + plate.extra();
    let action_deck = (sheet.0, card_top + card_height - deck_height, sheet.2, deck_height);
    let actions_label_cy = action_deck.1 + action_label_height * 0.5;
    let actions = action_rectangles(
        &plate,
        specs,
        &action_rows,
        &action_widths,
        action_left,
        action_deck.1 + action_label_height,
        row_height,
        row_step,
    );

    let tags_label_cy = facts_rule_y + if compact { 15.0 } else { 19.0 };
    let tags_y = tags_label_cy + if compact { 11.0 } else { 14.0 };
    let tag_bottom = action_deck.1 - gap;
    let max_tag_rows = (((tag_bottom - tags_y - row_height).max(0.0) / row_step).floor() as usize)
        .saturating_add(1)
        .max(1);
    let tag_flow = tag_flow(panel, content_width, gap, max_tag_rows);
    let (tags, tag_overflow, add, tags_end) =
        place_tag_flow(&tag_flow, content_left, gap, tags_y, row_height, row_step);

    BackLayout {
        rtl: false,
        card: (card_left, card_top, card_width, card_height),
        masthead,
        sheet,
        action_deck,
        content_left,
        content_right,
        title_left,
        title_right,
        action_left,
        action_right,
        kicker_cy,
        fav,
        hide: beside(fav, masthead.3),
        title_cy,
        title_size: title.size,
        title_lines: title.lines,
        title_line_height: title.line_height,
        text_lines: plate.lines,
        overflow: spilled(tags_end - action_deck.1, fact_spill(panel, &facts)),
        scale: 1.0,
        facts,
        facts_rule_y,
        tags_label_cy,
        tags,
        tag_overflow,
        add,
        actions_label_cy,
        actions,
    }
}

type Rect = (f32, f32, f32, f32);

#[derive(Debug, Clone, Copy, Default)]
pub struct ActionRects {
    pub playlist: Rect,
    pub transition: Option<Rect>,
    pub prepare: Option<Rect>,
    pub scene_properties: Option<Rect>,
    pub reset_thumbnail: Option<Rect>,
    pub reveal: Option<Rect>,
    pub copy_image: Option<Rect>,
    pub copy_path: Option<Rect>,
    pub effects: Option<Rect>,
    pub overview: Option<Rect>,
    pub delete: Rect,
    pub text: Option<Rect>,
}

impl ActionRects {
    fn map(self, place: impl Fn(Rect) -> Rect) -> Self {
        Self {
            playlist: place(self.playlist),
            transition: self.transition.map(&place),
            prepare: self.prepare.map(&place),
            scene_properties: self.scene_properties.map(&place),
            reset_thumbnail: self.reset_thumbnail.map(&place),
            reveal: self.reveal.map(&place),
            copy_image: self.copy_image.map(&place),
            copy_path: self.copy_path.map(&place),
            effects: self.effects.map(&place),
            overview: self.overview.map(&place),
            delete: place(self.delete),
            text: self.text.map(&place),
        }
    }
}

fn assign_actions(
    specs: Vec<(ActionKind, f32)>,
    rectangles: Vec<(f32, f32, f32, f32)>,
) -> ActionRects {
    let mut rects = ActionRects::default();
    for ((kind, _), rectangle) in specs.into_iter().zip(rectangles) {
        match kind {
            ActionKind::Playlist => rects.playlist = rectangle,
            ActionKind::Transition => rects.transition = Some(rectangle),
            ActionKind::Prepare => rects.prepare = Some(rectangle),
            ActionKind::Effects => rects.effects = Some(rectangle),
            ActionKind::SceneProperties => rects.scene_properties = Some(rectangle),
            ActionKind::ResetThumbnail => rects.reset_thumbnail = Some(rectangle),
            ActionKind::Reveal => rects.reveal = Some(rectangle),
            ActionKind::CopyImage => rects.copy_image = Some(rectangle),
            ActionKind::CopyPath => rects.copy_path = Some(rectangle),
            ActionKind::Overview => rects.overview = Some(rectangle),
            ActionKind::Delete => rects.delete = rectangle,
        }
    }
    rects
}

fn fact_count(panel: &BackPanel) -> usize {
    panel.fields.len().max(1)
}

fn action_rectangles(
    room: &TextRoom,
    specs: Vec<(ActionKind, f32)>,
    rows: &[Vec<usize>],
    widths: &[f32],
    left: f32,
    y: f32,
    height: f32,
    step: f32,
) -> ActionRects {
    let mut rectangles = vec![(0.0, 0.0, 0.0, 0.0); specs.len()];
    place_rows(rows, widths, &mut rectangles, left, room.gap, y, height, step);
    let text = room.place(&specs, &mut rectangles, left);
    ActionRects { text, ..assign_actions(specs, rectangles) }
}

fn wrap_indices(widths: &[f32], gap: f32, max_width: f32) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut row_width = 0.0;
    for (index, &width) in widths.iter().enumerate() {
        let projected =
            if rows.last().is_none_or(Vec::is_empty) { width } else { row_width + gap + width };
        if rows.last().is_some_and(|row| !row.is_empty()) && projected > max_width {
            rows.push(vec![index]);
            row_width = width;
        } else {
            rows.last_mut().expect("initial row").push(index);
            row_width = projected;
        }
    }
    rows
}

fn place_rows(
    rows: &[Vec<usize>],
    widths: &[f32],
    output: &mut [(f32, f32, f32, f32)],
    left: f32,
    gap: f32,
    y0: f32,
    height: f32,
    step: f32,
) -> f32 {
    let mut y = y0;
    for indices in rows {
        let mut x = left;
        for &index in indices {
            output[index] = (x, y, widths[index], height);
            x += widths[index] + gap;
        }
        y += step;
    }
    y
}
