use crate::frontend::scene_properties::{SceneProperties, view};
use crate::frontend::theme::Palette;
use iced::Size;

const ROWS: &str = "SKWD_SCENE_ROWS";
const OUT: &str = "SKWD_SCENE_OUT";
const SCREENS: [(f32, f32, &str); 2] = [(1920.0, 1080.0, "1080p"), (1366.0, 768.0, "768p")];

fn panel(path: &str) -> SceneProperties {
    let payload: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).expect("rows file")).expect("rows json");
    let rows = serde_json::from_value(payload["properties"].clone()).expect("rows");
    let we_id = payload["we_id"].as_str().unwrap_or_default();
    let mut panel = SceneProperties::opening(we_id, we_id);
    panel.accept(we_id, 0, &[], crate::infrastructure::scene_properties::decode_rows(rows));
    panel
}

#[test]
#[ignore = "manual offscreen render of the scene properties sheet"]
fn render_scene_properties() {
    let [rows, out] = crate::infrastructure::tool_env::tool_env([ROWS, OUT]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let palette = Palette::default();
    for path in rows.split(':') {
        let mut sheet = panel(path);
        let stem = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().into_owned();
        for (width, height, name) in SCREENS {
            let screen = Size::new(width, height);
            let file = format!("{out}/{stem}-{name}.png");
            crate::frontend::headless::capture(screen, crate::frontend::ui::UI_FONT, &file, || {
                view(&sheet, (width, height), 1.0, &palette)
            });
        }
        let groups: Vec<String> = sheet.groups_open.keys().cloned().collect();
        for group in groups {
            sheet.groups_open.insert(group, true);
        }
        let slider = sheet
            .shown_rows()
            .iter()
            .find(|row| row.kind == crate::domain::scene_properties::ScenePropertyKind::Range)
            .map(|row| row.name.clone());
        if let Some(name) = slider {
            sheet.edit_number(&name);
        }
        let (width, height, name) = SCREENS[0];
        let file = format!("{out}/{stem}-{name}-open.png");
        crate::frontend::headless::capture(
            Size::new(width, height),
            crate::frontend::ui::UI_FONT,
            &file,
            || view(&sheet, (width, height), 1.0, &palette),
        );
    }
}

const INPUT_ROWS: &str = "SKWD_SCENE_INPUT_ROWS";
const TYPED: &str = "A line typed by hand";
const PICKED: &str = "/home/me/Pictures/Workshop/npc-portrait.png";
const TOOL: &str = "/usr/bin/foot";
const TOOL_ARGUMENTS: &str = "--title 'Stardew notes'";
const SITE: &str = "stardewvalleywiki.com";
const COMMAND: &str = "notify-send 'Stardew' 'Good morning'";
const LINK: &str = "https://stardewvalleywiki.com/";
const MODAL_SETTLED: std::time::Duration = std::time::Duration::from_secs(2);

fn of_kind(
    app: &crate::app::App,
    kind: crate::domain::scene_properties::ScenePropertyKind,
) -> String {
    let panel = app.panels.scene_properties.as_ref().expect("sheet");
    panel.rows.iter().find(|row| row.kind == kind).map(|row| row.name.clone()).expect("row of kind")
}

fn input_steps() -> Vec<(&'static str, Vec<crate::frontend::scene_properties::ScenePropMsg>)> {
    use crate::domain::scene_properties::ShortcutKind;
    use crate::frontend::scene_properties::{ScenePropMsg as Msg, ShortcutStep};
    vec![
        ("inputs", vec![]),
        ("text-field", vec![Msg::FieldInput(String::new(), TYPED.into())]),
        ("number-active", vec![Msg::EditNumber(String::new())]),
        ("texture-set", vec![Msg::TextureChosen(String::new(), Ok(Some(PICKED.into())))]),
        ("shortcut-editor", vec![Msg::EditShortcut(String::new())]),
        (
            "shortcut-file",
            vec![
                Msg::EditShortcut(String::new()),
                Msg::ShortcutKind(ShortcutKind::File),
                Msg::ShortcutPath(TOOL.into()),
                Msg::ShortcutArguments(TOOL_ARGUMENTS.into()),
            ],
        ),
        (
            "shortcut-web",
            vec![
                Msg::EditShortcut(String::new()),
                Msg::ShortcutKind(ShortcutKind::Web),
                Msg::ShortcutPath(SITE.into()),
            ],
        ),
        (
            "shortcut-command",
            vec![
                Msg::EditShortcut(String::new()),
                Msg::ShortcutKind(ShortcutKind::Command),
                Msg::ShortcutPath(COMMAND.into()),
            ],
        ),
        (
            "shortcut-confirm",
            vec![
                Msg::EditShortcut(String::new()),
                Msg::ShortcutKind(ShortcutKind::Command),
                Msg::ShortcutPath(COMMAND.into()),
                Msg::ShortcutConfirm(ShortcutStep::Apply),
            ],
        ),
        ("link-confirm", vec![Msg::OpenLink(LINK.into())]),
    ]
}

fn named(
    message: crate::frontend::scene_properties::ScenePropMsg,
    app: &crate::app::App,
) -> crate::frontend::scene_properties::ScenePropMsg {
    use crate::domain::scene_properties::ScenePropertyKind as Kind;
    use crate::frontend::scene_properties::ScenePropMsg as Msg;
    match message {
        Msg::FieldInput(_, text) => Msg::FieldInput(of_kind(app, Kind::TextInput), text),
        Msg::EditNumber(_) => Msg::EditNumber(of_kind(app, Kind::Range)),
        Msg::TextureChosen(_, path) => Msg::TextureChosen(of_kind(app, Kind::SceneTexture), path),
        Msg::EditShortcut(_) => Msg::EditShortcut(of_kind(app, Kind::Shortcut)),
        other => other,
    }
}

#[test]
#[ignore = "manual offscreen render of the scene properties inputs"]
fn render_scene_inputs() {
    let [rows, out] = crate::infrastructure::tool_env::tool_env([INPUT_ROWS, OUT]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let payload: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&rows).expect("rows file")).expect("rows json");
    for (width, height, screen) in SCREENS {
        for (state, steps) in input_steps() {
            let mut app = super::test_app();
            app.scene.viewport = (width, height);
            super::scene_properties::load_rows(&mut app, payload.clone());
            let start = std::time::Instant::now();
            app.runtime_state.clock.pin(start);
            for step in steps {
                let step = named(step, &app);
                let _ = super::update(&mut app, crate::app::Message::SceneProps(step));
            }
            app.runtime_state.clock.pin(start + MODAL_SETTLED);
            std::sync::Arc::make_mut(&mut app.scene.render).vis = 1.0;
            let file = format!("{out}/phase2-{state}-{screen}.png");
            let app = &app;
            crate::frontend::headless::capture(
                Size::new(width, height),
                crate::frontend::ui::UI_FONT,
                &file,
                || crate::app::view::view_single(app),
            );
        }
    }
}

