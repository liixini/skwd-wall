use iced::widget::canvas::Frame;
use iced::{Point, Rectangle, Size};

use crate::frontend::animation::smoothstep;
use crate::frontend::scene::{BackPanel, card_flip_phases};
use crate::frontend::theme::Palette;

use super::actions::{draw_actions, draw_text};
use super::background::draw_surface;
use super::content::{draw_add, draw_fields, draw_tags, draw_toggles};
use super::layout::back_layout;

const UNSEEN: f32 = 0.01;

pub(crate) struct BackFades {
    pub(crate) surface: f32,
    pub(crate) content: f32,
    pub(crate) progress: f32,
}

pub(crate) fn back_fades(panel: &BackPanel) -> BackFades {
    if panel.unfurled.is_some() {
        return BackFades { surface: panel.progress, content: panel.progress, progress: 1.0 };
    }
    let (surface, progress) = if panel.coordinated_flip {
        let phases =
            card_flip_phases(panel.progress, panel.animate_flip_shader, panel.animate_flip_back);
        (phases.surface, phases.content)
    } else {
        (
            smoothstep(((panel.progress - 0.46) / 0.3).clamp(0.0, 1.0)),
            ((panel.progress - 0.56) / 0.44).clamp(0.0, 1.0),
        )
    };
    BackFades { surface, content: smoothstep(progress), progress }
}

pub fn back_seen(panel: &BackPanel) -> bool {
    back_fades(panel).surface > UNSEEN
}

pub(crate) fn draw_back(
    frame: &mut Frame,
    panel: &BackPanel,
    palette: &Palette,
    overview_set: bool,
    global_fade: f32,
) {
    let Some([cx, cy, hw, hh]) = panel.unfurled else {
        draw_card(frame, panel, palette, overview_set, global_fade);
        return;
    };
    let shown = Rectangle::new(Point::new(cx - hw, cy - hh), Size::new(hw * 2.0, hh * 2.0));
    frame.with_clip(shown, |frame| draw_card(frame, panel, palette, overview_set, global_fade));
}

fn draw_card(
    frame: &mut Frame,
    panel: &BackPanel,
    palette: &Palette,
    overview_set: bool,
    global_fade: f32,
) {
    let fades = back_fades(panel);
    let progress = fades.progress;
    let fade = fades.content * global_fade;
    let surface_fade = fades.surface * global_fade;
    if surface_fade <= UNSEEN {
        return;
    }
    let layout = back_layout(panel);
    draw_surface(frame, palette, panel, &layout, surface_fade);
    if fade <= UNSEEN {
        return;
    }
    draw_toggles(frame, palette, panel, &layout, progress, fade);
    draw_fields(frame, palette, panel, &layout, progress, fade);
    draw_tags(frame, palette, panel, &layout, progress, fade);
    draw_add(frame, palette, panel, &layout, progress, fade);
    draw_actions(frame, palette, panel, &layout, progress, fade, overview_set);
    draw_text(frame, palette, panel, &layout, progress, fade);
}

#[cfg(test)]
mod tests;
