use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::SystemTime;

use futures_channel::mpsc::UnboundedSender;
use log::{info, warn};
use serde_json::Value;

use crate::contracts::picker::format_config_number as fmt_num;
use crate::contracts::settings::OverviewMemo;
use crate::infrastructure::runtime::Wake;

use super::saver::{Job, Settled, SharedSettled, Writer, lock, on_disk};
use super::state::{PickerState, STATE_FILE};
use super::transaction::merge;

pub(super) const CONFIG_MODE: u32 = 0o600;

#[cfg(unix)]
fn secure_config_file(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(metadata) = std::fs::symlink_metadata(path) else { return false };
    if !metadata.file_type().is_file() || metadata.permissions().mode() & 0o7777 == 0o600 {
        return false;
    }
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).is_ok()
}

#[cfg(not(unix))]
fn secure_config_file(_path: &std::path::Path) -> bool {
    false
}

#[derive(Default)]
pub(crate) struct Writes {
    holds: Arc<AtomicUsize>,
    pending: AtomicBool,
    pub(super) wake: Option<UnboundedSender<Wake>>,
    pub(super) layouts: Vec<super::saved_layouts::LayoutSave>,
    pub(super) studio: super::transaction::StudioSave,
}

impl Writes {
    pub(super) fn settled(&self) -> impl FnOnce() + Send + 'static {
        let wake = self.wake.clone();
        move || {
            if let Some(wake) = wake {
                let _ = wake.unbounded_send(Wake::Saved);
            }
        }
    }
}

#[derive(Debug)]
pub struct WriteHold(Arc<AtomicUsize>);

impl WriteHold {
    fn take(holds: &Arc<AtomicUsize>) -> Self {
        holds.fetch_add(1, Ordering::Relaxed);
        Self(Arc::clone(holds))
    }
}

impl Clone for WriteHold {
    fn clone(&self) -> Self {
        Self::take(&self.0)
    }
}

impl Drop for WriteHold {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
thread_local! {
    static PERSISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) fn persisted() -> usize {
    PERSISTED.get()
}

#[cfg(test)]
static TEST_ROOT: std::sync::LazyLock<tempfile::TempDir> = std::sync::LazyLock::new(|| {
    unsafe { libc::atexit(remove_test_root) };
    tempfile::Builder::new().prefix("skwd-wall-tests-").tempdir().expect("test root")
});

#[cfg(test)]
extern "C" fn remove_test_root() {
    let _ = std::fs::remove_dir_all(TEST_ROOT.path());
}

#[cfg(test)]
pub(crate) fn test_fifo(path: &Path) {
    let made = std::process::Command::new("mkfifo").arg("--mode=600").arg(path).status();
    assert!(made.is_ok_and(|status| status.success()), "mkfifo");
}

#[cfg(test)]
pub(crate) fn test_dir() -> PathBuf {
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    TEST_ROOT.path().join(SEQ.fetch_add(1, Ordering::Relaxed).to_string())
}

pub struct Config {
    pub(super) data: Value,
    pub(super) layout: Option<skwd_config::picker_layout::Target>,
    pub(super) effective: OnceLock<Value>,
    pub(super) layout_cache: OnceLock<Result<skwd_config::picker_layout::Layouts, String>>,
    pub(crate) palette_previews: OnceLock<Vec<(String, Vec<String>)>>,
    pub(crate) overview: crate::contracts::settings::OverviewMemo,
    pub path: PathBuf,
    pub state: PickerState,
    pub(super) small: bool,
    pub(super) transient: bool,
    pub(super) writes: Writes,
    pub(super) writer: Writer,
    pub(super) on_disk: OnDisk,
    pub(super) on_battery: bool,
    pub(crate) probes: HostProbes,
}

#[derive(Default)]
pub(crate) struct OnDisk {
    settled: SharedSettled,
    queued: Mutex<Option<SystemTime>>,
}

impl OnDisk {
    fn holding(document: &Value) -> Self {
        Self {
            settled: Arc::new(Mutex::new(Settled::holding(document.clone()))),
            queued: Mutex::new(None),
        }
    }

    fn settled(&self) -> MutexGuard<'_, Settled> {
        lock(&self.settled)
    }

    fn queued(&self) -> MutexGuard<'_, Option<SystemTime>> {
        lock(&self.queued)
    }
}

