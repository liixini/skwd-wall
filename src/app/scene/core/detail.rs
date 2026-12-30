use std::collections::HashSet;
use std::sync::Arc;

use crate::contracts::settings::FLIP_EFFECTS;
use crate::domain::library::catalog::{Wallpaper, WallpaperKind};
use crate::frontend::scene::layout::{CardCorners, Mode};
use crate::frontend::scene::{
    BackPanel, CardPrepare, CardText, CardTransition, InstanceRaw, card_flip_phases,
    card_flip_shader_payload,
};

use super::layout_helpers::{SCRIM, linear4};
use super::model::{RebuildCtx, SceneCore};

fn human_size(bytes: i64) -> String {
    let val = bytes as f64;
    if val >= 1.0e9 {
        format!("{:.1} GB", val / 1.0e9)
    } else if val >= 1.0e6 {
        format!("{:.1} MB", val / 1.0e6)
    } else if val >= 1.0e3 {
        format!("{:.0} KB", val / 1.0e3)
    } else {
        format!("{bytes} B")
    }
}

fn civil_date(unix: i64) -> String {
    let days = unix / 86400;
    let z = days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}")
}

pub(super) fn type_label(item: &Wallpaper) -> &'static str {
    match item.effective_kind() {
        WallpaperKind::Video => crate::i18n::tr("card-back-type-video"),
        WallpaperKind::We => crate::i18n::tr("card-back-type-we"),
        WallpaperKind::Static => crate::i18n::tr("card-back-type-image"),
    }
}

fn build_item_fields(item: &Wallpaper) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    if item.width > 0 && item.height > 0 {
        fields.push((
            crate::i18n::tr("card-back-field-resolution").to_string(),
            format!("{} x {}", item.width, item.height),
        ));
    }
    if item.filesize > 0 {
        fields
            .push((crate::i18n::tr("card-back-field-size").to_string(), human_size(item.filesize)));
    }
    if item.mtime > 0 {
        fields.push((
            crate::i18n::tr("card-back-field-modified").to_string(),
            civil_date(item.mtime),
        ));
    }
    if item.apply_count > 0 {
        fields.push((
            crate::i18n::tr("card-back-field-applied").to_string(),
            crate::i18n::card_back_applied_times(item.apply_count),
        ));
    }
    fields
}

#[derive(Default)]
pub(super) struct BackContent {
    item: Wallpaper,
    locale: &'static str,
    title: Arc<str>,
    fields: Arc<[(String, String)]>,
    tags: Arc<[String]>,
    text: Option<Arc<CardText>>,
}

impl BackContent {
    fn refresh(&mut self, item: &Wallpaper, tags: &[String], text: Option<(Option<&str>, bool)>) {
        let locale = crate::i18n::active_tag();
        if self.item != *item || self.locale != locale {
            *self = Self {
                item: item.clone(),
                locale,
                title: item.title().into(),
                fields: build_item_fields(item).into(),
                ..Self::default()
            };
        }
        if *self.tags != *tags {
            self.tags = tags.into();
        }
        if self.text.as_deref().map(|text| (text.saved.as_deref(), text.editing)) != text {
            self.text = text.map(|(saved, editing)| {
                Arc::new(CardText {
                    saved: saved.map(str::to_owned),
                    default: item.title().to_owned(),
                    editing,
                })
            });
        }
    }
}

fn saved_text<'a>(text: Option<&'a (String, Option<String>)>, key: &str) -> Option<&'a str> {
    text.filter(|(text_key, _)| text_key == key)?.1.as_deref()
}

fn keyed<T: PartialEq>(slot: &mut Option<(String, T)>, key: &str, state: T) -> bool {
    let next = Some((key.to_string(), state));
    if *slot == next {
        return false;
    }
    *slot = next;
    true
}

impl SceneCore {
    pub(in crate::app) fn drawing_key(item: &Wallpaper) -> Option<&str> {
        if let Some(id) = item.key.strip_prefix(wall_proto::drawing::WE_KEY_PREFIX) {
            return (!id.is_empty() && !item.engine_id().is_empty()).then_some(item.key.as_str());
        }
        let prefix = match item.kind {
            WallpaperKind::Static => wall_proto::drawing::STATIC_KEY_PREFIX,
            WallpaperKind::Video => wall_proto::drawing::VIDEO_KEY_PREFIX,
            WallpaperKind::We => return None,
        };
        (!item.path.is_empty()
            && item.key.strip_prefix(prefix).is_some_and(|name| !name.is_empty()))
        .then_some(item.key.as_str())
    }

    pub fn set_card_transition(&mut self, key: &str, state: CardTransition) -> bool {
        let changed = keyed(&mut self.card.transition, key, state);
        self.motion.needs_frame |= changed;
        changed
    }

    pub fn set_card_prepare(&mut self, key: &str, state: CardPrepare) -> bool {
        let changed = keyed(&mut self.card.prepare, key, state);
        self.motion.needs_frame |= changed;
        changed
    }

    pub fn set_card_text(&mut self, key: &str, saved: Option<String>) -> bool {
        let changed = keyed(&mut self.card.text, key, saved);
        self.motion.needs_frame |= changed;
        changed
    }

