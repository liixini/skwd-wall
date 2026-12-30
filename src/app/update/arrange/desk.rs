use iced::advanced::image::Handle;

use crate::app::App;
use crate::infrastructure::desktop::{self, Crop};
use crate::infrastructure::runtime::Wake;

const DESK_THREAD: &str = "studio-desk";

pub(in crate::app) fn request(app: &mut App) {
    let art = app.daemon.current_wallpaper_art.clone();
    let scale = crate::frontend::components::surface_scale();
    let size =
        [app.scene.viewport.0, app.scene.viewport.1].map(|side| (side * scale).round() as u32);
    let sender = app.runtime_state.wake_tx.clone();
    let Some(session) = app.panels.arrange.as_mut() else { return };
    if session.desk_source == art {
        return;
    }
    session.desk_source.clone_from(&art);
    session.desk = None;
    let Some(path) = art else { return };
    desktop::crop_apart(DESK_THREAD, path, size, Crop::Cover, move |source, shown| {
        let _ = sender.unbounded_send(Wake::Desk { source, rgba: shown.rgba, size: shown.size });
    });
}

pub(in crate::app) fn delivered(app: &mut App, source: &str, rgba: Vec<u8>, size: [u32; 2]) {
    let Some(session) = app.panels.arrange.as_mut() else { return };
    if session.desk_source.as_deref() != Some(source) {
        return;
    }
    let [width, height] = size;
    session.desk = Some(Handle::from_rgba(width, height, rgba));
    app.retick();
}
