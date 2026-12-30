use super::*;
use crate::contracts::settings::SettingsSource;
use crate::frontend::arrange::{ArrangeMsg, StudioMsg};
use crate::frontend::settings::SettingsMsg;
use skwd_config::corners::SLICES;
use skwd_config::keys::selector;

const SETTLE: usize = 240;
const EASE_FRAMES: usize = 90;

fn begin() -> App {
    begin_in("slices")
}

fn begin_in(mode: &str) -> App {
    let mut app = test_app();
    app.scene.viewport = (1366.0, 768.0);
    let _ = update(&mut app, Message::SetViewMode(mode.to_owned()));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    app
}

fn set(app: &mut App, message: SettingsMsg) {
    let _ = update(app, Message::Settings(message));
}

fn studio(app: &mut App, message: StudioMsg) {
    let _ = update(app, Message::Arrange(ArrangeMsg::Studio(message)));
}

fn changes(app: &App) -> usize {
    app.panels.arrange.as_ref().unwrap().changes
}

fn setting<'a>(app: &'a App, path: &str) -> Option<&'a crate::frontend::settings::StudioSetting> {
    let cards = &app.panels.arrange.as_ref().unwrap().editor.studio.cards;
    let mut found = cards.iter().flat_map(|card| &card.settings);
    found.find(|setting| setting.row.control.path() == Some(path))
}

fn reason(app: &App, path: &str) -> Option<String> {
    setting(app, path).expect("setting").reason.clone()
}

fn width(app: &App) -> f64 {
    app.config.num_path(selector::EXPANDED_WIDTH)
}

#[test]
fn opens_with_cards() {
    let app = begin();
    let cards = &app.panels.arrange.as_ref().unwrap().editor.studio.cards;
    assert!(cards.len() > 5);
    let seeded = app.panels.settings.inputs.get(selector::EXPANDED_WIDTH);
    assert_eq!(seeded.map(String::as_str), Some(width(&app).to_string().as_str()));
}

#[test]
fn scrub_writes_without_easing() {
    let mut app = begin();
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("700")));
    assert_eq!(width(&app), 700.0);
    assert_eq!(app.scene.width_of(app.scene.current), 700.0);
    assert_eq!(changes(&app), 1);
}

#[test]
fn commit_records_step() {
    let mut app = begin();
    let steps = app.panels.arrange.as_ref().unwrap().history.entries().len();
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("700")));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.panels.arrange.as_ref().unwrap().history.entries().len(), steps + 1);
}

#[test]
fn typed_value_eases() {
    let mut app = begin();
    let before = app.scene.width_of(app.scene.current);
    app.panels.settings.edit = Some(1);
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("700")));
    run_frames(&mut app, 2);
    let shown = app.scene.width_of(app.scene.current);
    let gap = |at: f32| (at - 700.0).abs();
    assert!(gap(shown) > 1.0 && gap(shown) < gap(before), "{before} {shown}");
    run_frames(&mut app, EASE_FRAMES);
    assert_eq!(app.scene.width_of(app.scene.current), 700.0, "settles in {EASE_FRAMES} frames");
}

#[test]
fn toggle_counts_and_cancels() {
    let mut app = begin();
    let before = SettingsSource::flag(&app.config, selector::SLICE_SHADOWS);
    set(&mut app, SettingsMsg::Toggle(selector::SLICE_SHADOWS.to_owned(), !before));
    assert_eq!(SettingsSource::flag(&app.config, selector::SLICE_SHADOWS), !before);
    assert_eq!(changes(&app), 1);
    studio(&mut app, StudioMsg::Cancel);
    run_frames(&mut app, SETTLE);
    assert_eq!(SettingsSource::flag(&app.config, selector::SLICE_SHADOWS), before);
}

#[test]
fn reset_restores_defaults() {
    let mut app = begin();
    let fresh = width(&app);
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("777")));
    set(&mut app, SettingsMsg::Commit);
    studio(&mut app, StudioMsg::Reset);
    assert_eq!(width(&app), fresh);
}