#[derive(Default)]
pub(crate) struct HostProbes {
    pub(crate) semantic: OnceLock<bool>,
    pub(crate) devices: OnceLock<Vec<crate::contracts::capabilities::GraphicsDevice>>,
}

impl Config {
    pub(crate) fn transition_duration_ms(&self) -> u64 {
        if self.flag_default_true(skwd_config::keys::transition::PRESET_TIMING)
            && let Some(duration) = wall_proto::transitions::preset_duration_ms(
                &self.str_path(skwd_config::keys::transition::SHADER),
            )
        {
            return duration;
        }
        self.num_path(skwd_config::keys::transition::DURATION_MS) as u64
    }

    skwd_config::getters! {
        reduced_motion: bool_setting(skwd_config::schema::setting::motion::REDUCED);
        close_on_selection: bool_setting(skwd_config::schema::setting::general::CLOSE_ON_SELECTION);
        display_mode: text_setting(skwd_config::schema::setting::selector::DISPLAY_MODE);
        filter_bar_sticky: bool_setting(skwd_config::schema::setting::filter_bar::STICKY);
        hover_selects: bool_setting(skwd_config::schema::setting::general::HOVER_SELECTS);
        hex_arc: on_unless_off(skwd_config::keys::selector::HEX_ARC);
        launch_animation: str(skwd_config::keys::launch::ANIMATION, "fade");
        loop_around: off_unless_on(skwd_config::keys::selector::LOOP_AROUND);
        main_monitor: str(skwd_config::keys::system::MONITOR, "");
        sandy_swap_loop: off_unless_on(skwd_config::keys::selector::SANDY_SWAP_LOOP);
        sandy_video_out_live: on_unless_off(skwd_config::keys::selector::SANDY_OUTGOING_LIVE);
        search_always_visible: bool_setting(skwd_config::schema::setting::general::SEARCH_ALWAYS_VISIBLE);
        slice_parallax: off_unless_on(skwd_config::keys::selector::SLICE_PARALLAX);
        hex_parallax: off_unless_on(skwd_config::keys::selector::HEX_PARALLAX);
        slice_wobble: off_unless_on(skwd_config::keys::selector::SLICE_WOBBLE);
        still_blocks: on_unless_off(skwd_config::keys::performance::STILL_BLOCKS);
    }

    pub fn filter_bar_visibility(&self) -> skwd_config::FilterBarVisibility {
        skwd_config::filter_bar_visibility(self.root())
    }

    pub fn settings_wallpaper(&self) -> skwd_config::SettingsWallpaper {
        skwd_config::settings_wallpaper(self.root())
    }

    pub fn default_folder(&self) -> String {
        let folder = skwd_config::schema::setting::filter_bar::DEFAULT_FOLDER.read(self.root());
        if folder.is_empty() {
            String::from(crate::domain::library::filter::ALL_WALLPAPERS)
        } else {
            folder
        }
    }

    #[cfg(test)]
    pub(crate) fn from_data(data: Value) -> Self {
        let mut data = data;
        canonicalize_picker_config(&mut data);
        let dir = test_dir();
        Self {
            on_disk: OnDisk::holding(&data),
            data,
            layout: None,
            effective: OnceLock::new(),
            layout_cache: OnceLock::new(),
            palette_previews: OnceLock::new(),
            overview: OverviewMemo::default(),
            path: dir.join("config.json"),
            state: PickerState::empty(dir.join(STATE_FILE)),
            small: false,
            transient: false,
            writes: Writes::default(),
            writer: Writer::Inline,
            on_battery: false,
            probes: HostProbes::default(),
        }
    }

    pub fn load() -> Self {
        Self::open(skwd_config::config_path(), skwd_config::state_dir().join(STATE_FILE))
    }

    pub(crate) fn open(config_path: PathBuf, state_path: PathBuf) -> Self {
        Self::open_with(config_path, state_path, default_writer())
    }

