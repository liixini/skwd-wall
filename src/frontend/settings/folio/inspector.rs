#[cfg(test)]
mod tests;

use std::collections::HashMap;

use iced::widget::{Space, column, container};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::app::Message;
use crate::frontend::animation::MotionProfile;
use crate::frontend::theme::Palette;
use crate::frontend::ui::calm::{self, PLAIN_LEADING, Piece, Popover, SentenceSpec, Side, Token};
use crate::frontend::ui::icon::REVERT;
use crate::frontend::ui::probe::tagged;
use crate::frontend::ui::{Flow, TWISTY_OPEN, UI_FONT, cached_line_width, legible_type_scale, row};
use crate::i18n::{capitals, tr, tr_args};

use super::super::bar::{BAND_FROM, BAND_TO};
use super::super::control_id::{self, WHEEL_INSTANCE};
use super::super::places::{LIST_KEY, listed};
use super::super::studio::{Card, Face as CardFace, Setting, Shape};
use super::super::{ActionId, Control, SettingsMsg};
use super::sections::{CalmCtx, Paint, TokenSide, popover, token_key, token_pieces, wheel_panel};
use super::workbench::FocusCtx;
use crate::frontend::ui::studio_kit::{
    Choice, Face, Framed, KIT, LEADING, Plate, Segments, TYPE, Tones, chip, even_fits, framed, gem,
    hairline, plate, segments, small, switch, words,
};

const RESTORE: &str = "studio-was";
const FOLDED: &str = "studio-folded";
const ADD_BAND: &str = "studio-add-band";
const ON: &str = "settings-toggle-on";
const OFF: &str = "settings-toggle-off";
const FEWEST_SEGMENTS: usize = 2;
const MOST_SEGMENTS: usize = 4;

pub(crate) struct RowSpec {
    pad: f32,
    gap: f32,
    stack: f32,
    value_pad: [f32; 2],
    value_min: f32,
    stepper_min: f32,
    stepper_gap: f32,
    menu_pad: [f32; 4],
    menu_gap: f32,
    arrow: f32,
    text_min: f32,
    text_pad: [f32; 2],
    colour_pad: [f32; 4],
    swatch: f32,
    desc_drop: f32,
    desc_lift: f32,
    overflow: f32,
    head_pad: [f32; 2],
    note_pad: [f32; 2],
    fold_top: f32,
    fold_pad: [f32; 2],
    fold_drop: f32,
    place: f32,
    place_pad: f32,
    place_gap: f32,
    plate_pad: [f32; 2],
    plate_gap: f32,
    picks: [f32; 3],
    picks_pad: [f32; 2],
    chips_pad: f32,
    chips_gap: f32,
    reason: f32,
    found_pad: f32,
    gated_pad: f32,
    slider: f32,
    knob: f32,
    fill: f32,
    slack: f32,
    revert: f32,
    revert_gap: f32,
}

pub(crate) const ROW: RowSpec = RowSpec {
    pad: 7.0,
    gap: 10.0,
    stack: 6.0,
    value_pad: [2.0, 7.0],
    value_min: 50.0,
    stepper_min: 58.0,
    stepper_gap: 3.0,
    menu_pad: [4.0, 8.0, 4.0, 10.0],
    menu_gap: 8.0,
    arrow: 9.0,
    text_min: 96.0,
    text_pad: [4.0, 9.0],
    colour_pad: [4.0, 9.0, 4.0, 5.0],
    swatch: 16.0,
    desc_drop: 5.0,
    desc_lift: 3.0,
    overflow: 1.0,
    head_pad: [10.0, 2.0],
    note_pad: [6.0, 2.0],
    fold_top: 8.0,
    fold_pad: [9.0, 2.0],
    fold_drop: 4.0,
    place: 16.0,
    place_pad: 4.0,
    place_gap: 8.0,
    plate_pad: [7.0, 6.0],
    plate_gap: 6.0,
    picks: [6.0, 10.0, 4.0],
    picks_pad: [5.0, 9.0],
    chips_pad: 8.0,
    chips_gap: 7.0,
    reason: 150.0,
    found_pad: 8.0,
    gated_pad: 6.0,
    slider: 13.0,
    knob: 4.5,
    fill: 3.0,
    slack: 4.0,
    revert: 10.0,
    revert_gap: 3.0,
};

