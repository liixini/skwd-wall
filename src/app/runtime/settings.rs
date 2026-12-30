use crate::app::state::KeyedPlan;
use crate::contracts::settings::FolderKind;
use crate::contracts::settings::keys::library::{PROFILES, profile::NAME};
use crate::frontend::scene::Planned;
use crate::frontend::settings;

use super::super::{
    App, EFFECT_NAMES, Pending, WE_THUMBNAILS_TASK, browser_wall_params, layout_params,
};

impl App {
    pub(in crate::app) fn flipped_pin_key(&self) -> Option<&str> {
        let index = self.scene.flip_open().then(|| self.scene.flipped()).flatten()?;
        let source = *self.library_session.filtered.get(index)? as usize;
        let item = self.library_session.library.catalog().items.get(source)?;
        crate::app::scene::SceneCore::drawing_key(item)
    }

    pub(in crate::app) fn adopt_drawing_status(&mut self, status: wall_proto::drawing::Status) {
        crate::app::helpers::upgrade::status(self, &status);
        let card_open = self.flipped_pin_key() == Some(status.key.as_str());
        let previous = self.daemon.drawing.as_ref();
        let finished = card_open
            && previous.is_some_and(|previous| {
                previous.key == status.key
                    && previous.active_key == status.key
                    && previous.phase == wall_proto::drawing::Phase::Preparing
                    && previous.phase != status.phase
            });
        let repinned = previous.is_none_or(|previous| previous.pinned != status.pinned);
        let phased = previous.is_none_or(|previous| previous.phase != status.phase);
        let error = card_open
            .then_some(status.error.as_deref())
            .flatten()
            .filter(|error| !error.is_empty())
            .filter(|_| {
                matches!(
                    status.phase,
                    wall_proto::drawing::Phase::Failed | wall_proto::drawing::Phase::Paused
                )
            })
            .filter(|error| {
                !previous.is_some_and(|previous| {
                    previous.key == status.key
                        && previous.phase == status.phase
                        && previous.error.as_deref() == Some(*error)
                })
            })
            .map(|error| {
                status
                    .skipped
                    .and_then(|reason| settings::drawing_skip_detail(reason, Some(error)))
                    .unwrap_or_else(|| error.to_owned())
            });
        let phase = status.phase;
        let key = status.key.clone();
        self.daemon.drawing = Some(status);
        if finished {
            self.request_plan(key);
        }
        if phased && self.coverage_wanted() {
            self.request_coverage();
        }
        if repinned && self.panels.settings.open {
            self.seed_place_inputs();
        }
        let changed = card_open && self.refresh_card_transition();
        let has_error = error.is_some();
        if let Some(error) = error {
            if phase == wall_proto::drawing::Phase::Paused {
                self.show_toast(crate::i18n::tr_args!(crate::app::constants::DRAWING_CARD_STOPPED, error => error));
            } else {
                self.show_toast(crate::i18n::tr_args!(crate::app::constants::DRAWING_CARD_FAILED, error => error));
            }
        }
        if changed || has_error || self.panels.settings.open {
            self.retick();
        }
    }

    pub(in crate::app) fn refresh_card_transition(&mut self) -> bool {
        let Some(key) = self.flipped_pin_key().map(str::to_owned) else {
            return false;
        };
        let plan = self.daemon.plan.as_ref().filter(|plan| plan.key == key);
        let planned = match plan {
            None => Planned::Waiting,
            Some(KeyedPlan { plan: None, .. }) => Planned::Failed,
            Some(KeyedPlan { plan: Some(plan), .. }) => Planned::Ready(plan),
        };
        let status = self.daemon.drawing.as_ref().filter(|status| status.key == key);
        let state = crate::frontend::scene::CardTransition::read(planned, status);
        let prepare = crate::frontend::scene::CardPrepare::read(status);
        let text = self.scene.set_card_text(&key, status.and_then(|status| status.text.clone()));
        let transition = self.scene.set_card_transition(&key, state);
        self.scene.set_card_prepare(&key, prepare) || transition || text
    }

