use iced::alignment::Vertical;
use iced::widget::canvas::{Frame, Path, Stroke};
use iced::widget::text::LineHeight;
use iced::{Alignment, Color, Pixels, Point, Size};

use crate::frontend::scene::{BackPanel, CardPrepare, CardText, CardTransition};
use crate::frontend::theme::Palette;
use crate::frontend::ui::{UI_FONT, mid_text, with_alpha};
use crate::i18n::{capitals, tr};

use super::geometry::BackGeometry;
use super::layout::{
    ACTION_TEXT, BackLayout, LABEL_TEXT, TEXT_INSET, TEXT_LABEL_LINE, TEXT_PAD, TEXT_VALUE_LINE,
    back_rise,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ActionStyle {
    Primary,
    Selected,
    Secondary,
    Disabled,
}

const REVEAL_STAGGER: f32 = 3.72;
const TRANSITION_STAGGER: f32 = 3.6;
const PREPARE_STAGGER: f32 = 3.62;
const COPY_STAGGER: f32 = 3.74;
const COPY_LABELS: [&str; 2] = ["card-back-copy-image", "card-back-copy-path"];
const TEXT_STAGGER: f32 = 3.61;
const TEXT_VISIBLE_ALPHA: f32 = 0.01;
const TEXT_FILL: [f32; 2] = [0.36, 0.74];
const TEXT_EDGE: [f32; 2] = [0.46, 0.9];
const TEXT_LABEL_ALPHA: f32 = 0.72;
const TEXT_VALUE_ALPHA: [f32; 2] = [0.42, 0.9];
const RULE_GAP: f32 = 74.0;
const CHECK: [(f32, f32); 3] = [(10.0, 0.0), (13.0, 3.0), (19.0, -4.0)];
const CHECK_STROKE: f32 = 1.8;
const CHECK_SHIFT: f32 = 7.0;
const UNDERLINE: f32 = 2.0;

#[expect(clippy::too_many_lines, reason = "card back action composition")]
pub(super) fn draw_actions(
    frame: &mut Frame,
    palette: &Palette,
    panel: &BackPanel,
    layout: &BackLayout,
    progress: f32,
    fade: f32,
    overview_set: bool,
) {
    let geometry = BackGeometry::new(panel, layout);
    let (label_amount, label_delta_y) = back_rise(progress, 3.0);
    geometry.fill_text(
        frame,
        mid_text(
            tr("card-back-actions-label").to_string(),
            Point::new(
                layout.lead(layout.action_left, layout.action_right),
                layout.actions_label_cy + label_delta_y,
            ),
            with_alpha(palette.surface_text, 0.52 * fade * label_amount),
            geometry.px(LABEL_TEXT),
            UI_FONT,
            layout.lead_align(),
        ),
    );
    let (rule_from, rule_to) =
        actions_rule(layout.rtl, layout.action_left, layout.action_right, layout.scale);
    frame.stroke(
        &geometry.line(
            Point::new(rule_from, layout.actions_label_cy),
            Point::new(rule_to, layout.actions_label_cy),
        ),
        Stroke::default()
            .with_color(with_alpha(palette.outline, 0.25 * fade * label_amount))
            .with_width(1.0),
    );

    if let Some(overview) = layout.actions.overview {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            overview,
            if overview_set { tr("card-back-overview-set") } else { tr("card-back-overview") },
            palette.primary,
            if overview_set { ActionStyle::Selected } else { ActionStyle::Primary },
            3.35,
        );
    }
    if let Some(effects) = layout.actions.effects {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            effects,
            tr("card-back-effects"),
            palette.primary,
            ActionStyle::Secondary,
            3.55,
        );
    }
    if let (Some(rectangle), Some(transition)) = (layout.actions.transition, &panel.transition) {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            rectangle,
            &transition.label(),
            palette.primary,
            transition_style(transition),
            TRANSITION_STAGGER,
        );
    }
    if let (Some(rectangle), Some(prepare)) = (layout.actions.prepare, panel.prepare) {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            rectangle,
            prepare.label(),
            palette.primary,
            prepare_style(prepare),
            PREPARE_STAGGER,
        );
    }
    if let Some(scene_properties) = layout.actions.scene_properties {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            scene_properties,
            tr("card-back-scene-properties"),
            palette.primary,
            ActionStyle::Secondary,
            3.65,
        );
    }
    if let Some(reset) = layout.actions.reset_thumbnail {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            reset,
            tr("card-back-reset-thumbnail"),
            palette.primary,
            ActionStyle::Secondary,
            3.7,
        );
    }
    if let Some(reveal) = layout.actions.reveal {
        draw_action(
            frame,
            palette,
            geometry,
            progress,
            fade,
            reveal,
            tr("card-back-reveal"),
            palette.primary,
            ActionStyle::Secondary,
            REVEAL_STAGGER,
        );
    }
    for (rectangle, label) in
        [(layout.actions.copy_image, COPY_LABELS[0]), (layout.actions.copy_path, COPY_LABELS[1])]
    {
        if let Some(rectangle) = rectangle {
            draw_action(
                frame,
                palette,
                geometry,
                progress,
                fade,
                rectangle,
                tr(label),
                palette.primary,
                ActionStyle::Secondary,
                COPY_STAGGER,
            );
        }
    }
    draw_action(
        frame,
        palette,
        geometry,
        progress,
        fade,
        layout.actions.playlist,
        tr("card-back-playlist"),
        palette.primary,
        ActionStyle::Secondary,
        3.75,
    );
    draw_action(
        frame,
        palette,
        geometry,
        progress,
        fade,
        layout.actions.delete,
        panel.removal.label(),
        palette.destructive(),
        if panel.removal.enabled() { ActionStyle::Secondary } else { ActionStyle::Disabled },
        3.95,
    );
}