#[derive(Clone, Copy)]
pub struct Ink<'a> {
    pub values: &'a HashMap<String, String>,
    pub focus: FocusCtx<'a>,
    pub calm: CalmCtx,
    pub scale: f32,
    pub palette: &'a Palette,
    pub motion: MotionProfile,
    pub width: f32,
    pub restore: fn(String) -> Message,
}

impl<'a> Ink<'a> {
    fn paint(self) -> Paint<'a> {
        Paint {
            values: self.values,
            focus: self.focus,
            calm: self.calm,
            scale: self.scale,
            palette: self.palette,
            motion: self.motion,
            body: self.width,
            dim: false,
            reading: f32::INFINITY,
            owner: 0,
            undivided: true,
            trim: super::super::Trim::None,
            compact_headers: false,
            paged: false,
            portrait: false,
        }
    }

    fn tones(&self) -> Tones {
        Tones::of(self.palette)
    }

    fn px(&self, value: f32) -> f32 {
        value * self.scale
    }

    fn type_px(&self, size: f32) -> f32 {
        size * legible_type_scale(self.scale)
    }
}

fn title(text: String, color: Color, ink: Ink<'_>) -> Element<'_, Message> {
    container(words(text, TYPE.row, LEADING.row, ink.scale, color)).width(Length::Fill).into()
}

fn line<'a>(
    name: Element<'a, Message>,
    controls: Vec<Element<'a, Message>>,
    back: Option<Element<'a, Message>>,
    ink: Ink<'a>,
) -> Element<'a, Message> {
    let mut line = row![name].spacing(ink.px(ROW.gap)).align_y(Alignment::Center);
    for control in controls {
        line = line.push(control);
    }
    let mut body = column![line];
    if let Some(back) = back {
        body = body
            .push(container(back).align_x(iced::alignment::Horizontal::Right).width(Length::Fill));
    }
    container(body).padding([ink.px(ROW.pad), 0.0]).width(Length::Fill).into()
}

fn stacked<'a>(
    top: Element<'a, Message>,
    under: Element<'a, Message>,
    ink: Ink<'a>,
) -> Element<'a, Message> {
    container(column![top, under].spacing(ink.px(ROW.stack)))
        .padding([ink.px(ROW.pad), 0.0])
        .width(Length::Fill)
        .into()
}

fn quiet(text: String, size: f32, ink: Ink<'_>) -> Element<'_, Message> {
    let tones = ink.tones();
    calm::worded(text, size, ink.scale, tones.dim, PLAIN_LEADING)
}

fn described(text: String, ink: Ink<'_>) -> Element<'_, Message> {
    container(quiet(text, TYPE.small, ink))
        .padding(Padding { bottom: ink.px(ROW.desc_drop), ..Padding::ZERO })
        .width(Length::Fill)
        .into()
}

fn restore<'a>(setting: &Setting, ink: Ink<'a>) -> Option<Element<'a, Message>> {
    let was = setting.was.as_ref()?;
    let path = setting.row.control.path()?.to_owned();
    let tones = ink.tones();
    let note = words(
        tr_args!(RESTORE, value => was.as_str()),
        TYPE.small,
        LEADING.normal,
        ink.scale,
        tones.changed,
    );
    let mark = crate::frontend::ui::icon::icon(REVERT, ink.px(ROW.revert), tones.changed);
    let content = row![note, mark].spacing(ink.px(ROW.revert_gap)).align_y(Alignment::Center);
    Some(framed(Framed {
        content: content.into(),
        face: Face::bare(tones.changed),
        hover: tones.changed,
        padding: Padding::ZERO,
        width: Length::Shrink,
        message: Some((ink.restore)(path)),
        scale: ink.scale,
    }))
}

struct Valued<'a> {
    pieces: Vec<Piece<'a, Message>>,
    popover: Option<Popover<'a, Message>>,
    shown: String,
    min: f32,
    padding: [f32; 4],
    press: Option<Message>,
    lead: Option<Element<'a, Message>>,
    changed: bool,
    flush: bool,
}

