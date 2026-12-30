use crate::frontend::ui::probe::{Gesture, Press, pressable};
use crate::frontend::ui::reason;
use iced::widget::{button, column, container, image, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use super::builtin;
use super::state::{
    NUMBER_FIELD, PresetPanel, PresetView, ScenePropMsg, SceneProperties, ShareForm, ShortcutDraft,
    ShortcutStep,
};
use crate::app::Message;
use crate::domain::scene_properties::{
    Pasted, SceneAlert, SceneOrigin, SceneProperty, ScenePropertyKind, ShortcutKind, slider_text,
};
use crate::frontend::theme::Palette;
use crate::frontend::ui::{
    DropdownSpec, FOLIO_INDEX_WIDTH, TWISTY_CLOSED, TWISTY_OPEN, TYPE_SMALL, dropdown,
    folio_action, folio_action_rows, folio_action_width, folio_action_wrap,
    folio_destructive_action, folio_entry_style, folio_ghost_field, folio_ghost_input,
    folio_index_shell, folio_line_button_style, folio_masthead, folio_rule, folio_scroll_padding,
    folio_sheet, folio_sheet_dims, folio_slider, label, outside_press, row, with_alpha,
};
use crate::i18n::{tr, tr_args};

const SECTION_SPACING: f32 = 14.0;
const LABEL_WIDTH: f32 = 218.0;
const BODY_SIZE: f32 = 13.0;
const TITLE_SIZE: f32 = 15.0;
const GROUP_SIZE: f32 = 12.0;
const VALUE_SIZE: f32 = 11.0;
const NOTE_ALPHA: f32 = 0.58;
const LINE_HEIGHT: f32 = 1.35;
const ALERT_FILL_ALPHA: f32 = 0.16;
const ALERT_PADDING: f32 = 10.0;
const GROUP_PADDING: [f32; 2] = [10.0, 8.0];
const GROUP_GAP: f32 = 9.0;
const NUMBER_WIDTH: f32 = 86.0;
const CONTROL_GAP: f32 = 10.0;
const STACK_GAP: f32 = 9.0;
const ROW_GAP: f32 = 12.0;
const LABEL_GAP: f32 = 5.0;
const ADJACENT_GAP: f32 = 20.0;
const STACK_WIDTH: f32 = 590.0;
const CHOICE_ROWS: usize = 2;
const BUILTIN_DEFAULT: &str = "scene-props-builtin-default";
const FIELD_LABEL_WIDTH: f32 = 96.0;
const SHORTCUT_KINDS: [(ShortcutKind, &str); 4] = [
    (ShortcutKind::File, "scene-props-shortcut-file"),
    (ShortcutKind::Directory, "scene-props-shortcut-directory"),
    (ShortcutKind::Web, "scene-props-shortcut-web"),
    (ShortcutKind::Command, "scene-props-shortcut-command"),
];
const NOTHING_IMPORTED: &str = "scene-props-texture-none";
const NOTHING_BOUND: &str = "scene-props-shortcut-none";
const SELECT_FILE: &str = "scene-props-select-file";
const SELECT_FOLDER: &str = "scene-props-select-folder";
const SHOW_IN_FOLDER: &str = "scene-props-texture-reveal";
const REMOVE: &str = "scene-props-remove";
const ASSIGN: &str = "scene-props-shortcut-assign";
const EDITOR_TITLE: &str = "scene-props-shortcut-title";
const USAGE_HINT: &str = "scene-props-shortcut-hint";
const SECURITY_LEAD: &str = "scene-props-shortcut-security-lead";
const SECURITY_NOTICE: &str = "scene-props-shortcut-security";
const PATH_LABEL: &str = "scene-props-shortcut-path";
const ARGUMENTS_LABEL: &str = "scene-props-shortcut-arguments";
const URL_LABEL: &str = "scene-props-shortcut-url";
const COMMAND_LABEL: &str = "scene-props-shortcut-command-label";
const CLEAR: &str = "scene-props-shortcut-clear";
const TEST: &str = "scene-props-shortcut-test";
const APPLY: &str = "scene-props-shortcut-apply";
const CANCEL: &str = "scene-props-cancel";
pub const PRESET_NAME_FIELD: &str = "scene-props-preset-name-field";
const PRESETS_TITLE: &str = "scene-props-presets";
const PRESET_LOAD: &str = "scene-props-preset-load";
const PRESET_SAVE: &str = "scene-props-preset-save";
const PRESET_SHARE: &str = "scene-props-preset-share";
const PRESET_APPLY_ALL: &str = "scene-props-preset-apply-all";
const PRESET_EMPTY: &str = "scene-props-preset-empty";
const PRESET_LOCAL: &str = "scene-props-preset-local";
const PRESET_WORKSHOP: &str = "scene-props-preset-workshop";
const PRESET_NAME: &str = "scene-props-preset-name";
const PRESET_SAVE_NOTE: &str = "scene-props-preset-save-note";
const PRESET_DELETE: &str = "scene-props-preset-delete";
const SHARE_TITLE: &str = "scene-props-share-title";
const SHARE_NOTE: &str = "scene-props-share-note";
const SHARE_BASE64_NOTE: &str = "scene-props-share-base64-note";
const SHARE_COPY: &str = "scene-props-share-copy";
const SHARE_COPY_BASE64: &str = "scene-props-share-copy-base64";
const SHARE_PASTE: &str = "scene-props-share-paste";
const SHARE_APPLY: &str = "scene-props-share-apply";
const SHARE_READY: &str = "scene-props-share-ready";
const SHARE_UNREADABLE: &str = "scene-props-share-unreadable";
const SHARE_TOO_LONG: &str = "scene-props-share-too-long";
const SHARE_EMPTY: &str = "scene-props-share-empty";
const DEFAULTS_TITLE: &str = "scene-props-defaults-title";
const DEFAULTS_NOTE: &str = "scene-props-defaults-note";
const DEFAULTS_RESTORE: &str = "scene-props-defaults-restore";
const DEFAULTS_ALL: &str = "scene-props-defaults-all";
const DEFAULTS_SELECTION: &str = "scene-props-defaults-selection";
const DEFAULTS_APPLY: &str = "scene-props-defaults-apply";
pub(super) const FLAG_ON: &str = "scene-props-on";
pub(super) const FLAG_OFF: &str = "scene-props-off";

fn wrap(message: ScenePropMsg) -> Message {
    Message::SceneProps(message)
}

fn swatch<'a>(property: &SceneProperty, scale: f32, palette: &Palette) -> Element<'a, Message> {
    let colour = property
        .value
        .colour()
        .map_or(palette.surface, |[red, green, blue]| Color::from_rgb(red, green, blue));
    container(text(""))
        .width(Length::Fixed(38.0 * scale))
        .height(Length::Fixed(20.0 * scale))
        .style(move |_| crate::frontend::ui::box_style(colour, with_alpha(Color::BLACK, 0.38)))
        .into()
}

pub(super) fn flag_width(captions: [&str; 2], scale: f32) -> f32 {
    captions.iter().map(|caption| folio_action_width(caption, scale)).fold(0.0, f32::max)
}

fn control<'a>(
    property: &'a SceneProperty,
    panel: &'a SceneProperties,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let name = property.name.clone();
    match property.kind {
        ScenePropertyKind::Flag => {
            let on = property.value.flag();
            let caption = if on { tr(FLAG_ON) } else { tr(FLAG_OFF) };
            folio_action(
                caption,
                on,
                Some(wrap(ScenePropMsg::Toggle(name))),
                Length::Fixed(flag_width([tr(FLAG_ON), tr(FLAG_OFF)], scale)),
                scale,
                palette,
            )
        }
        ScenePropertyKind::Range => {
            let (min, max, step) = property.range();
            let value = property.value.number();
            let slide_name = name.clone();
            let entry: Element<'a, Message> = if let Some(draft) = panel.draft(&property.name) {
                let field = entry_field(
                    &property.name,
                    draft,
                    Length::Fixed(NUMBER_WIDTH * scale),
                    scale,
                    palette,
                )
                .id(iced::widget::Id::new(NUMBER_FIELD));
                let typed = wrap(ScenePropMsg::FieldInput(name.clone(), String::new()));
                outside_press(
                    pressable(field, &typed, Gesture::Type),
                    Some(wrap(ScenePropMsg::FieldCommit)),
                )
            } else {
                let edit = wrap(ScenePropMsg::EditNumber(name.clone()));
                pressable(
                    button(label(slider_text(value), VALUE_SIZE, scale, palette.surface_text))
                        .padding(0)
                        .on_press(edit.clone())
                        .style(move |_theme, status| {
                            folio_line_button_style(false, false, palette, 1.0, status)
                        }),
                    &edit,
                    Gesture::Press,
                )
            };
            row![
                container(folio_slider(
                    min,
                    max,
                    value.clamp(min, max),
                    step,
                    move |next| wrap(ScenePropMsg::Slide(slide_name.clone(), next)),
                    wrap(ScenePropMsg::Commit(name)),
                    palette,
                ))
                .width(Length::Fill),
                entry,
            ]
            .spacing(CONTROL_GAP * scale)
            .align_y(Alignment::Center)
            .into()
        }
        ScenePropertyKind::Choice => {
            let captions: Vec<String> = property
                .choices
                .iter()
                .map(|choice| builtin::choice_caption(property, choice))
                .collect();
            if folio_action_rows(&captions, available, scale) > CHOICE_ROWS {
                let current = property
                    .choices
                    .iter()
                    .position(|choice| choice.value.same_choice(&property.value))
                    .map(|idx| idx.to_string())
                    .unwrap_or_default();
                let options = captions
                    .into_iter()
                    .enumerate()
                    .map(|(idx, caption)| (idx.to_string(), caption));
                return dropdown(
                    DropdownSpec {
                        options: options.collect(),
                        current,
                        scale,
                        fade: 1.0,
                        palette,
                        focused: false,
                        width: Length::Fill,
                    },
                    move |picked| {
                        wrap(ScenePropMsg::Choose(
                            name.clone(),
                            picked.parse().unwrap_or(usize::MAX),
                        ))
                    },
                );
            }
            let actions = captions
                .into_iter()
                .zip(&property.choices)
                .enumerate()
                .map(|(idx, (caption, choice))| {
                    let active = choice.value.same_choice(&property.value);
                    (caption, active, wrap(ScenePropMsg::Choose(name.clone(), idx)))
                })
                .collect();
            folio_action_wrap(actions, available, scale, palette)
        }
        ScenePropertyKind::Colour => {
            let draft = panel.colour_draft(&property.name).unwrap_or_default();
            let input_name = name.clone();
            let mut editor = column![
                row![
                    swatch(property, scale, palette),
                    folio_ghost_field(
                        draft,
                        "1.000 1.000 1.000",
                        move |next| wrap(ScenePropMsg::ColourInput(input_name.clone(), next)),
                        wrap(ScenePropMsg::ColourCommit(name.clone())),
                        Length::Fill,
                        scale,
                        palette,
                    ),
                    folio_action(
                        tr("theme-designer-set-colour"),
                        false,
                        Some(wrap(ScenePropMsg::ColourCommit(name.clone()))),
                        Length::Fixed(folio_action_width(tr("theme-designer-set-colour"), scale)),
                        scale,
                        palette,
                    ),
                ]
                .spacing(8.0 * scale)
                .align_y(Alignment::Center)
            ]
            .spacing(5.0 * scale);
            for (channel, (caption, value)) in ["browser-red", "browser-green", "browser-blue"]
                .into_iter()
                .zip(property.value.colour().unwrap_or([1.0; 3]))
                .enumerate()
            {
                let slide_name = name.clone();
                editor = editor.push(
                    row![
                        container(label(tr(caption), TYPE_SMALL, scale, palette.surface_text))
                            .width(Length::Fixed(58.0 * scale)),
                        container(folio_slider(
                            0.0,
                            1.0,
                            f64::from(value).clamp(0.0, 1.0),
                            0.001,
                            move |next| wrap(ScenePropMsg::ColourSlide(
                                slide_name.clone(),
                                channel,
                                next
                            )),
                            wrap(ScenePropMsg::Commit(name.clone())),
                            palette,
                        ))
                        .width(Length::Fill),
                    ]
                    .spacing(8.0 * scale)
                    .align_y(Alignment::Center),
                );
            }
            editor.into()
        }
        ScenePropertyKind::TextInput => {
            let draft = panel.draft(&property.name);
            let field = entry_field(
                &property.name,
                draft.unwrap_or(property.value.text()),
                Length::Fill,
                scale,
                palette,
            );
            let typed = pressable(
                field,
                &wrap(ScenePropMsg::FieldInput(name, String::new())),
                Gesture::Type,
            );
            outside_press(typed, draft.map(|_| wrap(ScenePropMsg::FieldCommit)))
        }
        ScenePropertyKind::SceneTexture => {
            let path = property.value.text();
            let shown = std::path::Path::new(path)
                .file_name()
                .map(|file| file.to_string_lossy().into_owned())
                .filter(|_| property.file_set());
            let mut actions = vec![action(
                tr(SELECT_FILE),
                ScenePropMsg::PickTexture(name.clone()),
                scale,
                palette,
            )];
            if property.file_set() {
                actions.push(action(
                    tr(SHOW_IN_FOLDER),
                    ScenePropMsg::RevealTexture(name.clone()),
                    scale,
                    palette,
                ));
                actions.push(removal(ScenePropMsg::ClearFile(name), scale, palette));
            }
            file_row(shown.as_deref().unwrap_or(tr(NOTHING_IMPORTED)), actions, scale, palette)
        }
        ScenePropertyKind::Shortcut => {
            let shown =
                property.value.shortcut().filter(|_| property.file_set()).map(|shortcut| {
                    format!("{}: {}", shortcut_caption(shortcut.kind), shortcut.path)
                });
            let mut actions =
                vec![action(tr(ASSIGN), ScenePropMsg::EditShortcut(name.clone()), scale, palette)];
            if property.file_set() {
                actions.push(removal(ScenePropMsg::ClearFile(name), scale, palette));
            }
            file_row(shown.as_deref().unwrap_or(tr(NOTHING_BOUND)), actions, scale, palette)
        }
        _ => column![].into(),
    }
}

