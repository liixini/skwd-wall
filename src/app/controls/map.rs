use serde::Serialize;

use super::catalogue::CARD_FACE;
use super::function::Surface;
use super::panels::ARRANGE_PLATE;
use super::press::{Press, press};
use crate::app::App;
use crate::app::Message;
use crate::app::view::BarExtent;
use crate::frontend::scene::{CardPrepare, CardTransition, RemovalAction, UnsubscribeBlock};
use crate::frontend::settings::control_id;
use crate::frontend::ui::probe::{Gesture, Probed};
use crate::frontend::ui::{BackControl, back_covers, back_seen};
use iced::{Point, Rectangle, Size};

const REMOVAL_UNAVAILABLE: &str = "unsubscribe-unavailable";
const REMOVAL_UNKNOWN: &str = "steam-status-unknown";
const REMOVAL_DELETING: &str = "deleting";
const REMOVAL_UNSUBSCRIBING: &str = "unsubscribing";
const BAR_NO_WALLPAPER: &str = "no-wallpaper";
const TRANSITION_CHECKING: &str = "transition-checking";
const TRANSITION_PREPARING: &str = "transition-preparing";
const TRANSITION_PAUSED: &str = "transition-paused";
const PREPARE_CHECKING: &str = "prepare-checking";
const PREPARE_RUNNING: &str = "prepare-running";
const PREPARE_PAUSED: &str = "prepare-paused";
const PREPARE_DONE: &str = "prepare-done";
const STRAND_NO_PEER: &str = "no-overlapping-widget";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Published {
    pub(crate) id: String,
    pub(crate) function: String,
    pub(crate) bounds: [f32; 4],
    pub(crate) enabled: bool,
    pub(crate) reason: Option<String>,
    pub(crate) visible: bool,
    pub(crate) wallpaper: Option<String>,
    pub(crate) gesture: Gesture,
}

impl Published {
    fn new(surface: Surface, name: &str, function: &str, bounds: [f32; 4]) -> Self {
        Self {
            id: surface.id(name),
            function: surface.id(function),
            bounds,
            enabled: true,
            reason: None,
            visible: true,
            wallpaper: None,
            gesture: Gesture::Press,
        }
    }

    fn of(mut self, wallpaper: Option<&String>) -> Self {
        self.wallpaper = wallpaper.cloned();
        self
    }

    fn blocked(mut self, reason: Option<&'static str>) -> Self {
        self.enabled = reason.is_none();
        self.reason = reason.map(str::to_owned);
        self
    }
}

const fn removal_reason(removal: RemovalAction) -> Option<&'static str> {
    match removal {
        RemovalAction::Delete | RemovalAction::Unsubscribe => None,
        RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Client) => Some(REMOVAL_UNAVAILABLE),
        RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Unknown)
        | RemovalAction::SteamStatusUnknown => Some(REMOVAL_UNKNOWN),
        RemovalAction::Deleting => Some(REMOVAL_DELETING),
        RemovalAction::Unsubscribing => Some(REMOVAL_UNSUBSCRIBING),
    }
}

const fn transition_reason(state: &CardTransition) -> Option<&'static str> {
    match state {
        CardTransition::Default | CardTransition::Pinned(_) => None,
        CardTransition::Checking => Some(TRANSITION_CHECKING),
        CardTransition::Preparing => Some(TRANSITION_PREPARING),
        CardTransition::Paused => Some(TRANSITION_PAUSED),
    }
}

const fn prepare_reason(state: CardPrepare) -> Option<&'static str> {
    match state {
        CardPrepare::Unprepared | CardPrepare::Drawing | CardPrepare::SubjectFirst => None,
        CardPrepare::Checking => Some(PREPARE_CHECKING),
        CardPrepare::Preparing => Some(PREPARE_RUNNING),
        CardPrepare::Paused => Some(PREPARE_PAUSED),
        CardPrepare::Prepared | CardPrepare::DrawingOnly | CardPrepare::SubjectFirstOnly => {
            Some(PREPARE_DONE)
        }
    }
}

fn wallpaper_key(app: &App, slot: usize) -> Option<&String> {
    let source = *app.library_session.filtered.get(slot)? as usize;
    app.library_session.library.catalog().items.get(source).map(|item| &item.key)
}

fn back_controls(app: &App, out: &mut Vec<Published>) {
    let listed = app.scene.flip_open() && !app.menu_capturing();
    let Some(panel) = app.scene.render.back.as_ref().filter(|_| listed) else {
        return;
    };
    let wallpaper = app.scene.flipped().and_then(|slot| wallpaper_key(app, slot));
    let layout = crate::frontend::ui::back_layout(panel);
    for (control, rect) in layout.controls() {
        let (x, y, w, h) = crate::frontend::ui::back_bounds(panel, &layout, rect);
        let name = match control {
            BackControl::Tag(idx) => format!("{}.{idx}", control.name()),
            other => other.name().to_owned(),
        };
        let reason = match control {
            BackControl::Delete => removal_reason(panel.removal),
            BackControl::Transition => panel.transition.as_ref().and_then(transition_reason),
            BackControl::Prepare => panel.prepare.and_then(prepare_reason),
            _ => None,
        };
        out.push(
            Published::new(Surface::Card, &name, control.name(), [x, y, w, h])
                .of(wallpaper)
                .blocked(reason),
        );
    }
}

