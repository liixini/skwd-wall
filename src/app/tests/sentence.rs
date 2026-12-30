use std::time::Instant;

use super::*;
use crate::domain::library::catalog::WallpaperKind;
use crate::frontend::ui::{BarAction, BarVisualStyle, Clause, MenuKind};

const VIEWPORT: (f32, f32) = (1280.0, 720.0);
const AZURE: i64 = 7;
const FOLDER: &str = "anime";

fn spoken_app() -> App {
    let mut app = test_app();
    seed(
        &mut app,
        &[
            wall("anime/a.png", "static", AZURE, 0),
            wall("anime/b.png", "video", AZURE, 0),
            wall("city/c.png", "video", 0, 0),
        ],
    );
    app.library_session.folder_options = ["*", FOLDER, "city"].map(String::from).to_vec();
    app.scene.viewport = VIEWPORT;
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!("sentence"));
    let presets = [json!({"label": "4K", "orientation": "wide", "from": "3840x2160"})];
    app.config.set_key(skwd_config::keys::filter_bar::RESOLUTION_PRESETS, json!(presets));
    app
}

fn bar(app: &App) -> crate::frontend::ui::FilterBar<'_> {
    let geometry = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let mut bar = crate::app::view::filter_bar_program(app, VIEWPORT.0, VIEWPORT.1, geometry).0;
    bar.fade = 1.0;
    bar
}

fn centre(app: &App, name: &str) -> iced::Point {
    let (_, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let control = bar(app).controls().into_iter().find(|control| control.name == name);
    let middle = control.expect(name).bounds.center();
    iced::Point::new(rect.x + middle.x, rect.y + middle.y)
}

fn click(app: &mut App, name: &str) {
    use iced::widget::canvas::Program;
    let at = centre(app, name);
    let intent = {
        let program = bar(app);
        let (_, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
        let mut state = <crate::frontend::ui::FilterBar<'_> as Program<
            crate::frontend::ui::BarIntent,
        >>::State::default();
        let press =
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
        let cursor = iced::mouse::Cursor::Available(at);
        program.update(&mut state, &press, rect, cursor).expect("press").into_inner().0
    };
    let _ = update(app, crate::app::view::bar_intent_message(intent.expect("intent")));
}

#[test]
fn bar_speaks_sentence() {
    let app = spoken_app();
    let bar = bar(&app);
    assert_eq!(bar.visual_style, BarVisualStyle::Sentence);
    let sentence = bar.model.sentence().expect("sentence");
    assert_eq!(sentence.folders, [3, 2, 1]);
    let words =
        bar.model.items.iter().filter(|item| matches!(item.action, Some(BarAction::Clause(_))));
    assert_eq!(words.count(), Clause::ALL.len());
}

#[test]
fn clause_opens_list() {
    let mut app = spoken_app();
    click(&mut app, "clause:colour");
    assert_eq!(app.chrome.bar.menu, Some(MenuKind::Clause(Clause::Colour)));
    assert!(app.menu_capturing());
    assert!(bar(&app).popup().is_some());
    click(&mut app, "colour.8");
    assert_eq!(app.library_session.filters.color, AZURE);
    assert_eq!(app.chrome.bar.menu, None);
}

#[test]
fn folder_word_lists() {
    let mut app = spoken_app();
    click(&mut app, "clause:folder");
    assert_eq!(app.chrome.bar.menu, Some(MenuKind::Folders));
    let popup = bar(&app).popup().expect("popup");
    assert_eq!(popup.columns, 1);
    click(&mut app, "folder-menu.1");
    assert_eq!(app.library_session.filters.folder, FOLDER);
    let bar = bar(&app);
    let (_, folder) = bar
        .model
        .items
        .iter()
        .enumerate()
        .find(|(_, item)| matches!(item.action, Some(BarAction::Clause(Clause::Folder))))
        .expect("folder word");
    assert_eq!((folder.label.as_str(), folder.active), (FOLDER, true));
}

#[test]
fn escape_closes_list() {
    let mut app = spoken_app();
    let _ = update(&mut app, Message::ClauseMenu(Clause::Sort));
    assert!(bar(&app).popup().is_some());
    let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
    let _ = update(&mut app, Message::KeyPressed(escape, keyboard::Modifiers::default(), None));
    assert_eq!(app.chrome.bar.menu, None);
}

#[test]
fn keys_change_words() {
    let mut app = spoken_app();
    let _ = update(&mut app, Message::CycleType { backwards: false });
    let bar = bar(&app);
    let kind = bar
        .model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Clause(Clause::Kind))));
    let kind = kind.expect("type word");
    assert!(kind.active);
    assert_eq!(kind.label, crate::i18n::tr("filter-sentence-type-static"));
}