    pub(crate) fn open_with(config_path: PathBuf, state_path: PathBuf, writer: Writer) -> Self {
        let _ = secure_config_file(&config_path);
        let mut data = if let Ok(text) = std::fs::read_to_string(&config_path) {
            match serde_json::from_str(&text) {
                Ok(val) => val,
                Err(err) => {
                    let backup = config_path.with_extension("json.corrupt");
                    let _ = std::fs::copy(&config_path, &backup);
                    let _ = secure_config_file(&backup);
                    warn!(
                        "config parse error: {err}; the unparseable file was backed up to {} before any setting change overwrites it",
                        backup.display()
                    );
                    Value::Object(serde_json::Map::new())
                }
            }
        } else {
            info!("no config at {}, using defaults", config_path.display());
            Value::Object(serde_json::Map::new())
        };
        let mut on_file = data.clone();
        canonicalize_picker_config(&mut on_file);
        let mut state = PickerState::load(state_path);
        let migrated = state.take_legacy(&mut data);
        canonicalize_picker_config(&mut data);
        let adopted = take_layout_edits(&mut data);
        let config = Self {
            data,
            layout: None,
            effective: OnceLock::new(),
            layout_cache: OnceLock::new(),
            palette_previews: OnceLock::new(),
            overview: OverviewMemo::default(),
            path: config_path,
            state,
            small: false,
            transient: false,
            writes: Writes::default(),
            writer,
            on_disk: OnDisk::holding(&on_file),
            on_battery: skwd_config::on_battery_power(),
            probes: HostProbes::default(),
        };
        if migrated {
            config.migrate_state();
        } else if adopted {
            config.persist();
        }
        config
    }

    pub fn reload(&mut self) -> bool {
        if self.transient {
            return false;
        }
        let _ = secure_config_file(&self.path);
        let Some((mut val, modified)) = on_disk(&self.path) else { return false };
        let mut on_file = val.clone();
        canonicalize_picker_config(&mut on_file);
        let migrated = self.state.take_legacy(&mut val);
        canonicalize_picker_config(&mut val);
        let adopted = take_layout_edits(&mut val);
        if self.writer.pending() {
            val = self.merged_with(&val, modified);
        } else {
            *self.on_disk.settled() = Settled::holding(on_file);
        }
        let changed = val != self.data;
        if changed {
            self.replace_document(val);
        }
        if migrated {
            self.migrate_state();
        } else if adopted && changed {
            self.persist();
        }
        changed
    }

    fn merged_with(&self, theirs: &Value, modified: SystemTime) -> Value {
        let mut mine = self.data.clone();
        canonicalize_picker_config(&mut mine);
        let settled = self.on_disk.settled().clone();
        let edited = settled.edited_at(modified);
        let keep_mine = self
            .on_disk
            .queued()
            .is_some_and(|queued| edited.is_none_or(|edited| edited <= queued));
        merge(Some(settled.document()), Some(&mine), Some(theirs), Some(keep_mine))
            .ok()
            .flatten()
            .unwrap_or_else(|| theirs.clone())
    }

    pub fn set_screen_width(&mut self, width: f32) -> bool {
        let small = width <= 1600.0;
        let changed = self.small != small;
        self.small = small;
        self.overview.take();
        changed
    }

    pub fn on_battery_power(&self) -> bool {
        self.on_battery
    }

    pub(crate) fn forget_probes(&mut self) {
        self.probes = HostProbes::default();
    }

    pub(crate) fn set_on_battery_power(&mut self, on_battery: bool) -> bool {
        if self.on_battery == on_battery {
            return false;
        }
        self.on_battery = on_battery;
        true
    }

    pub(super) fn get(&self, path: &str) -> Option<&Value> {
        skwd_config::get(self.root(), path)
    }

    pub(super) fn str_at(&self, path: &str, default: &str) -> String {
        skwd_config::str_at(self.root(), path, default)
    }

    pub(super) fn num_at(&self, path: &str, default: f64) -> f64 {
        skwd_config::num_at(self.root(), path, default)
    }

    pub(super) fn sel_num(&self, key: &str, large: f64, small: f64) -> f64 {
        let def = if self.small { small } else { large };
        self.num_at(key, def)
    }

    pub fn set_key(&mut self, path: &str, value: Value) {
        if let Err(error) = self.set_keys(&[(path, value)]) {
            warn!("config: layout edit rejected: {error}");
        }
    }