    pub(in crate::app) fn adopt_plan(
        &mut self,
        key: String,
        plan: Option<wall_proto::transitions::Plan>,
    ) {
        let again = self.daemon.again.plan.take_if(|wanted| *wanted == key);
        self.daemon.plan = Some(KeyedPlan { key, plan });
        let changed = self.refresh_card_transition();
        if changed || self.panels.settings.open {
            self.retick();
        }
        if let Some(key) = again {
            self.request_plan(key);
        }
    }

    pub(in crate::app) fn adopt_coverage(&mut self, coverage: settings::Counted) {
        self.daemon.coverage = Some(coverage);
        if self.panels.settings.open {
            self.retick();
        }
        if std::mem::take(&mut self.daemon.again.coverage) {
            self.request_coverage();
        }
    }

    pub(in crate::app) fn request_plan(&mut self, key: String) {
        if key.is_empty() {
            return;
        }
        let waiting = self.daemon.pending.values().any(
            |pending| matches!(pending, Pending::TransitionPlan { key: asked } if *asked == key),
        );
        if waiting {
            self.daemon.again.plan = Some(key);
            return;
        }
        self.call_tracked(
            wall_proto::rpc::TRANSITION_PLAN,
            serde_json::json!(wall_proto::transitions::PlanRequest { key: key.clone() }),
            Pending::TransitionPlan { key },
        );
    }

    pub(in crate::app) fn coverage_wanted(&self) -> bool {
        self.panels.settings.open
            && self.panels.settings.tab == settings::page::WALLPAPERS_PREPARATION
    }

    pub(in crate::app) fn request_coverage(&mut self) {
        if self.daemon.pending.values().any(|pending| *pending == Pending::DrawingCoverage) {
            self.daemon.again.coverage = true;
            return;
        }
        self.call_tracked(
            wall_proto::rpc::DRAWING_COVERAGE,
            serde_json::json!({}),
            Pending::DrawingCoverage,
        );
    }

    pub(in crate::app) fn drawing_view_keys(&self) -> impl Iterator<Item = &str> {
        self.library_session
            .filtered
            .iter()
            .filter_map(|&index| self.library_session.library.catalog().items.get(index as usize))
            .filter_map(crate::app::scene::SceneCore::drawing_key)
    }

    pub(in crate::app) fn drawing_view_count(&self) -> usize {
        let open = self
            .panels
            .settings
            .open_section
            .is_some_and(|section| section.key == crate::frontend::settings::PREPARING_SECTION);
        let viewing = self.config.str_path(skwd_config::keys::drawing::SCOPE)
            == skwd_config::keys::drawing::SCOPE_VIEW;
        if open || viewing { self.drawing_view_keys().count() } else { 0 }
    }

    fn drawing_job(&self) -> settings::DrawingJob {
        let running = self.drawing_task().is_some_and(|task| task.state.is_active());
        settings::DrawingJob { running }
    }

    pub(in crate::app) fn prepare_library(&mut self) {
        let exclude = self.config.str_path(skwd_config::keys::drawing::LIBRARY_EXCLUDE);
        self.call_tracked(
            wall_proto::rpc::DRAWING_PREPARE,
            serde_json::json!(wall_proto::drawing::PrepareRequest {
                library: true,
                exclude: wall_proto::drawing::CacheSide::parse(&exclude),
                ..Default::default()
            }),
            Pending::DrawingAction,
        );
    }

    pub(in crate::app) fn drawing_task(&self) -> Option<&crate::contracts::daemon::TaskStatus> {
        self.daemon.tasks.values().find(|task| task.id == wall_proto::drawing::TASK)
    }

    pub(in crate::app) fn drawing_selection(&self) -> Option<&str> {
        self.selected_wallpaper().map(|wallpaper| wallpaper.key.as_str())
    }