#[test]
fn vertical_falls_back() {
    let mut app = spoken_app();
    app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!("vertical"));
    app.chrome.filter_bar_vertical = true;
    let bar = bar(&app);
    assert_eq!(bar.visual_style, BarVisualStyle::Slices);
    assert!(bar.model.facets.is_none());
}

fn word(app: &App, clause: Clause) -> iced::Point {
    let (model, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let mut items = model.items.iter();
    let item = items
        .find(|item| matches!(item.action, Some(BarAction::Clause(held)) if held == clause))
        .expect("word");
    iced::Point::new(rect.x + item.x + item.w * 0.5, rect.y + item.y + item.h * 0.5)
}

fn feed(app: &mut App, at: iced::Point, event: &iced::Event) {
    use iced::widget::canvas::Program;
    let intent = {
        let program = bar(app);
        let (_, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
        let mut state = <crate::frontend::ui::FilterBar<'_> as Program<
            crate::frontend::ui::BarIntent,
        >>::State::default();
        let cursor = iced::mouse::Cursor::Available(at);
        let action = program.update(&mut state, event, rect, cursor);
        action.and_then(|action| action.into_inner().0)
    };
    if let Some(intent) = intent {
        let _ = update(app, crate::app::view::bar_intent_message(intent));
    }
}

fn press(app: &mut App, at: iced::Point) {
    let left = iced::mouse::Button::Left;
    feed(app, at, &iced::Event::Mouse(iced::mouse::Event::ButtonPressed(left)));
}

#[test]
fn words_switch_lists() {
    let mut app = spoken_app();
    let steps = [
        (Clause::Colour, Some(MenuKind::Clause(Clause::Colour))),
        (Clause::Kind, Some(MenuKind::Clause(Clause::Kind))),
        (Clause::Folder, Some(MenuKind::Folders)),
        (Clause::Sort, Some(MenuKind::Clause(Clause::Sort))),
        (Clause::Sort, None),
    ];
    for (clause, open) in steps {
        let at = word(&app, clause);
        press(&mut app, at);
        assert_eq!(app.chrome.bar.menu, open, "{clause:?}");
    }
}

#[test]
fn words_hover_open() {
    let mut app = spoken_app();
    click(&mut app, "clause:colour");
    let at = word(&app, Clause::Kind);
    let moved = iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at });
    feed(&mut app, at, &moved);
    let hovered = app.chrome.bar.hover.expect("hovered word");
    let action = bar(&app).model.items[hovered].action.clone();
    assert!(matches!(action, Some(BarAction::Clause(Clause::Kind))));
}

const NARROW_HIDDEN: &str = "type:all,type:static,type:video,type:we,orient,resolution,folder,\
sort:date,sort:recent,sort:color,sort:pop,sort:richness,sort:minimalist,sort:res,favourites,\
random,theme,tagcloud,download,playlists,colour-studio,widgets,audio,audio-panel,hidden";

fn narrowed(hidden: &str) -> App {
    let mut app = spoken_app();
    app.config.set_key(skwd_config::keys::filter_bar::HIDDEN_BUTTONS, json!(hidden));
    app
}