    pub(super) fn write_key(&mut self, path: &str, value: Value) {
        self.palette_previews.take();
        self.overview.take();
        self.effective.take();
        self.layout_cache.take();
        let parts: Vec<&str> = path.split('.').collect();
        if !self.data.is_object() {
            self.data = Value::Object(serde_json::Map::new());
        }
        let mut cur = &mut self.data;
        for part in &parts[..parts.len() - 1] {
            match descend(cur, part) {
                Some(next) => cur = next,
                None => return,
            }
        }
        put(cur, parts[parts.len() - 1], value);
        skwd_config::picker_layout::settle(&mut self.data);
    }

    pub fn hold_writes(&self) -> WriteHold {
        WriteHold::take(&self.writes.holds)
    }

    pub fn flush_writes(&self) {
        if self.writes.holds.load(Ordering::Relaxed) == 0
            && self.writes.pending.swap(false, Ordering::Relaxed)
        {
            self.persist();
        }
    }

    #[cfg_attr(feature = "obs-trace", tracing::instrument(name = "config_persist", skip_all))]
    pub fn persist(&self) {
        if self.writes.holds.load(Ordering::Relaxed) > 0 {
            self.writes.pending.store(true, Ordering::Relaxed);
            return;
        }
        if self.transient {
            return;
        }
        self.writer.queue(self.config_job());
    }

    pub(super) fn migrate_state(&self) {
        self.writer.queue(self.state.job().then(self.config_job()));
    }

    pub(crate) fn wake_after_saves(&mut self, wake: UnboundedSender<Wake>) {
        self.writes.wake = Some(wake);
    }

    #[cfg(test)]
    pub(crate) fn save_through(&mut self, writer: Writer) {
        self.writer = writer;
    }

    pub(super) fn config_job(&self) -> Job {
        let mut data = self.data.clone();
        canonicalize_picker_config(&mut data);
        *self.on_disk.queued() = Some(SystemTime::now());
        Job::new(&self.path, data, CONFIG_MODE, config_written)
            .onto(&self.on_disk.settled)
            .restoring(&self.state.legacy)
    }

    pub(super) fn wrote(&self, document: &Value) {
        *self.on_disk.settled() = Settled::holding(document.clone());
    }

    fn store_state(&self) {
        if self.transient {
            return;
        }
        let migrating = self.state.holds_legacy();
        self.writer.queue(self.state.job());
        if migrating {
            self.persist();
        }
    }

    pub fn save_state(&mut self, path: &str, value: Value) {
        self.state.set(path, value);
        self.store_state();
    }

    pub fn clear_state(&mut self, path: &str) {
        self.state.clear(path);
        self.store_state();
    }

    pub fn save_key(&mut self, path: &str, value: Value) {
        self.set_key(path, value);
        self.persist();
    }

    pub fn root(&self) -> &Value {
        self.effective_document()
    }

    pub fn begin_transient(&mut self) -> Value {
        self.state.hold();
        self.begin_layout()
    }

    pub fn begin_layout(&mut self) -> Value {
        self.transient = true;
        self.data.clone()
    }

    pub fn replace_document(&mut self, document: Value) {
        self.data = document;
        self.palette_previews.take();
        self.overview.take();
        self.effective.take();
        self.layout_cache.take();
    }

    pub fn restore_transient(&mut self, snapshot: Value) {
        self.replace_document(snapshot);
        self.transient = false;
        if self.state.release() {
            return;
        }
        self.store_state();
    }

    #[cfg(test)]
    pub(crate) fn is_transient(&self) -> bool {
        self.transient
    }

    pub fn remove_key(&mut self, path: &str) {
        if let Err(error) = self.try_remove_key(path) {
            warn!("config: layout edit rejected: {error}");
        }
    }

    pub(super) fn try_remove_key(&mut self, path: &str) -> Result<(), String> {
        if self.remove_layout_value(path)? {
            return Ok(());
        }
        self.palette_previews.take();
        self.overview.take();
        self.effective.take();
        self.layout_cache.take();
        let parts: Vec<&str> = path.split('.').collect();
        let mut cur = &mut self.data;
        for part in &parts[..parts.len() - 1] {
            match cur.as_object_mut().and_then(|obj| obj.get_mut(*part)) {
                Some(next) => cur = next,
                None => return Ok(()),
            }
        }
        if let Some(obj) = cur.as_object_mut() {
            obj.remove(parts[parts.len() - 1]);
        }
        skwd_config::picker_layout::settle(&mut self.data);
        Ok(())
    }