fn entry_field<'a>(
    name: &str,
    value: &'a str,
    width: Length,
    scale: f32,
    palette: &'a Palette,
) -> iced::widget::TextInput<'a, Message> {
    let typed = name.to_owned();
    folio_ghost_input(
        value,
        "",
        move |next| wrap(ScenePropMsg::FieldInput(typed.clone(), next)),
        wrap(ScenePropMsg::FieldCommit),
        width,
        scale,
        palette,
    )
    .style(move |_theme, status| folio_entry_style(palette, status))
}

fn action<'a>(
    caption: &str,
    message: ScenePropMsg,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    folio_action(
        caption.to_owned(),
        false,
        Some(wrap(message)),
        Length::Fixed(folio_action_width(caption, scale)),
        scale,
        palette,
    )
}

fn removal(message: ScenePropMsg, scale: f32, palette: &Palette) -> Element<'_, Message> {
    folio_destructive_action(
        tr(REMOVE),
        false,
        Some(wrap(message)),
        Length::Fixed(folio_action_width(tr(REMOVE), scale)),
        scale,
        palette,
    )
}

fn file_row<'a>(
    shown: &str,
    actions: Vec<Element<'a, Message>>,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    column![
        paragraph(shown.to_owned(), VALUE_SIZE, palette.surface_text, scale),
        crate::frontend::ui::Flow::new(actions).spacing(CONTROL_GAP * scale),
    ]
    .spacing(LABEL_GAP * scale)
    .into()
}