fn assert_list_reachable(app: &App) {
    let (model, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    assert!(rect.x >= 0.0 && rect.x + rect.width <= VIEWPORT.0, "{rect:?}");
    let program = bar(app);
    let popup = program.popup().expect("list").rect;
    assert!(popup.x >= 0.0 && popup.x + popup.width <= model.width, "{popup:?} {}", model.width);
    for control in program.controls() {
        let right = control.bounds.x + control.bounds.width;
        assert!(control.bounds.x >= 0.0 && right <= rect.width, "{}", control.name);
    }
}

#[test]
fn narrow_list_reachable() {
    let without_folder = NARROW_HIDDEN.replace("folder,", "");
    for locale in ["en-US", RTL_LOCALE] {
        crate::i18n::with_language(locale, || {
            for (hidden, clause) in
                [(NARROW_HIDDEN, Clause::Colour), (without_folder.as_str(), Clause::Folder)]
            {
                let mut app = narrowed(hidden);
                app.library_session.folder_options =
                    vec![String::from("*"), "long folder name ".repeat(6)];
                let still = word(&app, clause);
                press(&mut app, still);
                assert_list_reachable(&app);
                let after = word(&app, clause);
                assert!(
                    (after.x - still.x).abs() <= DRIFT && (after.y - still.y).abs() <= DRIFT,
                    "{locale} {still:?} {after:?}"
                );
            }
        });
    }
}

const SCREENS: [(f32, f32); 3] = [VIEWPORT, (1366.0, 768.0), (1920.0, 1080.0)];
const MODES: [&str; 6] = ["slices", "wall", "hex", "sandy", "crescents", "bias"];
const DRIFT: f32 = 0.5;

fn places() -> Vec<Option<skwd_config::picker_layout::Position>> {
    use skwd_config::picker_layout::{Alignment, Offset, Position, Reference};
    let edges = [
        Alignment::Top,
        Alignment::Bottom,
        Alignment::Left,
        Alignment::Right,
        Alignment::BottomRight,
        Alignment::Center,
    ];
    let placed = edges.map(|alignment| {
        let offset = Offset { x: 0.0, y: 0.0 };
        Some(Position { reference: Reference::Screen, alignment, offset })
    });
    std::iter::once(None).chain(placed).collect()
}

fn faults(size: (f32, f32), style: &str, orientation: &str, mode: &str) -> Vec<String> {
    use skwd_config::picker_layout::Component;
    let messages = [
        Message::FolderMenuToggle,
        Message::ClauseMenu(Clause::Colour),
        Message::ClauseMenu(Clause::Sort),
        Message::Theme(crate::frontend::theme_designer::ThemeMsg::BackendMenu),
    ];
    let mut faults = Vec::new();
    for (place, placed) in places().into_iter().enumerate() {
        for message in &messages {
            let worded = style == "sentence" && orientation == "horizontal";
            if !worded && matches!(message, Message::ClauseMenu(_)) {
                continue;
            }
            let mut app = spoken_app();
            app.scene.viewport = size;
            app.library_session.folder_options =
                (0..30).map(|index| format!("folder{index}")).collect();
            app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!(style));
            app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!(orientation));
            app.chrome.filter_bar_vertical = orientation == "vertical";
            let layout = skwd_config::picker_layout::Size { width: size.0, height: size.1 };
            app.config.select_layout_output(Some(String::from("DP-1")), layout);
            app.config.set_position(Component::Bar, placed).unwrap();
            let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
            app.theme.bar_open = matches!(message, Message::Theme(_));
            let (_, content) = crate::app::view::filter_bar_geometry(
                &app,
                size.0,
                size.1,
                crate::app::view::BarExtent::Content,
            );
            app.scene.set_filter_bar_footprint(Some((
                orientation == "vertical",
                content.width,
                content.height,
            )));
            app.scene
                .set_filter_bar_rail((orientation == "vertical").then_some((content.width, 1.0)));
            let first = |app: &App| {
                let (model, rect) = crate::app::view::filter_bar_target(app, size.0, size.1);
                (rect.x + model.items[0].x, rect.y + model.items[0].y)
            };
            let before = first(&app);
            let _ = update(&mut app, message.clone());
            let case = format!("{size:?} {style} {orientation} {mode} {place} {message:?}");
            assert!(app.chrome.bar.menu.is_some(), "{case}");
            let after = first(&app);
            if (after.0 - before.0).abs() > DRIFT || (after.1 - before.1).abs() > DRIFT {
                faults.push(format!("moved {case} {before:?} {after:?}"));
            }
            let geometry = crate::app::view::filter_bar_target(&app, size.0, size.1);
            let rect = geometry.1;
            let mut program =
                crate::app::view::filter_bar_program(&app, size.0, size.1, geometry).0;
            program.fade = 1.0;
            let rows = program.controls();
            let off = rows.iter().any(|row| {
                let (left, top) = (rect.x + row.bounds.x, rect.y + row.bounds.y);
                let right = left + row.bounds.width;
                let bottom = top + row.bounds.height;
                left < -DRIFT || top < -DRIFT || right > size.0 + DRIFT || bottom > size.1 + DRIFT
            });
            if off || rows.is_empty() {
                faults.push(format!("off screen {case}"));
            }
        }
    }
    faults
}

#[test]
fn menus_hold_bar() {
    let mut found = Vec::new();
    for size in SCREENS {
        for style in ["slices", "facets", "sentence"] {
            for orientation in ["horizontal", "vertical"] {
                for mode in MODES {
                    found.extend(faults(size, style, orientation, mode));
                }
            }
        }
    }
    let shown: Vec<&String> = found.iter().take(8).collect();
    assert!(found.is_empty(), "{} {shown:#?}", found.len());
}