#[test]
fn corner_rows_follow_style() {
    let mut app = begin();
    set(&mut app, SettingsMsg::Pick(SLICES.style.to_owned(), String::from("straight")));
    assert_eq!(reason(&app, SLICES.values[0]).as_deref(), Some("pick Round corners"));
    set(&mut app, SettingsMsg::Pick(SLICES.style.to_owned(), String::from("round")));
    set(&mut app, SettingsMsg::Toggle(SLICES.same.to_owned(), false));
    assert!(reason(&app, SLICES.values[0]).is_none());
    set(&mut app, SettingsMsg::Input(SLICES.values[0].to_owned(), String::from("24")));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.config.num_path(SLICES.values[0]), 24.0);
}

#[test]
fn spacing_row_writes() {
    let mut app = begin();
    set(&mut app, SettingsMsg::Input(selector::SLICE_SPACING.to_owned(), String::from("12")));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.config.num_path(selector::SLICE_SPACING), 12.0);
}

#[test]
fn hand_spacing_spares_slices() {
    let mut app = begin_in("hand");
    let slices = app.config.num_path(selector::SLICE_SPACING);
    set(&mut app, SettingsMsg::Input(selector::HAND_SPREAD.to_owned(), String::from("300")));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.config.num_path(selector::HAND_SPREAD), 300.0);
    assert_eq!(app.config.num_path(selector::SLICE_SPACING), slices);
}

#[test]
fn spacing_key_modes() {
    assert!(setting(&begin(), selector::SLICE_SPACING).is_some());
    for mode in ["hand", "lighthouse", "crescents", "bias"] {
        assert!(setting(&begin_in(mode), selector::SLICE_SPACING).is_none(), "{mode}");
    }
}

#[test]
fn stage_click_closes_values() {
    let mut app = begin();
    app.panels.settings.pop = Some(7);
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Bar));
    assert!(app.panels.settings.pop.is_none());
}

#[test]
fn reset_keeps_globals() {
    let mut app = begin();
    let fresh = width(&app);
    let flip = app.config.num_path(selector::FLIP_DURATION_MS);
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("777")));
    set(&mut app, SettingsMsg::Commit);
    set(&mut app, SettingsMsg::Input(selector::FLIP_DURATION_MS.to_owned(), String::from("900")));
    set(&mut app, SettingsMsg::Commit);
    studio(&mut app, StudioMsg::Reset);
    assert_eq!(width(&app), fresh);
    assert_ne!(app.config.num_path(selector::FLIP_DURATION_MS), flip);
}

#[test]
fn browsing_not_counted() {
    let mut app = begin();
    let _ = update(&mut app, Message::SetTypeFilter(String::from("video")));
    assert_eq!(app.library_session.filters.kind, "video");
    assert_eq!(changes(&app), 0);
    studio(&mut app, StudioMsg::Cancel);
    run_frames(&mut app, SETTLE);
    assert_eq!(app.library_session.filters.kind, "video");
}

fn press(app: &mut App, letter: &str) {
    let key = iced::keyboard::Key::Character(letter.into());
    let _ = update(app, Message::KeyPressed(key, iced::keyboard::Modifiers::SHIFT, None));
}

#[test]
fn key_opens_studio() {
    let mut app = test_app();
    app.scene.viewport = (1366.0, 768.0);
    press(&mut app, "L");
    assert!(app.panels.arrange.is_some());
    assert!(!app.panels.settings.open);
    press(&mut app, "L");
    let session = app.panels.arrange.as_ref().unwrap();
    assert!(session.closing.is_none());
    assert_eq!(session.changes, 0);
}

type Open = fn(&mut App);

#[test]
fn key_waits_for_menus() {
    let opens: [(&str, Open); 8] = [
        ("settings", |app| {
            let _ = update(app, Message::ToggleSettings);
        }),
        ("help", |app| {
            let _ = update(app, Message::ToggleHelp);
        }),
        ("effects", |app| {
            let _ = update(app, Message::ToggleEffects);
        }),
        ("playlists", |app| {
            let _ = update(app, Message::OpenPlaylists);
        }),
        ("downloads", |app| {
            let _ = update(app, Message::ToggleDownloads);
        }),
        ("audio", |app| {
            let _ = update(app, Message::ToggleAudioPanel);
        }),
        ("tag cloud", |app| app.tags.cloud_open = true),
        ("source browser", |app| {
            let _ = update(app, Message::OpenBrowser(String::from("wallhaven")));
        }),
    ];
    for (name, open) in opens {
        let mut app = test_app();
        open(&mut app);
        press(&mut app, "L");
        assert!(app.panels.arrange.is_none(), "{name}");
    }
}