#[must_use]
pub fn shortcut_caption(kind: ShortcutKind) -> &'static str {
    SHORTCUT_KINDS.iter().find(|(known, _)| *known == kind).map_or("", |(_, key)| tr(key))
}

fn alert_box<'a>(
    body: Element<'a, Message>,
    alert: SceneAlert,
    scale: f32,
    palette: &Palette,
) -> Element<'a, Message> {
    let tone = alert_tone(alert, palette);
    container(body)
        .width(Length::Fill)
        .padding(ALERT_PADDING * scale)
        .style(move |_| crate::frontend::ui::box_style(with_alpha(tone, ALERT_FILL_ALPHA), tone))
        .into()
}

fn labelled<'a>(
    caption: &str,
    field: Element<'a, Message>,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    row![
        container(label(caption.to_owned(), BODY_SIZE, scale, palette.surface_text))
            .width(Length::Fixed(FIELD_LABEL_WIDTH * scale)),
        container(field).width(Length::Fill),
    ]
    .spacing(CONTROL_GAP * scale)
    .align_y(Alignment::Center)
    .into()
}

fn shortcut_field<'a>(
    value: &'a str,
    on_input: fn(String) -> ScenePropMsg,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let field = folio_ghost_input(
        value,
        "",
        move |next| wrap(on_input(next)),
        wrap(ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply)),
        Length::Fill,
        scale,
        palette,
    )
    .style(move |_theme, status| folio_entry_style(palette, status));
    pressable(field, &wrap(on_input(String::new())), Gesture::Type)
}

