use std::rc::Rc;
use std::time::Instant;

use super::*;
use crate::domain::library::filter::FacetCounts;
use crate::frontend::arrange::Pointer;
use crate::frontend::ui::{BarAction, BarItem, BarVisualStyle, facet_axes};

const VIEWPORT: (f32, f32) = (1280.0, 720.0);
const AZURE: usize = 7;
const NUDGE: f32 = 12.0;
const PAST_CENTRE: f32 = 14.0;

fn faceted_app() -> App {
    let mut app = test_app();
    seed(
        &mut app,
        &[
            wall("a.png", "static", 7, 0),
            wall("b.png", "video", 7, 0),
            wall("c.png", "video", 0, 0),
        ],
    );
    app.scene.viewport = VIEWPORT;
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!("facets"));
    app
}

fn counts(app: &App) -> Rc<FacetCounts> {
    let axes = facet_axes(&crate::app::view::bar_show(app, &app.config), &[]);
    app.facet_counts(&app.library_session.filters, axes)
}

fn faceted_bar(app: &App) -> crate::frontend::ui::FilterBar<'_> {
    let geometry = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    crate::app::view::filter_bar_program(app, VIEWPORT.0, VIEWPORT.1, geometry).0
}

#[test]
fn counts_held_until_change() {
    let mut app = faceted_app();
    let first = counts(&app);
    assert!(Rc::ptr_eq(&first, &counts(&app)));
    assert_eq!(first.kinds, [3, 1, 2, 0]);
    let _ = update(&mut app, Message::SetTypeFilter(String::from("video")));
    let videos = counts(&app);
    assert!(!Rc::ptr_eq(&first, &videos));
    assert_eq!((videos.total, videos.colours[AZURE]), (2, 1));
}

#[test]
fn counts_honour_playlist() {
    let mut app = faceted_app();
    app.library_session.playlist_filter = Some((8, "Manual".into(), ["a.png".into()].into()));
    app.refilter();
    let counts = counts(&app);
    assert_eq!(counts.total, 1);
    assert_eq!(counts.kinds, [1, 1, 0, 0]);
}

#[test]
fn bar_draws_facets() {
    let app = faceted_app();
    let bar = faceted_bar(&app);
    assert_eq!(bar.visual_style, BarVisualStyle::Facets);
    assert!(bar.model.facets.is_some());
}

#[test]
fn vertical_draws_slices() {
    let mut app = faceted_app();
    app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!("vertical"));
    app.chrome.filter_bar_vertical = true;
    let bar = faceted_bar(&app);
    assert_eq!(bar.visual_style, BarVisualStyle::Slices);
    assert!(bar.model.facets.is_none());
}

#[test]
fn colour_tip_counts() {
    let mut app = faceted_app();
    let _ = update(&mut app, Message::SetTypeFilter(String::from("video")));
    let mut bar = faceted_bar(&app);
    bar.fade = 1.0;
    bar.hover = bar.model.items.iter().position(|item| item.swatch == Some(AZURE));
    let (_, label, face) = bar.tip().expect("tip");
    let expected = crate::i18n::tr_args!(
        "filter-facets-tip-video",
        colour => crate::frontend::ui::swatch_title(AZURE),
        count => 1
    );
    assert_eq!(label, expected);
    assert!(face.and_then(|face| face.accent).is_some());
}

fn arranging() -> App {
    let mut app = faceted_app();
    let presets = [("4K", "3840x2160"), ("QHD", "2560x1440"), ("FHD", "1920x1080")]
        .map(|(label, from)| json!({"label": label, "orientation": "wide", "from": from}));
    app.config.set_key(skwd_config::keys::filter_bar::RESOLUTION_PRESETS, json!(presets));
    super::arrange_floats::open(app)
}

