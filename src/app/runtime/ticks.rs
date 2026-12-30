use std::time::{Duration, Instant};

use serde_json::json;

use crate::app::scene::{FrameDemand, RebuildCtx};
use crate::domain::library::catalog::WallpaperKind;
use crate::frontend::scene::layout::Mode;

use super::super::{App, Pending, TOAST_MS};

const PREHEAT_DEBOUNCE: Duration = Duration::from_millis(120);

pub(in crate::app) fn studio_deadline(
    now: Instant,
    studio: &crate::domain::studio::Studio,
) -> Option<Instant> {
    (studio.mode_choice == crate::domain::studio::ModeChoice::ByTime).then(|| {
        let (effective, wait) = crate::infrastructure::theme::studio_time();
        if studio.mode == effective { now + wait } else { now }
    })
}

impl App {
    pub(in crate::app) fn schedule_frame(&mut self) {
        if self.runtime_state.stashed
            || self.scene.viewport.0 <= 0.0
            || self.scene.viewport.1 <= 0.0
        {
            self.clear_animation_phase();
            self.runtime_state.frame_clock.schedule(None);
            return;
        }
        let now = self.runtime_state.clock.now();
        let deadline = if self.animating() {
            let interval = self.tick_interval();
            let deadline = crate::app::scene::rephase_animation_deadline(
                self.runtime_state.next_animation_tick,
                self.runtime_state.animation_interval,
                interval,
                self.runtime_state.last_tick,
                now,
            );
            self.runtime_state.next_animation_tick = Some(deadline);
            self.runtime_state.animation_interval = Some(interval);
            Some(deadline)
        } else {
            self.clear_animation_phase();
            let toast = self.runtime_state.toast.as_ref().map(|(_, since)| {
                let fade_ms =
                    self.motion_profile().duration_ms(crate::frontend::animation::MotionTier::Slow)
                        as u128;
                let wait_ms = TOAST_MS.saturating_sub(fade_ms) as u64;
                (*since + Duration::from_millis(wait_ms)).max(now)
            });
            let studio = self
                .panels
                .colour_studio
                .as_ref()
                .and_then(|studio| studio_deadline(now, &studio.model));
            let minute = self.panels.strand.as_ref().and_then(|strand| strand.minute);
            [
                self.scene.preview_deadline(),
                self.scene.exit_deadline(),
                crate::app::helpers::handover::deadline(self),
                self.scene.sharp_due(),
                self.scene.planes_deadline(),
                toast,
                crate::app::helpers::upgrade::deadline(self),
                studio,
                minute,
                self.tags.value_due(),
            ]
            .into_iter()
            .flatten()
            .min()
        };
        self.runtime_state.frame_clock.schedule(deadline);
    }

    fn clear_animation_phase(&mut self) {
        self.runtime_state.next_animation_tick = None;
        self.runtime_state.animation_interval = None;
        self.preview_resources.render_loop_active = false;
    }

    pub(in crate::app) fn retick(&mut self) {
        if self.runtime_state.stashed
            || self.scene.viewport.0 <= 0.0
            || self.scene.viewport.1 <= 0.0
        {
            return;
        }
        let now = self.runtime_state.clock.now();
        if !crate::app::scene::retick_due(
            self.preview_resources.render_loop_active,
            self.runtime_state.last_tick,
            now,
            self.tick_interval(),
        ) {
            return;
        }
        self.run_tick(now);
    }

    pub(in crate::app) fn detail_open(&self) -> bool {
        !matches!(self.scene.mode, Mode::Slices | Mode::Depth) && self.scene.flip_open()
    }

    pub(in crate::app) fn hand_grabs(&self) -> bool {
        self.scene.mode == Mode::Hand && self.scene.flipped().is_none() && !self.tags.mode
    }

