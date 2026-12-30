mod app;
mod backend;
mod contracts;
mod domain;
mod frontend;
mod helm_compat;
mod i18n;
mod infrastructure;
mod rendering;
mod shell;

#[cfg(all(feature = "obs-dhat", not(feature = "obs-heap")))]
use std::sync::OnceLock;

use log::info;

use infrastructure::observability::{
    init_startup_clock, log_startup_checkpoint, logging, metrics, rss_label,
};

#[cfg(feature = "obs-heap")]
#[global_allocator]
static GLOBAL: skwd_log::alloc::Counting<std::alloc::System> = skwd_log::alloc::system();

#[cfg(all(feature = "obs-dhat", not(feature = "obs-heap")))]
#[global_allocator]
static GLOBAL_DHAT: dhat::Alloc = dhat::Alloc;

#[cfg(all(feature = "obs-dhat", not(feature = "obs-heap")))]
static DHAT: OnceLock<std::sync::Mutex<Option<dhat::Profiler>>> = OnceLock::new();

#[cfg(target_env = "gnu")]
const MALLOC_ARENA_MAX: libc::c_int = 2;
#[cfg(target_env = "gnu")]
const MALLOC_MMAP_THRESHOLD: libc::c_int = 512 * 1024;
#[cfg(target_os = "linux")]
const FONT_CACHE_CHECKPOINT: &str = "font_cache_ready";

#[derive(Debug, PartialEq)]
enum Leading {
    WarmShaders,
    Help,
}

impl Leading {
    fn of(argument: &str) -> Option<Self> {
        match argument {
            shell::WARM_SHADERS_ARG => Some(Self::WarmShaders),
            "--help" | "-h" => Some(Self::Help),
            _ => None,
        }
    }
}

struct Args {
    arguments: Vec<String>,
    leading: Option<Leading>,
    debug: bool,
    version: bool,
}

fn parse_args(arguments: Vec<String>) -> Args {
    Args {
        leading: arguments.first().and_then(|argument| Leading::of(argument)),
        debug: arguments.iter().any(|argument| argument == "--debug"),
        version: arguments.iter().any(|argument| argument == "--version" || argument == "-V"),
        arguments,
    }
}

fn log_diag() {
    let cfg = infrastructure::config::Config::load();
    let socket = std::env::var("SKWD_WALL_V2_SOCK")
        .unwrap_or_else(|_| wall_proto::socket_path().display().to_string());
    info!("skwd-wall debug mode (metrics on, log=debug)");
    info!("  socket        = {socket}");
    info!("  wallpaper_dir = {}", cfg.wallpaper_dir());
    info!("  cache_dir     = {}", cfg.cache_dir());
    info!("  monitor       = {}", cfg.main_monitor());
    for key in ["WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "SKWD_WALL_V2_CONFIG", "SKWD_WALL_V2_SOCK"] {
        info!("  env {key} = {}", std::env::var(key).unwrap_or_else(|_| "(unset)".into()));
    }
}

fn init_logging(debug: bool) {
    #[cfg(feature = "obs-trace")]
    logging::init_tracing(debug);
    #[cfg(not(feature = "obs-trace"))]
    logging::init(debug);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let Some(result) = infrastructure::clipboard::try_serve(&arguments) {
        if let Err(err) = result {
            eprintln!("{err}");
            shell::leave(1);
        }
        return;
    }
    if arguments.first().is_some_and(|argument| argument == shell::GPU_IDS_ARG) {
        print!("{}", shell::format_ids(&rendering::capabilities::vulkan_ids()));
        return;
    }
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, MALLOC_ARENA_MAX);
        libc::mallopt(libc::M_MMAP_THRESHOLD, MALLOC_MMAP_THRESHOLD);
    }
    init_startup_clock();

    let args = parse_args(arguments);
    infrastructure::runtime::set_debug(args.debug);
    if args.leading == Some(Leading::WarmShaders) {
        init_logging(args.debug);
        hard_exit(shell::warm_shaders());
    }
    if args.leading == Some(Leading::Help) {
        println!("skwd-wall-v2 {}", env!("CARGO_PKG_VERSION"));
        println!(
            "usage: skwd-wall-v2 [--mixer] [--profile NAME] [--debug] [--version | -V]  (no arguments launches the picker)"
        );
        println!("  --mixer  Open the wallpaper mixer directly, including in a running instance.");
        println!("  --profile NAME  Open the picker in a library profile for this launch only.");
        println!("control commands delegate to skwd-helm:\n");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }
    if let Some(code) = helm_compat::try_delegate(&args.arguments) {
        shell::leave(code);
    }

    if args.version {
        println!("skwd-wall-v2 {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    #[cfg(target_os = "linux")]
    shell::save_before_signals();

    #[cfg(all(feature = "obs-dhat", not(feature = "obs-heap")))]
    let _ = DHAT.set(std::sync::Mutex::new(Some(dhat::Profiler::new_heap())));
    #[cfg(feature = "obs-tracy")]
    let _tracy = tracy_client::Client::start();
    init_logging(args.debug);
    infrastructure::config::Writer::shared().save_on_panic();

    if args.debug {
        metrics::force_on();
        log_diag();
    }

    if args.arguments.first().is_some_and(|argument| argument == skwd_config::GPU_MIGRATE_ARG) {
        shell::migrate_gpu();
        return;
    }
    let listener = shell::acquire_single_instance();
    shell::prepare_gpu();

    #[cfg(target_os = "linux")]
    if let Err(err) = shell::initialize_fonts() {
        log::error!("{err}");
        shell::leave(1);
    }

    #[cfg(target_os = "linux")]
    log_startup_checkpoint(FONT_CACHE_CHECKPOINT);

    shell::activate_single_instance(listener);

    if let Ok(ms) = std::env::var("SKWD_WALL_AUTO_EXIT_MS")
        && let Ok(ms) = ms.parse::<u64>()
    {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            info!("auto exit after {ms} ms, rss = {}", rss_label());
            hard_exit(0);
        });
    }

    log_startup_checkpoint("exec");
    let outcome = shell::run();
    shell::finish_run(&outcome);
    if let Err(err) = outcome {
        log::error!("{err}");
        shell::leave(1);
    }
}

pub use shell::hard_exit;

#[cfg(not(test))]
pub(crate) fn flush_obs_guards() {
    #[cfg(all(feature = "obs-dhat", not(feature = "obs-heap")))]
    if let Some(mutex) = DHAT.get() {
        if let Ok(mut guard) = mutex.lock() {
            drop(guard.take());
        }
    }
    #[cfg(feature = "obs-trace")]
    logging::flush_chrome();
}

#[path = "main_tests.rs"]
mod tests;