fn shortcut_editor<'a>(
    property: &'a SceneProperty,
    draft: &'a ShortcutDraft,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let kinds = SHORTCUT_KINDS
        .iter()
        .map(|(kind, key)| {
            (tr(key).to_owned(), draft.kind == Some(*kind), wrap(ScenePropMsg::ShortcutKind(*kind)))
        })
        .collect();
    let mut editor = column![
        paragraph(
            crate::i18n::tr_args!(EDITOR_TITLE, name => property.label.as_str()),
            TITLE_SIZE,
            palette.primary,
            scale
        ),
        folio_action_wrap(kinds, available, scale, palette),
    ]
    .spacing(STACK_GAP * scale);
    let security = || {
        alert_box(
            paragraph(
                format!("{} {}", tr(SECURITY_LEAD), tr(SECURITY_NOTICE)),
                BODY_SIZE,
                palette.surface_text,
                scale,
            ),
            SceneAlert::Danger,
            scale,
            palette,
        )
    };
    match draft.kind {
        None => {
            editor = editor.push(paragraph(tr(USAGE_HINT), BODY_SIZE, palette.surface_text, scale));
        }
        Some(kind) => {
            if kind != ShortcutKind::Directory {
                editor = editor.push(security());
            }
            let (caption, input): (&str, fn(String) -> ScenePropMsg) = match kind {
                ShortcutKind::Web => (tr(URL_LABEL), ScenePropMsg::ShortcutPath),
                ShortcutKind::Command => (tr(COMMAND_LABEL), ScenePropMsg::ShortcutPath),
                ShortcutKind::File | ShortcutKind::Directory => {
                    (tr(PATH_LABEL), ScenePropMsg::ShortcutPath)
                }
            };
            let field = shortcut_field(&draft.path, input, scale, palette);
            let field: Element<'a, Message> = if kind.picks() {
                let pick = if kind == ShortcutKind::Directory {
                    tr(SELECT_FOLDER)
                } else {
                    tr(SELECT_FILE)
                };
                row![
                    container(field).width(Length::Fill),
                    action(pick, ScenePropMsg::PickShortcutPath, scale, palette)
                ]
                .spacing(CONTROL_GAP * scale)
                .align_y(Alignment::Center)
                .into()
            } else {
                field
            };
            editor = editor.push(labelled(caption, field, scale, palette));
            if kind == ShortcutKind::File {
                let arguments = shortcut_field(
                    &draft.arguments,
                    ScenePropMsg::ShortcutArguments,
                    scale,
                    palette,
                );
                editor = editor.push(labelled(tr(ARGUMENTS_LABEL), arguments, scale, palette));
            }
        }
    }
    let testable = draft.shortcut().is_some();
    let test = folio_action(
        tr(TEST),
        false,
        Press::when(
            testable,
            wrap(ScenePropMsg::ShortcutConfirm(ShortcutStep::Test)),
            reason::UNCHANGED,
        ),
        Length::Fixed(folio_action_width(tr(TEST), scale)),
        scale,
        palette,
    );
    let clear = folio_destructive_action(
        tr(CLEAR),
        false,
        Some(wrap(ScenePropMsg::ShortcutClear)),
        Length::Fixed(folio_action_width(tr(CLEAR), scale)),
        scale,
        palette,
    );
    editor
        .push(
            row![
                clear,
                test,
                iced::widget::Space::new().width(Length::Fill),
                action(tr(CANCEL), ScenePropMsg::ShortcutCancel, scale, palette),
                folio_action(
                    tr(APPLY),
                    true,
                    Some(wrap(ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply))),
                    Length::Fixed(folio_action_width(tr(APPLY), scale)),
                    scale,
                    palette,
                ),
            ]
            .spacing(CONTROL_GAP * scale)
            .align_y(Alignment::Center),
        )
        .into()
}