pub(super) fn draw_text(
    frame: &mut Frame,
    palette: &Palette,
    panel: &BackPanel,
    layout: &BackLayout,
    progress: f32,
    fade: f32,
) {
    let (Some(rectangle), Some((field, size)), Some(text)) =
        (layout.actions.text, layout.text_field(), &panel.text)
    else {
        return;
    };
    let (amount, delta_y) = back_rise(progress, TEXT_STAGGER);
    let alpha = fade * amount;
    if alpha <= TEXT_VISIBLE_ALPHA {
        return;
    }
    let geometry = BackGeometry::new(panel, layout);
    let (x, y, width, height) = (rectangle.0, rectangle.1 + delta_y, rectangle.2, rectangle.3);
    let editing = usize::from(text.editing);
    let plate = geometry.path(&Path::rectangle(Point::new(x, y), Size::new(width, height)));
    frame.fill(&plate, with_alpha(palette.background, TEXT_FILL[editing] * alpha));
    frame.stroke(
        &plate,
        Stroke::default()
            .with_color(with_alpha(palette.primary, TEXT_EDGE[editing] * alpha))
            .with_width(1.0),
    );
    let lead = layout.lead_edge((x, y, width, height), geometry.px(TEXT_INSET));
    geometry.fill_text(
        frame,
        mid_text(
            capitals(CardText::label()),
            Point::new(lead, y + geometry.px(TEXT_PAD + TEXT_LABEL_LINE * 0.5)),
            with_alpha(palette.primary, TEXT_LABEL_ALPHA * alpha),
            geometry.px(LABEL_TEXT),
            UI_FONT,
            layout.lead_align(),
        ),
    );
    if text.editing {
        return;
    }
    let saved = usize::from(text.saved.is_some());
    let line_height = geometry.px(TEXT_VALUE_LINE);
    for (row, line) in layout.text_lines.iter().enumerate() {
        let mut value = mid_text(
            line.as_str(),
            Point::new(layout.lead_edge(field, 0.0), field.1 + delta_y + row as f32 * line_height),
            with_alpha(palette.surface_text, TEXT_VALUE_ALPHA[saved] * alpha),
            size,
            UI_FONT,
            layout.lead_align(),
        );
        value.align_y = Vertical::Top;
        value.line_height = LineHeight::Absolute(Pixels(line_height));
        geometry.fill_text(frame, value);
    }
}

pub(super) fn actions_rule(rtl: bool, left: f32, right: f32, scale: f32) -> (f32, f32) {
    let gap = RULE_GAP * scale;
    if rtl { (left, right - gap) } else { (left + gap, right) }
}