#[test]
fn picker_takes_keys() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    let picker = crate::app::update::arrange::placement::rect(
        &app,
        crate::frontend::arrange::Target::Picker,
    );
    let inside = [picker.center_x(), picker.center_y()];
    let press = crate::frontend::arrange::Pointer::Press(inside);
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Pointer(press)));
    assert!(app.panels.arrange.as_ref().unwrap().editor.studio.focus);
    let frame = app.config.picker_frame();
    let right = Message::KeyPressed(Key::Named(Named::ArrowRight), Modifiers::default(), None);
    let _ = update(&mut app, right);
    assert_eq!(app.config.picker_frame(), frame);
    let escape = Message::KeyPressed(Key::Named(Named::Escape), Modifiers::default(), None);
    let _ = update(&mut app, escape);
    let session = app.panels.arrange.as_ref().unwrap();
    assert!(!session.editor.studio.focus);
    assert_eq!(session.closing, Some(crate::app::state::arrange::Closing::Cancelled));
}

#[test]
fn compact_defaults_small_screen() {
    let mut app = test_app();
    app.scene.viewport = (1366.0, 768.0);
    app.config.set_screen_width(1366.0);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    assert_eq!(width(&app), 600.0);
    assert_eq!(app.config.num_path(selector::VISIBLE_COUNT), 8.0);
    let seeded = app.panels.settings.inputs.get(selector::EXPANDED_WIDTH);
    assert_eq!(seeded.map(String::as_str), Some("600"));
}

#[test]
fn escape_closes_field_first() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    let fresh = width(&app);
    set(&mut app, SettingsMsg::EditToken(1, selector::EXPANDED_WIDTH.to_owned()));
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("700")));
    let escape = Message::KeyPressed(Key::Named(Named::Escape), Modifiers::default(), None);
    let _ = update(&mut app, escape);
    assert!(app.panels.settings.edit.is_none());
    assert!(app.panels.settings.input_edit.is_none());
    assert_eq!(width(&app), fresh);
    let session = app.panels.arrange.as_ref().expect("studio open");
    assert!(session.editor.selected().is_some());
}

#[derive(Default)]
struct Laid {
    tags: Vec<(String, iced::Rectangle)>,
    words: Vec<(String, iced::Rectangle)>,
}

impl iced::advanced::widget::Operation for Laid {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn custom(
        &mut self,
        _id: Option<&iced::widget::Id>,
        bounds: iced::Rectangle,
        state: &mut dyn std::any::Any,
    ) {
        if let Some(tag) = state.downcast_ref::<crate::frontend::ui::probe::ControlTag>() {
            self.tags.push((tag.instance.clone(), bounds));
        }
    }

    fn text(&mut self, _id: Option<&iced::widget::Id>, bounds: iced::Rectangle, text: &str) {
        self.words.push((text.to_owned(), bounds));
    }
}

fn level(one: iced::Rectangle, other: iced::Rectangle) -> bool {
    one.y < other.y + other.height && other.y < one.y + one.height
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn field_fits_token() {
    use crate::frontend::settings::{TokenSide, control_id::EDITOR_INSTANCE, token_key};
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    let key = token_key(selector::EXPANDED_WIDTH, 0, TokenSide::Body);
    set(&mut app, SettingsMsg::EditToken(key, selector::EXPANDED_WIDTH.to_owned()));
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let mut laid = Laid::default();
    let view = crate::app::view::view_single(&app);
    crate::frontend::headless::operate(size, crate::frontend::ui::UI_FONT, view, &mut laid);
    let suffix = format!(".{EDITOR_INSTANCE}");
    let (name, field) = laid.tags.iter().find(|(name, _)| name.ends_with(&suffix)).expect("field");
    let owner = name.trim_end_matches(&suffix);
    let token = laid
        .tags
        .iter()
        .find(|(name, bounds)| name == owner && level(*bounds, *field))
        .map(|(_, bounds)| *bounds)
        .expect("token");
    let unit = laid
        .words
        .iter()
        .find(|(word, bounds)| word == "px" && level(*bounds, *field))
        .map(|(_, bounds)| *bounds)
        .expect("unit");
    let edge = size.width - crate::frontend::arrange::pane_inset();
    assert!(unit.x >= token.x && unit.x + unit.width <= edge, "{unit:?} past {token:?}");
}

#[test]
fn outline_follows_typing() {
    use crate::frontend::arrange::Target;
    let mut app = test_app();
    app.scene.viewport = (1280.0, 768.0);
    app.config.set_screen_width(1280.0);
    let walls: Vec<Value> = (0..12).map(|at| static_wall(&format!("w{at}.png"), at * 30)).collect();
    seed(&mut app, &walls);
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    app.panels.settings.edit = Some(1);
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("800")));
    let start = crate::app::update::arrange::picker_rect(&app).width;
    for _ in 0..EASE_FRAMES {
        run_frames(&mut app, 1);
        let live = crate::app::update::arrange::picker_rect(&app);
        let editor = &app.panels.arrange.as_ref().unwrap().editor;
        let outline = editor.rect(Target::Picker);
        assert!((outline.w - live.width).abs() < 0.5, "{} against {}", outline.w, live.width);
        let drawn = editor.selection.frame_rect().expect("outline");
        let pad = 2.0 * crate::frontend::strand::tokens::FRAME.pad / editor.zoom;
        assert!((drawn.w - pad - live.width).abs() < 0.5, "{} against {}", drawn.w, live.width);
    }
    assert!(crate::app::update::arrange::picker_rect(&app).width > start, "frame grew");
}