    pub fn browser_apply_button(&self, source: crate::contracts::browser::Source) -> bool {
        use crate::contracts::browser::Source;
        use skwd_config::keys::sources;
        let key = match source {
            Source::Wallhaven => sources::WALLHAVEN_SHOW_APPLY_BUTTON,
            Source::Steam => sources::STEAM_SHOW_APPLY_BUTTON,
            Source::Unsplash => sources::UNSPLASH_SHOW_APPLY_BUTTON,
            Source::Pexels => sources::PEXELS_SHOW_APPLY_BUTTON,
            Source::Youtube => sources::YOUTUBE_SHOW_APPLY_BUTTON,
            Source::Bing => return false,
        };
        self.flag_default_config(key)
    }

    pub fn flag_default_true(&self, path: &str) -> bool {
        self.get(path).and_then(Value::as_bool) != Some(false)
    }

    pub fn flag_default_config(&self, path: &str) -> bool {
        if let Some(same) = skwd_config::corners::same(self.root(), path) {
            return same;
        }
        skwd_config::schema::boolean_default(path).map_or_else(
            || self.get(path).and_then(Value::as_bool) == Some(true),
            |default| skwd_config::bool_at(self.root(), path, default),
        )
    }

    pub fn str_path(&self, path: &str) -> String {
        if path == skwd_config::keys::theme::MODE {
            return skwd_config::theme_mode(self.root());
        }
        if path == skwd_config::keys::we_render::ENGINE {
            return String::from("native");
        }
        if path == skwd_config::keys::general::FILTER_BAR_VISIBILITY {
            return self.filter_bar_visibility().key().to_string();
        }
        if let Some(style) = skwd_config::corners::style(self.root(), path) {
            return style.to_string();
        }
        if let Some(val) = self.get(path) {
            if let Some(text) = val.as_str() {
                return text.to_string();
            }
            if let Some(num) = val.as_f64() {
                return fmt_num(num);
            }
        }
        if let Some(value) = self.legacy_resolution_bound(path) {
            return value;
        }
        skwd_config::schema::text_default(path).map_or_else(
            || skwd_config::schema::number_default(path).map_or_else(String::new, fmt_num),
            str::to_string,
        )
    }

    fn legacy_resolution_bound(&self, path: &str) -> Option<String> {
        let base = path.strip_suffix(".from").or_else(|| path.strip_suffix(".to"))?;
        if !base.starts_with(skwd_config::keys::filter_bar::RESOLUTION_PRESETS) {
            return None;
        }
        let width = self.get(&format!("{base}.width"))?.as_i64()?;
        let height = self.get(&format!("{base}.height"))?.as_i64()?;
        (width > 0 && height > 0).then(|| format!("{width}x{height}"))
    }

    pub fn num_path(&self, path: &str) -> f64 {
        if let Some(value) = skwd_config::corners::number(self.root(), path) {
            return value;
        }
        if let Some(value) = skwd_config::schema::read_number_with(self.root(), path, self.small) {
            return value;
        }
        if let Some(num) = self.get(path).and_then(Value::as_f64) {
            return num;
        }
        match path {
            key if key.ends_with("sliceWidth") => self.slice_width() as f64,
            key if key.ends_with("expandedWidth") => self.expanded_width() as f64,
            key if key.ends_with("sliceHeight") => self.slice_height() as f64,
            key if key.ends_with("visibleCount") => self.visible_count() as f64,
            key if key.ends_with("sliceSpacing") => self.slice_spacing() as f64,
            key if key.ends_with("skewOffset") => self.skew_offset() as f64,
            key if key.ends_with("hexRadius") => self.hex_radius() as f64,
            key if key.ends_with("hexRows") => self.hex_rows() as f64,
            key if key.ends_with("hexCols") => self.hex_cols() as f64,
            key if key.ends_with("hexScrollStep") => self.hex_scroll_step() as f64,
            key if key.ends_with("hexArcIntensityX10") => {
                (self.hex_arc_intensity() * 10.0).round() as f64
            }
            key if key.ends_with("tagCloudWidth") => self.tag_cloud_width() as f64,
            key if key.ends_with("tagCloudHeight") => self.tag_cloud_height() as f64,
            key if key.ends_with("gridColumns") => self.grid_columns() as f64,
            key if key.ends_with("gridRows") => self.grid_rows() as f64,
            key if key.ends_with("gridThumbWidth") => self.grid_thumb_width() as f64,
            key if key.ends_with("gridThumbHeight") => self.grid_thumb_height() as f64,
            key if key.ends_with("sandyGrain") => self.sandy_grain() as f64,
            key if key.ends_with("sandyRingSize") => (self.sandy_ring_size() * 100.0) as f64,
            key if key.ends_with("sandyResScale") => (self.sandy_res_scale() * 100.0) as f64,
            key if key.ends_with("sandyLod") => self.sandy_lod() as f64,
            key if key.ends_with("cornerTL")
                || key.ends_with("cornerTR")
                || key.ends_with("cornerBR")
                || key.ends_with("cornerBL") =>
            {
                16.0
            }
            key if key.ends_with("wallhavenColumns") || key.ends_with("steamColumns") => 6.0,
            key if key.ends_with("wallhavenRows") || key.ends_with("steamRows") => 3.0,
            key if key.ends_with("wallhavenThumbWidth") || key.ends_with("steamThumbWidth") => {
                300.0
            }
            key if key.ends_with("wallhavenThumbHeight") || key.ends_with("steamThumbHeight") => {
                169.0
            }
            _ => skwd_config::schema::number_default(path).unwrap_or(0.0),
        }
    }

