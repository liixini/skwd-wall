use std::sync::PoisonError;

use super::super::atlas;
use super::frame_resources::{
    CANVAS, Drawn, FootageRaw, FramePass, HELD_SIZES, NO_LIVE, PlaneTextures, Target, WHOLE,
    recycle, reuse, shown,
};
use super::model::ScenePipeline;
use super::textures::SlotRaw;
use crate::contracts::rendering::{
    Canvas, Colour, FOOTAGE, FrameLayout, LiveFrame, RendererSnapshot, SharedFeed,
};

pub(super) const PLAYING: usize = 0;
pub(super) const OUTGOING: usize = 1;
pub(super) const CARD: FrameLayout = FrameLayout {
    size: [atlas::NEAR_W, atlas::NEAR_H],
    fill: paper_geom::FillMode::Fill,
    background: paper_geom::Background { color: [0; 3], blur: false },
    span: None,
};

pub(super) struct Showing {
    pub(super) planes: PlaneTextures,
    pub(super) layout: FrameLayout,
    pub(super) colour: Colour,
}

impl ScenePipeline {
    pub(super) fn sync_feed(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        feed: &SharedFeed,
        render: &RendererSnapshot,
    ) {
        let mut shared = feed.lock().unwrap_or_else(PoisonError::into_inner);
        let routed = self
            .live
            .is_some_and(|slot| shared.lanes.iter().any(|lane| lane.canvas == Canvas::Layer(slot)));
        self.fed =
            shared.lanes.iter().any(|lane| matches!(lane.canvas, Canvas::Card | Canvas::Outgoing));
        let due: Vec<_> = shared
            .lanes
            .iter_mut()
            .filter_map(|lane| lane.frame.take().map(|frame| (lane.canvas, frame)))
            .collect();
        drop(shared);
        if !routed {
            self.end_live(device, queue);
        }
        let mut shown = Vec::new();
        for (canvas, frame) in due {
            let (which, layout) = match canvas {
                Canvas::Card => (PLAYING, CARD),
                Canvas::Outgoing => (OUTGOING, CARD),
                Canvas::Layer(slot) => {
                    let size = self.sharp_size();
                    let Some(layout) = render.frame_layout.filter(|layout| layout.size == size)
                    else {
                        continue;
                    };
                    let Some(held) = self.sharp_ids.get_mut(slot as usize) else { continue };
                    *held = None;
                    if self.live != Some(slot) {
                        self.end_live(device, queue);
                        self.live = Some(slot);
                    }
                    (PLAYING, layout)
                }
                Canvas::Bake(slot) => {
                    if self.draw_side(device, queue, slot, &frame, render) {
                        shown.push((frame.token, frame.at));
                    }
                    continue;
                }
            };
            if self.show(device, queue, which, &frame, layout) {
                shown.push((frame.token, frame.at));
            }
        }
        if shown.is_empty() {
            return;
        }
        let anchor = paper_control::monotonic_ms();
        let mut shared = feed.lock().unwrap_or_else(PoisonError::into_inner);
        for (token, at) in shown {
            shared.showed(token, at, anchor);
        }
    }

    fn draw_side(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: u32,
        frame: &LiveFrame,
        render: &RendererSnapshot,
    ) -> bool {
        let size = self.sharp_size();
        let Some(layout) = render.frame_layout.filter(|layout| layout.size == size) else {
            return false;
        };
        let Some(held) = self.sharp_ids.get_mut(slot as usize) else { return false };
        *held = None;
        let (layer, views) = self.slot_views(device, queue, slot);
        let pass = self.frames.get_or_insert_with(|| FramePass::new(device));
        let drawn = Drawn { planes: frame.planes.as_ref(), layout: &layout, blend: frame.blend };
        if !pass.draw(device, queue, &drawn, &Target::Slot(views.each_ref())) {
            return false;
        }
        self.slotted(queue, slot, SlotRaw::yuv(size, frame.planes.colour(), layer));
        true
    }