fn last_step(app: &App) -> String {
    let history = &app.panels.arrange.as_ref().unwrap().history;
    history.entries().last().map(|entry| entry.label.clone()).unwrap_or_default()
}

#[test]
fn grid_spacing_steps() {
    let mut app = begin_in("wall");
    let before = app.config.num_path(selector::GRID_GAP_X);
    let wider = (before + 12.0).to_string();
    set(&mut app, SettingsMsg::Input(selector::GRID_GAP_X.to_owned(), wider));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.config.num_path(selector::GRID_GAP_X), before + 12.0);
    assert_eq!(last_step(&app), "arrange-step-style");
}

#[test]
fn shared_corners_keep_each() {
    use skwd_config::corners::GRID;
    let mut app = begin_in("wall");
    set(&mut app, SettingsMsg::Pick(GRID.style.to_owned(), String::from("round")));
    set(&mut app, SettingsMsg::Toggle(GRID.same.to_owned(), false));
    set(&mut app, SettingsMsg::Input(GRID.values[2].to_owned(), String::from("40")));
    set(&mut app, SettingsMsg::Commit);
    let kept = app.config.corners(&GRID).values;
    set(&mut app, SettingsMsg::Toggle(GRID.same.to_owned(), true));
    let now = app.config.corners(&GRID);
    assert!(now.same);
    assert_eq!(now.values, kept);
    assert_eq!(last_step(&app), "arrange-step-style");
}

#[test]
fn corner_styles_cut() {
    use skwd_config::corners::{CornerStyle, GRID};
    let mut app = begin_in("wall");
    let seen: Vec<CornerStyle> = ["round", "chamfered", "straight"]
        .into_iter()
        .map(|style| {
            set(&mut app, SettingsMsg::Pick(GRID.style.to_owned(), style.to_owned()));
            app.config.corners(&GRID).style
        })
        .collect();
    assert_eq!(seen, [CornerStyle::Round, CornerStyle::Chamfered, CornerStyle::Straight]);
    set(&mut app, SettingsMsg::Pick(GRID.style.to_owned(), String::from("chamfered")));
    set(&mut app, SettingsMsg::Input(GRID.all.to_owned(), String::from("28")));
    set(&mut app, SettingsMsg::Commit);
    assert_eq!(app.config.corners(&GRID).all, 28.0);
    assert!(reason(&app, GRID.all).is_none());
}

#[test]
fn each_corner_edits() {
    use skwd_config::corners::GRID;
    let mut app = begin_in("wall");
    set(&mut app, SettingsMsg::Pick(GRID.style.to_owned(), String::from("round")));
    set(&mut app, SettingsMsg::Toggle(GRID.same.to_owned(), false));
    let before = app.config.corners(&GRID).values;
    assert!(GRID.values.iter().all(|path| reason(&app, path).is_none()));
    set(&mut app, SettingsMsg::Input(GRID.values[2].to_owned(), String::from("40")));
    set(&mut app, SettingsMsg::Commit);
    let after = app.config.corners(&GRID).values;
    assert_eq!(after[2], 40.0);
    for at in [0, 1, 3] {
        assert_eq!(after[at], before[at], "corner {at}");
    }
}