fn links<'a>(
    property: &'a SceneProperty,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Option<Element<'a, Message>> {
    let actions: Vec<_> = property
        .links
        .iter()
        .filter(|link| !link.label.is_empty())
        .map(|link| (link.label.clone(), false, wrap(ScenePropMsg::OpenLink(link.url.clone()))))
        .collect();
    (!actions.is_empty()).then(|| folio_action_wrap(actions, available, scale, palette))
}

fn paragraph<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
    size: f32,
    colour: Color,
    scale: f32,
) -> Element<'a, Message> {
    label(content, size, scale, colour)
        .line_height(iced::widget::text::LineHeight::Relative(LINE_HEIGHT))
        .width(Length::Fill)
        .into()
}

fn alert_tone(alert: SceneAlert, palette: &Palette) -> Color {
    match alert {
        SceneAlert::Info => palette.secondary,
        SceneAlert::Success => palette.tertiary,
        SceneAlert::Warning => palette.primary,
        SceneAlert::Danger => palette.error,
    }
}

fn layout_row<'a>(
    property: &'a SceneProperty,
    panel: &'a SceneProperties,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Option<Element<'a, Message>> {
    let caption = property.label.as_str();
    Some(match property.kind {
        ScenePropertyKind::Group => {
            let open = panel.group_open(&property.name);
            let toggle = wrap(ScenePropMsg::ToggleGroup(property.name.clone()));
            let header = button(
                row![
                    label(
                        if open { TWISTY_OPEN } else { TWISTY_CLOSED },
                        GROUP_SIZE,
                        scale,
                        palette.primary
                    ),
                    paragraph(caption, GROUP_SIZE, palette.primary, scale),
                ]
                .spacing(GROUP_GAP * scale)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(GROUP_PADDING.map(|side| side * scale))
            .on_press(toggle.clone())
            .style(move |_theme, status| {
                folio_line_button_style(false, false, palette, 1.0, status)
            });
            pressable(header, &toggle, Gesture::Press)
        }
        ScenePropertyKind::Title => {
            column![folio_rule(palette), paragraph(caption, TITLE_SIZE, palette.primary, scale)]
                .spacing(ROW_GAP * scale)
                .into()
        }
        ScenePropertyKind::Text => {
            let mut body = column![paragraph(caption, BODY_SIZE, palette.surface_text, scale)]
                .spacing(LABEL_GAP * scale);
            if let Some(links) = links(property, available, scale, palette) {
                body = body.push(links);
            }
            match property.alerted() {
                Some(alert) => alert_box(body.into(), alert, scale, palette),
                None => body.into(),
            }
        }
        ScenePropertyKind::Divider => {
            let mut divider = column![folio_rule(palette)].spacing(ROW_GAP * scale);
            if !caption.is_empty() {
                divider = divider.push(paragraph(caption, BODY_SIZE, palette.surface_text, scale));
            }
            divider.into()
        }
        ScenePropertyKind::Image => {
            let path = property.image.as_deref()?;
            let picture = image(image::Handle::from_path(path));
            let picture = if property.image_fit { picture.width(Length::Fill) } else { picture };
            let picture: Element<'a, Message> = match property.links.first() {
                Some(link) => {
                    let open = wrap(ScenePropMsg::OpenLink(link.url.clone()));
                    pressable(
                        button(picture).padding(0).on_press(open.clone()).style(
                            move |_theme, status| {
                                folio_line_button_style(false, false, palette, 1.0, status)
                            },
                        ),
                        &open,
                        Gesture::Press,
                    )
                }
                None => picture.into(),
            };
            container(picture).width(Length::Fill).center_x(Length::Fill).into()
        }
        ScenePropertyKind::Unsupported => {
            paragraph(caption, BODY_SIZE, palette.surface_text, scale)
        }
        _ => return None,
    })
}