fn spot(app: &App, wanted: impl Fn(&BarAction) -> bool) -> [f32; 2] {
    let (model, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let mut items = model.items.iter();
    let item = items.find(|item| item.action.as_ref().is_some_and(&wanted)).expect("cell");
    [rect.x + item.x + item.w * 0.5, rect.y + item.y + item.h * 0.5]
}

fn lift(app: &mut App, from: [f32; 2], to: [f32; 2]) {
    super::arrange_floats::point(app, Pointer::Press(from));
    super::arrange_floats::point(app, Pointer::Release(from));
    super::arrange_floats::point(app, Pointer::Press(from));
    super::arrange_floats::point(app, Pointer::Move([from[0], from[1] + NUDGE]));
    super::arrange_floats::point(app, Pointer::Move(to));
}

fn lifted(app: &App) -> String {
    let reorder = app.chrome.bar.reorder.as_ref().expect("lifted");
    let drawn = reorder.edit_bar(BarVisualStyle::Facets, &[]);
    drawn.items[drawn.lifted].label.clone()
}

#[test]
fn drag_lifts_cell() {
    let tall =
        |action: &BarAction| matches!(action, BarAction::Orient(shape) if shape == "portrait");
    let fhd = |action: &BarAction| matches!(action, BarAction::Resolution(key) if key.contains("1920x1080"));
    for (wanted, label) in [(&tall as &dyn Fn(&BarAction) -> bool, "TALL"), (&fhd, "FHD")] {
        let mut app = arranging();
        let from = spot(&app, wanted);
        lift(&mut app, from, [from[0], from[1] + NUDGE]);
        assert_eq!(lifted(&app), label);
    }
}

#[test]
fn group_holds_drag() {
    let random = |action: &BarAction| matches!(action, BarAction::Random);
    let favourites = |action: &BarAction| matches!(action, BarAction::Favs);
    let all = |action: &BarAction| matches!(action, BarAction::SetType { key: "", .. });
    let changed = |app: &App| app.chrome.bar.reorder.as_ref().expect("lifted").changed();

    let mut app = arranging();
    let (from, to) = (spot(&app, random), spot(&app, all));
    lift(&mut app, from, to);
    assert!(!changed(&app), "crossed groups");
    super::arrange_floats::point(&mut app, Pointer::Release(to));
    assert_eq!(app.config.filter_bar_order(), arranging().config.filter_bar_order());

    let mut app = arranging();
    let (from, to) = (spot(&app, random), spot(&app, favourites));
    lift(&mut app, from, [to[0] - PAST_CENTRE, to[1]]);
    assert!(changed(&app), "within group");
}

type Picks = fn(&BarAction) -> bool;

fn arranging_ordered(style: &str, order: &str) -> App {
    let mut app = faceted_app();
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!(style));
    app.config.set_key(skwd_config::keys::filter_bar::BUTTON_ORDER, json!(order));
    super::arrange_floats::open(app)
}

fn shown_ids(app: &App) -> Vec<String> {
    let (model, _) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let mut ids: Vec<String> = model.items.iter().filter_map(BarItem::edit_id).collect();
    ids.dedup();
    ids
}

#[test]
fn drop_moves_one() {
    let random: Picks = |action| matches!(action, BarAction::Random);
    let favourites: Picks = |action| matches!(action, BarAction::Favs);
    let wanted = [(random, favourites, -PAST_CENTRE), (favourites, random, PAST_CENTRE)];
    for style in ["facets", "sentence"] {
        for stored in ["settings,favourites,random", ""] {
            for (dragged, onto, past) in wanted {
                let mut ids = shown_ids(&arranging_ordered("slices", stored));
                let mut app = arranging_ordered(style, stored);
                let (from, to) = (spot(&app, dragged), spot(&app, onto));
                let to = [to[0] + past, to[1]];
                lift(&mut app, from, to);
                super::arrange_floats::point(&mut app, Pointer::Release(to));
                let at = |id: &str| ids.iter().position(|held| held == id).expect("button");
                let pick = at("favourites").min(at("random"));
                ids.swap(pick, pick + 1);
                let saved = app.config.filter_bar_order().join(",");
                assert_eq!(saved, ids.join(","), "{style} {stored:?} {past}");
            }
        }
    }
}

#[test]
fn first_move_follows() {
    let random = |action: &BarAction| matches!(action, BarAction::Random);
    let favourites = |action: &BarAction| matches!(action, BarAction::Favs);
    let mut app = arranging();
    let (from, to) = (spot(&app, random), spot(&app, favourites));
    let to = [to[0] - PAST_CENTRE, to[1]];
    super::arrange_floats::point(&mut app, Pointer::Press(from));
    super::arrange_floats::point(&mut app, Pointer::Release(from));
    super::arrange_floats::point(&mut app, Pointer::Press(from));
    super::arrange_floats::point(&mut app, Pointer::Move(to));
    let reorder = app.chrome.bar.reorder.as_ref().expect("lifted");
    let drawn = reorder.edit_bar(BarVisualStyle::Facets, &[]);
    let item = &drawn.items[drawn.lifted];
    assert!((item.x + item.w * 0.5 - to[0]).abs() < 0.01, "{} {}", item.x, to[0]);
    assert!(reorder.changed(), "slot taken");
}