    pub(in crate::app) fn wants_transition_preview(&self) -> bool {
        let transition_section = crate::frontend::settings::is_transition_preview_section(
            self.panels.settings.open_section,
        );
        let settings = self.panels.settings.open
            && transition_section
            && self.config.flag_default_true(skwd_config::keys::transition::PREVIEW);
        (self.studio_plays() || settings)
            && self.config.flag_default_true(skwd_config::keys::transition::ENABLED)
    }

    pub(in crate::app) fn studio_plays(&self) -> bool {
        self.panels.arrange.as_ref().is_some_and(|session| {
            let studio = &session.editor.studio;
            studio.playing && studio.object == crate::frontend::arrange::Object::Transitions
        })
    }

    pub(in crate::app) fn studio_previews(&self) -> bool {
        self.studio_plays() && self.panels.transition_preview.frame.is_some()
    }

    pub(in crate::app) fn animating(&self) -> bool {
        self.frame_demand() != FrameDemand::Idle || self.wants_transition_preview()
    }

    pub(in crate::app) fn tick_interval(&self) -> std::time::Duration {
        let base = self.config.frame_interval();
        let demand = self.frame_demand();
        let demand_interval = match demand {
            FrameDemand::Idle | FrameDemand::Motion | FrameDemand::Direct => base,
            FrameDemand::Preview => base.max(Duration::from_secs_f32(1.0 / 30.0)),
            FrameDemand::Passive => base.max(Duration::from_secs_f32(1.0 / 20.0)),
        };
        if self.wants_transition_preview() {
            let preview_interval = self.config.transition_preview_interval().max(base);
            if demand == FrameDemand::Idle {
                return preview_interval;
            }
            return demand_interval.min(preview_interval);
        }
        demand_interval
    }

    #[expect(clippy::too_many_lines, reason = "frame demand scheduling algorithm")]
    fn frame_demand(&self) -> FrameDemand {
        let mut demand = self.scene.frame_demand();
        if self
            .source_browser
            .browser
            .as_ref()
            .is_some_and(|browser| browser.view.media.loading || browser.view.details_loading)
        {
            demand = demand.max(FrameDemand::Passive);
        }
        if self.source_browser.browser.is_some() && self.source_browser.media.handles.len() > 1 {
            demand = demand.max(FrameDemand::Preview);
        }
        if self.source_browser.media.cards.visible {
            demand = demand.max(FrameDemand::Preview);
        }
        if self
            .runtime_state
            .demo
            .as_ref()
            .is_some_and(|session| session.scroll_rate.abs() > f32::EPSILON)
        {
            demand = demand.max(FrameDemand::Direct);
        }
        if self.theme.hover_since.is_some()
            || self.theme.job_pending.is_some()
            || self
                .source_browser
                .browser
                .as_ref()
                .is_some_and(crate::frontend::browser::Browser::busy)
        {
            demand = demand.max(FrameDemand::Passive);
        }
        if !self.theme.fade_t.settled()
            || (self.scene.lighthouse_dial().is_some() && self.toast_rise() < 1.0)
            || self.runtime_state.toast.as_ref().is_some_and(|(_, since)| {
                let fade_ms =
                    self.motion_profile().duration_ms(crate::frontend::animation::MotionTier::Slow)
                        as u128;
                since.elapsed().as_millis() + fade_ms >= TOAST_MS
            })
            || self.source_browser.browser.as_ref().is_some_and(|br| {
                (br.session.preview.is_some() && self.source_browser.preview_animation < 1.0)
                    || self.source_browser.preview_closing
                    || br.view.thumb_fades.values().any(|spring| !spring.settled())
                    || br.view.hover_fades.values().any(|spring| !spring.settled())
            })
        {
            demand = demand.max(FrameDemand::Preview);
        }
        if crate::app::update::arrange::animating(self)
            || (self.tags.cloud_open && !self.tags.cloud_entrance.settled())
            || (self.panels.settings.open && !self.panels.settings.entrance.settled())
            || (self.panels.settings.open && !self.panels.settings.tab_anim.settled())
            || (self.panels.settings.open && !self.panels.settings.emblem_anim.settled())
            || (self.panels.settings.open && !self.panels.settings.section_anim.settled())
            || (self.panels.settings.open && !self.panels.settings.control_anim.settled())
            || (self.panels.settings.open && self.panels.settings.sections_animating())
            || ((self.panels.settings.open || self.panels.effects.is_some())
                && self.panels.settings.bars_animating())
            || self
                .panels
                .schedule
                .as_ref()
                .is_some_and(crate::frontend::schedule_editor::ScheduleEditor::animating)
            || self
                .panels
                .effects
                .as_ref()
                .is_some_and(crate::frontend::effects::Effects::animating)
            || self
                .panels
                .audio
                .as_ref()
                .is_some_and(crate::frontend::audio_panel::AudioPanel::animating)
            || self
                .panels
                .theme_designer
                .as_ref()
                .is_some_and(crate::frontend::theme_designer::ThemeDesigner::animating)
            || self
                .panels
                .colour_studio
                .as_ref()
                .is_some_and(crate::frontend::colour_studio::ColourStudio::animating)
            || self.panels.strand.as_ref().is_some_and(crate::frontend::strand::Strand::animating)
            || crate::app::helpers::modal::moving(self, self.runtime_state.clock.now())
            || (self.source_browser.browser.is_some() && !self.source_browser.entrance.settled())
            || self.chrome.filter_bar_animating()
        {
            demand = demand.max(FrameDemand::Motion);
        }
        if !self.tags.cloud_scroll.settled()
            || !self.chrome.bar.menu_scroll.settled()
            || self.chrome.pane_scrolls.values().any(|pane| !pane.spring.settled() || pane.dirty)
            || (self.source_browser.browser.is_some()
                && !self.source_browser.wall.filtered.is_empty()
                && self.source_browser.wall.scene.is_animating())
            || (demand != FrameDemand::Idle
                && self.runtime_state.clock.now().duration_since(self.input.last_activity)
                    < Duration::from_millis(120))
        {
            demand = FrameDemand::Direct;
        }
        demand
    }

