#[cfg(target_os = "linux")]
mod display;
mod exit;
#[cfg(target_os = "linux")]
mod fontconfig_env;
#[cfg(target_os = "linux")]
mod fonts;
mod gpu;
mod handover;
mod launch;
#[cfg(target_os = "linux")]
mod signals;
mod tests;

#[cfg(target_os = "linux")]
pub use display::close_display;
#[cfg(unix)]
pub use exit::exec;
#[cfg(target_os = "linux")]
pub use exit::finish_exit;
#[cfg(all(unix, not(test)))]
pub use exit::replace;
pub use exit::{finish_run, hard_exit, leave, wind_down};
#[cfg(test)]
pub use gpu::RESTARTS;
pub use gpu::{
    GPU_IDS_ARG, format_ids, gpu_drift, migrate_gpu, picker_adapter, picker_gpu, prepare_gpu,
    relaunch, restart_picker,
};
pub use handover::{begin_closing, request_handled};
pub use launch::*;
#[cfg(target_os = "linux")]
pub use signals::save_before_signals;