#[test]
fn close_trims_heap() {
    let mut app = begin();
    let before = crate::shell::TRIMS.with(std::cell::Cell::get);
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Cancel));
    run_frames(&mut app, SETTLE);
    assert!(app.panels.arrange.is_none(), "studio closed");
    assert!(crate::shell::TRIMS.with(std::cell::Cell::get) > before, "heap trimmed");
}

#[test]
fn desk_lives_with_studio() {
    use crate::infrastructure::runtime::Wake;
    let mut app = begin();
    let art = String::from("/nowhere/desk.png");
    app.daemon.current_wallpaper_art = Some(art.clone());
    studio(&mut app, StudioMsg::Panel);
    let desk = Wake::Desk { source: art, rgba: vec![0; 16], size: [2, 2] };
    let _ = update(&mut app, Message::Daemon(desk));
    assert!(app.panels.arrange.as_ref().unwrap().desk.is_some(), "desk shown");
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Cancel));
    run_frames(&mut app, SETTLE);
    assert!(app.panels.arrange.is_none(), "desk dropped");
}

#[test]
fn close_returns_inputs() {
    let mut app = test_app();
    app.scene.viewport = (1366.0, 768.0);
    let keys = |app: &App| -> std::collections::BTreeSet<String> {
        app.panels.settings.inputs.keys().cloned().collect()
    };
    let before = keys(&app);
    for _ in 0..3 {
        let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
        run_frames(&mut app, SETTLE);
        studio(&mut app, StudioMsg::Panel);
        let _ = update(&mut app, Message::Arrange(ArrangeMsg::Cancel));
        run_frames(&mut app, SETTLE);
    }
    assert!(app.panels.arrange.is_none(), "studio closed");
    assert_eq!(keys(&app), before);
}

const RGBA: usize = 4;

fn stage_shot(app: &App) -> Vec<Vec<u8>> {
    let screen = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let output = [screen.width, screen.height];
    let editor = &app.panels.arrange.as_ref().unwrap().editor;
    let stage = crate::frontend::arrange::stage(output, &editor.studio, app.config.ui_scale());
    let [wide, high] = stage.desktop(output).map(|side| side as usize);
    let [left, top] = stage.origin.map(|side| side as usize);
    let shot = crate::frontend::headless::render(
        screen,
        crate::frontend::ui::UI_FONT,
        (1, iced::mouse::Cursor::Unavailable),
        iced::Color::BLACK,
        || crate::app::view::view_single(app),
    );
    let stride = screen.width as usize * RGBA;
    (top..top + high)
        .map(|y| shot[y * stride + left * RGBA..y * stride + (left + wide) * RGBA].to_vec())
        .collect()
}

fn screen_shot(app: &App) -> Vec<u8> {
    let screen = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    crate::frontend::headless::render(
        screen,
        crate::frontend::ui::UI_FONT,
        (1, iced::mouse::Cursor::Unavailable),
        iced::Color::BLACK,
        || crate::app::view::view_single(app),
    )
}