    pub(in crate::app) fn tick_browser_anim(&mut self, dt: f32) {
        if self.source_browser.browser.is_none() {
            return;
        }
        let (
            count,
            loading,
            has_unready,
            preview,
            preview_loading,
            page,
            last_page,
            busy,
            page_failed,
        ) = {
            let br = self.source_browser.browser.as_ref().unwrap();
            (
                br.session.items.len(),
                br.session.loading,
                br.thumbs_pending(),
                br.session.preview.is_some(),
                br.preview_loading(),
                br.session.page,
                br.session.last_page,
                br.transfer_busy(),
                br.session.page_failed,
            )
        };

        self.source_browser.entrance.tick(dt);
        if loading || preview_loading || busy {
            self.source_browser.spinner_phase =
                (self.source_browser.spinner_phase + dt * 6.0) % std::f32::consts::TAU;
        }
        if has_unready || loading {
            self.source_browser.shimmer_phase =
                (self.source_browser.shimmer_phase + dt * 0.8) % 1.0;
        }
        self.tick_preview_anim(dt, preview);

        let hover_fading = {
            let br = self.source_browser.browser.as_mut().unwrap();
            br.view.thumb_fades.retain(|_, spring| {
                spring.tick(dt);
                !spring.settled()
            });
            br.view.hover_fades.retain(|_, spring| {
                spring.tick(dt);
                !(spring.settled() && spring.target <= 0.0)
            });
            br.view.hover_fades.values().any(|spring| !spring.settled())
        };
        if hover_fading {
            self.source_browser.wall.scene.touch();
        }

        let visible_end = self.source_browser.wall.scene.visible_range().1;
        if !loading && !page_failed && page < last_page && count > 0 && visible_end + 8 >= count {
            self.run_browser_search(true);
        }
    }