    pub fn array_len(&self, path: &str) -> usize {
        self.get(path).and_then(Value::as_array).map_or(0, std::vec::Vec::len)
    }

    pub fn array_values(&self, path: &str) -> Vec<Value> {
        self.get(path).and_then(Value::as_array).cloned().unwrap_or_default()
    }

    pub fn array_slice(&self, path: &str) -> &[Value] {
        self.get(path).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }

    pub fn array_push(&mut self, path: &str, value: Value) {
        self.palette_previews.take();
        self.overview.take();
        self.effective.take();
        self.layout_cache.take();
        let needs_init = !matches!(self.get(path), Some(Value::Array(_)));
        if needs_init {
            self.set_key(path, Value::Array(Vec::new()));
        }
        let parts: Vec<&str> = path.split('.').collect();
        let mut cur = &mut self.data;
        for part in &parts {
            let Some(next) = cur.as_object_mut().and_then(|obj| obj.get_mut(*part)) else {
                return;
            };
            cur = next;
        }
        if let Some(arr) = cur.as_array_mut() {
            arr.push(value);
        }
        skwd_config::picker_layout::settle(&mut self.data);
        self.persist();
    }

    pub fn array_remove(&mut self, path: &str, idx: usize) {
        self.palette_previews.take();
        self.overview.take();
        self.effective.take();
        self.layout_cache.take();
        let parts: Vec<&str> = path.split('.').collect();
        let mut cur = &mut self.data;
        for part in &parts {
            match cur.as_object_mut().and_then(|obj| obj.get_mut(*part)) {
                Some(val) => cur = val,
                None => return,
            }
        }
        if let Some(arr) = cur.as_array_mut()
            && idx < arr.len()
        {
            arr.remove(idx);
        }
        skwd_config::picker_layout::settle(&mut self.data);
        self.persist();
    }

    pub fn ensure_selector_enabled(&mut self) {
        let exists =
            self.get(skwd_config::keys::selector::COMPONENTS).is_some_and(Value::is_object);
        if !exists {
            self.set_key(skwd_config::keys::selector::ENABLED, Value::Bool(true));
        }
    }
}

pub(super) fn config_written(path: &Path, result: Result<bool, String>) {
    match result {
        Ok(true) => {
            #[cfg(test)]
            PERSISTED.set(PERSISTED.get() + 1);
            info!("config saved to {}", path.display());
        }
        Ok(false) => {}
        Err(error) => {
            #[cfg(test)]
            lock(&FAILED).push(path.to_path_buf());
            warn!("config: {error}");
        }
    }
}

#[cfg(test)]
pub(super) static FAILED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

#[cfg(test)]
pub(crate) fn default_writer() -> Writer {
    Writer::Inline
}

#[cfg(not(test))]
pub(crate) fn default_writer() -> Writer {
    Writer::shared()
}