fn default_text(property: &SceneProperty) -> String {
    match property.kind {
        ScenePropertyKind::Range => slider_text(property.default.number()),
        ScenePropertyKind::Choice => property
            .choices
            .iter()
            .find(|choice| choice.value.same_choice(&property.default))
            .map(|choice| builtin::choice_caption(property, choice))
            .filter(|caption| !caption.is_empty())
            .unwrap_or_else(|| property.default.display()),
        _ => property.default.display(),
    }
}

fn notice(message: &str, colour: Color, scale: f32) -> Element<'_, Message> {
    container(label(message, 12.0, scale, colour)).padding(24.0 * scale).into()
}

fn reading<'a>(
    panel: &'a SceneProperties,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    if panel.loading {
        return notice(tr("scene-props-loading"), palette.surface_text, scale);
    }
    let mut body = column![].spacing(SECTION_SPACING * scale);
    if let Some(global) = panel.global_fps {
        let mut actions = vec![(
            tr("scene-props-fps-default").to_string(),
            panel.fps.is_none(),
            wrap(ScenePropMsg::Fps(None)),
        )];
        actions.extend([15, 24, 30, 60, 90, 120, 144, 240].map(|fps| {
            (fps.to_string(), panel.fps == Some(fps), wrap(ScenePropMsg::Fps(Some(fps))))
        }));
        body = body.push(
            column![
                label(tr("scene-props-fps"), 13.0, scale, palette.surface_text),
                label(
                    tr_args!("scene-props-fps-note", fps => global),
                    TYPE_SMALL,
                    scale,
                    with_alpha(palette.surface_text, 0.58)
                ),
                folio_action_wrap(actions, available, scale, palette),
                row![
                    container(folio_slider(
                        1.0,
                        240.0,
                        f64::from(panel.fps.unwrap_or(global)),
                        1.0,
                        |fps| wrap(ScenePropMsg::FpsSlide(fps as u32)),
                        wrap(ScenePropMsg::FpsCommit),
                        palette,
                    ))
                    .width(Length::Fill),
                    label(
                        panel.fps.unwrap_or(global).to_string(),
                        11.0,
                        scale,
                        palette.surface_text
                    ),
                ]
                .spacing(10.0 * scale)
                .align_y(Alignment::Center),
            ]
            .spacing(9.0 * scale),
        );
    }
    if panel.rows.is_empty() {
        body = body.push(notice(tr("scene-props-empty"), palette.surface_text, scale));
    }
    if let Some(error) = &panel.error {
        body = body.push(notice(error.as_str(), palette.primary, scale));
    }
    for property in panel.shown_rows() {
        if !property.editable() {
            if let Some(layout) = layout_row(property, panel, available, scale, palette) {
                body = body.push(layout);
            }
            continue;
        }
        let caption = builtin::caption(property);
        let mut title = column![paragraph(caption, BODY_SIZE, palette.surface_text, scale)]
            .spacing(LABEL_GAP * scale);
        let authored = default_text(property);
        if property.changed() && !authored.is_empty() {
            let note = if property.origin == SceneOrigin::Builtin {
                tr_args!(BUILTIN_DEFAULT, value => authored)
            } else {
                tr_args!("scene-props-default", value => authored)
            };
            title = title.push(label(
                note,
                TYPE_SMALL,
                scale,
                with_alpha(palette.surface_text, NOTE_ALPHA),
            ));
        }
        let stacked = available < STACK_WIDTH * scale;
        let controls_width =
            if stacked { available } else { available - (LABEL_WIDTH + ADJACENT_GAP) * scale };
        let controls = control(property, panel, controls_width, scale, palette);
        let contents: Element<'a, Message> = if stacked {
            column![title, controls].spacing(STACK_GAP * scale).into()
        } else {
            row![
                container(title).width(Length::Fixed(LABEL_WIDTH * scale)),
                container(controls).width(Length::Fill),
            ]
            .spacing(ADJACENT_GAP * scale)
            .align_y(Alignment::Center)
            .into()
        };
        let mut entry = column![folio_rule(palette), contents].spacing(ROW_GAP * scale);
        if let Some(draft) = panel.shortcut.as_ref().filter(|draft| draft.name == property.name) {
            entry = entry.push(shortcut_editor(property, draft, available, scale, palette));
        }
        body = body.push(entry);
    }

    if !panel.rows.is_empty() {
        body = body.push(presets_section(panel, available, scale, palette));
    }
    container(scrollable(body.padding(folio_scroll_padding(23.0, 27.0, scale))))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn preset_row<'a>(
    caption: &str,
    actions: Vec<Element<'a, Message>>,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let mut line = row![paragraph(caption.to_owned(), BODY_SIZE, palette.surface_text, scale)]
        .spacing(CONTROL_GAP * scale)
        .align_y(Alignment::Center);
    for action in actions {
        line = line.push(action);
    }
    line.into()
}

fn primary<'a>(
    caption: &str,
    message: ScenePropMsg,
    enabled: bool,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    folio_action(
        caption.to_owned(),
        true,
        Press::when(enabled, wrap(message), reason::UNCHANGED),
        Length::Fixed(folio_action_width(caption, scale)),
        scale,
        palette,
    )
}