fn valued<'a>(spec: Valued<'a>, ink: Ink<'a>) -> Element<'a, Message> {
    let Valued { pieces, popover, shown, min, padding, press, lead, changed, flush } = spec;
    let tones = ink.tones();
    let mut palette = *ink.palette;
    if changed {
        palette.primary = tones.changed;
    }
    let words = calm::sentence(SentenceSpec {
        pieces,
        size: TYPE.row,
        leading: LEADING.normal,
        scale: ink.scale,
        palette,
        plane: tones.field,
        focused: None,
        ring: false,
        popover,
        centred: false,
    });
    let [top, right, bottom, left] = padding.map(|px| ink.px(px));
    let lead_room = lead.as_ref().map_or(0.0, |_| ink.px(ROW.swatch + ROW.menu_gap));
    let natural = cached_line_width(&shown, ink.type_px(TYPE.row), UI_FONT)
        + lead_room
        + left
        + right
        + ink.px(ROW.slack + 2.0 * KIT.edge);
    let content: Element<'a, Message> = match lead {
        Some(lead) => {
            row![lead, words].spacing(ink.px(ROW.menu_gap)).align_y(Alignment::Center).into()
        }
        None if flush => {
            container(words).align_x(iced::alignment::Horizontal::Right).width(Length::Fill).into()
        }
        None => words,
    };
    let tall = Length::Fixed(ink.type_px(TYPE.row) * LEADING.normal);
    framed(Framed {
        content: container(content).height(tall).center_y(tall).into(),
        face: Face::field(&tones),
        hover: tones.accent,
        padding: Padding { top, right, bottom, left },
        width: Length::Fixed(natural.max(ink.px(min))),
        message: press,
        scale: ink.scale,
    })
}

fn number_box<'a>(setting: &Setting, min: f32, ink: Ink<'a>) -> Option<Element<'a, Message>> {
    let Control::Number { key, unit, .. } = &setting.row.control else { return None };
    let menu = setting.shape == Shape::Menu;
    let paint = ink.paint();
    let raw = ink.values.get(key).map_or("", String::as_str);
    let value = super::number_editor::number_caption(key, raw, "");
    let mut pieces: Vec<Piece<'a, Message>> =
        token_pieces(&setting.row.control, TokenSide::Body, Some(&value), paint)
            .into_iter()
            .map(Piece::bare)
            .collect();
    let mut shown = value.clone();
    if !unit.is_empty() && value != tr("settings-transitions-rate-auto") {
        let unit = format!(" {unit}");
        shown.push_str(&unit);
        pieces.push(Piece::inked(unit, ink.type_px(TYPE.row), ink.tones().dim));
    }
    if menu {
        let arrow = format!(" {TWISTY_OPEN}");
        shown.push_str(&arrow);
        pieces.push(Piece::inked(arrow, ink.type_px(ROW.arrow), ink.tones().dim));
    }
    let identity = token_key(key, 0, TokenSide::Body);
    let [vertical, horizontal] = ROW.value_pad;
    let padding = if menu { ROW.menu_pad } else { [vertical, horizontal, vertical, horizontal] };
    Some(valued(
        Valued {
            pieces,
            popover: popover(&setting.row, TokenSide::Body, ink.tones().field, paint),
            shown,
            min,
            padding,
            press: Some(Message::Settings(SettingsMsg::EditToken(identity, key.clone()))),
            lead: None,
            changed: setting.was.is_some(),
            flush: !menu,
        },
        ink,
    ))
}

fn bounded(path: &str) -> Option<(f64, f64, f64)> {
    let (min, max, step) = super::number_editor::scrub_bounds(path);
    (min.is_finite() && max.is_finite() && max > min).then_some((min, max, step))
}

fn slider<'a>(setting: &Setting, ink: Ink<'a>) -> Option<Element<'a, Message>> {
    let Control::Number { key, path, .. } = &setting.row.control else { return None };
    let (min, max, step) = bounded(path)?;
    let raw = ink.values.get(key).map_or("", String::as_str);
    let value = raw.trim().parse::<f64>().unwrap_or(min);
    let tones = ink.tones();
    let tone = if setting.was.is_some() { tones.changed } else { tones.accent };
    let look = crate::frontend::ui::SliderLook {
        track: tones.edge,
        fill: tone,
        knob: tone,
        knob_fill: tone,
        metrics: crate::frontend::ui::SliderMetrics {
            track: KIT.edge * ink.scale,
            fill: ink.px(ROW.fill),
            radius: ink.px(ROW.knob) * std::f32::consts::SQRT_2,
            inset: ink.px(ROW.knob) * std::f32::consts::SQRT_2,
            bleed: ink.px(ROW.knob) * std::f32::consts::SQRT_2,
            height: ink.px(ROW.slider),
        },
    };
    let input = key.clone();
    let previous = raw.to_owned();
    let change = move |next: f64| {
        let text =
            super::number_editor::number_step_text(next, step, Some(&previous)).unwrap_or_default();
        Message::Settings(SettingsMsg::Input(input.clone(), text))
    };
    let slider = crate::frontend::ui::folio_slider(
        min,
        max,
        value,
        step,
        change,
        Message::Settings(SettingsMsg::Commit),
        look,
    );
    let tagged = match control_id::tag(&setting.row.control) {
        Some(tag) => tagged(slider, &tag.instance(SLIDER_INSTANCE)),
        None => slider,
    };
    Some(tagged)
}

