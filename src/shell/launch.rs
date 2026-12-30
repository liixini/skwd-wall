use std::time::Duration;

use crate::app;
use crate::infrastructure::runtime::{AUDITION_PANEL, MIXER_PANEL, OPEN_VERB, SHOW_VERB};
use crate::rendering::warm::DeviceOpener;

pub(super) static UI_FONT_BYTES: &[u8] = include_bytes!("../../assets/RobotoCondensed-Bold-UI.ttf");
pub(super) static NERD_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/SymbolsNerdFont-Regular.ttf");
pub(super) static SIMPLIFIED_UI_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/RobotoCondensed-Bold-SC.ttf");
pub(super) static JAPANESE_UI_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/RobotoCondensed-Bold-JP.ttf");
pub(super) static ARABIC_UI_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/RobotoCondensed-Bold-AR.ttf");
pub(super) static BENGALI_UI_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/RobotoCondensed-Bold-BN.ttf");
pub(super) static DEVANAGARI_UI_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/RobotoCondensed-Bold-HI.ttf");
pub const WARM_SHADERS_ARG: &str = "--warm-shaders";
const CTRL_IO_TIMEOUT: Duration = Duration::from_secs(2);
#[cfg(feature = "obs-trace")]
const CONTROL_ENQUEUE: &str = "control_enqueue";
const FRAMES_ENV: &str = "SKWD_WALL_FRAMES";
pub(super) const POWER_PREF_ENV: &str = "WGPU_POWER_PREF";
pub(super) const HIGH_PERFORMANCE: &str = "high";
const COPIED_FRAMES: &str = "copy";
const CTRL_READ_TIMEOUT: Duration = Duration::from_millis(300);
#[cfg(target_os = "linux")]
const CLOSING_POLL: Duration = Duration::from_millis(5);
#[cfg(target_os = "linux")]
const CLOSING_LIMIT: Duration = Duration::from_secs(2);
#[cfg(target_os = "linux")]
type Serving = (std::os::unix::net::UnixListener, std::thread::JoinHandle<()>);
#[cfg(target_os = "linux")]
static SERVING: std::sync::Mutex<Option<Serving>> = std::sync::Mutex::new(None);
#[cfg(target_os = "linux")]
pub(super) const CTRL_LINE_MAX: usize = 4 * libc::PATH_MAX as usize;
#[cfg(target_os = "linux")]
const CTRL_DRAIN_MAX: u64 = 1 << 20;
#[cfg(target_os = "linux")]
const CTRL_LINE_END: u8 = b'\n';
#[cfg(target_os = "linux")]
const CTRL_ERROR_KEY: &str = "error";
#[cfg(target_os = "linux")]
const FONT_LOCALE_FALLBACK: &str = "en-US";
#[cfg(target_os = "linux")]
const FULL_FONT_SCAN: bool = cfg!(any(feature = "obs-tracy", feature = "obs-chrome"));
#[cfg(target_os = "linux")]
static DRIVER_RECLAIM_SCHEDULED: std::sync::Once = std::sync::Once::new();
#[cfg(target_os = "linux")]
static LAYERSHELL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(target_os = "linux")]
const INPUT_EXTENT: i32 = 1 << 15;
#[cfg(target_os = "linux")]
pub(super) const NVIDIA_COMPILER_RECLAIM_ADVICE: libc::c_int = libc::MADV_COLD;

pub struct SmallExec(iced::futures::executor::ThreadPool);

impl iced::executor::Executor for SmallExec {
    fn new() -> Result<Self, iced::futures::io::Error> {
        iced::futures::executor::ThreadPool::builder()
            .pool_size(1)
            .name_prefix("iced-exec")
            .create()
            .map(Self)
    }

    fn spawn(&self, future: impl std::future::Future<Output = ()> + Send + 'static) {
        self.0.spawn_ok(future);
    }