    fn tick_preview_anim(&mut self, dt: f32, preview: bool) {
        let rate = 1_000.0
            / self.source_browser.motion.duration_ms(crate::frontend::animation::MotionTier::Fast);
        if self.source_browser.preview_closing {
            self.source_browser.preview_animation =
                (self.source_browser.preview_animation - dt * rate).max(0.0);
            if self.source_browser.preview_animation <= 0.0 {
                self.source_browser.preview_closing = false;
                if let Some(br) = self.source_browser.browser.as_mut() {
                    br.session.preview = None;
                }
            }
        } else if preview && self.source_browser.preview_animation < 1.0 {
            self.source_browser.preview_animation =
                (self.source_browser.preview_animation + dt * rate).min(1.0);
        }
    }

    pub(in crate::app) fn preheat_focused(&mut self, now: Instant) {
        if !self.config.video_preview_enabled() || self.config.battery_saver_active() {
            let _ = self.library_session.preheat.poll(None, now, PREHEAT_DEBOUNCE);
            return;
        }
        let fidx = self.scene.hover.unwrap_or(self.scene.current);
        let target = self
            .library_session
            .filtered
            .get(fidx)
            .and_then(|&sidx| self.library_session.library.catalog().items.get(sidx as usize))
            .filter(|item| item.kind == WallpaperKind::Video && !item.path.is_empty())
            .map(|item| item.path.as_str());
        if let Some(path) = self.library_session.preheat.poll(target, now, PREHEAT_DEBOUNCE) {
            self.daemon.client.call("wall.preheat", json!({ "path": path }));
        }
    }

    fn request_tall_thumb(&mut self) {
        if self.scene.mode != Mode::Hand || !self.scene.hand_reveal_open() {
            return;
        }
        let Some(&store) = self.library_session.filtered.get(self.scene.current) else {
            return;
        };
        let Some(item) = self.library_session.library.catalog().items.get(store as usize) else {
            return;
        };
        if !item.is_tall() || !self.scene.tall_needs(store as usize) {
            return;
        }
        let video = item.effective_kind() == WallpaperKind::Video;
        let source = if video && !item.video_file.is_empty() {
            item.video_file.clone()
        } else {
            item.path.clone()
        };
        crate::infrastructure::preview::ensure_tall(
            store as usize,
            source,
            item.thumb.clone(),
            video,
            self.preview_resources.decoder.clone(),
        );
    }