    pub fn card_text(&self, key: &str) -> Option<&str> {
        saved_text(self.card.text.as_ref(), key)
    }

    pub fn set_text_editing(&mut self, key: Option<&str>) {
        let editing = key.map(str::to_owned);
        self.motion.needs_frame |= self.card.text_editing != editing;
        self.card.text_editing = editing;
    }

    pub fn clear_card_transition(&mut self) {
        let transition = self.card.transition.take().is_some();
        let text = self.card.text.take().is_some();
        if self.card.prepare.take().is_some() || transition || text {
            self.motion.needs_frame = true;
        }
    }

    pub fn set_removal_action(&mut self, action: crate::frontend::scene::RemovalAction) {
        if self.card.removal != action {
            self.card.removal = action;
            self.motion.needs_frame = true;
        }
    }

    pub fn flipped(&self) -> Option<usize> {
        self.card.flipped
    }

    pub fn shows_back(&self, idx: usize) -> bool {
        self.card.turned == Some(idx)
    }

    pub(super) fn still_turned(&self, shader: f32) -> bool {
        shader > FLIP_EFFECTS[self.card.flip_effect as usize].turned_above
    }

    #[cfg(test)]
    pub(crate) fn set_flipped_for_test(&mut self, flipped: Option<usize>) {
        self.card.flipped = flipped;
    }

    pub fn flip_open(&self) -> bool {
        self.card.flipped.is_some() && (self.card.flip.target > 0.5 || self.card.det_target > 0.5)
    }

    pub fn flip_clocked(&self) -> bool {
        matches!(
            self.mode,
            Mode::Slices
                | Mode::Depth
                | Mode::Sandy
                | Mode::Hand
                | Mode::Lighthouse
                | Mode::Crescents
                | Mode::Bias
        )
    }

    pub fn close_flip(&mut self) {
        if self.card.flipped.is_some() {
            if self.mode == Mode::Hand {
                self.hand_flip_begin(true);
            }
            if self.flip_clocked() && !self.card.flip_shader_enabled && !self.card.flip_back_enabled
            {
                self.card.flip.snap(0.0);
                self.card.flipped = None;
            } else {
                self.card.flip.retarget(0.0);
            }
            self.card.det_target = 0.0;
            self.card.tag_open.snap(0.0);
            self.motion.needs_frame = true;
        }
    }

    pub fn set_tag_editing(&mut self, open: bool) {
        self.card.tag_open.retarget(if open { 1.0 } else { 0.0 });
        self.motion.needs_frame = true;
    }

    pub fn pop_tag_chip(&mut self, idx: usize) {
        self.card.pop_idx = idx as i32;
        self.card.chip_pop.snap(0.0);
        self.card.chip_pop.retarget(1.0);
        self.motion.needs_frame = true;
    }

    pub fn open_detail(&mut self, idx: usize, src: Option<[f32; 4]>) {
        if self.card.flipped != Some(idx) {
            self.card.det_p = 0.0;
        }
        self.card.flipped = Some(idx);
        if let Some(src) = src {
            self.card.det_src = self.unplace_card(src);
        }
        self.card.det_target = 1.0;
        self.card.fav_snap = true;
        self.motion.needs_frame = true;
    }

    fn drive_fav(&mut self, is_fav: bool) -> f32 {
        self.card.fav_target = if is_fav { 1.0 } else { 0.0 };
        if self.card.fav_snap {
            self.card.fav_fill = self.card.fav_target;
            self.card.fav_snap = false;
        }
        self.card.fav_fill
    }

    pub(super) fn make_back_panel(
        &mut self,
        ctx: &RebuildCtx<'_>,
        store_idx: usize,
        cx: f32,
        cy: f32,
        hw: f32,
        hh: f32,
        skew: f32,
        edge_tilt: f32,
        corners: CardCorners,
        progress: f32,
    ) -> BackPanel {
        let item = &ctx.catalog.items[store_idx];
        let is_fav = ctx.catalog.is_favourite(item);
        let fav_fill = self.drive_fav(is_fav);
        let text = Self::drawing_key(item).map(|key| {
            (
                saved_text(self.card.text.as_ref(), key),
                self.card.text_editing.as_deref() == Some(key),
            )
        });
        self.card.back_content.refresh(item, ctx.catalog.tags_for(item), text);
        let content = &self.card.back_content;
        BackPanel {
            cx,
            cy,
            hw,
            hh,
            skew,
            edge_tilt,
            corners,
            progress,
            unfurled: None,
            layout: None,
            coordinated_flip: matches!(
                self.mode,
                Mode::Slices | Mode::Depth | Mode::Sandy | Mode::Hand
            ),
            embedded: matches!(
                self.mode,
                Mode::Slices
                    | Mode::Depth
                    | Mode::Hand
                    | Mode::Lighthouse
                    | Mode::Crescents
                    | Mode::Bias
            ),
            animate_flip_shader: self.card.flip_shader_enabled,
            animate_flip_back: self.card.flip_back_enabled,
            title: content.title.clone(),
            kind_label: type_label(item),
            fields: content.fields.clone(),
            tags: content.tags.clone(),
            favourite: is_fav,
            fav_fill,
            hidden: ctx.catalog.hidden.contains(&item.key),
            add_open: self.card.tag_open.x.clamp(0.0, 1.0),
            chip_pop: self.card.chip_pop.x.clamp(0.0, 1.0),
            pop_idx: self.card.pop_idx,
            static_img: item.kind == WallpaperKind::Static,
            transition: Self::drawing_key(item).map(|_| {
                self.card
                    .transition
                    .as_ref()
                    .filter(|(key, _)| key == &item.key)
                    .map_or(CardTransition::Checking, |(_, state)| state.clone())
            }),
            text: content.text.clone(),
            prepare: Self::drawing_key(item).map(|_| {
                self.card
                    .prepare
                    .as_ref()
                    .filter(|(key, _)| key == &item.key)
                    .map_or(CardPrepare::Checking, |(_, state)| *state)
            }),
            overview_available: crate::infrastructure::runtime::is_niri(),
            scene_properties: item.effective_kind() == WallpaperKind::We && !item.we_id.is_empty(),
            reset_thumbnail: item.kind == WallpaperKind::We && !item.we_id.is_empty(),
            revealable: !item.path.is_empty(),
            picture_behind: self.mode == Mode::Hand,
            removal: self.card.removal,
            locale: content.locale,
        }
    }