fn railed(style: &str, hidden: &str, size: (f32, f32)) -> App {
    let mut app = narrowed(hidden);
    app.scene.viewport = size;
    app.library_session.folder_options = (0..30).map(|index| format!("folder{index}")).collect();
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!(style));
    app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!("vertical"));
    app.chrome.filter_bar_vertical = true;
    let layout = skwd_config::picker_layout::Size { width: size.0, height: size.1 };
    app.config.select_layout_output(Some(String::from("DP-1")), layout);
    app
}

fn rail_faults(size: (f32, f32), app: &mut App, message: Message, case: &str) -> Vec<String> {
    let drawn = |app: &App| crate::app::view::filter_bar_target(app, size.0, size.1);
    let left = |rect: iced::Rectangle| crate::frontend::ui::mirror_x(rect.x, rect.width, size.0);
    let (closed, shut) = drawn(app);
    let _ = update(app, message);
    assert!(app.chrome.bar.menu.is_some(), "{case}");
    let (model, rect) = drawn(app);
    let program = crate::app::view::filter_bar_program(app, size.0, size.1, drawn(app)).0;
    let rows = {
        let mut program = program;
        program.fade = 1.0;
        let listed = match app.chrome.bar.menu {
            Some(MenuKind::Backends) => program.backend_options.len(),
            _ => program.folder_options.len(),
        };
        (program.controls(), listed.min(crate::frontend::ui::MENU_MAX_ROWS))
    };
    let mut faults = Vec::new();
    let (first, held) = (&closed.items[0], &model.items[0]);
    let moved = (left(shut) + first.x - left(rect) - held.x, shut.y + first.y - rect.y - held.y);
    if moved.0.abs() > DRIFT || moved.1.abs() > DRIFT {
        faults.push(format!("moved {case} {moved:?}"));
    }
    if rows.0.len() != rows.1 {
        faults.push(format!("rows {case} {} of {}", rows.0.len(), rows.1));
    }
    let rail_start = model.items.iter().map(|item| item.x).fold(f32::MAX, f32::min);
    let rail_end = model.items.iter().map(|item| item.x + item.w).fold(0.0, f32::max);
    let beside = rows.0.iter().all(|row| {
        let (from, to) = (row.bounds.x, row.bounds.x + row.bounds.width);
        to <= rail_start + DRIFT || from >= rail_end - DRIFT
    });
    if !beside {
        faults.push(format!("inside rail {case}"));
    }
    let held = rect.x >= -DRIFT
        && rect.y >= -DRIFT
        && rect.x + rect.width <= size.0 + DRIFT
        && rect.y + rect.height <= size.1 + DRIFT
        && rows.0.iter().all(|row| {
            row.bounds.x >= -DRIFT
                && row.bounds.y >= -DRIFT
                && row.bounds.x + row.bounds.width <= rect.width + DRIFT
                && row.bounds.y + row.bounds.height <= rect.height + DRIFT
        });
    if !held {
        faults.push(format!("off screen {case} {rect:?}"));
    }
    faults
}

#[test]
fn menus_hold_rail() {
    use skwd_config::picker_layout::Component;
    let short = NARROW_HIDDEN.replace("folder,", "").replace("theme,", "");
    let backends = Message::Theme(crate::frontend::theme_designer::ThemeMsg::BackendMenu);
    let cases = [
        ("", Message::FolderMenuToggle),
        (short.as_str(), Message::FolderMenuToggle),
        ("", backends),
    ];
    let mut found = Vec::new();
    for locale in ["en-US", RTL_LOCALE] {
        crate::i18n::with_language(locale, || {
            for size in SCREENS {
                for style in ["slices", "facets", "sentence"] {
                    for (place, placed) in places().into_iter().enumerate() {
                        for (hidden, message) in &cases {
                            let mut app = railed(style, hidden, size);
                            app.config.set_position(Component::Bar, placed).unwrap();
                            app.theme.bar_open = matches!(message, Message::Theme(_));
                            let case =
                                format!("{locale} {size:?} {style} {place} {}", hidden.len());
                            found.extend(rail_faults(size, &mut app, message.clone(), &case));
                        }
                    }
                }
            }
        });
    }
    let shown: Vec<&String> = found.iter().take(8).collect();
    assert!(found.is_empty(), "{} {shown:#?}", found.len());
}

