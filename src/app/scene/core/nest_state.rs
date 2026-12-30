use crate::contracts::picker::{Handover, LighthouseEdge};
use crate::contracts::rendering::{BORDER_WIDTH, HOLE, HOLE_RADIUS, INSTANCE_FLAGS, InstanceRaw};
use crate::domain::library::catalog::Catalog;
use crate::domain::library::filter::{DEFAULT_SORT, next_in_order};
use crate::frontend::animation::{MS_PER_SECOND, MotionProfile, Tween, ease_in_out_cubic};
use crate::frontend::nav::wrap;
use crate::frontend::scene::bias::BIAS;
use crate::frontend::scene::crescents::{CRESCENTS, Disc};
use crate::frontend::scene::handover::HANDOVER;
use crate::frontend::scene::layout::{CardCorners, Mode};
use crate::frontend::scene::lighthouse::{EdgeFrame, FOLD};
use crate::frontend::scene::nest::{NestSpec, closed};
use crate::frontend::scene::{ExitTiming, SharpenSpec};

use super::exit_state::Exit;
use super::layout_helpers::{CardSpec, linear4};
use super::model::{RebuildCtx, RebuildSinks, SceneCore};
use super::sharp_state::Stance;

const OPENING_REASON: &str = "nest_opening";

pub(super) struct NestState {
    pub(super) opening: Tween,
    pub(super) picked: Option<u32>,
    pub(super) steered: bool,
    pub(super) list: Vec<u32>,
    pub(super) sort: String,
    pub(super) storm: bool,
    pub(super) typed: bool,
    pub(super) desktop: Backdrop,
}

