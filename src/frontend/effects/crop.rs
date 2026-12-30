use crate::frontend::ui::probe::Press;
use crate::frontend::ui::reason;
use iced::advanced::image::Id;
use iced::widget::canvas::{self, Action, Frame, Path, Stroke};
use iced::widget::{column, container, image, stack};
use iced::{Alignment, Element, Event, Length, Point, Rectangle, Size, mouse};

use crate::app::Message;
use crate::contracts::media::{CROP_MAX_ZOOM, ImageCrop, TRANSFORM_CATEGORY};
use crate::frontend::theme::Palette;
use crate::frontend::ui::{folio_action, folio_slider, label, row, start, with_alpha};
use crate::i18n::tr;

use super::{Effects, EffectsMode, EffectsMsg, NAV_EFFECT};
use crate::frontend::components::touch::Touched;

const RATIOS: [Option<[u32; 2]>; 6] =
    [None, Some([16, 9]), Some([21, 9]), Some([32, 9]), Some([9, 16]), Some([1, 1])];
const MARGIN: f32 = 24.0;
const GAP: f32 = 10.0;
const TITLE_SIZE: f32 = 26.0;
const CONTROL_SIZE: f32 = 13.0;
const BUTTON_WIDTH: f32 = 116.0;
const RATIO_WIDTH: f32 = 70.0;
const ZOOM_WIDTH: f32 = 260.0;
const ZOOM_STEP: f64 = 0.05;
const SHADE_ALPHA: f32 = 0.66;
const OUTLINE_WIDTH: f32 = 2.0;
const CROP_SAVED: &str = "effects-saved-to";
const CROP_FAILED: &str = "effects-crop-failed";

#[derive(Debug, Clone, Copy)]
pub enum CropAction {
    Open,
    Back,
    Focus(bool),
    Aspect(Option<[u32; 2]>),
    Zoom(f64),
    Pan([f64; 2]),
    Save,
}

impl From<CropAction> for Message {
    fn from(action: CropAction) -> Self {
        Self::Effects(EffectsMsg::Crop(action))
    }
}

#[cfg_attr(test, derive(Debug))]
pub(super) struct CropEditor {
    crop: ImageCrop,
    image: image::Handle,
}

impl Effects {
    pub(crate) fn set_crop_size(&mut self, size: [u32; 2]) {
        self.crop_size = Some(size);
    }

    pub(crate) fn cropping(&self) -> bool {
        self.crop.is_some() && self.mode() == EffectsMode::Studio
    }

    pub(super) fn crop_ready(&self) -> bool {
        self.crop_size.is_some() && !self.is_busy()
    }

    pub(crate) fn crop_focused(&self) -> bool {
        self.editor.crop_focused
            && self.editor.nav_focus == NAV_EFFECT
            && self.selected().is_some_and(|effect| effect.category == TRANSFORM_CATEGORY)
    }

    pub(crate) fn edit_crop(&mut self, action: CropAction) {
        if let CropAction::Focus(focused) = action {
            self.editor.crop_focused = focused;
            return;
        }
        if self.is_busy() || self.mode() != EffectsMode::Studio || !self.has_effects_page() {
            return;
        }
        let Some(size) = self.crop_size else { return };
        match action {
            CropAction::Open => {
                let Some(rgba) = &self.preview.rgba else { return };
                let image = image::Handle::from_rgba(
                    self.preview.width,
                    self.preview.height,
                    rgba.as_ref().clone(),
                );
                self.crop = Some(CropEditor { crop: ImageCrop::default(), image });
                self.panel.status.clear();
            }
            CropAction::Back => {
                self.crop = None;
                self.panel.status.clear();
            }
            _ => {
                if let Some(editor) = &mut self.crop {
                    let crop = &mut editor.crop;
                    match action {
                        CropAction::Aspect(aspect) => {
                            let next = ImageCrop { aspect, ..*crop };
                            if next.rect(size).is_some() {
                                *crop = next;
                            }
                        }
                        CropAction::Zoom(zoom) => crop.zoom = zoom.clamp(1.0, CROP_MAX_ZOOM),
                        CropAction::Pan(delta) => {
                            let Some([_, _, width, height]) = crop.rect(size) else { return };
                            for (axis, extent) in [width, height].into_iter().enumerate() {
                                let half = f64::from(extent) / f64::from(size[axis]) * 0.5;
                                let center = crop.center[axis].clamp(half, 1.0 - half);
                                crop.center[axis] = (center + delta[axis]).clamp(half, 1.0 - half);
                            }
                        }
                        _ => return,
                    }
                    self.panel.status.clear();
                }
            }
        }
    }

    pub(crate) fn crop_copy(&self) -> Option<(ImageCrop, Id)> {
        let editor = self.crop.as_ref()?;
        let crop = editor.crop;
        let size = self.crop_size?;
        let rect = crop.rect(size)?;
        (self.cropping() && !self.is_busy() && rect != [0, 0, size[0], size[1]])
            .then_some((crop, editor.image.id()))
    }

    pub(crate) fn finish_crop(&mut self, editor: Id, result: Result<String, String>) {
        if self.crop.as_ref().is_none_or(|current| current.image.id() != editor) {
            return;
        }
        self.panel.busy = false;
        self.panel.status = match result {
            Ok(output) => crate::i18n::tr_args!(CROP_SAVED, output => output),
            Err(error) => crate::i18n::tr_args!(CROP_FAILED, error => error),
        };
    }

