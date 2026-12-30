use std::collections::hash_map::Entry;

use iced::advanced::image::Handle;

use crate::app::App;
use crate::frontend::settings::{page, picture_size};
use crate::infrastructure::desktop::{self, Crop};
use crate::infrastructure::runtime::Wake;

const DISPLAY_THREAD: &str = "settings-display";

pub(super) fn request(app: &mut App) {
    let settings = &app.panels.settings;
    if !settings.open || settings.tab != page::WALLPAPERS_DISPLAYS {
        return;
    }
    let scale = app.config.ui_scale() * crate::frontend::components::surface_scale();
    let wanted: Vec<(String, [u32; 2])> = app
        .daemon
        .output_statuses
        .iter()
        .filter(|out| out.is_connected())
        .filter_map(|out| {
            let path = app.daemon.output_wallpaper_art.get(out.target())?.image.clone()?;
            let (width, height) = out.logical_size();
            Some((path, picture_size([width, height], scale)))
        })
        .collect();
    for (path, size) in wanted {
        let Entry::Vacant(slot) = app.panels.settings.pictures.entry(path.clone()) else {
            continue;
        };
        slot.insert(None);
        let sender = app.runtime_state.wake_tx.clone();
        desktop::crop_apart(DISPLAY_THREAD, path, size, Crop::Cover, move |source, shown| {
            let _ =
                sender.unbounded_send(Wake::Display { source, rgba: shown.rgba, size: shown.size });
        });
    }
}

pub(in crate::app) fn delivered(
    app: &mut App,
    source: &str,
    rgba: Vec<u8>,
    size: [u32; 2],
) -> bool {
    let Some(slot) = app.panels.settings.pictures.get_mut(source) else {
        return false;
    };
    let [width, height] = size;
    *slot = Some(Handle::from_rgba(width, height, rgba));
    true
}