const SLIDER_INSTANCE: &str = "slider";

fn number<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let Control::Number { key, path, .. } = &setting.row.control else { return Vec::new() };
    let tones = ink.tones();
    let name = || title(setting.row.title.clone(), tones.text, ink);
    if setting.shape == Shape::Menu {
        let boxed = number_box(setting, 0.0, ink).into_iter().collect();
        return vec![line(name(), boxed, restore(setting, ink), ink)];
    }
    if setting.shape == Shape::Ruled && bounded(path).is_some() {
        let gap = ink.px(ROW.gap);
        let lead = row![name()]
            .extend(restore(setting, ink))
            .spacing(gap)
            .align_y(Alignment::Center)
            .width(Length::Fill);
        let top = row![lead]
            .extend(number_box(setting, ROW.value_min, ink))
            .spacing(gap)
            .align_y(Alignment::Center);
        let [above, below] = [ROW.stack, ROW.pad].map(|px| ink.px(px - ROW.overflow));
        return slider(setting, ink).map_or_else(Vec::new, |slider| {
            let body = column![top, slider].spacing(above);
            let pad = Padding { top: ink.px(ROW.pad), bottom: below, ..Padding::ZERO };
            vec![container(body).padding(pad).width(Length::Fill).into()]
        });
    }
    let (_, _, step) = super::number_editor::scrub_bounds(path);
    let steps = [(-step, MINUS), (step, PLUS)].map(|(delta, glyph)| {
        let message = Message::Settings(SettingsMsg::NumberStep(key.clone(), delta));
        small(glyph, Some(message), ink.scale, tones)
    });
    let [less, more] = steps;
    let stepper = row![less]
        .extend(number_box(setting, ROW.stepper_min, ink))
        .push(more)
        .spacing(ink.px(ROW.stepper_gap))
        .align_y(Alignment::Center);
    vec![line(name(), vec![stepper.into()], restore(setting, ink), ink)]
}

const MINUS: &str = "−";
const PLUS: &str = "+";

fn trailing<'a>(content: Element<'a, Message>, ink: Ink<'a>) -> Element<'a, Message> {
    container(content)
        .align_x(iced::alignment::Horizontal::Right)
        .width(Length::Fill)
        .padding(Padding { bottom: ink.px(ROW.fold_drop), ..Padding::ZERO })
        .into()
}

struct Listed<'c> {
    path: &'c str,
    list: &'c [(String, String)],
    current: &'c str,
    disabled: &'c [String],
}

fn options(control: &Control) -> Option<Listed<'_>> {
    match control {
        Control::Dropdown { path, options, current, .. } => {
            Some(Listed { path, list: options, current, disabled: &[] })
        }
        Control::Chips { path, options, current, disabled, .. } => {
            Some(Listed { path, list: options, current, disabled })
        }
        _ => None,
    }
}

fn choice<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let control = &setting.row.control;
    let Some(Listed { path, list, current, disabled }) = options(control) else {
        return Vec::new();
    };
    let tones = ink.tones();
    let name = title(setting.row.title.clone(), tones.text, ink);
    let captions: Vec<&str> = list.iter().map(|(_, caption)| caption.as_str()).collect();
    let even = setting.shape != Shape::Menu
        && (FEWEST_SEGMENTS..=MOST_SEGMENTS).contains(&list.len())
        && !control.unlisted()
        && even_fits(&captions, ink.width, ink.scale);
    let mut out = Vec::new();
    if even {
        let choices = list
            .iter()
            .map(|(value, caption)| Choice {
                caption: caption.clone(),
                on: value == current,
                message: (!disabled.contains(value))
                    .then(|| Message::Settings(SettingsMsg::Pick(path.to_owned(), value.clone()))),
                tag: Some(
                    crate::frontend::ui::probe::ControlTag::new(control_id::SURFACE, path)
                        .instance(value),
                ),
            })
            .collect();
        let cells = segments(Segments {
            choices,
            padding: KIT.segment_pad,
            even: true,
            scale: ink.scale,
            tones,
        });
        out.push(stacked(name, cells, ink));
        out.extend(restore(setting, ink).map(|back| trailing(back, ink)));
    } else {
        out.push(line(name, vec![menu(setting, ink)], restore(setting, ink), ink));
    }
    out
}