pub(super) fn transition_style(transition: &CardTransition) -> ActionStyle {
    match transition {
        CardTransition::Default => ActionStyle::Secondary,
        CardTransition::Pinned(_) => ActionStyle::Selected,
        CardTransition::Checking | CardTransition::Preparing | CardTransition::Paused => {
            ActionStyle::Disabled
        }
    }
}

pub(super) fn prepare_style(prepare: CardPrepare) -> ActionStyle {
    match prepare {
        CardPrepare::Unprepared | CardPrepare::Drawing | CardPrepare::SubjectFirst => {
            ActionStyle::Secondary
        }
        CardPrepare::Prepared | CardPrepare::DrawingOnly | CardPrepare::SubjectFirstOnly => {
            ActionStyle::Selected
        }
        CardPrepare::Checking | CardPrepare::Preparing | CardPrepare::Paused => {
            ActionStyle::Disabled
        }
    }
}

fn draw_action(
    frame: &mut Frame,
    palette: &Palette,
    geometry: BackGeometry,
    progress: f32,
    fade: f32,
    rectangle: (f32, f32, f32, f32),
    label: &str,
    accent: Color,
    style: ActionStyle,
    slot: f32,
) {
    let (amount, delta_y) = back_rise(progress, slot);
    let alpha = fade
        * amount
        * if style == ActionStyle::Disabled {
            crate::frontend::components::DISABLED_ALPHA
        } else {
            1.0
        };
    if alpha <= 0.01 {
        return;
    }
    let rtl = geometry.rtl();
    let (x, y, width, height) = (rectangle.0, rectangle.1 + delta_y, rectangle.2, rectangle.3);
    let lead = |inset: f32| if rtl { x + width - inset } else { x + inset };
    let control = geometry.path(&Path::rectangle(Point::new(x, y), Size::new(width, height)));
    frame.fill(&control, with_alpha(palette.background, 0.58 * alpha));
    let primary = style == ActionStyle::Primary;
    let selected = style == ActionStyle::Selected;
    let shift = if selected { geometry.px(CHECK_SHIFT) } else { 0.0 };
    if selected {
        frame.fill(&control, with_alpha(accent, 0.16 * alpha));
        let [first, rest @ ..] = CHECK
            .map(|(dx, dy)| Point::new(lead(geometry.px(dx)), y + height * 0.5 + geometry.px(dy)));
        let check = geometry.path(&Path::new(|builder| {
            builder.move_to(first);
            for point in rest {
                builder.line_to(point);
            }
        }));
        frame.stroke(
            &check,
            Stroke::default()
                .with_color(with_alpha(accent, alpha))
                .with_width(geometry.px(CHECK_STROKE)),
        );
    } else if primary {
        let slant = height * 0.72;
        let sweep = amount.mul_add(width + slant * 2.0, -slant);
        let top = (sweep - slant).clamp(0.0, width);
        let bottom = (sweep + slant).clamp(0.0, width);
        let wipe = geometry.path(&Path::new(|builder| {
            builder.move_to(Point::new(lead(0.0), y));
            builder.line_to(Point::new(lead(top), y));
            builder.line_to(Point::new(lead(bottom), y + height));
            builder.line_to(Point::new(lead(0.0), y + height));
            builder.close();
        }));
        frame.fill(&wipe, with_alpha(accent, 0.94 * fade));
    } else if style != ActionStyle::Disabled {
        let underline = geometry.path(&Path::rectangle(
            Point::new(
                if rtl { x + width - width * amount } else { x },
                y + height - geometry.px(UNDERLINE),
            ),
            Size::new(width * amount, geometry.px(UNDERLINE)),
        ));
        frame.fill(&underline, with_alpha(accent, 0.72 * fade));
    }
    frame.stroke(
        &control,
        Stroke::default()
            .with_color(with_alpha(accent, if primary { 0.92 } else { 0.42 } * alpha))
            .with_width(1.0),
    );
    geometry.fill_text(
        frame,
        mid_text(
            label.to_string(),
            Point::new(x + width * 0.5 + if rtl { -shift } else { shift }, y + height * 0.5),
            with_alpha(if primary { palette.primary_text } else { palette.surface_text }, alpha),
            geometry.px(ACTION_TEXT),
            UI_FONT,
            Alignment::Center,
        ),
    );
}