fn closing<'a>(
    confirm: Element<'a, Message>,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    row![
        iced::widget::Space::new().width(Length::Fill),
        action(tr(CANCEL), ScenePropMsg::PresetClose, scale, palette),
        confirm,
    ]
    .spacing(CONTROL_GAP * scale)
    .align_y(Alignment::Center)
    .into()
}

fn note<'a>(
    caption: impl iced::widget::text::IntoFragment<'a>,
    scale: f32,
    palette: &Palette,
) -> Element<'a, Message> {
    label(caption, TYPE_SMALL, scale, with_alpha(palette.surface_text, NOTE_ALPHA))
        .line_height(iced::widget::text::LineHeight::Relative(LINE_HEIGHT))
        .width(Length::Fill)
        .into()
}

fn preset_editor<'a>(
    panel: &'a SceneProperties,
    open: &'a PresetPanel,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let mut editor = column![].spacing(STACK_GAP * scale);
    match open {
        PresetPanel::Save { name } => {
            let field = folio_ghost_input(
                name,
                "",
                |next| wrap(ScenePropMsg::PresetName(next)),
                wrap(ScenePropMsg::PresetSave),
                Length::Fill,
                scale,
                palette,
            )
            .id(iced::widget::Id::new(PRESET_NAME_FIELD))
            .style(move |_theme, status| folio_entry_style(palette, status));
            let typed = wrap(ScenePropMsg::PresetName(String::new()));
            editor = editor
                .push(labelled(
                    tr(PRESET_NAME),
                    pressable(field, &typed, Gesture::Type),
                    scale,
                    palette,
                ))
                .push(note(tr(PRESET_SAVE_NOTE), scale, palette))
                .push(closing(
                    primary(
                        tr(PRESET_SAVE),
                        ScenePropMsg::PresetSave,
                        !name.trim().is_empty(),
                        scale,
                        palette,
                    ),
                    scale,
                    palette,
                ));
        }
        PresetPanel::Load => {
            editor = editor.push(paragraph(tr(PRESET_LOCAL), TITLE_SIZE, palette.primary, scale));
            if panel.presets.local.is_empty() {
                editor = editor.push(paragraph(
                    tr(PRESET_EMPTY),
                    BODY_SIZE,
                    palette.surface_text,
                    scale,
                ));
            }
            for name in &panel.presets.local {
                editor = editor.push(preset_row(
                    name,
                    vec![
                        action(
                            tr(PRESET_LOAD),
                            ScenePropMsg::PresetLoad(name.clone()),
                            scale,
                            palette,
                        ),
                        folio_destructive_action(
                            tr(PRESET_DELETE),
                            false,
                            Some(wrap(ScenePropMsg::PresetDelete(name.clone()))),
                            Length::Fixed(folio_action_width(tr(PRESET_DELETE), scale)),
                            scale,
                            palette,
                        ),
                    ],
                    scale,
                    palette,
                ));
            }
            editor = editor.push(closing(column![].into(), scale, palette));
        }
        PresetPanel::Share { text, pasted } => {
            let status = match pasted {
                Some(Pasted::Ready { count, .. }) => Some(tr_args!(SHARE_READY, count => *count)),
                Some(Pasted::Empty) => Some(tr(SHARE_EMPTY).to_owned()),
                Some(Pasted::Unreadable) => Some(tr(SHARE_UNREADABLE).to_owned()),
                Some(Pasted::TooLong) => Some(tr(SHARE_TOO_LONG).to_owned()),
                None => None,
            };
            let ready = matches!(pasted, Some(Pasted::Ready { .. }));
            editor = editor
                .push(paragraph(tr(SHARE_TITLE), TITLE_SIZE, palette.primary, scale))
                .push(paragraph(tr(SHARE_NOTE), BODY_SIZE, palette.surface_text, scale))
                .push(
                    container(paragraph(
                        text.json.as_str(),
                        VALUE_SIZE,
                        palette.surface_text,
                        scale,
                    ))
                    .width(Length::Fill)
                    .padding(ALERT_PADDING * scale)
                    .style(move |_| {
                        crate::frontend::ui::box_style(
                            palette.surface,
                            with_alpha(palette.surface_text, NOTE_ALPHA),
                        )
                    }),
                )
                .push(note(tr(SHARE_BASE64_NOTE), scale, palette))
                .push(
                    crate::frontend::ui::Flow::new(vec![
                        action(
                            tr(SHARE_COPY),
                            ScenePropMsg::ShareCopy(ShareForm::Json),
                            scale,
                            palette,
                        ),
                        action(
                            tr(SHARE_COPY_BASE64),
                            ScenePropMsg::ShareCopy(ShareForm::Base64),
                            scale,
                            palette,
                        ),
                        action(tr(SHARE_PASTE), ScenePropMsg::SharePaste, scale, palette),
                    ])
                    .spacing(CONTROL_GAP * scale),
                );
            if let Some(status) = status {
                let tone = if ready { palette.surface_text } else { palette.error };
                editor = editor.push(paragraph(status, BODY_SIZE, tone, scale));
            }
            editor = editor.push(closing(
                primary(tr(SHARE_APPLY), ScenePropMsg::ShareApply, ready, scale, palette),
                scale,
                palette,
            ));
        }
        PresetPanel::Defaults { options, everywhere } => {
            editor = editor
                .push(paragraph(tr(DEFAULTS_TITLE), TITLE_SIZE, palette.primary, scale))
                .push(paragraph(tr(DEFAULTS_NOTE), BODY_SIZE, palette.surface_text, scale));
            for (idx, option) in options.iter().enumerate() {
                let caption = tr(if option.on { FLAG_ON } else { FLAG_OFF });
                let value = builtin::shown_value(option.key, &option.value);
                let named = if value.is_empty() {
                    builtin::named(option.key).to_owned()
                } else {
                    format!("{} ({value})", builtin::named(option.key))
                };
                editor = editor.push(
                    row![
                        folio_action(
                            caption,
                            option.on,
                            Some(wrap(ScenePropMsg::DefaultToggle(idx))),
                            Length::Fixed(flag_width([tr(FLAG_ON), tr(FLAG_OFF)], scale)),
                            scale,
                            palette,
                        ),
                        paragraph(named, BODY_SIZE, palette.surface_text, scale),
                    ]
                    .spacing(CONTROL_GAP * scale)
                    .align_y(Alignment::Center),
                );
            }
            let scopes = vec![
                (tr(DEFAULTS_ALL).to_owned(), *everywhere, wrap(ScenePropMsg::DefaultScope(true))),
                (
                    tr_args!(DEFAULTS_SELECTION, count => 1),
                    !*everywhere,
                    wrap(ScenePropMsg::DefaultScope(false)),
                ),
            ];
            let enabled = options.iter().any(|option| option.on);
            editor = editor
                .push(action(tr(DEFAULTS_RESTORE), ScenePropMsg::DefaultRestore, scale, palette))
                .push(folio_action_wrap(scopes, available, scale, palette))
                .push(closing(
                    primary(
                        tr(DEFAULTS_APPLY),
                        ScenePropMsg::DefaultApply,
                        enabled,
                        scale,
                        palette,
                    ),
                    scale,
                    palette,
                ));
        }
    }
    editor.into()
}