fn menu<'a>(setting: &Setting, ink: Ink<'a>) -> Element<'a, Message> {
    let control = &setting.row.control;
    let paint = ink.paint();
    let tones = ink.tones();
    let blank = setting.row.look.blank.as_deref().filter(|_| control.current_label().is_none());
    let mut pieces: Vec<Piece<'a, Message>> =
        token_pieces(control, TokenSide::Body, blank, paint).into_iter().map(Piece::bare).collect();
    let shown = control.current_label().or(blank).map_or_else(
        || tr_args!(super::sections::CUSTOM_KEY, value => options(control).map_or("", |found| found.current)),
        str::to_owned,
    );
    pieces.push(Piece::inked(format!(" {TWISTY_OPEN}"), ink.type_px(ROW.arrow), tones.dim));
    let identity = control.token().map(|token| token_key(&token, 0, TokenSide::Body));
    valued(
        Valued {
            pieces,
            popover: popover(&setting.row, TokenSide::Body, tones.field, paint),
            shown: format!("{shown} {TWISTY_OPEN}"),
            min: 0.0,
            padding: ROW.menu_pad,
            press: identity.map(|key| Message::Settings(SettingsMsg::OpenPop(key))),
            lead: None,
            changed: setting.was.is_some(),
            flush: false,
        },
        ink,
    )
}

fn field<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let control = &setting.row.control;
    let paint = ink.paint();
    let tones = ink.tones();
    let blank = setting.row.look.blank.as_deref();
    if let Some(open) = open_limit(control, ink) {
        return vec![line(
            title(setting.row.title.clone(), tones.text, ink),
            vec![open],
            None,
            ink,
        )];
    }
    let pieces: Vec<Piece<'a, Message>> =
        token_pieces(control, TokenSide::Body, blank, paint).into_iter().map(Piece::bare).collect();
    let shown = match control {
        Control::TextField { key, .. } => {
            let raw = ink.values.get(key).map_or("", String::as_str);
            if raw.is_empty() { blank.unwrap_or_default().to_owned() } else { raw.to_owned() }
        }
        Control::Resolution { .. } => calm::spoken(&pieces),
        _ => String::new(),
    };
    let press = match control {
        Control::TextField { key, .. } => control.token().map(|token| {
            Message::Settings(SettingsMsg::EditToken(
                token_key(&token, 0, TokenSide::Body),
                key.clone(),
            ))
        }),
        _ => None,
    };
    let [vertical, horizontal] = ROW.text_pad;
    let boxed = valued(
        Valued {
            pieces,
            popover: popover(&setting.row, TokenSide::Body, tones.field, paint),
            shown,
            min: ROW.text_min,
            padding: [vertical, horizontal, vertical, horizontal],
            press,
            lead: None,
            changed: setting.was.is_some(),
            flush: false,
        },
        ink,
    );
    let name = title(setting.row.title.clone(), tones.text, ink);
    vec![line(name, vec![boxed], restore(setting, ink), ink)]
}

fn open_limit<'a>(control: &Control, ink: Ink<'a>) -> Option<Element<'a, Message>> {
    let Control::Resolution { key, .. } = control else { return None };
    let base = key.rsplit_once('.').filter(|(_, leaf)| *leaf == BAND_TO).map(|(base, _)| base)?;
    let set = |path: &str| ink.values.get(path).is_some_and(|raw| !raw.is_empty());
    if set(key) || !set(&format!("{base}.{BAND_FROM}")) {
        return None;
    }
    let caption = sentence_start(tr(super::sections::NO_MAXIMUM));
    let message = Message::Settings(SettingsMsg::ResolutionLimit(key.clone(), true));
    let token = Piece::token(
        token_key(key, 0, TokenSide::Body),
        caption.clone(),
        Token::Text,
        message.clone(),
    );
    let tagged_token = match control_id::tag(control) {
        Some(tag) => token.control(tag.instance(control_id::LIMIT_INSTANCE)).bare(),
        None => token.bare(),
    };
    let [vertical, horizontal] = ROW.text_pad;
    Some(valued(
        Valued {
            pieces: vec![tagged_token],
            popover: None,
            shown: caption,
            min: ROW.text_min,
            padding: [vertical, horizontal, vertical, horizontal],
            press: Some(message),
            lead: None,
            changed: false,
            flush: false,
        },
        ink,
    ))
}

