use crate::contracts::picker::Handover;
use crate::contracts::rendering::{BORDER_WIDTH, OPACITY};
use crate::frontend::scene::handover::HANDOVER;
use crate::frontend::scene::layout::CardCorners;
use crate::frontend::scene::lighthouse::{EdgeFrame, FOLD, dock};
use crate::frontend::scene::{BackPanel, InstanceRaw};

use super::layout_helpers::{SCRIM, linear4};
use super::model::{RebuildCtx, RebuildSinks, SceneCore};

impl SceneCore {
    pub fn flip_back(&mut self, count: usize) {
        self.land_glide(count);
        self.drop_glide();
        self.lighthouse.swap = None;
        self.toggle_flip(self.current);
    }

    pub(super) fn back_fold(&self) -> f32 {
        if self.mode.fullscreen() && self.card.flipped.is_some() { self.card.flip.x } else { 0.0 }
    }

    fn back_open(&self) -> f32 {
        let shut = if self.handover() == Handover::Home {
            self.chrome_shut(HANDOVER.chrome)
        } else {
            self.exit_clock().filter(|clock| clock.revealing).map_or(0.0, |clock| clock.reveal)
        };
        self.back_fold() * (1.0 - shut)
    }

    pub(super) fn dim_behind_back(&self, sinks: &mut RebuildSinks<'_>) {
        let alpha = FOLD.dim * self.back_open();
        if alpha <= 0.0 {
            return;
        }
        let [vw, vh] = [self.viewport.0, self.viewport.1];
        sinks.instances.push(InstanceRaw {
            rect: [vw * 0.5, vh * 0.5, vw * 0.5, vh * 0.5],
            fill: linear4(SCRIM, alpha),
            params: [0.0, 0.0, 1.0, 0.0],
            ..Default::default()
        });
    }

    pub(super) fn back_clear(&self) -> f32 {
        1.0 - FOLD.rise(self.back_fold())
    }

    pub(super) fn shut_back(&mut self, store: Option<u32>, list: &[u32]) {
        if self.card.flipped.is_none() {
            return;
        }
        let Some(kept) = store.and_then(|store| list.iter().position(|&item| item == store)) else {
            self.card.flip.snap(0.0);
            self.card.flipped = None;
            return;
        };
        self.card.flipped = Some(kept);
        self.close_flip();
    }

    pub(super) fn place_back(
        &mut self,
        ctx: &mut RebuildCtx<'_>,
        sinks: &mut RebuildSinks<'_>,
        frame: &EdgeFrame,
        hub: f32,
    ) {
        let Some(&store) = self.card.flipped.and_then(|idx| ctx.filtered.get(idx)) else {
            return;
        };
        let rise = FOLD.rise(self.back_open());
        let params = self.xp.lighthouse;
        let screen = [self.viewport.0, self.viewport.1];
        let dock = dock(frame, screen, hub, rise);
        let corners = CardCorners::default();
        let alpha = (rise * FOLD.fade).min(1.0);
        if rise > 0.0 {
            let rect = dock.shown;
            let mut body = self.body_instance(
                ctx,
                sinks.wanted,
                store as usize,
                rect,
                corners,
                0.0,
                0.0,
                true,
            );
            self.pin_to_screen(&mut body, rect);
            self.sharpen(&mut body, ctx, store);
            let [_, _, hw, hh] = rect;
            body.params[BORDER_WIDTH] = params.borders.fitted(hw, hh).selected;
            body.params[OPACITY] = alpha;
            body.border = linear4(ctx.palette.primary, rise);
            sinks.instances.push(body);
        }
        let [cx, cy, hw, hh] = dock.full;
        let panel =
            self.make_back_panel(ctx, store as usize, cx, cy, hw, hh, 0.0, 0.0, corners, alpha);
        self.card.pending_back = Some(BackPanel { unfurled: Some(dock.shown), ..panel });
    }
}