    fn selected_wallpaper(&self) -> Option<&crate::domain::library::catalog::Wallpaper> {
        let index = self.scene.flipped().unwrap_or_else(|| self.acting());
        let catalog = *self.library_session.filtered.get(index)? as usize;
        let wallpaper = self.library_session.library.catalog().items.get(catalog)?;
        crate::app::scene::SceneCore::drawing_key(wallpaper).map(|_| wallpaper)
    }

    fn selected_plan(&self) -> Option<&wall_proto::transitions::Plan> {
        let key = self.drawing_selection()?;
        self.daemon.plan.as_ref().filter(|plan| plan.key == key)?.plan.as_ref()
    }

    pub(in crate::app) fn request_drawing_status(&mut self) {
        let key = self.drawing_selection().unwrap_or_default().to_string();
        let request = self.call_tracked(
            wall_proto::rpc::DRAWING_STATUS,
            serde_json::json!(wall_proto::drawing::KeyRequest { key: key.clone(), output: None }),
            Pending::DrawingStatus,
        );
        if request == 0 {
            self.scene.clear_card_transition();
        }
        self.request_plan(key);
    }

    pub(in crate::app) fn outdoor_mode(&self) -> bool {
        self.config.flag_default_config(skwd_config::keys::weather::ENABLED)
            && self.config.str_path(skwd_config::keys::weather::SOURCE)
                == skwd_config::keys::weather::SOURCE_OUTDOORS
    }

    pub(in crate::app) fn outdoor_location_key(&self) -> String {
        wall_proto::weather_location_key(
            &skwd_config::locale(self.config.root()),
            skwd_config::num_at(self.config.root(), skwd_config::keys::schedule::LATITUDE, 0.0),
            skwd_config::num_at(self.config.root(), skwd_config::keys::schedule::LONGITUDE, 0.0),
        )
    }

    pub(in crate::app) fn weather_pending(&self) -> bool {
        self.daemon.pending.values().any(|pending| *pending == Pending::WeatherAction)
    }