fn colour<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let Control::Colour { path, hex } = &setting.row.control else { return Vec::new() };
    let paint = ink.paint();
    let tones = ink.tones();
    let key = token_key(path, 0, TokenSide::Body);
    let open = Message::Settings(SettingsMsg::OpenPop(key));
    let tag = crate::frontend::ui::probe::ControlTag::new(control_id::SURFACE, path.as_str());
    let popover = (ink.calm.pop == Some(key)).then(|| Popover {
        key,
        side: Side::BelowEnd,
        content: tagged(wheel_panel(path, hex, paint), &tag.clone().instance(WHEEL_INSTANCE)),
    });
    let token = Piece::token(key, hex.clone(), Token::Menu, open.clone()).control(tag).bare();
    let swatch = super::super::colour::swatch(hex, ink.px(ROW.swatch), ink.palette);
    let boxed = valued(
        Valued {
            pieces: vec![token],
            popover,
            shown: hex.clone(),
            min: 0.0,
            padding: ROW.colour_pad,
            press: Some(open),
            lead: Some(swatch),
            changed: setting.was.is_some(),
            flush: false,
        },
        ink,
    );
    let name = title(setting.row.title.clone(), tones.text, ink);
    vec![line(name, vec![boxed], restore(setting, ink), ink)]
}

fn toggled<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let tones = ink.tones();
    let (on, message) = match &setting.row.control {
        Control::Toggle { path, value } => (*value, SettingsMsg::Toggle(path.clone(), !value)),
        Control::ToggleAction { id, value } => (*value, SettingsMsg::Run(id.clone())),
        _ => return Vec::new(),
    };
    let button =
        switch(on, tr(if on { ON } else { OFF }), Message::Settings(message), ink.scale, tones);
    let button = match control_id::tag(&setting.row.control) {
        Some(tag) => tagged(button, &tag),
        None => button,
    };
    let name = title(setting.row.title.clone(), tones.text, ink);
    vec![line(name, vec![button], restore(setting, ink), ink)]
}

fn act<'a>(id: &ActionId, caption: &str, ink: Ink<'a>) -> Element<'a, Message> {
    let armed = ink.focus.armed == Some(id);
    let caption = if armed {
        tr_args!(super::control::CONFIRM_KEY, label => caption)
    } else {
        caption.to_owned()
    };
    plate(Plate {
        caption,
        accent: armed,
        size: TYPE.control,
        padding: ROW.plate_pad,
        width: Length::FillPortion(1),
        message: Some(Message::Settings(SettingsMsg::Run(id.clone()))),
        tag: Some(control_id::action_tag(id)),
        scale: ink.scale,
        tones: ink.tones(),
    })
}

fn actions<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let tones = ink.tones();
    let items: Vec<(ActionId, String)> = match &setting.row.control {
        Control::ActionBtn { id, label } => vec![(id.clone(), label.clone())],
        Control::ActionChips { items } => items.clone(),
        _ => return Vec::new(),
    };
    if let Some(at) = setting.place {
        return vec![placed(at, setting, &items, ink)];
    }
    if items.iter().all(|(id, _)| matches!(id, ActionId::CreateResolutionPresetBand(_))) {
        return vec![picks(setting, &items, ink)];
    }
    let plates = items.iter().map(|(id, caption)| act(id, caption, ink)).collect::<Vec<_>>();
    let line = Flow::new(plates).spacing(ink.px(ROW.plate_gap));
    vec![stacked(title(setting.row.title.clone(), tones.text, ink), line.into(), ink)]
}