fn stage_centre(app: &App) -> Vec<u8> {
    let shot = stage_shot(app);
    let row = &shot[shot.len() / 2];
    let at = row.len() / RGBA / 2 * RGBA;
    row[at..at + RGBA].to_vec()
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn first_frame_shows() {
    use crate::contracts::rendering::PreviewRequest;
    use crate::frontend::effects::next_source_version;
    const FRAME: [u8; 4] = [200, 30, 90, 255];
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    app.scene.viewport = (2560.0, 1440.0);
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays());
    let [width, height] = crate::app::update::arrange::preview_size(&app).expect("stage size");
    let pixels = FRAME.repeat(width as usize * height as usize);
    app.panels.transition_preview.frame = Some(PreviewRequest {
        rgba: std::sync::Arc::new(pixels),
        width,
        height,
        version: next_source_version(),
        shader: crate::domain::effects::ShaderSpec::default(),
    });
    assert_eq!(stage_centre(&app), FRAME);
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn open_band_unlimited() {
    use crate::frontend::arrange::Object;
    use crate::frontend::settings::control_id::LIMIT_INSTANCE;
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    app.scene.viewport = (2560.0, 1440.0);
    studio(&mut app, StudioMsg::Object(Object::Bar));
    let upper = format!("{}.0.to", skwd_config::keys::filter_bar::RESOLUTION_PRESETS);
    let limit = format!("{upper}.{LIMIT_INSTANCE}");
    let open = band_tags(&mut app, "2560x1440");
    assert!(open.contains(&limit), "open token {open:?}");
    assert!(open.iter().all(|tag| !tag.starts_with(&upper) || *tag == limit), "no size field");
    let blank = band_tags(&mut app, "");
    assert!(!blank.contains(&limit), "no open token");
    assert!(blank.iter().any(|tag| tag.starts_with(&format!("{upper}."))), "size field");
}

fn band_tags(app: &mut App, from: &str) -> Vec<String> {
    let band =
        serde_json::json!([{"label": "1440p", "orientation": "wide", "from": from, "to": ""}]);
    app.config.set_key(skwd_config::keys::filter_bar::RESOLUTION_PRESETS, band);
    studio(app, StudioMsg::Object(crate::frontend::arrange::Object::Bar));
    let studio_state = &app.panels.arrange.as_ref().unwrap().editor.studio;
    let sizes = studio_state.cards.iter().position(|card| card.key == "studio-card-sizes");
    studio(app, StudioMsg::Topic(sizes.expect("sizes topic")));
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let mut laid = Laid::default();
    let view = crate::app::view::view_single(app);
    crate::frontend::headless::operate(size, crate::frontend::ui::UI_FONT, view, &mut laid);
    laid.tags.into_iter().map(|(tag, _)| tag).collect()
}

#[test]
fn preview_waits_frame() {
    use crate::contracts::rendering::PreviewRequest;
    let mut app = begin();
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays() && !app.studio_previews());
    app.panels.transition_preview.frame = Some(PreviewRequest {
        rgba: std::sync::Arc::new(vec![0; 4]),
        width: 1,
        height: 1,
        version: crate::frontend::effects::next_source_version(),
        shader: crate::domain::effects::ShaderSpec::default(),
    });
    assert!(app.studio_previews());
}

#[test]
fn play_marks_pressed() {
    let mut app = begin();
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    assert!(!app.studio_plays(), "idle before press");
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays() && !app.studio_previews(), "on without frame");
}

#[test]
fn play_ends_with_studio() {
    let mut app = begin();
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    studio(&mut app, StudioMsg::Play);
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Done));
    run_frames(&mut app, 2);
    assert!(!app.studio_plays(), "off after close");
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn waiting_lights_play() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    app.scene.viewport = (2560.0, 1440.0);
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    let idle = screen_shot(&app);
    studio(&mut app, StudioMsg::Play);
    assert!(screen_shot(&app) != idle, "play drawn on");
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn waiting_keeps_picker() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    app.scene.viewport = (2560.0, 1440.0);
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    let idle = stage_shot(&app);
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays() && !app.studio_previews());
    assert!(stage_shot(&app) == idle, "stage kept while waiting");
}

fn still_wake(app: &mut App, colour: [u8; 4]) -> crate::infrastructure::runtime::Wake {
    studio(app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    studio(app, StudioMsg::Play);
    let size = crate::app::update::arrange::preview_size(app).expect("stage size");
    let colours = paper_control::transitions::TransitionColours::default();
    let run = crate::infrastructure::preview::PreviewRun {
        from: "/wall/from.png",
        to: "/wall/to.png",
        shader: "fade",
        fill_mode: "fill",
        duration_ms: 1000,
        frame_ms: 16,
        colours: &colours,
        size,
        once: true,
        analysis: None,
    };
    let generation = app.panels.transition_preview.still_for(&run).expect("still asked");
    let rgba = colour.repeat(size[0] as usize * size[1] as usize);
    crate::infrastructure::runtime::Wake::Still { generation, rgba, size }
}

#[test]
fn still_hides_picker() {
    let mut app = begin();
    let still = still_wake(&mut app, [200, 30, 90, 255]);
    assert!(!app.studio_previews(), "picker while decoding");
    let _ = update(&mut app, Message::Daemon(still));
    assert!(app.studio_previews());
}

#[test]
fn still_ends_with_run() {
    let mut app = begin();
    let still = still_wake(&mut app, [200, 30, 90, 255]);
    let _ = update(&mut app, Message::Daemon(still.clone()));
    app.config.set_key(skwd_config::keys::transition::ENABLED, serde_json::json!(false));
    run_frames(&mut app, 2);
    assert!(!app.studio_plays() && app.panels.transition_preview.frame.is_none(), "still gone");
    let before = crate::shell::TRIMS.with(std::cell::Cell::get);
    let _ = update(&mut app, Message::Daemon(still));
    assert!(app.panels.transition_preview.frame.is_none(), "late still dropped");
    assert_eq!(crate::shell::TRIMS.with(std::cell::Cell::get), before + 1, "late still trimmed");
}

#[test]
fn object_drops_still() {
    let mut app = begin();
    let still = still_wake(&mut app, [200, 30, 90, 255]);
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Picker));
    let _ = update(&mut app, Message::Daemon(still));
    assert!(app.panels.transition_preview.frame.is_none());
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn still_fills_stage() {
    const STILL: [u8; 4] = [40, 180, 60, 255];
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    app.scene.viewport = (2560.0, 1440.0);
    let still = still_wake(&mut app, STILL);
    let _ = update(&mut app, Message::Daemon(still));
    assert_eq!(stage_centre(&app), STILL);
}