    pub(super) fn crop_view<'a>(&self, scale: f32, palette: &'a Palette) -> Element<'a, Message> {
        let (Some(editor), Some(size)) = (self.crop.as_ref(), self.crop_size) else {
            return container("").into();
        };
        let crop = editor.crop;
        let busy = self.is_busy();
        let toolbar = row![
            folio_action(
                tr("effects-crop-back"),
                false,
                Press::when(!busy, CropAction::Back.into(), reason::BUSY),
                Length::Fixed(BUTTON_WIDTH * scale),
                scale,
                palette
            ),
            label(tr("effects-crop"), TITLE_SIZE, scale, palette.surface_text),
            container("").width(Length::Fill),
            folio_action(
                tr(if busy { "effects-crop-saving" } else { "effects-crop-save" }),
                true,
                Press::when(self.crop_copy().is_some(), CropAction::Save.into(), reason::BUSY),
                Length::Fixed(BUTTON_WIDTH * scale),
                scale,
                palette
            ),
        ]
        .spacing(GAP * scale)
        .align_y(Alignment::Center);

        let mut ratios = row![].spacing(GAP * scale);
        for aspect in RATIOS {
            let text = aspect.map_or_else(
                || tr("effects-crop-original").to_string(),
                |[wide, high]| format!("{wide}:{high}"),
            );
            ratios = ratios.push(folio_action(
                text,
                crop.aspect == aspect,
                Press::when(
                    !busy && ImageCrop { aspect, ..crop }.rect(size).is_some(),
                    CropAction::Aspect(aspect).into(),
                    reason::UNAVAILABLE,
                ),
                Length::Fixed(RATIO_WIDTH * scale),
                scale,
                palette,
            ));
        }
        let zoom = row![
            label(tr("effects-crop-zoom"), CONTROL_SIZE, scale, palette.surface_text),
            container(folio_slider(
                1.0,
                CROP_MAX_ZOOM,
                crop.zoom,
                ZOOM_STEP,
                |value| CropAction::Zoom(value).into(),
                Message::Noop,
                palette,
            ))
            .width(Length::Fixed(ZOOM_WIDTH * scale)),
        ]
        .spacing(GAP * scale)
        .align_y(Alignment::Center);

        container(
            column![
                toolbar,
                stack![
                    image(editor.image.clone()).width(Length::Fill).height(Length::Fill),
                    crate::frontend::ui::probe::pressable(
                        canvas::Canvas::new(Touched::drags(CropCanvas {
                            crop,
                            size,
                            palette: *palette,
                            busy
                        }))
                        .width(Length::Fill)
                        .height(Length::Fill),
                        &Message::from(CropAction::Pan(crop.center)),
                        crate::frontend::ui::probe::Gesture::Drag,
                    ),
                ],
                ratios.wrap().align_x(start()),
                zoom,
                label(self.panel.status.clone(), CONTROL_SIZE, scale, palette.surface_text),
            ]
            .spacing(GAP * scale)
            .align_x(start()),
        )
        .padding(MARGIN * scale)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

struct CropCanvas {
    crop: ImageCrop,
    size: [u32; 2],
    palette: Palette,
    busy: bool,
}

impl CropCanvas {
    fn image_bounds(&self, bounds: Size) -> Rectangle {
        let source = Size::new(self.size[0] as f32, self.size[1] as f32);
        let scale = (bounds.width / source.width).min(bounds.height / source.height);
        let size = Size::new(source.width * scale, source.height * scale);
        Rectangle::new(
            Point::new((bounds.width - size.width) * 0.5, (bounds.height - size.height) * 0.5),
            size,
        )
    }
}

impl canvas::Program<Message> for CropCanvas {
    type State = Option<Point>;

    fn update(
        &self,
        drag: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        if self.busy {
            *drag = None;
            return None;
        }
        let image = self.image_bounds(bounds.size());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                *drag = cursor.position_in(bounds).filter(|point| image.contains(*point));
                drag.map(|_| Action::capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let start = drag.as_mut()?;
                let next = Point::new(position.x - bounds.x, position.y - bounds.y);
                let delta = next - *start;
                *start = next;
                Some(
                    Action::publish(
                        CropAction::Pan([
                            f64::from(delta.x / image.width.max(1.0)),
                            f64::from(delta.y / image.height.max(1.0)),
                        ])
                        .into(),
                    )
                    .and_capture(),
                )
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                drag.take().map(|_| Action::capture())
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                *drag = None;
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _drag: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let image = self.image_bounds(bounds.size());
        let mut frame = Frame::new(renderer, bounds.size());
        if let Some([left, top, width, height]) = self.crop.rect(self.size) {
            let sx = image.width / self.size[0] as f32;
            let sy = image.height / self.size[1] as f32;
            let left = left as f32 * sx;
            let top = top as f32 * sy;
            let width = width as f32 * sx;
            let height = height as f32 * sy;
            let right = (image.width - left - width).max(0.0);
            let bottom = (image.height - top - height).max(0.0);
            let shade = with_alpha(self.palette.background, SHADE_ALPHA);
            for (x, y, width, height) in [
                (0.0, 0.0, image.width, top),
                (0.0, top, left, height),
                (left + width, top, right, height),
                (0.0, top + height, image.width, bottom),
            ] {
                frame.fill_rectangle(
                    Point::new(image.x + x, image.y + y),
                    Size::new(width, height),
                    shade,
                );
            }
            frame.stroke(
                &Path::rectangle(
                    Point::new(image.x + left, image.y + top),
                    Size::new(width, height),
                ),
                Stroke::default().with_color(self.palette.primary).with_width(OUTLINE_WIDTH),
            );
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        drag: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if drag.is_some() {
            mouse::Interaction::Grabbing
        } else if !self.busy
            && cursor
                .position_in(bounds)
                .is_some_and(|point| self.image_bounds(bounds.size()).contains(point))
        {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}