fn placed<'a>(
    at: usize,
    setting: &Setting,
    items: &[(ActionId, String)],
    ink: Ink<'a>,
) -> Element<'a, Message> {
    let tones = ink.tones();
    let number = container(words(at.to_string(), TYPE.small, LEADING.normal, ink.scale, tones.dim))
        .width(Length::Fixed(ink.px(ROW.place)))
        .align_x(iced::alignment::Horizontal::Right);
    let mut line = row![number, title(setting.row.title.clone(), tones.text, ink)]
        .spacing(ink.px(ROW.place_gap))
        .align_y(Alignment::Center);
    let mut moves = row![].spacing(ink.px(ROW.stepper_gap));
    for (id, caption) in items {
        let message = Some(Message::Settings(SettingsMsg::Run(id.clone())));
        moves = moves
            .push(tagged(small(caption, message, ink.scale, tones), &control_id::action_tag(id)));
    }
    line = line.push(moves);
    container(line).padding([ink.px(ROW.place_pad), 0.0]).width(Length::Fill).into()
}

fn picks<'a>(
    setting: &Setting,
    items: &[(ActionId, String)],
    ink: Ink<'a>,
) -> Element<'a, Message> {
    let tones = ink.tones();
    let buttons = items
        .iter()
        .map(|(id, caption)| {
            let caption = tr_args!(ADD_BAND, name => caption.as_str());
            let face = Face::field(&tones);
            let [vertical, horizontal] = ROW.picks_pad.map(|px| ink.px(px));
            let button = framed(Framed {
                content: words(caption, TYPE.control, LEADING.normal, ink.scale, face.text).into(),
                face,
                hover: tones.accent,
                padding: Padding::from([vertical, horizontal]),
                width: Length::Shrink,
                message: Some(Message::Settings(SettingsMsg::Run(id.clone()))),
                scale: ink.scale,
            });
            tagged(button, &control_id::action_tag(id))
        })
        .collect();
    let [gap, top, bottom] = ROW.picks.map(|px| ink.px(px));
    let body = column![
        title(setting.row.title.clone(), tones.text, ink),
        Flow::new(buttons).spacing(ink.px(ROW.picks_pad[0])).wrap(),
    ]
    .spacing(ink.px(ROW.chips_gap));
    column![
        Space::new().height(Length::Fixed(gap)),
        hairline(tones.rule, ink.scale, true),
        container(body).padding(Padding { top, bottom, ..Padding::ZERO }).width(Length::Fill),
    ]
    .into()
}

fn heading<'a>(text: &str, top: f32, bottom: f32, ink: Ink<'a>) -> Element<'a, Message> {
    let tones = ink.tones();
    container(words(capitals(text), TYPE.small, LEADING.normal, ink.scale, tones.dim))
        .padding(Padding { top: ink.px(top), bottom: ink.px(bottom), ..Padding::ZERO })
        .into()
}

fn note(text: String, ink: Ink<'_>) -> Element<'_, Message> {
    let [top, bottom] = ROW.note_pad.map(|px| ink.px(px));
    container(quiet(text, TYPE.hint, ink))
        .padding(Padding { top, bottom, ..Padding::ZERO })
        .width(Length::Fill)
        .into()
}

fn setting_rows<'a>(setting: &Setting, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let mut out = match &setting.row.control {
        Control::Number { .. } => number(setting, ink),
        Control::Toggle { .. } | Control::ToggleAction { .. } => toggled(setting, ink),
        Control::Dropdown { .. } | Control::Chips { .. } => choice(setting, ink),
        Control::TextField { .. } | Control::Resolution { .. } => field(setting, ink),
        Control::Colour { .. } => colour(setting, ink),
        Control::ActionBtn { .. } | Control::ActionChips { .. } => actions(setting, ink),
        Control::Static => vec![note(setting.row.title.clone(), ink)],
        _ => vec![line(
            title(setting.row.title.clone(), ink.tones().text, ink),
            Vec::new(),
            None,
            ink,
        )],
    };
    if let Some(hint) = setting.hint.clone().filter(|hint| !hint.is_empty())
        && let Some(last) = out.pop()
    {
        let pulled = column![last, described(hint, ink)].spacing(-ink.px(ROW.desc_lift));
        out.push(pulled.into());
    }
    out
}