    pub(in crate::app) fn settings_runtime_status(&self) -> settings::RuntimeStatus<'_> {
        settings::RuntimeStatus {
            outputs: &self.daemon.output_names,
            statuses: &self.daemon.output_statuses,
            previews: Some(&self.daemon.output_wallpaper_art),
            pictures: Some(&self.panels.settings.pictures),
            library_watch: self.daemon.library_watch.as_ref(),
            playback: Some(&self.daemon.playback),
            app_themes: self.daemon.app_themes.as_ref(),
            weather: self.daemon.weather.as_ref(),
            weather_pending: self.weather_pending(),
            playlists: &self.daemon.weather_playlists,
            sddm_themes: &self.panels.settings.sddm_themes,
            drawing: self.daemon.drawing.as_ref(),
            drawing_selection: self.selected_wallpaper(),
            drawing_view_count: self.drawing_view_count(),
            drawing_job: self.drawing_job(),
            coverage: self.daemon.coverage.as_ref(),
            plan: self.selected_plan(),
            connected: self.daemon.connected,
            we_assets_missing: self.panels.settings.we_assets_missing,
            palette: self.theme.colors.as_ref(),
            bar_buttons: self.panels.arrange.as_ref().map_or(&[], |session| &session.buttons),
            display: self.panels.settings.display.as_deref().and_then(|name| {
                let at = self.daemon.output_statuses.iter().position(|out| out.name == name)?;
                u8::try_from(at).ok()
            }),
        }
    }

    pub(in crate::app) fn check_we_assets(&mut self) {
        let setting = self.config.str_path(skwd_config::keys::paths::STEAM_WE_ASSETS);
        let scene = self.workshop_dir();
        self.panels.settings.we_assets_missing = self.we_assets_missing(&scene);
        let key = crate::infrastructure::capabilities::assets_key(
            &crate::infrastructure::capabilities::AssetsQuery {
                home: &self.runtime_state.home,
                setting: &setting,
                env: self.runtime_state.we_assets_env.as_deref(),
                scene: &scene,
            },
        );
        self.look_up_assets(key, &setting, &scene);
    }

    pub(in crate::app) fn place_source(&self) -> settings::PlaceSource<'_> {
        settings::PlaceSource {
            cfg: &self.config,
            themes: &self.daemon.effect_themes,
            folders: &self.library_session.all_folders,
            model_task: &self.panels.settings.model_task,
            backends: self.theme.backends.as_deref().unwrap_or(&[]),
            runtime: self.settings_runtime_status(),
        }
    }

    pub(in crate::app) fn page_ctx(&self) -> settings::PageCtx<'_> {
        let settings = &self.panels.settings;
        settings::PageCtx {
            cfg: &self.config,
            folders: &self.library_session.all_folders,
            watch: self.daemon.library_watch.as_ref(),
            profiles: settings::ProfilesCtx {
                selected: settings.profile,
                filter: &settings.profile_filter,
            },
            lists: settings::FoldersCtx {
                drafts: &settings.folder_drafts,
                undo: settings.folder_undo.as_ref().map(|undo| (undo.kind, undo.path.as_str())),
            },
            folds: &settings.expanded_details,
        }
    }

    pub(in crate::app) fn settings_source_ctx(&self) -> settings::SourceCtx<'_> {
        settings::SourceCtx {
            config: &self.config,
            values: &self.panels.settings.inputs,
            themes: &self.daemon.effect_themes,
            folders: &self.library_session.all_folders,
            backends: self.theme.backends.as_deref().unwrap_or(&[]),
            runtime: self.settings_runtime_status(),
            thumbnail_task: self.daemon.tasks.values().find(|task| task.id == WE_THUMBNAILS_TASK),
            clip_task: self
                .daemon
                .tasks
                .values()
                .find(|task| task.id == wall_proto::scene_clip::TASK),
            drawing_task: self.drawing_task(),
            model_task: self.panels.settings.model_task.clone(),
            empty_pages: self.panels.settings.empty_pages.as_deref().unwrap_or_default(),
        }
    }

    pub(in crate::app) fn sync_filter_bar_chrome(&mut self) {
        let vertical = crate::app::view::layout::bar_vertical(&self.config, self.scene.mode);
        self.chrome.sync_filter_bar(vertical);
    }

    pub(in crate::app) fn apply_bar_default(&mut self) {
        let mode = self.config.filter_bar_visibility();
        self.chrome.filter_bar_mode = mode;
        self.chrome.filter_bar_visible =
            self.chrome.filter_bar_forced || mode == skwd_config::FilterBarVisibility::Always;
        self.chrome.clear_filter_hover();
        self.chrome.bar.cache.clear();
        self.retick();
    }

    pub(in crate::app) fn follow_bar_mode(&mut self) {
        if self.panels.arrange.is_none()
            && self.chrome.filter_bar_mode != self.config.filter_bar_visibility()
        {
            self.apply_bar_default();
        }
    }

    pub(in crate::app) fn place_hover_zone(&mut self) {
        let context =
            crate::app::view::layout::LayoutContext::projected(&self.config, self.scene.viewport);
        self.chrome.filter_bar_hover_zone =
            if let Some(ring) = crate::app::view::dial_layout(self, &context) {
                let (vw, vh) = self.scene.viewport;
                ring.hub_bounds(iced::Size::new(vw, vh))
            } else {
                let rect = crate::app::view::bar_bounds(self, &context);
                crate::app::update::arrange::placement::resolve(
                    self,
                    crate::frontend::arrange::Target::Bar,
                    rect,
                )
            };
        self.chrome.bar.cache.zone_placed();
    }

    pub(in crate::app) fn filter_hover_allowed(&self) -> bool {
        self.chrome.filter_bar_mode == skwd_config::FilterBarVisibility::Hover
            && self.panels.arrange.is_none()
            && self.runtime_state.demo.is_none()
            && !self.menu_capturing()
            && !self.detail_open()
    }

    pub(in crate::app) fn hover_filter_bar(&mut self, x: f32, y: f32) -> bool {
        if self.chrome.bar.menu.is_some() || !self.filter_hover_allowed() {
            return false;
        }
        if self.chrome.bar.cache.zone_stale() {
            self.place_hover_zone();
        }
        let inside = self.chrome.filter_bar_hover_zone.contains(iced::Point::new(x, y));
        let changed = self.chrome.track_filter_hover(inside);
        if changed {
            self.retick();
        }
        changed && inside
    }

    pub(in crate::app) fn leave_filter_bar(&mut self) {
        if self.chrome.clear_filter_hover() {
            self.retick();
        }
    }

    pub(in crate::app) fn apply_search_default(&mut self) {
        if self.config.search_always_visible() && !self.tags.cloud_open {
            self.reveal_tag_cloud();
            self.retick();
        }
    }

    pub(in crate::app) fn follow_search_setting(&mut self) {
        if self.config.search_always_visible() {
            self.apply_search_default();
        } else if self.tags.cloud_open {
            self.close_overlay(crate::app::overlay::Overlay::TagCloud);
        }
    }

    pub(in crate::app) fn motion_profile(&self) -> crate::frontend::animation::MotionProfile {
        crate::frontend::animation::MotionProfile::new(
            self.config.motion_fast_ms(),
            self.config.motion_standard_ms(),
            self.config.motion_slow_ms(),
        )
    }

    pub(in crate::app) fn apply_motion_speeds(&mut self) {
        let motion = self.motion_profile();
        self.panels.settings.set_motion_profile(motion);
        self.scene.set_motion_profile(motion);
        self.chrome.set_motion_profile(motion);
        self.source_browser.set_motion_profile(motion);
        self.tags.set_motion_profile(motion);
        self.theme.set_motion_profile(motion);
        if let Some(audio) = self.panels.audio.as_mut() {
            audio.set_motion_profile(motion);
        }
        if let Some(effects) = self.panels.effects.as_mut() {
            effects.set_motion_profile(motion);
        }
        if let Some(schedule) = self.panels.schedule.as_mut() {
            schedule.set_motion_profile(motion);
        }
    }

    pub(in crate::app) fn init_settings_inputs(&mut self) {
        self.panels.settings.inputs.clear();
        let place = self.place_source().place(&self.panels.settings.tab);
        for row in place.sections.iter().flat_map(settings::Section::rows) {
            self.init_settings_row_inputs(row);
        }
        for kind in [FolderKind::Source, FolderKind::Excluded] {
            for row in settings::folder_ledger(&self.config, kind, None).rows {
                self.panels.settings.inputs.insert(row.key, row.path);
            }
            let draft = self.panels.settings.folder_drafts.get(kind.key()).cloned();
            self.panels
                .settings
                .inputs
                .insert(settings::draft_key(kind), draft.unwrap_or_default());
        }
        let filter = self.panels.settings.profile_filter.clone();
        self.panels.settings.inputs.insert(settings::FILTER_KEY.to_string(), filter);
        for (index, entry) in self.config.array_values(PROFILES).iter().enumerate() {
            let name = entry[NAME].as_str().unwrap_or_default().to_owned();
            self.panels.settings.inputs.insert(format!("{PROFILES}.{index}.{NAME}"), name);
        }
    }

    pub(in crate::app) fn seed_search_inputs(&mut self) {
        let rows: Vec<settings::Row> = self
            .panels
            .settings
            .search_results
            .iter()
            .flat_map(|result| {
                let home = result.home.iter().flat_map(settings::Section::rows);
                result.setting.iter().chain(home).cloned().collect::<Vec<_>>()
            })
            .collect();
        self.seed_missing(rows);
    }

    pub(in crate::app) fn seed_place_inputs(&mut self) {
        let place = self.place_source().place(&self.panels.settings.tab);
        let rows = place.sections.iter().flat_map(settings::Section::rows).cloned().collect();
        self.seed_missing(rows);
    }

    fn seed_missing(&mut self, rows: Vec<settings::Row>) {
        for row in rows {
            let known = row
                .control
                .token()
                .is_some_and(|key| self.panels.settings.inputs.contains_key(&key));
            if !known {
                self.init_settings_row_inputs(&row);
            }
        }
    }

    pub(in crate::app) fn init_settings_row_inputs(&mut self, row: &settings::Row) {
        match &row.control {
            settings::Control::ActionBtn {
                id: settings::ActionId::ChooseRunningProcess, ..
            } => {
                let key = skwd_config::keys::playback::PROCESSES;
                self.panels.settings.inputs.insert(key.to_string(), self.config.str_path(key));
            }
            settings::Control::Number { key, path, .. } => {
                let value = self.config.num_path(path.as_str());
                self.panels
                    .settings
                    .inputs
                    .insert(key.clone(), crate::contracts::picker::format_config_number(value));
            }
            settings::Control::Resolution { key, path, .. } => {
                let value = self.config.str_path(path);
                let base = path.rsplit_once('.').map_or("", |(base, _)| base);
                let tall = self.config.str_path(&format!("{base}.orientation")) == "tall";
                let value = crate::domain::library::filter::parse_resolution(&value).map_or(
                    value,
                    |(width, height)| {
                        let (width, height) = if tall {
                            (width.min(height), width.max(height))
                        } else {
                            (width.max(height), width.min(height))
                        };
                        format!("{width}x{height}")
                    },
                );
                self.panels.settings.inputs.insert(key.clone(), value);
            }
            settings::Control::TextField { key, .. } if key == settings::LAYOUT_NAME_KEY => {
                let view = self.config.saved_layouts_view();
                let name = view.current().unwrap_or_default().to_string();
                self.panels.settings.inputs.insert(key.clone(), name);
            }
            settings::Control::TextField { key, path, .. }
            | settings::Control::KeyBinding { key, path, .. } => {
                self.panels.settings.inputs.insert(
                    key.clone(),
                    crate::contracts::settings::SettingsSource::text(&self.config, path),
                );
            }
            settings::Control::Details { rows, .. } | settings::Control::StackBar { rows, .. } => {
                for row in rows {
                    self.init_settings_row_inputs(row);
                }
            }
            _ => {}
        }
    }

    pub(in crate::app) fn apply_layout(&mut self) {
        let layout = layout_params(&self.config);
        let reduced = self.config.reduced_motion();
        let changed = self.scene.mode != layout.mode;
        let animate = !changed && !reduced;
        if changed && !reduced {
            self.scene.begin_transition(0, [0.5, 0.5]);
        }
        if !layout.mode.fullscreen() {
            self.drop_lift();
        }
        self.scene.set_mode(layout.mode);
        if changed || self.scene.sharpening().is_none() {
            crate::app::helpers::sharp::release(self);
        }
        if changed {
            crate::shell::trim_heap();
        }
        crate::app::helpers::footage::prune(self);
        self.scene.set_picker_frame(crate::app::update::arrange::placement::frame(self));
        self.scene.set_params(layout.slices, layout.grid, layout.hex, &layout.extra, animate);
        self.scene.set_filter_swap_ms(self.config.filter_swap_ms());
        self.scene.set_open_fade_ms(self.config.open_fade_ms());
        self.scene.set_open_fade_from(self.config.open_fade_from());
        self.scene.set_launch_animation(&self.config.launch_animation());
        self.scene.set_card_flip_options(
            self.config.card_flip_duration_ms(),
            self.config.card_flip_shader(),
            self.config.card_flip_back_reveal(),
        );
        let effect = self.config.str_path(skwd_config::keys::selector::FLIP_EFFECT);
        if let Some(id) = EFFECT_NAMES.iter().position(|&name| name == effect)
            && self.scene.card_flip_effect() != id as u32
        {
            self.scene.set_effect(id as u32);
        }
        self.apply_motion_speeds();
        self.follow_bar_mode();
        self.scene.touch();
        self.chrome.bar.cache.clear();
        self.retick();
    }

    pub(in crate::app) fn snap_layout(&mut self) {
        self.scene.set_picker_frame(crate::app::update::arrange::placement::frame(self));
        let layout = layout_params(&self.config);
        self.scene.set_params(layout.slices, layout.grid, layout.hex, &layout.extra, false);
        self.source_browser.wall.set_base_grid(browser_wall_params(&self.config));
        if self.panels.settings.open {
            self.init_settings_inputs();
        }
    }

    pub(in crate::app) fn reload_bindings(&mut self) {
        self.input.bindings = crate::infrastructure::config::load_bindings(&self.config);
    }

    pub(in crate::app) fn sync_picker_preview(&mut self) {
        self.scene.set_preview_config(
            self.config.video_preview_enabled(),
            self.config.video_preview_delay_ms(),
            self.config.video_preview_fps(),
        );
        self.scene.set_sandy_res_scale(self.config.sandy_res_scale());
        let tier = crate::infrastructure::capabilities::remembered_card()
            .map_or(crate::contracts::capabilities::GraphicsTier::Other, |card| card.tier);
        self.scene.set_sandy_lod(crate::rendering::capabilities::effective_lod(
            self.config.sandy_lod(),
            self.config.sandy_lod_auto(),
            tier,
        ));
    }

    pub(in crate::app) fn adopt_external_config(&mut self) -> bool {
        let outdoor_mode_before = self.outdoor_mode();
        let source_roots_before = skwd_config::library_folders(self.config.root());
        let profiles_before = profile_config(&self.config);
        let saved_themes_before = self.config.array_values(skwd_config::keys::theme::SAVED_THEMES);
        let semantic_before = (
            self.config.flag_default_true(skwd_config::keys::semantic::ENABLED),
            self.config.str_path(skwd_config::keys::semantic::MANIFEST),
            self.config.str_path(skwd_config::keys::semantic::INDEX_PROFILE),
        );
        let search_default = self.config.search_always_visible();
        if !self.config.reload() {
            return false;
        }
        if outdoor_mode_before != self.outdoor_mode() {
            self.daemon.pending.retain(|_, pending| *pending != Pending::List);
            self.request_library_list();
        }
        if source_roots_before != skwd_config::library_folders(self.config.root())
            || profiles_before != profile_config(&self.config)
        {
            self.reload_library_profile();
        }
        if saved_themes_before != self.config.array_values(skwd_config::keys::theme::SAVED_THEMES) {
            self.call_tracked("effects.list", serde_json::json!({}), Pending::EffectThemes);
        }
        let previous = crate::i18n::active_script();
        crate::i18n::set_language(&self.config.str_path(skwd_config::keys::general::LANGUAGE));
        crate::shell::reload_ui_font(previous);
        let semantic_after = (
            self.config.flag_default_true(skwd_config::keys::semantic::ENABLED),
            self.config.str_path(skwd_config::keys::semantic::MANIFEST),
            self.config.str_path(skwd_config::keys::semantic::INDEX_PROFILE),
        );
        self.reload_bindings();
        self.init_settings_inputs();
        self.sync_picker_preview();
        self.apply_layout();
        self.sync_semantic_enabled();
        if search_default != self.config.search_always_visible() {
            self.follow_search_setting();
        }
        if semantic_before != semantic_after {
            self.clear_semantic_search();
            self.request_semantic_search();
        }
        crate::app::helpers::gpu::watch(self);
        true
    }
}

fn profile_config(
    config: &crate::infrastructure::config::Config,
) -> (String, Vec<serde_json::Value>) {
    (
        config.str_path(skwd_config::keys::library::PROFILE),
        config.array_values(skwd_config::keys::library::PROFILES),
    )
}
