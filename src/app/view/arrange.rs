use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, Stack, button, container, image, opaque, scrollable, stack, text};
use iced::{Color, ContentFit, Element, Length, Padding, Rectangle, Shadow, Size, Vector};

use crate::app::helpers::upgrade::Progress;
use crate::app::update::arrange::placement;
use crate::app::{App, Message};
use crate::contracts::rendering::PreviewRenderer;
use crate::domain::strand::zone_top;
use crate::frontend::arrange::{self, ArrangeMsg, Target, Zoom};
use crate::frontend::components;
use crate::frontend::components::tag::{TAG, Tag};
use crate::frontend::settings;
use crate::frontend::strand::tokens::FRAME;
use crate::frontend::theme::Palette;
use crate::frontend::ui::row;
use crate::frontend::ui::{self, UI_FONT};
use crate::infrastructure::config::Config;
use crate::rendering::effects::GpuPreviewRenderer;

const ENTRY: &str = "arrange-entry";
const STAGE_SHADOW: Shadow = Shadow {
    color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.6 },
    offset: Vector::new(0.0, 18.0),
    blur_radius: 50.0,
};
pub(crate) const ENTRY_PAD: f32 = 18.0;
const ENTRY_TYPE: f32 = 12.0;
const ENTRY_LINE: f32 = 1.3;
const ENTRY_BUTTON_PAD: f32 = 10.0;
const THREAD_CLEAR: f32 = 8.0;
const ENTRY_INSET: f32 = ENTRY_BUTTON_PAD + ENTRY_BUTTON_PAD;
pub(crate) const ENTRY_HEIGHT: f32 = ENTRY_TYPE * ENTRY_LINE + ENTRY_INSET;
pub(crate) const FLOAT_CLEAR: f32 =
    2.0 * (FRAME.widget_pad + FRAME.gem * FRAME.gem_grow) + FRAME.stem_min;

pub(crate) const fn rest_bottom(height: f32) -> f32 {
    let edge = height - ENTRY_PAD;
    let thread = zone_top(height) - THREAD_CLEAR;
    if edge < thread { edge } else { thread }
}

pub(crate) fn clear_bottom(
    app: &App,
    config: &Config,
    viewport: (f32, f32),
    corner: (f32, f32),
    size: Size,
) -> f32 {
    let (left, bottom) = corner;
    let context = super::layout::LayoutContext::projected(config, viewport);
    let ring = super::dial_layout(app, &context);
    let panel = super::tag_cloud_bounds(app, &context, ring.as_ref());
    let near = Rectangle {
        x: panel.x - FLOAT_CLEAR,
        y: panel.y - FLOAT_CLEAR,
        width: panel.width + 2.0 * FLOAT_CLEAR,
        height: panel.height + 2.0 * FLOAT_CLEAR,
    };
    let rest =
        Rectangle { x: left, y: bottom - size.height, width: size.width, height: size.height };
    if rest.intersects(&near) { bottom.min(panel.y - FLOAT_CLEAR) } else { bottom }
}

pub(crate) fn float_left(app: &App, config: &Config, viewport: (f32, f32)) -> f32 {
    if config.filter_bar_orientation() != super::layout::VERTICAL {
        return ENTRY_PAD;
    }
    let context = super::layout::LayoutContext::projected(config, viewport);
    let bar = super::chrome::bar_bounds(app, &context);
    let right = bar.x + bar.width;
    if bar.x < viewport.0 - right { right + ENTRY_PAD } else { ENTRY_PAD }
}

pub(crate) fn arrange_bounds(app: &App, config: &Config, viewport: (f32, f32)) -> Rectangle {
    let width = ui::cached_line_width(crate::i18n::tr(ENTRY), ENTRY_TYPE, UI_FONT);
    let size = Size::new(width + ENTRY_INSET, ENTRY_HEIGHT);
    let left = float_left(app, config, viewport);
    let shared = crate::app::swatch_on(config) && config.swatch_position().is_none();
    let wide =
        if shared { size.width.max(crate::app::swatch_width(app, config)) } else { size.width };
    let stack = Size::new(wide, size.height);
    let bottom = clear_bottom(app, config, viewport, (left, rest_bottom(viewport.1)), stack);
    let corner = (left, bottom);
    placement::floated(config.arrange_position(), corner, size, viewport)
}

pub(crate) fn pinned<'a>(
    app: &App,
    target: Target,
    plate: Element<'a, Message>,
) -> Element<'a, Message> {
    let rect = placement::drawn(app, target);
    let bottom = (app.scene.viewport.1 - rect.y - rect.height).max(0.0);
    container(plate)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(iced::alignment::Vertical::Bottom)
        .padding(Padding { left: rect.x, bottom, ..Padding::ZERO })
        .into()
}

pub(super) fn entry(app: &App) -> Element<'_, Message> {
    let label = text(crate::i18n::tr(ENTRY))
        .font(UI_FONT)
        .size(ENTRY_TYPE)
        .line_height(iced::widget::text::LineHeight::Relative(ENTRY_LINE));
    let plate = button(label)
        .padding(ENTRY_BUTTON_PAD)
        .on_press(Message::Arrange(ArrangeMsg::Begin))
        .style(move |_, status| ui::folio_button_style(false, false, &app.theme.palette, status));
    pinned(app, Target::Arrange, plate.into())
}