impl NestState {
    pub(super) fn new() -> Self {
        let opening =
            MotionProfile::default().override_tween(1.0, CRESCENTS.nest.open * MS_PER_SECOND);
        Self {
            opening,
            picked: None,
            steered: false,
            list: Vec::new(),
            sort: String::from(DEFAULT_SORT),
            storm: false,
            typed: false,
            desktop: Backdrop::Unknown,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Backdrop {
    Unknown,
    Applied(u32),
    Elsewhere,
}

pub(super) struct Swapped {
    pub(super) before: Vec<u32>,
    pub(super) from: Option<u32>,
    pub(super) storm: bool,
    pub(super) typed: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Pane {
    pub(super) store: u32,
    pub(super) filtered: Option<usize>,
    pub(super) rect: [f32; 4],
    pub(super) skew: f32,
    pub(super) disc: Option<f32>,
    pub(super) seam: f32,
    pub(super) under: bool,
    pub(super) hole: Option<Disc>,
}

pub(super) fn nest_spec(mode: Mode) -> &'static NestSpec {
    match mode {
        Mode::Bias => &BIAS.nest,
        _ => &CRESCENTS.nest,
    }
}

fn stamp_hole(body: &mut InstanceRaw, hole: Disc) {
    let [x, y] = hole.centre;
    body.quad_l[..HOLE_RADIUS].copy_from_slice(&[x, y]);
    body.quad_l[HOLE_RADIUS] = hole.radius;
    body.misc[INSTANCE_FLAGS] |= HOLE;
}

impl SceneCore {
    pub(super) fn nest_stance(
        &self,
        spec: &'static SharpenSpec,
        exit: &'static ExitTiming,
        sides: bool,
    ) -> Stance {
        Stance {
            spec,
            resting: self.camera_settled() && self.nest.opening.settled(),
            frozen: self.exit.phase != Exit::Idle,
            exit,
            brace: None,
            wait: None,
            picked: self.nest.picked.filter(|_| !self.stilled()),
            landing: 0,
            sides,
        }
    }

    pub(super) fn nest_select(&mut self, idx: usize, count: usize) {
        self.camera.x += wrap(self.current as f32 - idx as f32, count as f32);
        self.nest.steered = true;
    }

    pub fn open_nest_first(&mut self, count: usize) -> bool {
        let opening = !self.nest.opening.settled();
        if !self.mode.nests() || !opening || self.nest.steered {
            return false;
        }
        self.user_engaged = true;
        self.reset_to_index(0, count);
        self.start_over();
        self.sharpen_now();
        log::debug!("nest: opens on the applied wallpaper");
        true
    }

    pub(super) fn start_nest_opening(&mut self) {
        let ms = nest_spec(self.mode).open * MS_PER_SECOND * self.motion.scale;
        self.nest.opening = self.motion.profile.override_tween(0.0, ms);
        self.nest.opening.retarget(1.0);
        self.nest.steered = false;
        self.crescents.ripple = None;
        self.crescents.shown.clear();
        self.bias.changes.clear();
        self.sharpen_now();
    }

    pub(super) fn tick_nest(&mut self, dt: f32) {
        self.nest.opening.tick(dt);
        self.tick_crescents(dt);
        self.tick_bias(dt);
    }

    pub(super) fn nest_chrome(&self) -> f32 {
        if !self.mode.nests() {
            return 1.0;
        }
        let time = match self.handover() {
            Handover::Cover => nest_spec(self.mode).chrome_apply,
            Handover::Home | Handover::Picker => HANDOVER.chrome,
        };
        1.0 - self.chrome_shut(time)
    }

    pub(super) fn nest_reason(&self) -> Option<&'static str> {
        if self.nest.opening.settled() {
            self.crescents_reason().or_else(|| self.bias_reason())
        } else {
            Some(OPENING_REASON)
        }
    }

    pub fn nest_replaying(&self) -> bool {
        self.mode.nests() && (self.nest.storm || self.nest_reason().is_some())
    }

    pub(super) fn nest_rest(&self) -> f32 {
        let open = closed(self.nest.opening.x);
        open.max(self.peeked()).max(self.nest_shut())
    }

    pub(super) fn nest_shut(&self) -> f32 {
        if self.handover() == Handover::Cover { ease_in_out_cubic(self.exit.windup.x) } else { 0.0 }
    }

    pub fn desktop_is(&mut self, backdrop: Backdrop) {
        self.nest.desktop = backdrop;
    }

    pub fn remap_desktop(&mut self, moved: impl Fn(u32) -> Option<u32>) {
        if let Backdrop::Applied(applied) = self.nest.desktop {
            self.nest.desktop = moved(applied).map_or(Backdrop::Elsewhere, Backdrop::Applied);
        }
    }

    fn desktop_shows(&self, store: u32) -> bool {
        if self.stilled() {
            return false;
        }
        match self.nest.desktop {
            Backdrop::Unknown => !self.nest.opening.settled(),
            Backdrop::Applied(_) => self.desktop_plays(store) && self.sharp_layer(store).is_none(),
            Backdrop::Elsewhere => false,
        }
    }

    pub fn desktop_plays(&self, store: u32) -> bool {
        matches!(self.nest.desktop, Backdrop::Applied(applied) if applied == store)
    }

    pub fn mark_typed(&mut self) {
        self.nest.typed = true;
    }

    pub fn sort_nest(&mut self, sort: &str) {
        sort.clone_into(&mut self.nest.sort);
    }

    pub fn remap_nest(&mut self, moved: impl Fn(u32) -> Option<u32>) {
        let stores = |list: &[u32]| list.iter().filter_map(|&store| moved(store)).collect();
        let depths = |bands: &mut Vec<(u32, f32)>| {
            bands.retain_mut(|(store, _)| moved(*store).map(|to| *store = to).is_some());
        };
        let before = self.nest.list.len();
        self.nest.list = stores(&self.nest.list);
        if self.nest.list.len() != before {
            self.nest.list.clear();
        }
        self.nest.picked = self.nest.picked.and_then(&moved);
        depths(&mut self.crescents.shown);
        if let Some(ripple) = self.crescents.ripple.as_mut() {
            depths(&mut ripple.from);
        }
        self.bias.changes.retain_mut(|change| {
            change.prev = stores(&change.prev);
            moved(change.from).map(|from| change.from = from).is_some()
        });
    }

    pub(super) fn sync_nest(&mut self, catalog: &Catalog, list: &[u32]) -> Option<Swapped> {
        let starting_over = std::mem::take(&mut self.starting_over);
        if self.nest.list == list {
            return None;
        }
        let storm = std::mem::take(&mut self.nest.storm);
        let typed = std::mem::take(&mut self.nest.typed);
        let before = std::mem::replace(&mut self.nest.list, list.to_vec());
        let flipped = self.card.flipped.and_then(|idx| before.get(idx).copied());
        self.shut_back(flipped, list);
        let from = self.nest.picked;
        if starting_over {
            self.nest.picked = None;
        } else {
            self.keep_nest_pick(catalog, list);
        }
        Some(Swapped { before, from, storm, typed })
    }

    fn keep_nest_pick(&mut self, catalog: &Catalog, list: &[u32]) {
        let Some(picked) = self.nest.picked else { return };
        let Some(at) = next_in_order(catalog, &self.nest.sort, picked, list) else { return };
        self.current = at;
        self.camera.snap(0.0);
    }

    pub(super) fn nest_back(&mut self, ctx: &mut RebuildCtx<'_>, sinks: &mut RebuildSinks<'_>) {
        self.dim_behind_back(sinks);
        let frame = EdgeFrame::new(LighthouseEdge::Bottom, [self.viewport.0, self.viewport.1]);
        self.place_back(ctx, sinks, &frame, FOLD.bare());
    }

    pub(super) fn nest_window(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
        pane: &Pane,
    ) {
        let [cx, cy, hw, hh] = pane.rect;
        let store = pane.store;
        let corners = pane.disc.map_or_else(CardCorners::default, |_| CardCorners::round(hw));
        let mut body = if let Some(filtered_idx) = pane.filtered.filter(|_| !self.flip_open()) {
            let (body, mut hit) = self.place_card(
                ctx,
                sinks.wanted,
                sinks.chrome,
                &CardSpec {
                    filtered_idx,
                    store_idx: store as usize,
                    cx,
                    cy,
                    hw,
                    hh,
                    skew: pane.skew,
                    edge_tilt: 0.0,
                    corners,
                    hex: false,
                    view: 0,
                    chrome_radius: 0.0,
                    opacity: 1.0,
                    chrome_opacity: 0.0,
                    body_inset: 0.0,
                    near_ok: true,
                },
            );
            hit.disc = pane.disc;
            sinks.hits.push(hit);
            body
        } else {
            self.body_instance(
                ctx,
                sinks.wanted,
                store as usize,
                pane.rect,
                corners,
                pane.skew,
                0.0,
                true,
            )
        };
        if pane.under && self.desktop_shows(store) {
            return;
        }
        self.pin_to_screen(&mut body, pane.rect);
        self.sharpen(&mut body, ctx, store);
        body.border = linear4(ctx.palette.background, 1.0);
        body.params[BORDER_WIDTH] = pane.seam;
        if let Some(hole) = pane.hole {
            stamp_hole(&mut body, hole);
        }
        sinks.instances.push(body);
    }
}