fn card_faces(app: &App, out: &mut Vec<Published>) {
    if app.menu_capturing() || app.scene.flip_open() {
        return;
    }
    let fold = app.scene.render.back.as_ref().filter(|back| back_seen(back));
    let clear = app
        .scene
        .render
        .hits
        .iter()
        .filter(|hit| !fold.is_some_and(|back| back_covers(back, hit.cx, hit.cy)));
    out.extend(clear.map(|hit| {
        let name = format!("{CARD_FACE}.{}", hit.index);
        let bounds = [hit.cx - hit.hw, hit.cy - hit.hh, hit.hw * 2.0, hit.hh * 2.0];
        Published::new(Surface::Card, &name, CARD_FACE, bounds).of(wallpaper_key(app, hit.index))
    }));
}

fn bar_controls(app: &App, out: &mut Vec<Published>) {
    if !crate::app::view::filter_bar_mounted(app) {
        return;
    }
    let (width, height) = app.scene.viewport;
    let geometry = crate::app::view::filter_bar_geometry(app, width, height, BarExtent::Expanded);
    let (program, origin) = crate::app::view::filter_bar_program(app, width, height, geometry);
    let left = crate::frontend::ui::mirror_x(origin.x, origin.width, width);
    out.extend(program.controls().into_iter().map(|control| {
        let bounds = control.bounds;
        Published::new(
            Surface::Bar,
            &control.name,
            control.function,
            [left + bounds.x, origin.y + bounds.y, bounds.width, bounds.height],
        )
        .blocked((!control.enabled).then_some(BAR_NO_WALLPAPER))
    }));
}

fn arrange_plates(app: &App, out: &mut Vec<Published>) {
    let Some(session) = app.panels.arrange.as_ref().filter(|session| session.editor.hits_ready())
    else {
        return;
    };
    out.extend(session.editor.plates().into_iter().map(|(id, rect)| {
        Published::new(Surface::Arrange, &id, ARRANGE_PLATE, [rect.x, rect.y, rect.w, rect.h])
    }));
}

fn pressed(surface: Surface, press: Press, bounds: [f32; 4], gesture: Gesture) -> Published {
    let tag = press.tag();
    Published { gesture, ..Published::new(surface, &tag.instance, &tag.function, bounds) }
}

fn strand_controls(app: &App, out: &mut Vec<Published>) {
    let Some(strand) = app.panels.strand.as_ref() else {
        return;
    };
    out.extend(strand.controls().into_iter().map(|(hit, rect, dim)| {
        let (press, gesture) = super::press::strand(&hit);
        pressed(Surface::Strand, press, [rect.x, rect.y, rect.w, rect.h], gesture)
            .blocked(dim.then_some(STRAND_NO_PEER))
    }));
}

fn studio_controls(app: &App, out: &mut Vec<Published>) {
    let Some(studio) = app.panels.colour_studio.as_ref() else {
        return;
    };
    let (width, height) = app.scene.viewport;
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(width, height));
    let controls = studio.controls(&app.theme.palette, app.config.ui_scale(), bounds);
    out.extend(controls.into_iter().filter_map(|control| {
        let press = press(&Message::Studio(control.message))?;
        let area = control.bounds;
        Some(pressed(
            Surface::ColourStudio,
            press,
            [area.x, area.y, area.width, area.height],
            control.gesture,
        ))
    }));
}

pub(crate) fn published(app: &App) -> Vec<Published> {
    let mut controls = Vec::new();
    if app.panels.strand.is_some() {
        strand_controls(app, &mut controls);
        return controls;
    }
    if app.panels.colour_studio.is_some() {
        studio_controls(app, &mut controls);
        return controls;
    }
    if app.panels.arrange.is_some() {
        arrange_plates(app, &mut controls);
        return controls;
    }
    bar_controls(app, &mut controls);
    back_controls(app, &mut controls);
    card_faces(app, &mut controls);
    controls
}

fn probed_name(app: &App, surface: &str, name: &str) -> String {
    if surface != control_id::SURFACE {
        return format!("{surface}.{name}");
    }
    let place =
        crate::frontend::settings::canonical_place(&app.panels.settings.tab).unwrap_or_default();
    super::settings::setting_id(place, name)
}

pub(crate) fn probed_id(taken: &[String], name: String, surface: &str) -> Option<String> {
    if !taken.contains(&name) {
        return Some(name);
    }
    if surface == control_id::SURFACE {
        return None;
    }
    (2..=taken.len() + 1).map(|ordinal| format!("{name}.{ordinal}")).find(|id| !taken.contains(id))
}

pub(crate) fn with_probed(app: &App, found: Vec<Probed>) -> Vec<Published> {
    let mut controls = published(app);
    let mut taken: Vec<String> = controls.iter().map(|control| control.id.clone()).collect();
    for probe in found {
        let name = probed_name(app, &probe.surface, &probe.instance);
        let Some(id) = probed_id(&taken, name, &probe.surface) else {
            continue;
        };
        taken.push(id.clone());
        let bounds = probe.bounds;
        controls.push(Published {
            id,
            function: probed_name(app, &probe.surface, &probe.function),
            bounds: [bounds.x, bounds.y, bounds.width, bounds.height],
            enabled: probe.reason.is_none(),
            reason: probe.reason,
            visible: probe.visible,
            wallpaper: None,
            gesture: probe.gesture,
        });
    }
    controls
}
