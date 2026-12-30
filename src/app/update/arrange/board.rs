use iced::{Color, Rectangle};
use paper_widgets::Tones;

use super::{picker_rect, placement, search_rect};
use crate::app::App;
use crate::domain::strand::Rect;
use crate::frontend::arrange::{Board, Button, Grid, Target};
use crate::frontend::scene::layout::Mode;
use crate::frontend::strand::raster::ink;
use crate::frontend::ui::BarItem;

pub(super) fn rect(rect: Rectangle) -> Rect {
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

fn rgb(color: Color) -> [u8; 3] {
    let [red, green, blue, _] = color.into_rgba8();
    [red, green, blue]
}

pub(super) fn tones(app: &App) -> Tones {
    let palette = &app.theme.palette;
    let colours = paper_control::Palette {
        text: rgb(palette.surface_text),
        accent: rgb(palette.primary),
        shade: rgb(palette.surface),
    };
    ink(&colours, paper_widgets::luminance(colours.shade))
}

pub(super) fn board(app: &App) -> Board {
    let (width, height) = app.scene.viewport;
    let (model, bar) = crate::app::view::filter_bar_target(app, width, height);
    let buttons: Vec<Button> = model
        .items
        .iter()
        .filter_map(|item: &BarItem| {
            item.edit_id().map(|id| Button {
                id,
                rect: Rect::new(bar.x + item.x, bar.y + item.y, item.w, item.h),
            })
        })
        .collect();
    let present = Target::ALL.map(|target| placement::present(&app.config, target));
    let buttons = if model.ring.is_some() { Vec::new() } else { buttons };
    let attached = Target::ALL.map(|target| {
        app.config.position(placement::component(target)).is_some_and(|position| {
            position.reference == skwd_config::picker_layout::Reference::Picker
        })
    });
    let gridded = app.scene.mode == Mode::Grid;
    let grid = gridded.then(|| {
        let (columns, rows) = app.scene.grid_capacity();
        Grid {
            cell: [app.config.grid_thumb_width(), app.config.grid_thumb_height()],
            gap: [app.config.grid_gap_x(), app.config.grid_gap_y()],
            cells: [columns, rows],
        }
    });
    let session = app.panels.arrange.as_ref();
    let conflict = session.is_some_and(|session| session.conflict.is_some());
    Board {
        rects: [
            rect(picker_rect(app)),
            rect(bar),
            rect(search_rect(app)),
            rect(placement::rect(app, Target::Arrange)),
            rect(placement::rect(app, Target::Swatch)),
        ],
        attached,
        present,
        buttons,
        grid,
        movable: app.scene.frame_moves_picker(),
        resizable: app.scene.frame_sizes_picker(),
        steps: session.map_or(0, |session| session.history.index()),
        conflict,
    }
}