const PRESET_ROWS: &str = "SKWD_SCENE_PRESET_ROWS";
const PRESET_NAME: &str = "Night drive";
const SAVED: [&str; 3] = ["Calm", "Night drive", "Warm evening"];
const WORKSHOP: [(&str, &str); 2] = [("3427522122", "Initial D AE86"), ("3139337064", "Lain")];
const PASTED: &str = "eyJyYXRlIjogNDAsICJ3ZWNfZSI6IHRydWUsICJ3ZWNfYnJzIjogMzB9";
const GARBLED: &str = "not wallpaper settings";

fn preset_steps() -> Vec<(&'static str, Vec<crate::frontend::scene_properties::ScenePropMsg>)> {
    use crate::frontend::scene_properties::{PresetView, ScenePropMsg as Msg};
    vec![
        ("builtins", vec![]),
        (
            "preset-save",
            vec![Msg::PresetOpen(PresetView::Save), Msg::PresetName(PRESET_NAME.into())],
        ),
        (
            "preset-overwrite",
            vec![
                Msg::PresetOpen(PresetView::Save),
                Msg::PresetName(PRESET_NAME.into()),
                Msg::PresetSave,
            ],
        ),
        ("preset-load", vec![Msg::PresetOpen(PresetView::Load)]),
        ("share", vec![Msg::PresetOpen(PresetView::Share)]),
        (
            "share-pasted",
            vec![Msg::PresetOpen(PresetView::Share), Msg::SharePasted(Some(PASTED.into()))],
        ),
        (
            "share-invalid",
            vec![Msg::PresetOpen(PresetView::Share), Msg::SharePasted(Some(GARBLED.into()))],
        ),
        ("apply-all", vec![Msg::PresetOpen(PresetView::Defaults)]),
    ]
}

#[test]
#[ignore = "manual offscreen render of the scene presets"]
fn render_scene_presets() {
    use crate::domain::scene_properties::{ScenePresets, WorkshopPreset};
    let [rows, out] = crate::infrastructure::tool_env::tool_env([PRESET_ROWS, OUT]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    for path in rows.split(':') {
        let stem = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().into_owned();
        let payload: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).expect("rows file")).expect("rows json");
        for (width, height, screen) in SCREENS {
            for (state, steps) in preset_steps() {
                let mut app = super::test_app();
                app.scene.viewport = (width, height);
                super::scene_properties::load_rows(&mut app, payload.clone());
                if let Some(panel) = app.panels.scene_properties.as_mut() {
                    panel.presets = ScenePresets {
                        local: SAVED.map(str::to_owned).to_vec(),
                        workshop: WORKSHOP
                            .map(|(id, title)| WorkshopPreset {
                                id: id.into(),
                                title: title.into(),
                            })
                            .to_vec(),
                        shared: Vec::new(),
                    };
                }
                let start = std::time::Instant::now();
                app.runtime_state.clock.pin(start);
                for step in steps {
                    let _ = super::update(&mut app, crate::app::Message::SceneProps(step));
                }
                app.runtime_state.clock.pin(start + MODAL_SETTLED);
                std::sync::Arc::make_mut(&mut app.scene.render).vis = 1.0;
                let file = format!("{out}/phase4-{stem}-{state}-{screen}.png");
                let app = &app;
                crate::frontend::headless::capture(
                    Size::new(width, height),
                    crate::frontend::ui::UI_FONT,
                    &file,
                    || crate::app::view::view_single(app),
                );
            }
        }
    }
}