#[test]
fn preview_end_trims_heap() {
    let mut app = begin();
    studio(&mut app, StudioMsg::Object(crate::frontend::arrange::Object::Transitions));
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays());
    let before = crate::shell::TRIMS.with(std::cell::Cell::get);
    app.config.set_key(skwd_config::keys::transition::ENABLED, serde_json::json!(false));
    run_frames(&mut app, 2);
    assert!(!app.studio_plays(), "preview ended");
    assert_eq!(crate::shell::TRIMS.with(std::cell::Cell::get), before + 1, "trimmed once");
}

fn topic(app: &App) -> &'static str {
    let studio = &app.panels.arrange.as_ref().unwrap().editor.studio;
    studio.cards[studio.topic()].key
}

#[test]
fn topic_remembered_per_object() {
    use crate::frontend::arrange::Object;
    let mut app = begin();
    assert_eq!(topic(&app), "studio-card-size");
    studio(&mut app, StudioMsg::Topic(0));
    studio(&mut app, StudioMsg::Object(Object::Bar));
    assert_eq!(topic(&app), "studio-card-buttons");
    studio(&mut app, StudioMsg::Topic(0));
    studio(&mut app, StudioMsg::Object(Object::Picker));
    assert_eq!(topic(&app), "studio-card-style");
    studio(&mut app, StudioMsg::Object(Object::Bar));
    assert_eq!(topic(&app), "studio-card-bar-look");
}

#[test]
fn topic_clears_search() {
    let mut app = begin();
    studio(&mut app, StudioMsg::Search(String::from("frame")));
    studio(&mut app, StudioMsg::Topic(2));
    let studio_state = &app.panels.arrange.as_ref().unwrap().editor.studio;
    assert!(studio_state.query.is_empty());
    assert_eq!(topic(&app), "studio-card-placement");
}

#[test]
fn search_counts_hits() {
    let mut app = begin();
    studio(&mut app, StudioMsg::Search(String::from("frame")));
    let studio_state = &app.panels.arrange.as_ref().unwrap().editor.studio;
    let hits = crate::frontend::arrange::matching(&studio_state.cards, &studio_state.query);
    let placement =
        hits.iter().find(|card| card.key == "studio-card-placement").expect("placement");
    assert_eq!(placement.settings.len(), 5);
    assert_eq!(placement.settings.iter().filter(|setting| setting.reason.is_some()).count(), 4);
}

#[test]
fn changed_row_shows_was() {
    let mut app = begin();
    let before = app.config.num_path(selector::SKEW_OFFSET);
    set(&mut app, SettingsMsg::Input(selector::SKEW_OFFSET.to_owned(), (before + 9.0).to_string()));
    set(&mut app, SettingsMsg::Commit);
    let was = setting(&app, selector::SKEW_OFFSET).expect("slant").was.clone();
    assert_eq!(was, Some(format!("{before} px")));
    assert!(setting(&app, selector::SLICE_SPACING).expect("space").was.is_none());
}

#[test]
fn was_restores_value() {
    let mut app = begin();
    let before = app.config.num_path(selector::SKEW_OFFSET);
    set(&mut app, SettingsMsg::Input(selector::SKEW_OFFSET.to_owned(), (before + 9.0).to_string()));
    set(&mut app, SettingsMsg::Commit);
    let steps = app.panels.arrange.as_ref().unwrap().history.entries().len();
    studio(&mut app, StudioMsg::Restore(selector::SKEW_OFFSET.to_owned()));
    assert_eq!(app.config.num_path(selector::SKEW_OFFSET), before);
    assert!(setting(&app, selector::SKEW_OFFSET).expect("slant").was.is_none());
    assert_eq!(app.panels.arrange.as_ref().unwrap().history.entries().len(), steps + 1);
}