#[test]
fn rail_menu_scrolls() {
    for locale in ["en-US", RTL_LOCALE] {
        crate::i18n::with_language(locale, || {
            let mut app = railed("slices", "", VIEWPORT);
            let _ = update(&mut app, Message::FolderMenuToggle);
            let _ = update(&mut app, Message::FolderMenuScroll(10000.0));
            app.chrome.bar.menu_scroll.snap(app.chrome.bar.menu_scroll.target);
            click(&mut app, "folder-menu.29");
            assert_eq!(app.library_session.filters.folder, "folder29", "{locale}");
            assert_eq!(app.chrome.bar.menu, None);
        });
    }
}

const OUT: &str = "SKWD_SENTENCE_OUT";
const PASSES: usize = 3;
const COLUMNS: usize = 4;
const RTL_LOCALE: &str = "fa-IR";

fn shoot(app: &App, out: &str, name: &str, at: Option<iced::Point>) {
    let screen = iced::Size::new(VIEWPORT.0, VIEWPORT.1);
    let cursor = at.map_or(iced::mouse::Cursor::Unavailable, iced::mouse::Cursor::Available);
    let pixels = crate::frontend::headless::render(
        screen,
        crate::frontend::ui::UI_FONT,
        (PASSES, cursor),
        iced::Color::BLACK,
        || crate::app::view::view_single(app),
    );
    crate::frontend::headless::save(screen, pixels, &format!("{out}/{name}.png"));
}

fn hover_row(app: &mut App, name: &str) -> iced::Point {
    let index = bar(app).controls().iter().position(|control| control.name == name);
    let at = centre(app, name);
    app.chrome.bar.menu_hover = index;
    at
}

#[test]
#[ignore = "manual offscreen render of the Sentence bar"]
fn render_sentence() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, super::bias_render::FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut rx) = super::bias_render::library(&list, VIEWPORT);
    let rows: Vec<Vec<&str>> = list.lines().map(|line| line.split('\t').collect()).collect();
    edit_catalog(&mut app, |catalog| {
        for (item, row) in catalog.items.iter_mut().zip(&rows) {
            item.kind = match row[COLUMNS - 2] {
                "video" => WallpaperKind::Video,
                "we" => WallpaperKind::We,
                _ => WallpaperKind::Static,
            };
            item.hue = row[COLUMNS - 1].parse().expect("hue");
        }
    });
    app.library_session.folder_options =
        ["*", FOLDER, "city", "nature", "space"].map(String::from).to_vec();
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!("sentence"));
    let presets = [("4K", "3840x2160"), ("QHD", "2560x1440"), ("FHD", "1920x1080")]
        .map(|(label, from)| json!({"label": label, "orientation": "wide", "from": from}));
    app.config.set_key(skwd_config::keys::filter_bar::RESOLUTION_PRESETS, json!(presets));
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    let mut now = Instant::now();
    super::bias_render::land(&mut app, &mut rx, &mut now);
    shoot(&app, &out, "sentence-0", None);
    let _ = update(&mut app, Message::SetTypeFilter(String::from("video")));
    let _ = update(&mut app, Message::SetFolder(String::from(FOLDER)));
    let _ = update(&mut app, Message::SetColorFilter(AZURE));
    let _ = update(&mut app, Message::SetSort(String::from("pop")));
    let task = crate::contracts::daemon::TaskStatus {
        capabilities: crate::contracts::daemon::TaskCapabilities {
            pause: true,
            resume: false,
            stop: true,
        },
        progress: 94,
        total: 224,
        ..crate::contracts::daemon::TaskStatus::running("semantic-tags", "semantic-tags", "Tags")
    };
    app.daemon.tasks.update(task);
    super::bias_render::land(&mut app, &mut rx, &mut now);
    let _ = update(&mut app, Message::ClauseMenu(Clause::Colour));
    let at = hover_row(&mut app, "colour.8");
    shoot(&app, &out, "sentence-1", Some(at));
    let _ = update(&mut app, Message::ClauseMenu(Clause::Colour));
    let _ = update(&mut app, Message::FolderMenuToggle);
    shoot(&app, &out, "sentence-folders", None);
    let _ = update(&mut app, Message::FolderMenuToggle);
    crate::i18n::pin_language(Some(RTL_LOCALE));
    crate::shell::use_bundled_fonts(crate::i18n::Script::Arabic);
    app.chrome.bar.cache.clear();
    shoot(&app, &out, "sentence-rtl", None);
    crate::i18n::pin_language(None);
}