pub(super) fn canonicalize_picker_config(data: &mut Value) {
    skwd_config::canonicalize_depth_layout(data);
    skwd_config::canonicalize_paper_engine(data);
    skwd_config::canonicalize_we_renderer(data);
    skwd_config::canonicalize_backdrop_blur(data);
    canonicalize_resolution_presets(data);
    canonicalize_browser_apply_button(data);
}

pub(super) fn take_layout_edits(data: &mut Value) -> bool {
    let before = data.get(skwd_config::picker_layout::BASELINE).cloned();
    let keys = skwd_config::picker_layout::adopt(data);
    if !keys.is_empty() {
        info!("config: outside edit of {keys:?} replaces layout profile values");
    }
    data.get(skwd_config::picker_layout::BASELINE) != before.as_ref()
}

fn canonicalize_browser_apply_button(data: &mut Value) {
    let Some(sources) = data.get_mut("sources").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(previous) = sources.remove("showApplyButton").and_then(|value| value.as_bool()) else {
        return;
    };
    for source in
        crate::contracts::browser::Source::ALL.into_iter().filter(|source| source.searchable())
    {
        let settings =
            sources.entry(source.key()).or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Some(settings) = settings.as_object_mut() {
            settings.entry("showApplyButton").or_insert(Value::Bool(previous));
        }
    }
}

fn canonicalize_resolution_presets(data: &mut Value) {
    let Some(entries) = data
        .get_mut("filterBar")
        .and_then(|value| value.get_mut("resolutionPresets"))
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    let bounds: Vec<Option<(i64, i64, bool)>> = entries
        .iter()
        .map(|entry| {
            let dimensions = entry
                .get("from")
                .and_then(Value::as_str)
                .and_then(crate::domain::library::filter::parse_resolution)
                .or_else(|| {
                    entry
                        .get("width")
                        .and_then(Value::as_i64)
                        .zip(entry.get("height").and_then(Value::as_i64))
                })?;
            let tall = match entry.get("orientation").and_then(Value::as_str) {
                Some("tall") => true,
                Some("wide") => false,
                _ => dimensions.1 > dimensions.0,
            };
            Some((dimensions.0, dimensions.1, tall))
        })
        .collect();
    for (index, entry) in entries.iter_mut().enumerate() {
        let Some(object) = entry.as_object_mut() else { continue };
        let tall = bounds[index].is_some_and(|(_, _, tall)| tall);
        object
            .entry("orientation")
            .or_insert_with(|| Value::String(if tall { "tall" } else { "wide" }.to_string()));
        let legacy = object
            .get("width")
            .and_then(Value::as_i64)
            .zip(object.get("height").and_then(Value::as_i64))
            .map(|(width, height)| format!("{width}x{height}"));
        if let Some(legacy) = legacy {
            object.entry("from").or_insert_with(|| Value::String(legacy.clone()));
            object.entry("to").or_insert_with(|| {
                let upper = bounds[index + 1..]
                    .iter()
                    .flatten()
                    .find(|(_, _, candidate_tall)| *candidate_tall == tall)
                    .map_or_else(String::new, |(width, height, _)| {
                        format!("{}x{}", width.saturating_sub(1), height.saturating_sub(1))
                    });
                Value::String(upper)
            });
        }
        object.remove("width");
        object.remove("height");
    }
}

fn descend<'a>(cur: &'a mut Value, part: &str) -> Option<&'a mut Value> {
    if cur.is_array() {
        let idx = part.parse::<usize>().ok()?;
        return cur.as_array_mut()?.get_mut(idx);
    }
    if !cur.is_object() {
        *cur = Value::Object(serde_json::Map::new());
    }
    Some(
        cur.as_object_mut()
            .unwrap()
            .entry(part.to_string())
            .or_insert_with(|| Value::Object(serde_json::Map::new())),
    )
}

fn put(cur: &mut Value, last: &str, value: Value) {
    if cur.is_array() {
        if let Some(slot) = last
            .parse::<usize>()
            .ok()
            .and_then(|idx| cur.as_array_mut().and_then(|arr| arr.get_mut(idx)))
        {
            *slot = value;
        }
        return;
    }
    if !cur.is_object() {
        *cur = Value::Object(serde_json::Map::new());
    }
    cur.as_object_mut().unwrap().insert(last.to_string(), value);
}

#[cfg(all(test, unix))]
mod tests;