    fn show(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        which: usize,
        frame: &LiveFrame,
        layout: FrameLayout,
    ) -> bool {
        let prior = self.showing[which].as_ref().map(|held| (held.layout, held.colour));
        let (planes, fresh) = self.canvas(device, which, frame.planes.size());
        let blend = if fresh { 1.0 } else { frame.blend };
        let drawn = Drawn { planes: frame.planes.as_ref(), layout: &layout, blend };
        let pass = self.frames.get_or_insert_with(|| FramePass::new(device));
        if !pass.draw(device, queue, &drawn, &Target::Planes(&planes)) {
            if let Some((layout, colour)) = prior.filter(|_| !fresh) {
                self.showing[which] = Some(Showing { planes, layout, colour });
            } else {
                recycle(&mut self.spare, planes, HELD_SIZES);
            }
            return false;
        }
        let colour = frame.planes.colour();
        if let Some(held) = self.showing[which].replace(Showing { planes, layout, colour }) {
            recycle(&mut self.spare, held.planes, HELD_SIZES);
        }
        self.placed(device, queue, fresh);
        true
    }

    fn canvas(
        &mut self,
        device: &wgpu::Device,
        which: usize,
        size: [u32; 2],
    ) -> (PlaneTextures, bool) {
        if let Some(held) = self.showing[which].take_if(|held| held.planes.size == size) {
            return (held.planes, false);
        }
        if let Some(planes) = reuse(&mut self.spare, size) {
            return (planes, true);
        }
        self.spare.truncate(self.room().saturating_sub(1));
        let pass = self.frames.get_or_insert_with(|| FramePass::new(device));
        (pass.planes(device, size, CANVAS), true)
    }

    fn room(&self) -> usize {
        HELD_SIZES.saturating_sub(self.showing.iter().flatten().count())
    }

    fn placed(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, fresh: bool) {
        self.spare.truncate(self.room());
        if fresh {
            self.rebind(device);
            self.sandy_bind = None;
        }
        self.publish(queue);
    }

    fn end_live(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let Some(slot) = self.live.take() else { return };
        let size = self.sharp_size();
        let target =
            ((slot as usize) < self.sharp_ids.len()).then(|| self.slot_views(device, queue, slot));
        let mut baked = None;
        if let (Some(pass), Some(showing), Some((layer, views))) =
            (&mut self.frames, &self.showing[PLAYING], &target)
            && showing.layout.size == size
        {
            pass.bake(device, queue, showing, views.each_ref());
            baked = Some(SlotRaw::yuv(size, showing.colour, *layer));
        }
        if let Some(raw) = baked {
            self.slotted(queue, slot, raw);
        }
        self.publish(queue);
    }

    pub(super) fn drop_live(&mut self, queue: &wgpu::Queue, slot: Option<u32>) {
        if self.live.is_some() && (slot.is_none() || self.live == slot) {
            self.live = None;
            self.publish(queue);
        }
    }

    pub(super) fn freeze_outgoing(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let Some(playing) = self.showing[PLAYING].take() else { return };
        if let Some(outgoing) = self.showing[OUTGOING].replace(playing) {
            recycle(&mut self.spare, outgoing.planes, HELD_SIZES);
        }
        self.placed(device, queue, true);
    }

    pub(super) fn prune_footage(&mut self, device: &wgpu::Device, render: &RendererSnapshot) {
        if !render.keep_planes {
            self.spare.clear();
        }
        if self.showing.iter().all(Option::is_none)
            || render.playing
            || self.live.is_some()
            || self.fed
        {
            return;
        }
        let card = render.instances.iter().any(|instance| instance.misc[0] == FOOTAGE);
        let sandy = render.sandy.is_some_and(|sandy| sandy.video_in > 0.0 || sandy.video_out > 0.0);
        if card || sandy {
            return;
        }
        let showing = std::mem::take(&mut self.showing);
        if render.keep_planes {
            for held in showing.into_iter().flatten() {
                recycle(&mut self.spare, held.planes, HELD_SIZES);
            }
        }
        self.rebind(device);
        self.sandy_bind = None;
    }

    pub(super) fn footage_planes(&self, which: usize) -> [&wgpu::Texture; 2] {
        self.showing[which]
            .as_ref()
            .map_or(self.blank.each_ref(), |held| [&held.planes.luma, &held.planes.chroma])
    }

    fn publish(&self, queue: &wgpu::Queue) {
        let mut raw = FootageRaw::default();
        for (slot, held) in raw.shown.iter_mut().zip(&self.showing) {
            if let Some(held) = held {
                *slot = shown(held.planes.size, &held.layout, WHOLE, held.colour);
            }
        }
        raw.live[0] = self.live.map_or(NO_LIVE, |slot| slot as i32);
        queue.write_buffer(&self.footage, 0, bytemuck::bytes_of(&raw));
    }
}