fn chips<'a>(card: &Card, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let tones = ink.tones();
    let mut out = Vec::new();
    let mut group: Vec<Element<'a, Message>> = Vec::new();
    let mut head: Option<&str> = None;
    let flush = |head: Option<&str>, group: Vec<Element<'a, Message>>| -> Element<'a, Message> {
        let mut body = column![].spacing(ink.px(ROW.chips_gap));
        if let Some(head) = head {
            body =
                body.push(words(capitals(head), TYPE.small, LEADING.normal, ink.scale, tones.dim));
        }
        body = body.push(Flow::new(group).spacing(ink.px(ROW.picks_pad[0])).wrap());
        container(body).padding([ink.px(ROW.chips_pad), 0.0]).width(Length::Fill).into()
    };
    for setting in card.settings.iter().filter(|setting| setting.reason.is_none()) {
        let Control::Toggle { path, value } = &setting.row.control else {
            out.extend(setting_rows(setting, ink));
            continue;
        };
        if setting.head.is_some() && !group.is_empty() {
            out.push(flush(head, std::mem::take(&mut group)));
        }
        if let Some(found) = setting.head.as_deref() {
            head = Some(found);
        }
        let message = Message::Settings(SettingsMsg::Toggle(path.clone(), !value));
        let cell = chip(
            Choice {
                caption: setting.row.title.clone(),
                on: *value,
                message: Some(message),
                tag: control_id::tag(&setting.row.control),
            },
            ink.scale,
            tones,
        );
        group.push(cell);
    }
    if !group.is_empty() {
        out.push(flush(head, group));
    }
    out
}

fn sentence_start(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        let mut opened = capitals(&first.to_string());
        opened.push_str(letters.as_str());
        opened
    })
}

fn folded(card: &Card) -> Vec<String> {
    let mut lines: Vec<(String, Vec<&str>)> = Vec::new();
    for setting in &card.settings {
        let Some(reason) = setting.reason.as_deref() else { continue };
        let key = setting.fold.as_deref().unwrap_or(reason);
        match lines.iter_mut().find(|(known, _)| known == key) {
            Some((_, rows)) => rows.push(&setting.row.title),
            None => lines.push((key.to_owned(), vec![&setting.row.title])),
        }
    }
    lines
        .into_iter()
        .map(|(key, rows)| {
            let owned = card.settings.iter().any(|setting| setting.fold.as_deref() == Some(&key));
            if owned {
                return key;
            }
            sentence_start(
                &tr_args!(FOLDED, reason => key.as_str(), rows => listed(LIST_KEY, &rows)),
            )
        })
        .collect()
}

fn fold_line(text: String, ink: Ink<'_>) -> Element<'_, Message> {
    let tones = ink.tones();
    let mark = container(gem(None, tones.dim, ink.scale))
        .padding(Padding { top: ink.px(ROW.fold_drop), ..Padding::ZERO });
    let words = container(quiet(text, TYPE.hint, ink)).width(Length::Fill);
    let [top, bottom] = ROW.fold_pad.map(|px| ink.px(px));
    column![
        Space::new().height(Length::Fixed(ink.px(ROW.fold_top))),
        calm::dashed_rule(tones.edge, ink.scale),
        container(row![mark, words].spacing(ink.px(ROW.place_gap))).padding(Padding {
            top,
            bottom,
            ..Padding::ZERO
        }),
    ]
    .into()
}

pub fn studio_rows<'a>(card: &Card, ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let mut out = if card.face == CardFace::Chips {
        chips(card, ink)
    } else {
        let mut out = Vec::new();
        for setting in card.settings.iter().filter(|setting| setting.reason.is_none()) {
            if let Some(head) = setting.head.as_deref() {
                out.push(heading(head, ROW.head_pad[0], ROW.head_pad[1], ink));
            }
            out.extend(setting_rows(setting, ink));
        }
        out
    };
    out.extend(folded(card).into_iter().map(|text| fold_line(text, ink)));
    out
}

pub fn studio_hits<'a>(cards: &[Card], ink: Ink<'a>) -> Vec<Element<'a, Message>> {
    let tones = ink.tones();
    let mut out = Vec::new();
    for card in cards {
        out.push(heading(&card.title, ROW.found_pad, 0.0, ink));
        for setting in &card.settings {
            let Some(reason) = setting.reason.clone() else {
                out.extend(setting_rows(setting, ink));
                continue;
            };
            let why = container(quiet(reason, TYPE.small, ink))
                .max_width(ink.px(ROW.reason))
                .align_x(iced::alignment::Horizontal::Right);
            let gated = row![title(setting.row.title.clone(), tones.dim, ink), why]
                .spacing(ink.px(ROW.gap))
                .align_y(Alignment::Center);
            out.push(
                container(gated).padding([ink.px(ROW.gated_pad), 0.0]).width(Length::Fill).into(),
            );
        }
    }
    out
}