    fn block_on<T>(&self, future: impl std::future::Future<Output = T>) -> T {
        iced::futures::executor::block_on(future)
    }
}

pub fn warm_shaders() -> i32 {
    super::gpu::aim_gpu(&config_root());
    configure_thumbnail_profile();
    match crate::rendering::warm::warm(device_opener()) {
        Ok(()) => 0,
        Err(error) => {
            log::error!("{error}");
            1
        }
    }
}

pub fn run() -> Result<(), String> {
    configure_thumbnail_profile();
    if let Some(open) = device_opener() {
        iced_wgpu::set_device_opener(open);
    }
    #[cfg(target_os = "linux")]
    {
        unsafe { std::env::set_var("WGPU_BACKEND", "vulkan") };
        run_linux()
    }
    #[cfg(not(target_os = "linux"))]
    run_winit()
}

#[cfg(target_os = "linux")]
pub(crate) fn initialize_fonts() -> Result<(), String> {
    use iced_wgpu::graphics::text::font_system;

    let catalog = super::fonts::database();
    let system = if FULL_FONT_SCAN {
        font_system()
    } else if catalog.is_ok() {
        match slim_font_system() {
            Ok(system) => system,
            Err(err) => {
                log::warn!("font scan fallback: {err}");
                font_system()
            }
        }
    } else {
        font_system()
    };
    let mut system = system.write().map_err(|err| err.to_string())?;
    match catalog {
        Ok(catalog) => merge_catalog(&mut system, catalog),
        Err(err) => {
            log::warn!("font cache unavailable: {err}");
            remove_ui_faces(system.raw().db_mut());
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn merge_catalog(
    system: &mut iced_wgpu::graphics::text::FontSystem,
    mut catalog: iced_wgpu::graphics::text::cosmic_text::fontdb::Database,
) {
    use iced_wgpu::graphics::text::cosmic_text;

    for face in system.raw().db().faces() {
        if let cosmic_text::fontdb::Source::Binary(_) = &face.source {
            catalog.load_font_source(face.source.clone());
        }
    }
    remove_ui_faces(&mut catalog);
    let locale = sys_locale::get_locale().unwrap_or_else(|| String::from(FONT_LOCALE_FALLBACK));
    *system.raw() = cosmic_text::FontSystem::new_with_locale_and_db(locale, catalog);
}

#[cfg(target_os = "linux")]
fn slim_font_system()
-> Result<&'static std::sync::RwLock<iced_wgpu::graphics::text::FontSystem>, String> {
    use iced_wgpu::graphics::text::font_system;

    let cache = std::path::PathBuf::from(skwd_config::cache_dir());
    super::fontconfig_env::with_empty_config(&cache, font_system)
}

fn configure_thumbnail_profile() {
    let compressed =
        compressed_thumbnail_profile(std::env::var("SKWD_WALL_THUMBNAILS").ok().as_deref());
    crate::contracts::preview::set_compressed_thumbnails(compressed);
    iced_wgpu::set_texture_compression_bc_required(compressed);
    log::info!("thumbnail profile: {}", if compressed { "bc" } else { "rgba-poc" });
}

fn device_opener() -> Option<DeviceOpener> {
    if copied_frames(std::env::var(FRAMES_ENV).ok().as_deref()) {
        log::info!("footage: copy route, {FRAMES_ENV}={COPIED_FRAMES}");
        return None;
    }
    Some(crate::rendering::video::open)
}

pub(super) fn copied_frames(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.eq_ignore_ascii_case(COPIED_FRAMES))
}

pub(super) fn compressed_thumbnail_profile(value: Option<&str>) -> bool {
    !value.is_some_and(|value| value.eq_ignore_ascii_case("rgba-poc"))
}

pub(super) fn configure_picker_power_preference(root: &serde_json::Value) {
    if let Some(preference) = std::env::var_os(POWER_PREF_ENV) {
        log::info!(
            "picker GPU preference overridden by {POWER_PREF_ENV}={}",
            preference.to_string_lossy()
        );
        return;
    }
    let on_battery = skwd_config::on_battery_power();
    let preference = picker_power_preference(root, on_battery);
    crate::infrastructure::own_env::set(POWER_PREF_ENV, preference);
    log::info!("picker GPU power preference: {preference} (on_battery={on_battery})");
}

pub(super) fn config_root() -> serde_json::Value {
    std::fs::read_to_string(skwd_config::config_path())
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

pub(super) fn picker_power_preference(root: &serde_json::Value, on_battery: bool) -> &'static str {
    skwd_config::effective_gpu_preference(root, on_battery)
}

pub fn on_first_gpu_frame() {
    schedule_cold_start_reclaim();
}

#[cfg(target_os = "linux")]
fn schedule_cold_start_reclaim() {
    DRIVER_RECLAIM_SCHEDULED.call_once(|| {
        if std::env::var("SKWD_VK_RECLAIM_DRIVER").as_deref() == Ok("0") {
            return;
        }
        let _ = std::thread::Builder::new().name("rss-reclaim".into()).spawn(|| {
            std::thread::sleep(Duration::from_secs(3));
            reclaim_cold_start_pages();
        });
    });
}

#[cfg(not(target_os = "linux"))]
fn schedule_cold_start_reclaim() {}

#[cfg(target_os = "linux")]
fn reclaim_cold_start_pages() {
    let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else { return };
    let mut cooled = 0usize;
    let mut mappings = 0usize;
    for line in maps.lines() {
        let Some((start, len)) = cold_nvidia_compiler_mapping(line) else { continue };
        if unsafe { libc::madvise(start.cast(), len, NVIDIA_COMPILER_RECLAIM_ADVICE) } == 0 {
            cooled = cooled.saturating_add(len);
            mappings += 1;
        }
    }
    trim_heap();
    if mappings > 0 {
        log::info!(
            "cooled NVIDIA compiler pages: {mappings} mappings, {} MiB virtual",
            cooled / (1024 * 1024)
        );
    }
}

#[cfg(target_os = "linux")]
pub(super) fn cold_nvidia_compiler_mapping(line: &str) -> Option<(*mut libc::c_void, usize)> {
    let mut fields = line.split_whitespace();
    let range = fields.next()?;
    let permissions = fields.next()?;
    if !permissions.starts_with('r') || permissions.as_bytes().get(1) == Some(&b'w') {
        return None;
    }
    if !line.contains("libnvidia-gpucomp.so") {
        return None;
    }
    let (start, end) = range.split_once('-')?;
    let start = usize::from_str_radix(start, 16).ok()?;
    let end = usize::from_str_radix(end, 16).ok()?;
    (end > start).then_some((start as *mut libc::c_void, end - start))
}

#[cfg(target_os = "linux")]
pub(super) fn control_socket_name() -> String {
    let uid = unsafe { libc::getuid() };
    match std::env::var("SKWD_WALL_V2_INSTANCE") {
        Ok(tag) if !tag.is_empty() => format!("skwd-wall-v2.{uid}.{tag}"),
        _ => format!("skwd-wall-v2.{uid}"),
    }
}

#[cfg(target_os = "linux")]
pub fn acquire_single_instance() -> Option<std::os::unix::net::UnixListener> {
    use std::io::ErrorKind;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};

    let name = control_socket_name();
    let Ok(addr) = SocketAddr::from_abstract_name(name.as_bytes()) else {
        return None;
    };
    let deadline = std::time::Instant::now() + CLOSING_LIMIT;
    let mut show = crate::infrastructure::runtime::startup_relaunched();
    loop {
        match UnixListener::bind_addr(&addr) {
            Ok(listener) => return Some(listener),
            Err(err) if err.kind() == ErrorKind::AddrInUse => {
                match UnixStream::connect_addr(&addr) {
                    Err(_) if std::time::Instant::now() < deadline => {
                        show = true;
                        std::thread::sleep(CLOSING_POLL);
                    }
                    stream => signal_running(stream.ok(), show),
                }
            }
            Err(err) => {
                log::warn!("single-instance guard unavailable: {err}");
                return None;
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn signal_running(stream: Option<std::os::unix::net::UnixStream>, show: bool) -> ! {
    use std::io::Write;
    let command = launcher_command(
        crate::infrastructure::runtime::startup_panel().as_deref(),
        crate::infrastructure::runtime::startup_profile().as_deref(),
        crate::infrastructure::runtime::startup_command(),
        show,
    );
    if let (Some(mut stream), Some(command)) = (stream, command) {
        let _ = stream.write_all(command.as_bytes());
    }
    log::info!("toggle: signaled running instance, exiting");
    crate::hard_exit(0);
}

pub(super) fn launcher_command(
    start: Option<&str>,
    profile: Option<&str>,
    open: Option<String>,
    show: bool,
) -> Option<String> {
    startup_control_command(start, profile)
        .or_else(|| open.map(|line| format!("{line}\n")))
        .or_else(|| show.then(|| format!("{SHOW_VERB}\n")))
}

#[cfg(target_os = "linux")]
pub fn activate_single_instance(listener: Option<std::os::unix::net::UnixListener>) {
    let Some(listener) = listener else { return };
    let closer = listener.try_clone();
    let thread = std::thread::Builder::new()
        .name("toggle-listener".into())
        .spawn(move || serve_control(&listener));
    match (closer, thread) {
        (Ok(closer), Ok(thread)) => {
            *SERVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((closer, thread));
        }
        _ => log::warn!("control: the listener cannot be stopped before exit"),
    }
}

#[cfg(target_os = "linux")]
pub fn stop_single_instance() {
    let serving = SERVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    let Some((listener, thread)) = serving else { return };
    let listener = std::os::unix::net::UnixStream::from(std::os::fd::OwnedFd::from(listener));
    match listener.shutdown(std::net::Shutdown::Read) {
        Ok(()) => {
            let _ = thread.join();
        }
        Err(err) => log::warn!("control: cannot stop the listener: {err}"),
    }
}

#[cfg(target_os = "linux")]
fn serve_control(listener: &std::os::unix::net::UnixListener) {
    for stream in listener.incoming() {
        if stream.as_ref().is_err_and(|err| err.kind() == std::io::ErrorKind::InvalidInput) {
            break;
        }
        let Some(wake) =
            stream.map_or(Some(crate::infrastructure::runtime::Wake::Toggle), read_control_command)
        else {
            continue;
        };
        log::info!("control: {wake:?}");
        if super::handover::hold(&wake) {
            continue;
        }
        if matches!(wake, crate::infrastructure::runtime::Wake::Toggle)
            && crate::app::wake_sender().is_none()
        {
            crate::hard_exit(0);
        }
        while !super::handover::closing() {
            if let Some(tx) = crate::app::wake_sender() {
                #[cfg(feature = "obs-trace")]
                let _command = matches!(wake, crate::infrastructure::runtime::Wake::Command(_))
                    .then(|| tracing::info_span!(CONTROL_ENQUEUE).entered());
                let _ = tx.unbounded_send(wake);
                break;
            }
            std::thread::sleep(CLOSING_POLL);
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) fn read_control_command(
    stream: std::os::unix::net::UnixStream,
) -> Option<crate::infrastructure::runtime::Wake> {
    use std::io::{BufRead, Read};
    let _ = stream.set_read_timeout(Some(CTRL_READ_TIMEOUT));
    let mut line = Vec::new();
    let mut reader = std::io::BufReader::new(&stream);
    let _ = reader.by_ref().take((CTRL_LINE_MAX + 1) as u64).read_until(CTRL_LINE_END, &mut line);
    if line.len() > CTRL_LINE_MAX && line.last() != Some(&CTRL_LINE_END) {
        let rest = reader.take(CTRL_DRAIN_MAX).skip_until(CTRL_LINE_END).unwrap_or(0);
        let length = line.len() + rest;
        log::warn!("control: refused a {length}-byte command, the limit is {CTRL_LINE_MAX}");
        let error = format!("control command longer than {CTRL_LINE_MAX} bytes");
        write_reply(stream, &serde_json::json!({ CTRL_ERROR_KEY: error }).to_string());
        return None;
    }
    let wake = parse_control_command(&String::from_utf8_lossy(&line));
    Some(attach_reply(wake, stream))
}

#[cfg(target_os = "linux")]
fn write_reply(mut stream: std::os::unix::net::UnixStream, response: &str) {
    use std::io::Write;
    let _ = stream.set_write_timeout(Some(CTRL_IO_TIMEOUT));
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(&[CTRL_LINE_END]);
}

pub(super) fn parse_control_command(raw: &str) -> crate::infrastructure::runtime::Wake {
    let line = raw.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        crate::infrastructure::runtime::Wake::Toggle
    } else {
        crate::infrastructure::runtime::Wake::Command(line.into())
    }
}

pub(super) fn startup_control_command(
    start: Option<&str>,
    profile: Option<&str>,
) -> Option<String> {
    match (start, profile) {
        (Some(panel @ (MIXER_PANEL | AUDITION_PANEL)), _) => Some(format!("{OPEN_VERB} {panel}\n")),
        (_, Some(id)) => {
            Some(format!("{} {id}\n", crate::infrastructure::runtime::PROFILE_COMMAND))
        }
        _ => None,
    }
}

#[cfg(target_os = "linux")]
pub(super) fn attach_reply(
    wake: crate::infrastructure::runtime::Wake,
    stream: std::os::unix::net::UnixStream,
) -> crate::infrastructure::runtime::Wake {
    match wake {
        crate::infrastructure::runtime::Wake::Command(line)
            if wall_proto::picker_control::is_query(&line) =>
        {
            let reply =
                crate::infrastructure::runtime::Reply::new(Box::new(move |response: &str| {
                    write_reply(stream, response);
                }));
            crate::infrastructure::runtime::Wake::Query(line, reply)
        }
        other => other,
    }
}

#[cfg(not(target_os = "linux"))]
pub fn acquire_single_instance() {}

#[cfg(not(target_os = "linux"))]
pub fn activate_single_instance((): ()) {}

#[cfg(not(target_os = "linux"))]
pub fn stop_single_instance() {}

#[cfg(test)]
thread_local! {
    pub static TRIMS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(target_os = "linux")]
pub fn trim_heap() {
    #[cfg(test)]
    TRIMS.with(|trims| trims.set(trims.get() + 1));
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::malloc_trim(0)
    };
}

#[cfg(not(target_os = "linux"))]
pub fn trim_heap() {}

#[cfg(target_os = "linux")]
fn run_linux() -> Result<(), String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::env::var_os("SKWD_WALL_FORCE_WINIT").is_none()
    {
        run_layershell()
    } else {
        run_winit()
    }
}

#[cfg(target_os = "linux")]
fn boot() -> (app::App, iced::Task<app::Message>) {
    (app::App::default(), iced::Task::none())
}

#[cfg(target_os = "linux")]
fn run_layershell() -> Result<(), String> {
    use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
    use iced_layershell::settings::{LayerShellSettings, Settings};

    ensure_layershell_available()?;
    log::info!("shell mode: layershell (warm daemon)");
    LAYERSHELL.store(true, std::sync::atomic::Ordering::Relaxed);
    iced_layershell::daemon(boot, namespace, app::update, app::view)
        .settings(Settings {
            layer_settings: LayerShellSettings {
                anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
                layer: Layer::Overlay,
                exclusive_zone: -1,
                size: Some((0, 0)),
                margin: (0, 0, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::Exclusive,
                start_mode: start_mode(),
                events_transparent: false,
            },
            fonts: startup_fonts(),
            default_font: crate::frontend::ui::UI_FONT,
            antialiasing: true,
            ..Settings::default()
        })
        .recover_on_output_loss(true)
        .style(app::style)
        .subscription(app::subscription)
        .executor::<SmallExec>()
        .run()
        .map_err(|error| {
            layershell_run_error_message(
                &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
                &error,
            )
        })
}

#[cfg(target_os = "linux")]
fn ensure_layershell_available() -> Result<(), String> {
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, QueueHandle};

    struct RegistryProbe;

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for RegistryProbe {
        fn event(
            _state: &mut Self,
            _registry: &wl_registry::WlRegistry,
            _event: wl_registry::Event,
            _globals: &GlobalListContents,
            _connection: &Connection,
            _queue: &QueueHandle<Self>,
        ) {
        }
    }

    let connection = Connection::connect_to_env()
        .map_err(|error| format!("Wayland connection failed: {error}"))?;
    let (globals, _queue) = registry_queue_init::<RegistryProbe>(&connection)
        .map_err(|error| format!("Wayland registry initialization failed: {error}"))?;
    let available = globals.contents().with_list(|list| {
        list.iter()
            .any(|global| layer_shell_global_usable(global.interface.as_str(), global.version))
    });
    if available {
        Ok(())
    } else {
        Err(layershell_error_message(
            &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            "zwlr_layer_shell_v1 version 3 or newer was not advertised",
        ))
    }
}

#[cfg(target_os = "linux")]
pub(super) fn layer_shell_global_usable(interface: &str, version: u32) -> bool {
    interface == "zwlr_layer_shell_v1" && version >= 3
}

#[cfg(target_os = "linux")]
pub(super) fn layershell_error_message(desktop: &str, underlying: &str) -> String {
    let lower = desktop.to_lowercase();
    let compositor = if lower.contains("gnome") || lower.contains("unity") {
        format!("{desktop} (Mutter) does not implement the wlr-layer-shell protocol")
    } else if lower.is_empty() {
        String::from("this compositor does not implement the wlr-layer-shell protocol")
    } else {
        format!("{desktop} does not appear to implement the wlr-layer-shell protocol")
    };
    format!(
        "skwd-wall could not create its layer-shell surface: {compositor}.\n\
         skwd-wall requires a wlroots-based compositor (niri, sway, Hyprland, river, wayfire, labwc), \
         KWin/KDE Plasma, or another compositor that supports wlr-layer-shell.\n\
         Set SKWD_WALL_FORCE_WINIT=1 to run in a plain window instead (limited).\n\
         (underlying error: {underlying})"
    )
}

#[cfg(target_os = "linux")]
pub(super) fn layershell_run_error_message(
    desktop: &str,
    error: &iced_layershell::Error,
) -> String {
    use iced_layershell::Error;

    match error {
        Error::ExecutorCreationFailed(underlying) => format!(
            "skwd-wall could not start its async task executor.\n\
             This is an internal runtime initialization failure, not a missing layer-shell protocol.\n\
             Run `skwd-walld --bug-report` to collect logs for an issue.\n\
             (underlying error: {underlying})"
        ),
        Error::GraphicsCreationFailed(underlying) => format!(
            "skwd-wall could not initialize GPU rendering for its layer-shell surface.\n\
             Check that a working Vulkan/wgpu adapter with BC texture compression is available.\n\
             Set SKWD_WALL_THUMBNAILS=rgba-poc to use the uncompressed compatibility profile, \
             then run `skwd-walld --bug-report` to collect logs if initialization still fails.\n\
             (underlying error: {underlying:?})"
        ),
        Error::WindowCreationFailed(underlying) => {
            let compositor = if desktop.is_empty() { "the current compositor" } else { desktop };
            format!(
                "skwd-wall could not create its layer-shell surface under {compositor}.\n\
                 The compositor advertised wlr-layer-shell, but surface creation failed.\n\
                 Set SKWD_WALL_FORCE_WINIT=1 to run in a plain window instead (limited).\n\
                 (underlying error: {underlying})"
            )
        }
        Error::WaylandDispatchFailed(underlying) => format!(
            "skwd-wall's Wayland layer-shell event loop failed after startup.\n\
             Check the compositor log for connection details.\n\
             (underlying error: {underlying:?})"
        ),
    }
}

#[cfg(target_os = "linux")]
fn start_mode() -> iced_layershell::settings::StartMode {
    use iced_layershell::settings::StartMode;
    if let Ok(name) = std::env::var("SKWD_WALL_OUTPUT")
        && !name.is_empty()
    {
        return StartMode::TargetScreen(name);
    }
    let monitor = crate::infrastructure::config::Config::load().main_monitor();
    if !monitor.is_empty() {
        log::info!("targeting configured monitor {monitor}");
        return StartMode::TargetScreen(monitor);
    }
    StartMode::Active
}

#[cfg(target_os = "linux")]
fn namespace() -> String {
    String::from("skwd-wall")
}

pub(crate) fn ui_font_bytes(script: crate::i18n::Script) -> &'static [u8] {
    match script {
        crate::i18n::Script::Latin | crate::i18n::Script::Cyrillic => UI_FONT_BYTES,
        crate::i18n::Script::Simplified => SIMPLIFIED_UI_FONT_BYTES,
        crate::i18n::Script::Japanese => JAPANESE_UI_FONT_BYTES,
        crate::i18n::Script::Arabic => ARABIC_UI_FONT_BYTES,
        crate::i18n::Script::Bengali => BENGALI_UI_FONT_BYTES,
        crate::i18n::Script::Devanagari => DEVANAGARI_UI_FONT_BYTES,
    }
}

#[cfg_attr(feature = "obs-trace", tracing::instrument(skip_all))]
pub fn reload_ui_font(previous: crate::i18n::Script) {
    let script = crate::i18n::active_script();
    if std::ptr::eq(ui_font_bytes(script), ui_font_bytes(previous)) {
        return;
    }
    use_ui_font(script);
}

#[cfg(test)]
struct FontShare {
    script: Option<crate::i18n::Script>,
    holders: usize,
}

#[cfg(test)]
static FONT_SHARE: std::sync::Mutex<FontShare> =
    std::sync::Mutex::new(FontShare { script: None, holders: 0 });

#[cfg(test)]
static FONT_FREED: std::sync::Condvar = std::sync::Condvar::new();

#[cfg(test)]
struct HeldFace(crate::i18n::Script);

#[cfg(test)]
impl Drop for HeldFace {
    fn drop(&mut self) {
        let mut share = FONT_SHARE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        share.holders -= 1;
        if share.holders == 0 {
            share.script = None;
            FONT_FREED.notify_all();
        }
    }
}

#[cfg(test)]
thread_local! {
    static HELD_FACE: std::cell::RefCell<Option<HeldFace>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn hold_face(script: crate::i18n::Script) {
    HELD_FACE.with_borrow_mut(|held| {
        if held.as_ref().is_some_and(|face| face.0 == script) {
            return;
        }
        held.take();
        let mut share = FONT_SHARE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while share.holders > 0 && share.script != Some(script) {
            share = FONT_FREED.wait(share).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        share.script = Some(script);
        share.holders += 1;
        *held = Some(HeldFace(script));
    });
}

pub(crate) fn use_ui_font(script: crate::i18n::Script) {
    #[cfg(test)]
    hold_face(script);
    let mut font_system =
        iced_wgpu::graphics::text::font_system().write().expect("font system poisoned");
    remove_ui_faces(font_system.raw().db_mut());
    font_system.load_font(std::borrow::Cow::Owned(ui_font_bytes(script).to_vec()));
}

#[cfg(test)]
pub(crate) fn use_bundled_fonts(script: crate::i18n::Script) {
    use_ui_font(script);
    let mut font_system =
        iced_wgpu::graphics::text::font_system().write().expect("font system poisoned");
    remove_family_faces(font_system.raw().db_mut(), crate::frontend::ui::NERD_FONT_FAMILY);
    font_system.load_font(std::borrow::Cow::Owned(NERD_FONT_BYTES.to_vec()));
}

pub(super) fn remove_ui_faces(db: &mut iced_wgpu::graphics::text::cosmic_text::fontdb::Database) {
    remove_family_faces(db, crate::frontend::ui::UI_FONT_FAMILY);
}

fn remove_family_faces(
    db: &mut iced_wgpu::graphics::text::cosmic_text::fontdb::Database,
    name: &str,
) {
    let faces: Vec<_> = db
        .faces()
        .filter(|face| face.families.iter().any(|(family, _)| family == name))
        .map(|face| face.id)
        .collect();
    for id in faces {
        db.remove_face(id);
    }
}

pub(super) fn startup_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    let config = crate::infrastructure::config::Config::load();
    crate::i18n::set_language(&config.str_path(skwd_config::keys::general::LANGUAGE));
    vec![ui_font_bytes(crate::i18n::active_script()).into(), NERD_FONT_BYTES.into()]
}

fn run_winit() -> Result<(), String> {
    log::info!("shell mode: winit");
    iced::application(app::App::default, app::update, app::view_single)
        .settings(iced::Settings { fonts: startup_fonts(), ..iced::Settings::default() })
        .default_font(crate::frontend::ui::UI_FONT)
        .antialiasing(true)
        .window(iced::window::Settings {
            fullscreen: true,
            decorations: false,
            transparent: true,
            level: iced::window::Level::AlwaysOnTop,
            ..iced::window::Settings::default()
        })
        .style(app::style)
        .subscription(app::subscription)
        .executor::<SmallExec>()
        .run()
        .map_err(|err| err.to_string())
}

#[cfg(target_os = "linux")]
fn layer_input(id: iced::window::Id, released: bool) -> Option<iced::Task<app::Message>> {
    LAYERSHELL.load(std::sync::atomic::Ordering::Relaxed).then(|| {
        use iced_layershell::reexport::KeyboardInteractivity;
        let keyboard_interactivity =
            if released { KeyboardInteractivity::None } else { KeyboardInteractivity::Exclusive };
        let callback = iced_layershell::actions::ActionCallback::new(move |region| {
            if !released {
                region.add(0, 0, INPUT_EXTENT, INPUT_EXTENT);
            }
        });
        iced::Task::batch([
            iced::Task::done(app::Message::KeyboardInteractivityChange {
                id,
                keyboard_interactivity,
            }),
            iced::Task::done(app::Message::SetInputRegion { id, callback }),
        ])
    })
}

pub fn release_input(id: iced::window::Id, released: bool) -> iced::Task<app::Message> {
    #[cfg(target_os = "linux")]
    if let Some(task) = layer_input(id, released) {
        return task;
    }
    if released {
        iced::window::enable_mouse_passthrough(id)
    } else {
        iced::window::disable_mouse_passthrough(id)
    }
}

pub fn stash_surface(id: iced::window::Id, stashed: bool) -> iced::Task<app::Message> {
    #[cfg(target_os = "linux")]
    if let Some(task) = layer_input(id, stashed) {
        return task;
    }
    if stashed {
        iced::window::minimize(id, true)
    } else {
        iced::Task::batch([iced::window::minimize(id, false), iced::window::gain_focus(id)])
    }
}

pub fn picker_output(id: iced::window::Id) -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        iced_layershell::output_name(id)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        None
    }
}
