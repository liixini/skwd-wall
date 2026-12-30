use crate::app::helpers::modal::{Answer, Ask};
use crate::app::{App, Message};
use crate::contracts::capabilities::{GraphicsDevice, PickerGpu};
use crate::frontend::components::modal::Choice;
use crate::i18n::{tr, tr_args};

const TOPIC: &str = "settings-performance-device-label";
const TITLE: &str = "picker-gpu-restart-title";
const TEXT: &str = "picker-gpu-restart-text";
const TEXT_AUTOMATIC: &str = "picker-gpu-restart-text-automatic";
const TEXT_AWAKE: &str = "picker-gpu-restart-text-awake";
const LATER: &str = "picker-gpu-restart-later";
const RESTART: &str = "picker-gpu-restart-confirm";

pub(crate) struct GpuWatch {
    pub(crate) picker: PickerGpu,
    pub(crate) adapter: fn() -> String,
    pub(crate) devices: fn() -> Vec<GraphicsDevice>,
    pub(crate) seen: String,
    pub(crate) asking: bool,
}

impl GpuWatch {
    pub(crate) fn new() -> Self {
        Self {
            picker: crate::shell::picker_gpu(),
            adapter: crate::shell::picker_adapter,
            devices: crate::infrastructure::capabilities::graphics_devices,
            seen: String::new(),
            asking: false,
        }
    }
}

pub(crate) fn watch(app: &mut App) {
    let id = skwd_config::configured_gpu_device(app.config.root());
    let gpu = &mut app.runtime_state.gpu;
    if app.runtime_state.stashed || gpu.asking || gpu.seen == id {
        return;
    }
    gpu.seen.clone_from(&id);
    let devices = (gpu.devices)();
    let wanted = devices.iter().find(|device| device.id == id);
    if !crate::shell::gpu_drift(&gpu.picker, wanted.map(|device| device.id.as_str())) {
        return;
    }
    let text = prompt_text(gpu, &devices, wanted);
    gpu.asking = true;
    log::info!("picker: wallpaper GPU {id} differs from the picker's, asking to restart");
    let answer = |key, choice| Answer::of(key, Some(Message::GpuRestart(choice)));
    crate::app::helpers::modal::ask(
        app,
        Ask {
            topic: tr(TOPIC).to_owned(),
            title: tr(TITLE).to_owned(),
            text: vec![text.into()],
            dismiss: Some(answer(LATER, Choice::Dismiss)),
            alternative: None,
            confirm: answer(RESTART, Choice::Confirm),
        },
    );
}

fn prompt_text(
    gpu: &GpuWatch,
    devices: &[GraphicsDevice],
    wanted: Option<&GraphicsDevice>,
) -> String {
    let held = gpu
        .picker
        .device
        .as_ref()
        .and_then(|id| devices.iter().find(|device| device.id == *id))
        .map(|device| device.name.clone());
    match (wanted, held) {
        (None, held) => {
            let picker = held.unwrap_or_else(gpu.adapter);
            tr_args!(TEXT_AUTOMATIC, picker => picker.as_str())
        }
        (Some(wallpapers), Some(held)) => {
            tr_args!(TEXT_AWAKE, wallpapers => wallpapers.name.as_str(), held => held.as_str())
        }
        (Some(wallpapers), None) => {
            let picker = (gpu.adapter)();
            tr_args!(TEXT, wallpapers => wallpapers.name.as_str(), picker => picker.as_str())
        }
    }
}

pub(crate) fn answered(app: &mut App, choice: Choice) {
    app.runtime_state.gpu.asking = false;
    if choice == Choice::Confirm {
        crate::app::warm::restart_picker(app);
    }
}