fn presets_section<'a>(
    panel: &'a SceneProperties,
    available: f32,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let open = panel.preset.as_ref().map(PresetPanel::view);
    let views = [
        (PresetView::Load, PRESET_LOAD),
        (PresetView::Save, PRESET_SAVE),
        (PresetView::Share, PRESET_SHARE),
        (PresetView::Defaults, PRESET_APPLY_ALL),
    ];
    let actions = views
        .into_iter()
        .map(|(view, key)| {
            (tr(key).to_owned(), open == Some(view), wrap(ScenePropMsg::PresetOpen(view)))
        })
        .collect();
    let mut section = column![
        folio_rule(palette),
        paragraph(tr(PRESETS_TITLE), TITLE_SIZE, palette.primary, scale),
        folio_action_wrap(actions, available, scale, palette),
    ]
    .spacing(ROW_GAP * scale);
    if let Some(open) = &panel.preset {
        section = section.push(preset_editor(panel, open, available, scale, palette));
    }
    if !panel.presets.workshop.is_empty() {
        section = section.push(paragraph(tr(PRESET_WORKSHOP), BODY_SIZE, palette.primary, scale));
        for preset in &panel.presets.workshop {
            section = section.push(preset_row(
                &preset.title,
                vec![action(
                    tr(PRESET_LOAD),
                    ScenePropMsg::WorkshopLoad(preset.id.clone()),
                    scale,
                    palette,
                )],
                scale,
                palette,
            ));
        }
    }
    section.into()
}

fn index_column<'a>(
    panel: &'a SceneProperties,
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    let note = tr_args!(
        "scene-props-count",
        editable => panel.editable_count(),
        changed => panel.changed_count()
    );
    let reset = folio_action(
        tr("scene-props-reset"),
        false,
        Press::when(
            panel.fps.is_some() || panel.rows.iter().any(|row| row.overridden),
            wrap(ScenePropMsg::Reset),
            reason::UNCHANGED,
        ),
        Length::Fill,
        scale,
        palette,
    );
    folio_index_shell(panel.title.as_str(), note, vec![reset], 12.0 * scale, scale, palette)
}

pub fn view<'a>(
    panel: &'a SceneProperties,
    viewport: (f32, f32),
    scale: f32,
    palette: &'a Palette,
) -> Element<'a, Message> {
    folio_sheet(
        folio_masthead(
            tr("scene-props-crumb").to_string(),
            wrap(ScenePropMsg::Close),
            scale,
            palette,
        ),
        index_column(panel, scale, palette),
        reading(
            panel,
            folio_sheet_dims(viewport, scale).0 - FOLIO_INDEX_WIDTH * scale.max(0.9) - 54.0 * scale,
            scale,
            palette,
        ),
        wrap(ScenePropMsg::Close),
        viewport,
        scale,
        1.0,
        FOLIO_INDEX_WIDTH,
        palette,
    )
}