    pub fn set_favourite(&mut self, fav: bool) {
        self.card.fav_target = if fav { 1.0 } else { 0.0 };
        self.motion.needs_frame = true;
    }

    pub fn toggle_flip(&mut self, idx: usize) {
        if self.card.flipped == Some(idx) && self.card.flip.target > 0.5 {
            self.close_flip();
        } else {
            if self.card.flipped != Some(idx) {
                self.card.flipped = Some(idx);
                self.card.flip.snap(0.0);
            }
            if self.mode == Mode::Hand {
                self.hand_flip_begin(false);
            }
            if !self.card.flip_shader_enabled && !self.card.flip_back_enabled {
                self.card.flip.snap(1.0);
            } else {
                self.card.flip.retarget(1.0);
            }
            self.card.fav_snap = true;
        }
        self.motion.needs_frame = true;
    }

    pub(super) fn rebuild_flip_overlay(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        instances: &mut Vec<InstanceRaw>,
        wanted: &mut HashSet<usize>,
    ) {
        if matches!(self.mode, Mode::Slices | Mode::Depth) || self.mode.fullscreen() {
            return;
        }
        let Some(fi) = self.card.flipped else { return };
        let prog = self.card.det_p.clamp(0.0, 1.0);
        if prog <= 0.001 {
            return;
        }
        let Some(&si) = ctx.filtered.get(fi) else { return };
        let store_idx = si as usize;
        let (vw, vh) = self.viewport;
        let ease = 1.0 - (1.0 - prog).powi(2);
        let reveal = ((prog - 0.42) / 0.58).clamp(0.0, 1.0);
        let thw = (vw * 0.455).min((vw - 72.0).max(320.0) * 0.5);
        let thh = (vh * 0.43).min((vh - 64.0).max(240.0) * 0.5);
        let src = self.card.det_src;
        let cx = src[0] + (vw * 0.5 - src[0]) * ease;
        let cy = src[1] + (vh * 0.5 - src[1]) * ease;
        let hw = src[2] + (thw - src[2]) * ease;
        let hh = src[3] + (thh - src[3]) * ease;
        let corners = CardCorners::default();
        instances.push(InstanceRaw {
            rect: [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5],
            fill: linear4(SCRIM, 0.72 * ease),
            params: [0.0, 0.0, 1.0, 0.0],
            misc: [0, 0, 0, 4],
            ..Default::default()
        });
        instances.push(InstanceRaw {
            rect: [cx, cy + 14.0 * ease, hw + 8.0 * ease, hh + 8.0 * ease],
            radii: [0.0; 4],
            fill: [0.0, 0.0, 0.0, 0.45 * ease],
            params: [0.0, 0.0, ease, 0.0],
            misc: [0, 0, 0, 0],
            ..Default::default()
        });
        let mut body =
            self.body_instance(ctx, wanted, store_idx, [cx, cy, hw, hh], corners, 0.0, 0.0, true);
        body.params[2] = (prog * 8.0).min(1.0);
        let phases =
            card_flip_phases(prog, self.card.flip_shader_enabled, self.card.flip_back_enabled);
        body.flip = card_flip_shader_payload(phases.shader, fi, self.card.flip_effect);
        body.tint = [0.0, 0.0, 0.0, 0.20 * reveal];
        instances.push(body);
        let progress = 0.55 + reveal * 0.45;
        self.card.pending_back = Some(self.make_back_panel(
            ctx,
            store_idx,
            vw * 0.5,
            vh * 0.5,
            thw,
            thh,
            0.0,
            0.0,
            corners,
            progress,
        ));
    }
}

#[cfg(test)]
#[path = "detail_tests.rs"]
mod tests;