#[test]
fn reset_topic_spares_others() {
    let mut app = begin();
    let fresh = width(&app);
    let flip = app.config.num_path(selector::FLIP_DURATION_MS);
    set(&mut app, SettingsMsg::Input(selector::EXPANDED_WIDTH.to_owned(), String::from("777")));
    set(&mut app, SettingsMsg::Commit);
    set(&mut app, SettingsMsg::Input(selector::FLIP_DURATION_MS.to_owned(), String::from("900")));
    set(&mut app, SettingsMsg::Commit);
    studio(&mut app, StudioMsg::ResetTopic);
    assert_eq!(width(&app), fresh);
    assert_ne!(app.config.num_path(selector::FLIP_DURATION_MS), flip);
}

fn laid(app: &App, size: iced::Size) -> Laid {
    let mut laid = Laid::default();
    let view = crate::app::view::view_single(app);
    crate::frontend::headless::operate(size, crate::frontend::ui::UI_FONT, view, &mut laid);
    laid
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn rail_keeps_controls() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = begin();
    studio(&mut app, StudioMsg::Panel);
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let probe = laid(&app, size);
    let words: Vec<String> = probe.words.into_iter().map(|(word, _)| word).collect();
    for wanted in ["Show panel", "Play", "Fit", "100%", "Cancel · 0", "Done"] {
        assert!(words.iter().any(|word| word == wanted), "{wanted} in {words:?}");
    }
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn column_fits_everywhere() {
    use crate::contracts::picker::Mode;
    use crate::frontend::arrange::{Object, STAGE};
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let size = iced::Size::new(1366.0, 768.0);
    let side = size.width - STAGE.column;
    let mut faults = Vec::new();
    for language in crate::i18n::LANGUAGES {
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(language.tag, || {
            let modes: &[Mode] =
                if language.tag == "en-US" { &Mode::ALL } else { &[Mode::Slices, Mode::Hand] };
            for mode in modes {
                let mut app = test_app();
                app.scene.viewport = (size.width, size.height);
                let _ = update(&mut app, Message::SetViewMode(mode.as_key().to_owned()));
                let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
                run_frames(&mut app, 2);
                let objects: &[Object] =
                    if *mode == Mode::Slices { &Object::ALL } else { &[Object::Picker] };
                for object in objects {
                    studio(&mut app, StudioMsg::Object(*object));
                    let count = app.panels.arrange.as_ref().unwrap().editor.studio.cards.len();
                    for at in 0..count {
                        studio(&mut app, StudioMsg::Topic(at));
                        let [start, end] = if crate::frontend::ui::rtl() {
                            [0.0, STAGE.column]
                        } else {
                            [side, size.width]
                        };
                        let words = laid(&app, size).words;
                        let column =
                            words.iter().filter(|(_, at)| at.x + 1.0 >= start && at.x < end);
                        for (word, bounds) in column {
                            if bounds.x + bounds.width > end + 0.5 || word.contains('…') {
                                faults.push(format!(
                                    "{} {mode:?} {object:?} {at}: {word:?} {bounds:?}",
                                    language.tag
                                ));
                            }
                        }
                    }
                }
            }
        });
    }
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    assert!(faults.is_empty(), "{} faults\n{}", faults.len(), faults.join("\n"));
}

#[test]
fn search_escape_first() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut app = begin();
    studio(&mut app, StudioMsg::Search(String::from("frame")));
    let escape = || Message::KeyPressed(Key::Named(Named::Escape), Modifiers::default(), None);
    let _ = update(&mut app, escape());
    let session = app.panels.arrange.as_ref().unwrap();
    assert!(session.closing.is_none(), "field first");
    assert!(session.editor.studio.query.is_empty(), "query cleared");
    let _ = update(&mut app, Message::KeyReleased(Key::Named(Named::Escape)));
    let _ = update(&mut app, escape());
    let closing = app.panels.arrange.as_ref().unwrap().closing;
    assert_eq!(closing, Some(crate::app::state::arrange::Closing::Cancelled));
}