pub(super) fn preparing(app: &App, progress: Progress) -> Element<'_, Message> {
    let entry = placement::drawn(app, Target::Arrange);
    let tag = Tag {
        text: progress.text,
        action: progress.action,
        done: progress.done,
        on_press: Message::Settings(settings::SettingsMsg::Run(progress.then)),
        palette: &app.theme.palette,
    };
    let above = entry.y - TAG.lift - tag.size().height;
    let top = if above >= 0.0 { above } else { entry.y + entry.height + TAG.lift };
    container(tag.view())
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding { left: entry.x, top, ..Padding::ZERO })
        .into()
}

fn backdrop(art: Option<image::Handle>, palette: &Palette) -> Element<'_, Message> {
    match art {
        Some(art) => image(art)
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover)
            .into(),
        None => container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| ui::bg_style(palette.background))
            .into(),
    }
}

pub(super) fn studio<'a>(app: &'a App, picker: Stack<'a, Message>) -> Element<'a, Message> {
    let session = app.panels.arrange.as_ref().unwrap();
    let editor = &session.editor;
    let palette = &app.theme.palette;
    let (width, height) = app.scene.viewport;
    let output = [width, height];
    let scale = app.config.ui_scale();
    let stage = arrange::stage(output, &editor.studio, scale);
    let plays = app.studio_previews();
    let mut shown = stack![backdrop(session.desk.clone(), palette), picker];
    let style = ui::BarVisualStyle::from_key(&app.config.filter_bar_visual_style());
    if let Some(reorder) = app.chrome.bar.reorder.as_ref().filter(|_| !plays) {
        let bar = reorder.edit_bar(style, &app.theme.swatch);
        shown = shown.push(arrange::edit_bar(bar, palette).map(Message::Arrange));
    }
    if let Some(frame) = app.panels.transition_preview.frame.clone().filter(|_| plays) {
        shown = shown.push(opaque(GpuPreviewRenderer.view(frame)));
    }
    let [wide, high] = stage.desktop(output);
    let edge = arrange::rule(palette);
    let rim = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| ui::box_style(Color::TRANSPARENT, edge));
    let mut layers = stack![components::scaled(shown, Size::new(width, height), stage.zoom), rim];
    if !plays {
        layers = layers.push(components::layered(
            editor.canvas(app.chrome.bar.menu.is_some()).map(Message::Arrange),
        ));
    }
    let framed =
        container(layers).width(Length::Fixed(wide)).height(Length::Fixed(high)).style(|_| {
            let mut style = ui::bg_style(Color::TRANSPARENT);
            style.shadow = STAGE_SHADOW;
            style
        });
    let placed = container(framed)
        .padding(Padding { left: stage.at[0], top: stage.at[1], ..Padding::ZERO })
        .width(Length::Fixed(stage.content[0]))
        .height(Length::Fixed(stage.content[1]));
    let area: Element<'_, Message> = match editor.studio.zoom {
        Zoom::Fit => placed.into(),
        Zoom::Full => scrollable(placed)
            .direction(Direction::Both {
                vertical: Scrollbar::default(),
                horizontal: Scrollbar::default(),
            })
            .on_scroll(|seen| {
                let offset = seen.absolute_offset();
                Message::Arrange(ArrangeMsg::Studio(arrange::StudioMsg::Scroll([
                    offset.x, offset.y,
                ])))
            })
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    };
    let mut body = row![container(area).width(Length::Fill).height(Length::Fill)];
    let studio = &editor.studio;
    if studio.panel {
        let state = &app.panels.settings;
        let ink = settings::Ink {
            values: &state.inputs,
            focus: settings::FocusCtx {
                keyboard_focus: state.focus,
                focused_control: state.focused_control,
                focused_choice: state.focused_choice,
                expanded_details: &state.expanded_details,
                bar_reveals: &state.bar_reveals,
                active_input: state.input_edit.as_ref().map(|edit| edit.key.as_str()),
                armed: state.armed.as_ref(),
            },
            calm: settings::CalmCtx {
                open: None,
                section: 0,
                busy: 0.0,
                pop: state.pop,
                edit: state.edit,
                instant: settings::SETTINGS_MOTION.reduced(app.motion_profile()),
                closing: None,
            },
            scale,
            palette,
            motion: app.motion_profile(),
            width: arrange::pane_width(scale),
            restore: |path| Message::Arrange(ArrangeMsg::Studio(arrange::StudioMsg::Restore(path))),
        };
        body = body.push(arrange::studio_column(&arrange::Column {
            studio,
            mode: app.scene.mode,
            changes: session.changes,
            ink,
        }));
    } else {
        body = body.push(arrange::studio_rail(arrange::Rail {
            studio,
            changes: session.changes,
            scale,
            palette,
        }));
    }
    let desk = arrange::desk(palette);
    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| ui::bg_style(desk))
        .into()
}