    pub(in crate::app) fn run_tick(&mut self, now: Instant) {
        self.sync_browser_media(now);
        crate::app::update::drive_transition_preview(self);
        self.scene.input_idle =
            now.duration_since(self.input.last_activity) > std::time::Duration::from_secs(60);
        crate::zone!("run_tick");
        if !self.preview_resources.render_loop_active {
            self.runtime_state.metrics.rest();
        }
        let since = crate::app::scene::tick_origin(
            self.preview_resources.render_loop_active,
            self.runtime_state.last_tick,
            self.runtime_state.next_animation_tick,
            now,
        );
        let dt = crate::app::scene::tick_step(since, now);
        self.runtime_state.last_tick = Some(now);
        self.tick_demo_scroll(dt);
        let apply_done = if let Some(eff) = self.panels.effects.as_mut() {
            eff.tick(dt);
            eff.apply_finished()
        } else {
            false
        };
        if apply_done && let Some(eff) = self.panels.effects.take() {
            for path in eff.discardable_previews() {
                self.discard_effect_preview(&path);
            }
            crate::app::warm::exit_picker(self);
        }
        if let Some(panel) = self.panels.audio.as_mut() {
            panel.tick(dt);
        }
        if let Some(designer) = self.panels.theme_designer.as_mut() {
            designer.tick(dt);
        }
        match self.panels.colour_studio.as_mut() {
            Some(studio) => {
                let clock = match self.runtime_state.studio_clock {
                    Some((due, mode)) if now < due => mode,
                    _ => {
                        let (mode, wait) = crate::infrastructure::theme::studio_time();
                        self.runtime_state.studio_clock = Some((now + wait, mode));
                        mode
                    }
                };
                studio.set_time_mode(clock);
                studio.tick(dt);
            }
            None => self.runtime_state.studio_clock = None,
        }
        crate::app::update::strand::tick(self, now, dt);
        crate::app::helpers::modal::settle(self, now);
        crate::app::helpers::upgrade::expire(self, now);
        let t0 = Instant::now();
        {
            crate::zone!("preheat");
            self.preheat_focused(now);
        }
        self.request_tall_thumb();
        {
            crate::zone!("browser_anim");
            self.tick_browser_anim(dt);
        }
        {
            crate::zone!("tick_overlays");
            self.tick_overlays(dt);
        }
        {
            crate::zone!("theme_preview");
            self.update_theme_preview(now, dt);
        }
        if let Some(item) = self
            .scene
            .flipped()
            .and_then(|index| self.library_session.filtered.get(index))
            .and_then(|&index| self.library_session.library.catalog().items.get(index as usize))
        {
            use crate::frontend::scene::RemovalAction;
            let pending = self.daemon.pending.values().find_map(|request| {
                if let Pending::RemoveWallpaper { key, unsubscribe } = request
                    && key == &item.key
                {
                    Some(*unsubscribe)
                } else {
                    None
                }
            });
            let action = match pending {
                Some(true) => RemovalAction::Unsubscribing,
                Some(false) => RemovalAction::Deleting,
                None if item.steam_subscribed => self
                    .unsubscribe_block()
                    .map_or(RemovalAction::Unsubscribe, RemovalAction::UnsubscribeBlocked),
                None if item.steam_confirmation_required => RemovalAction::SteamStatusUnknown,
                None => RemovalAction::Delete,
            };
            self.scene.set_removal_action(action);
        }
        let was_fading = !self.scene.chrome_settled();
        {
            crate::zone!("scene_tick");
            self.scene.loop_around = self.config.loop_around();
            self.scene.sync_clock(since);
            let edge = self.scene.xp.lighthouse.edge;
            crate::app::helpers::sharp::resized(self);
            self.scene.tick(
                now,
                RebuildCtx {
                    catalog: self.library_session.library.catalog(),
                    filtered: &self.library_session.filtered,
                    atlas: &mut self.preview_resources.atlas,
                    pool: &self.preview_resources.decoder,
                    palette: &self.theme.palette,
                    uploads: &self.preview_resources.uploads,
                    hover_fades: None,
                },
            );
            if self.scene.take_portrait() {
                crate::app::helpers::handover::shoot(self);
            }
            crate::app::helpers::handover::expire(self, now);
            crate::app::warm::hide_when_due(self);
            if self.scene.take_exit_give_up() {
                crate::app::helpers::lighthouse::unanswered(self);
            }
            crate::app::helpers::sharp::poll(self, now);
            crate::app::helpers::footage::poll(self);
            crate::app::update::arrange::follow(self);
            if self.scene.xp.lighthouse.edge != edge {
                self.chrome.bar.cache.repaint();
            }
        }
        if self.source_browser.browser.is_some() {
            crate::zone!("browser_wall_tick");
            let hover_fades = self.source_browser.browser.as_ref().map(|br| &br.view.hover_fades);
            let gp = self.source_browser.wall.layout_grid();
            let (_, _, width, height) = crate::frontend::browser::wall_aperture_dims(
                self.scene.viewport,
                gp,
                self.config.ui_scale(),
            );
            self.source_browser.wall.set_viewport(width, height);
            self.source_browser.wall.scene.sync_clock(since);
            self.source_browser.wall.scene.tick(
                now,
                RebuildCtx {
                    catalog: &self.source_browser.wall.catalog,
                    filtered: &self.source_browser.wall.filtered,
                    atlas: &mut self.source_browser.wall.atlas,
                    pool: &self.source_browser.wall.decoder,
                    palette: &self.theme.palette,
                    uploads: &self.source_browser.wall.uploads,
                    hover_fades,
                },
            );
            self.source_browser.wall.chrome_cache.clear();
        }
        {
            crate::zone!("flush_filter");
            self.flush_pending_filter();
        }
        if was_fading || !self.scene.chrome_settled() {
            self.chrome.bar.cache.repaint();
            self.chrome.cache.clear();
        }
        if self.scene.lighthouse_dial().is_some()
            && (self.scene.is_animating() || !self.tags.cloud_entrance.settled())
        {
            self.chrome.bar.cache.repaint();
        }
        {
            crate::zone!("metrics_frame");
            self.runtime_state.metrics.on_frame(
                now,
                t0.elapsed(),
                self.scene.render.instances.len(),
            );
        }
        let sig = {
            crate::zone!("chrome_sig");
            crate::frontend::ui::chrome_signature(
                &self.scene.render.chrome,
                self.scene.render.back.as_ref(),
                &self.theme.palette,
            )
        };
        if sig != self.chrome.signature {
            self.chrome.signature = sig;
            self.chrome.cache.clear();
        }
        if let Some((_, since)) = &self.runtime_state.toast
            && now.duration_since(*since).as_millis() >= TOAST_MS
        {
            self.runtime_state.toast = None;
        }
        if self.runtime_state.toast.is_none() {
            self.scene.end_stranded();
            crate::app::warm::hide_when_due(self);
        }
        let animating = self.animating();
        let interval = self.tick_interval();
        crate::app::scene::record_animation_tick(
            animating,
            &mut self.runtime_state.next_animation_tick,
            &mut self.runtime_state.animation_interval,
            now,
            interval,
        );
        self.preview_resources.render_loop_active = animating;
        crate::frame_mark!();
    }

