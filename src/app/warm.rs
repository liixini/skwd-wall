use super::{App, Message};
use crate::infrastructure::runtime::{Wake, run_in_background};

const CLEAR_WAIT: std::time::Duration = std::time::Duration::from_millis(60);

static SHOWN_AT: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

fn note_show_requested() {
    *SHOWN_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
        Some(std::time::Instant::now());
}

pub(crate) fn note_overlay_drawn() {
    let taken = SHOWN_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    if let Some(shown) = taken {
        log::info!(
            "warm: overlay drawn {:.1} ms after show",
            shown.elapsed().as_secs_f64() * 1000.0
        );
    }
}

pub(crate) fn adopt_first_window(
    app: &mut App,
    id: iced::window::Id,
    width: f32,
    height: f32,
) -> iced::Task<Message> {
    if app.runtime_state.overlay == Some(id) {
        return if app.tags.cloud_open {
            iced::widget::operation::focus(super::tag_query_id())
        } else {
            iced::Task::none()
        };
    }
    if app.runtime_state.overlay.is_some() {
        return iced::Task::none();
    }
    app.runtime_state.overlay = Some(id);
    app.runtime_state.picker_output = crate::shell::picker_output(id);
    app.scene.viewport = (width, height);
    crate::app::update::arrange::placement::select(app, app.runtime_state.picker_output.clone());
    app.apply_layout();
    if app.config.set_screen_width(width) {
        app.snap_layout();
    }
    app.refit_start_position();
    app.chrome.snap_filter_bar();
    app.theme.suspended = false;
    note_show_requested();
    app.scene.begin_open_fade();
    app.open_on_applied();
    app.retick();
    log::info!("adopted initial surface {id:?} as the overlay");
    match app.runtime_state.start_command.take() {
        Some(command) => crate::app::update::run_ui_command(app, &command),
        None => iced::Task::none(),
    }
}

pub(crate) fn sync_output(app: &mut App, output: Option<String>) {
    let Some(output) = output else { return };
    let current = app.runtime_state.picker_output.as_deref() == Some(output.as_str());
    if app.panels.arrange.is_some() || (current && app.config.layout_output().is_some()) {
        return;
    }
    app.runtime_state.picker_output = Some(output.clone());
    crate::app::update::arrange::placement::select(app, Some(output));
    let width = app.scene.viewport.0;
    app.config.set_screen_width(width);
    app.apply_layout();
    app.snap_layout();
    app.refit_start_position();
    app.chrome.snap_filter_bar();
    app.open_on_applied();
    app.scene.sharp_retry();
}

pub(crate) fn restart_picker(app: &mut App) {
    crate::shell::begin_closing();
    #[cfg(target_os = "linux")]
    crate::shell::close_display();
    app.on_hidden();
    crate::shell::restart_picker();
}

#[cfg(target_os = "linux")]
pub(crate) fn exit_picker(app: &mut App) -> ! {
    crate::shell::begin_closing();
    crate::shell::close_display();
    app.on_hidden();
    crate::shell::finish_exit()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn exit_picker(app: &mut App) -> ! {
    app.save_browse_position();
    crate::hard_exit(0)
}

pub(crate) fn toggle(app: &mut App) -> iced::Task<Message> {
    if app.runtime_state.stashed {
        return reappear(app);
    }
    if app.runtime_state.overlay.is_some() {
        exit_picker(app);
    }
    iced::Task::none()
}

pub(crate) fn toggle_stash(app: &mut App) -> iced::Task<Message> {
    if app.runtime_state.stashed { reappear(app) } else { stash(app) }
}

pub(crate) fn stash(app: &mut App) -> iced::Task<Message> {
    let Some(id) = app.runtime_state.overlay else { return iced::Task::none() };
    if app.runtime_state.stashed {
        return iced::Task::none();
    }
    app.runtime_state.stashed = true;
    crate::app::update::strand::dismiss(app);
    app.panels.transition_preview.stop();
    app.scene.release_while_hidden();
    crate::app::helpers::footage::release(app);
    crate::app::helpers::sharp::release(app);
    log::info!("stashed the overlay");
    crate::shell::stash_surface(id, true)
}

pub(crate) fn reappear(app: &mut App) -> iced::Task<Message> {
    if app.panels.settings.file_picking {
        return iced::Task::none();
    }
    let was_stashed = app.runtime_state.stashed;
    let shown = unstash(app, RestoreLibrary::Conceal);
    if was_stashed {
        app.theme.armed = false;
        app.apply_bar_default();
        app.chrome.snap_filter_bar();
        app.apply_search_default();
        crate::app::helpers::gpu::watch(app);
        crate::app::helpers::upgrade::reopened(app);
        crate::app::helpers::layer_notice::ask(app);
        app.request_drawing_status();
    }
    shown
}

#[derive(Clone, Copy)]
pub(crate) enum RestoreLibrary {
    Conceal,
    Preserve,
}

pub(crate) fn unstash(app: &mut App, library: RestoreLibrary) -> iced::Task<Message> {
    let Some(id) = app.runtime_state.overlay else { return iced::Task::none() };
    if !app.runtime_state.stashed {
        return iced::Task::none();
    }
    app.runtime_state.stashed = false;
    app.input.clear();
    if matches!(library, RestoreLibrary::Conceal) {
        app.conceal();
    }
    app.chrome.cache.clear();
    app.chrome.bar.cache.clear();
    app.scene.touch();
    app.retick();
    log::info!("restored the stashed overlay");
    crate::shell::stash_surface(id, false)
}

pub(crate) fn sync_input(app: &mut App) -> iced::Task<Message> {
    let bare = app.scene.exit_bare();
    let Some(id) = app.runtime_state.overlay.filter(|_| !app.runtime_state.stashed) else {
        return iced::Task::none();
    };
    if app.runtime_state.input_released == bare {
        return iced::Task::none();
    }
    app.runtime_state.input_released = bare;
    log::info!("scene: input released: {bare}");
    crate::shell::release_input(id, bare)
}

pub(crate) fn request_hide(app: &App) {
    let _ = app.runtime_state.wake_tx.unbounded_send(Wake::Hide);
}

pub(crate) fn hide_when_due(app: &mut App) -> bool {
    let due = app.scene.take_exit_hide();
    if due {
        log::debug!("scene: hide requested");
        if app.scene.exit_clears() {
            hide_after_clear(app);
        } else {
            request_hide(app);
        }
    }
    due
}

fn hide_after_clear(app: &mut App) {
    let wake = app.runtime_state.wake_tx.clone();
    run_in_background(Box::new(move || {
        std::thread::sleep(CLEAR_WAIT);
        let _ = wake.unbounded_send(Wake::Hide);
    }));
    app.retick();
}

#[cfg(test)]
mod tests;