#[test]
fn folder_cell_copy() {
    let expected = crate::i18n::capitals(crate::i18n::tr("filter-sentence-list-folder-all"));
    for style in ["facets", "slices", "hex", "wall"] {
        let mut bar_app = faceted_app();
        bar_app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!(style));
        let bar = faceted_bar(&bar_app);
        let folder = bar
            .model
            .items
            .iter()
            .find(|item| matches!(item.action, Some(BarAction::FolderToggle)))
            .expect("folder cell");
        assert!(folder.label.contains(&expected), "{style}: {}", folder.label);
    }
    let dial =
        crate::frontend::ui::folder_caption(crate::domain::library::filter::ALL_WALLPAPERS, &[]);
    assert_eq!(dial, expected);
}

const OUT: &str = "SKWD_FACETS_OUT";
const PASSES: usize = 3;
const DESIGN_HUES: [i64; 26] =
    [99, 7, 7, 99, 6, 0, 99, 7, 1, 99, 7, 6, 99, 8, 7, 99, 5, 7, 99, 1, 99, 7, 10, 99, 11, 4];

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

fn hover_azure(app: &mut App) -> iced::Point {
    let (model, rect) = crate::app::view::filter_bar_target(app, VIEWPORT.0, VIEWPORT.1);
    let index = model.items.iter().position(|item| item.swatch == Some(AZURE)).expect("azure");
    app.chrome.bar.hover = Some(index);
    let item = &model.items[index];
    iced::Point::new(rect.x + item.x + item.w * 0.5, rect.y + item.y + item.h * 0.5)
}

#[test]
#[ignore = "manual offscreen render of the Facets bar"]
fn render_facets() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, super::bias_render::FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let (mut app, mut rx) = super::bias_render::library(&list, VIEWPORT);
    edit_catalog(&mut app, |catalog| {
        for (at, item) in catalog.items.iter_mut().enumerate() {
            item.hue = DESIGN_HUES[at % DESIGN_HUES.len()];
            if at % 4 == 1 {
                item.kind = crate::domain::library::catalog::WallpaperKind::Video;
            }
        }
    });
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!("facets"));
    let presets = [("4K", "3840x2160"), ("QHD", "2560x1440"), ("FHD", "1920x1080")]
        .map(|(label, from)| json!({"label": label, "orientation": "wide", "from": from}));
    app.config.set_key(skwd_config::keys::filter_bar::RESOLUTION_PRESETS, json!(presets));
    let _ = update(&mut app, Message::SetViewMode(String::from("slices")));
    let mut now = Instant::now();
    super::bias_render::land(&mut app, &mut rx, &mut now);
    shoot(&app, &out, "facets-0", None);
    let _ = update(&mut app, Message::SetTypeFilter(String::from("video")));
    let task = crate::contracts::daemon::TaskStatus {
        capabilities: crate::contracts::daemon::TaskCapabilities {
            pause: true,
            resume: false,
            stop: true,
        },
        progress: 137,
        total: 224,
        ..crate::contracts::daemon::TaskStatus::running("semantic-tags", "semantic-tags", "Tags")
    };
    app.daemon.tasks.update(task);
    super::bias_render::land(&mut app, &mut rx, &mut now);
    let at = hover_azure(&mut app);
    shoot(&app, &out, "facets-1", Some(at));
    app.chrome.bar.hover = None;
    app.theme.bar_open = true;
    shoot(&app, &out, "facets-theme", None);
}

#[test]
fn library_change_repaints() {
    let mut app = faceted_app();
    let _ = counts(&app);
    let before = app.chrome.bar.cache.repaints();
    app.refilter();
    assert_eq!(app.chrome.bar.cache.repaints(), before + 1);
    assert!(app.library_session.facets.borrow().is_none());
}