    pub(in crate::app) fn tick_demo_scroll(&mut self, dt: f32) {
        let rate = self.runtime_state.demo.as_ref().map_or(0.0, |session| session.scroll_rate);
        if rate.abs() <= f32::EPSILON || !matches!(self.scene.mode, Mode::Slices | Mode::Sandy) {
            return;
        }
        self.scene.slice_scroll(rate * dt, self.library_session.filtered.len());
    }

    fn tick_overlays(&mut self, dt: f32) {
        crate::app::update::arrange::tick(self, dt);
        if self.chrome.tick_filter_bar(dt) {
            self.chrome.bar.cache.repaint();
        }
        if self.panels.settings.open {
            self.panels.settings.entrance.tick(dt);
        }
        if let Some(schedule) = self.panels.schedule.as_mut() {
            schedule.tick(dt);
        }
        if self.tags.cloud_open {
            self.tags.cloud_entrance.tick(dt);
        }
        if !self.tags.cloud_scroll.settled() {
            self.tags.cloud_scroll.tick(dt);
        }
        if !self.chrome.bar.menu_scroll.settled() {
            self.chrome.bar.menu_scroll.tick(dt);
            self.chrome.bar.cache.repaint();
        }
        for pane in self.chrome.pane_scrolls.values_mut() {
            if !pane.spring.settled() {
                pane.spring.tick(dt);
                pane.dirty = true;
            }
        }
        if self.panels.settings.open && !self.panels.settings.tab_anim.settled() {
            self.panels.settings.tab_anim.tick(dt);
        }
        if self.panels.settings.open && !self.panels.settings.emblem_anim.settled() {
            self.panels.settings.emblem_anim.tick(dt);
        }
        if self.panels.settings.open {
            self.panels.settings.section_anim.tick(dt);
            self.panels.settings.control_anim.tick(dt);
            self.panels.settings.tick_sections(dt);
        }
        if self.panels.settings.open || self.panels.effects.is_some() {
            self.panels.settings.tick_bars(dt);
            crate::app::update::settings_background::sync_monitors(self);
        }
    }
}

#[cfg(test)]
#[path = "ticks_studio_time_tests.rs"]
mod studio_time_tests;
