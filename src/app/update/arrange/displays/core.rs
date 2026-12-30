const INVENTORY_UNAVAILABLE: &str =
    "display inventory unavailable; retry when displays are connected";
const DISPLAY_SIZE_CHANGED: &str = "arrange-recipient-resized";
const SOURCE_SIZE_CHANGED: &str = "arrange-source-resized";
const DISPLAY_UNAVAILABLE: &str = "display unavailable";
const DISPLAY_SELECTION_CLOSED: &str = "display selection closed";
use std::collections::BTreeMap;

use skwd_config::picker_layout::{Layouts, Size};

use crate::app::App;
use crate::app::state::arrange::displays::OutputReview;

const ERROR: &str = "arrange-display-error";

pub(in crate::app::update::arrange) fn initial_reviews(
    app: &App,
) -> BTreeMap<String, OutputReview> {
    app.config
        .layout_output()
        .map(|output| {
            let viewport = Size { width: app.scene.viewport.0, height: app.scene.viewport.1 };
            (output.to_owned(), OutputReview { viewport })
        })
        .into_iter()
        .collect()
}

pub(in crate::app::update::arrange) fn validate_save(app: &mut App) -> bool {
    match save_ready(app) {
        Ok(()) => true,
        Err(error) => {
            app.show_toast(crate::i18n::tr_args!(ERROR, error => error));
            false
        }
    }
}

fn save_ready(app: &App) -> Result<(), String> {
    let session = app.panels.arrange.as_ref().ok_or_else(|| DISPLAY_SELECTION_CLOSED.to_owned())?;
    let original = Layouts::read(&super::super::document(session.history.original()))?;
    let current = Layouts::read(app.config.document())?;
    let changed: Vec<_> = current
        .outputs
        .iter()
        .filter(|(output, profile)| original.outputs.get(*output) != Some(*profile))
        .collect();
    if changed.is_empty() {
        return Ok(());
    }
    if app.daemon.output_statuses.is_empty() {
        return Err(INVENTORY_UNAVAILABLE.to_owned());
    }
    for (output, profile) in changed {
        let expected =
            session.output_reviews.get(output).map_or(profile.viewport, |review| review.viewport);
        let status = app
            .daemon
            .output_statuses
            .iter()
            .find(|status| status.is_connected() && status.monitor() == output)
            .ok_or_else(|| DISPLAY_UNAVAILABLE.to_owned())?;
        let (width, height) = status.logical_size();
        if width as f32 != expected.width || height as f32 != expected.height {
            let key = if app.config.layout_output() == Some(output.as_str()) {
                SOURCE_SIZE_CHANGED
            } else {
                DISPLAY_SIZE_CHANGED
            };
            return Err(crate::i18n::tr(key).to_string());
        }
    }
    Ok(())
}
