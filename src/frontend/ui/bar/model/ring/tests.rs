#![cfg(test)]

use iced::{Point, Rectangle, Size};

use super::super::super::super::theme_bar::ThemeBar;
use super::super::super::tests::filter_bar;
use super::super::super::{BarIntent, BarState, BarVisualStyle, FilterBar, MenuKind};
use super::super::builder::{build_bar, mirror_model};
use super::super::types::{BarAudio, BarInput, BarModel, BarShow};
use super::{DIAL, MOTION, RingLayout, RingPlace, Sector, ringify_bar};
use crate::contracts::daemon::{TaskCapabilities, TaskStatus};
use crate::contracts::picker::LighthouseEdge;
use crate::domain::library::filter::{Filters, ResolutionPreset};
use crate::frontend::scene::lighthouse::{Dial, Hub};
use crate::frontend::ui::TIP;

const SCREENS: [[f32; 2]; 2] = [[1280.0, 720.0], [1366.0, 768.0]];
const EDGES: [LighthouseEdge; 4] =
    [LighthouseEdge::Bottom, LighthouseEdge::Top, LighthouseEdge::Left, LighthouseEdge::Right];
const EPS: f32 = 0.01;
const BACKENDS: usize = 14;

fn show() -> BarShow {
    let mut show = BarShow::all();
    show.resolution_presets = vec![ResolutionPreset {
        label: String::from("4K"),
        orientation: String::from("wide"),
        from_width: 3840,
        from_height: 2160,
        to_width: None,
        to_height: None,
    }];
    show
}

fn folders() -> Vec<String> {
    ["*", "/walls/anime", "/walls/space"].map(String::from).to_vec()
}

fn task() -> TaskStatus {
    TaskStatus {
        capabilities: TaskCapabilities { pause: true, resume: false, stop: true },
        ..TaskStatus::running("scan", "scan", "Scan")
    }
}

struct Bar {
    show: BarShow,
    folders: Vec<String>,
    audio: bool,
    tasks: Vec<TaskStatus>,
    theme: bool,
    menu: Option<MenuKind>,
}

impl Bar {
    fn all() -> Self {
        Self {
            show: show(),
            folders: folders(),
            audio: false,
            tasks: Vec::new(),
            theme: false,
            menu: None,
        }
    }

    fn straight(&self, rtl: bool) -> BarModel {
        let tasks: Vec<&TaskStatus> = self.tasks.iter().collect();
        let theme = ThemeBar {
            backend: String::from("matugen"),
            menu_open: self.menu == Some(MenuKind::Backends),
            backend_count: BACKENDS,
            ..Default::default()
        };
        let mut model = build_bar(BarInput {
            filters: &Filters::default(),
            folders: &self.folders,
            show: &self.show,
            theme: self.theme.then_some(&theme),
            tasks: &tasks,
            menu: self.menu.filter(|kind| *kind == MenuKind::Folders),
            audio: BarAudio::new(self.audio, true),
            downloads: true,
            random_on: false,
            menu_up: false,
            scale: 1.0,
            max_width: f32::MAX,
            facets: None,
        });
        if rtl {
            let extent = model.width;
            mirror_model(&mut model, true, extent, 1.0);
        }
        model
    }

    fn dial(&self, edge: LighthouseEdge, screen: [f32; 2], rtl: bool) -> BarModel {
        let mut model = self.straight(rtl);
        let origin = ringify_bar(&mut model, &RingPlace { edge, screen, scale: 1.0 });
        model.translate(origin.x, origin.y);
        model.width = screen[0];
        model.height = screen[1];
        model
    }
}

fn ring(model: &BarModel) -> &RingLayout {
    model.ring.as_ref().unwrap()
}

fn mid(ring: &RingLayout, sector: Sector) -> Point {
    let band = ring.bands[sector.band];
    ring.at(sector.mid(), (band.r0 + band.r1) * 0.5)
}

fn members(model: &BarModel, band: usize) -> Vec<(String, Sector)> {
    let mut cells: Vec<_> = model
        .items
        .iter()
        .zip(&ring(model).cells)
        .filter_map(|(item, cell)| Some((item.edit_id()?, (*cell)?)))
        .filter(|(_, sector)| sector.band == band)
        .collect();
    cells.sort_by(|left, right| left.1.a0.total_cmp(&right.1.a0));
    cells
}

fn ids(model: &BarModel, band: usize) -> Vec<String> {
    members(model, band).into_iter().map(|(id, _)| id).collect()
}

fn inside(rect: Rectangle, screen: [f32; 2]) -> bool {
    rect.x >= -EPS
        && rect.y >= -EPS
        && rect.x + rect.width <= screen[0] + EPS
        && rect.y + rect.height <= screen[1] + EPS
}

fn clear_of_hub(ring: &RingLayout, rect: Rectangle) -> bool {
    let near = Point::new(
        ring.hub.x.clamp(rect.x, rect.x + rect.width),
        ring.hub.y.clamp(rect.y, rect.y + rect.height),
    );
    near.distance(ring.hub) >= ring.outer() - EPS
}

#[test]
fn one_cell_each() {
    let bar = Bar { audio: true, tasks: vec![task()], theme: true, ..Bar::all() };
    let model = bar.dial(LighthouseEdge::Bottom, SCREENS[0], false);
    for (item, cell) in model.items.iter().zip(&ring(&model).cells) {
        assert_eq!(cell.is_some(), item.edit_id().is_some(), "{}", item.label);
    }
    let controls = model.items.iter().filter(|item| item.edit_id().is_some()).count();
    let cells = ring(&model).cells.iter().flatten().count();
    assert_eq!(controls, cells);
}

#[test]
fn rings_follow_design() {
    let model = Bar::all().dial(LighthouseEdge::Bottom, SCREENS[0], false);
    assert_eq!(ring(&model).bands.len(), DIAL.bands.len());
    assert_eq!(
        ids(&model, 0),
        [
            "type:all",
            "type:static",
            "type:video",
            "type:we",
            "orient",
            "resolution",
            "folder",
            "hidden"
        ]
    );
    let second = ids(&model, 1);
    assert_eq!(second.len(), 9 + 13);
    assert_eq!(&second[..2], ["sort:date", "sort:recent"]);
    assert!(second[9..].iter().all(|id| id.starts_with("color")));
    assert_eq!(
        ids(&model, 2),
        [
            "theme",
            "tagcloud",
            "download",
            "playlists",
            "colour-studio",
            "widgets",
            "settings",
            "stash"
        ]
    );
}

#[test]
fn rings_follow_order() {
    let mut bar = Bar::all();
    bar.show.order = ["stash", "orient", "sort:pop", "type:we"].map(String::from).to_vec();
    bar.show.hidden_buttons = ["type:video", "favourites"].map(String::from).to_vec();
    let model = bar.dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let first = ids(&model, 0);
    assert_eq!(&first[..2], ["orient", "type:we"]);
    assert!(!first.contains(&String::from("type:video")));
    assert_eq!(ids(&model, 1)[0], "sort:pop");
    assert!(!ids(&model, 1).contains(&String::from("favourites")));
    assert_eq!(ids(&model, 2)[0], "stash");
}

#[test]
fn empty_ring_compacts() {
    let mut bar = Bar::all();
    bar.show.types.clear();
    bar.show.orient = false;
    bar.show.resolution = false;
    bar.show.folder = false;
    bar.show.hidden = None;
    let model = bar.dial(LighthouseEdge::Bottom, SCREENS[0], false);
    assert!(ids(&model, 0)[0].starts_with("sort:"));
    assert!((ring(&model).bands[0].r0 - DIAL.bands[0].r0).abs() < EPS);
}

#[test]
fn cells_stay_apart() {
    for edge in EDGES {
        for rtl in [false, true] {
            let bar = Bar { audio: true, ..Bar::all() };
            let model = bar.dial(edge, SCREENS[0], rtl);
            for (band_index, band) in ring(&model).bands.iter().enumerate() {
                let cells = members(&model, band_index);
                assert!(!cells.is_empty());
                for pair in cells.windows(2) {
                    assert!(pair[0].1.a1 <= pair[1].1.a0 + EPS, "{edge:?} {:?}", pair[0].0);
                }
                assert!(cells.iter().all(|(_, sector)| {
                    sector.a0 >= -band.half - EPS && sector.a1 <= band.half + EPS
                }));
            }
        }
    }
}

#[test]
fn overflow_moves_outward() {
    let bar = Bar { audio: true, ..Bar::all() };
    let model = bar.dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let layout = ring(&model);
    assert_eq!(layout.bands.len(), DIAL.bands.len() + 1);
    let last = DIAL.bands[DIAL.bands.len() - 1];
    let extra = layout.bands[DIAL.bands.len()];
    let step = last.r1 - DIAL.bands[DIAL.bands.len() - 2].r1;
    assert!((extra.r0 - last.r0 - step).abs() < EPS);
    assert!((extra.r1 - extra.r0 - (last.r1 - last.r0)).abs() < EPS);
    assert_eq!(ids(&model, DIAL.bands.len()), ["settings", "stash"]);
    assert_eq!(ids(&model, 2).len(), 8);
}

#[test]
fn few_cells_keep_size() {
    let mut bar = Bar::all();
    bar.show.colors = false;
    let model = bar.dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let band = ring(&model).bands[1];
    let cells = members(&model, 1);
    let span = cells.last().unwrap().1.a1 - cells[0].1.a0;
    let unit = 2.0 * band.half / band.capacity;
    assert!((span - cells.len() as f32 * unit).abs() < EPS);
    assert!((cells[0].1.a0 + span * 0.5).abs() < EPS);
}

#[test]
fn content_centres_inside() {
    for edge in EDGES {
        let model = Bar { audio: true, ..Bar::all() }.dial(edge, SCREENS[1], false);
        let layout = ring(&model);
        for (item, cell) in model.items.iter().zip(&layout.cells) {
            let Some(sector) = *cell else { continue };
            let centre = mid(layout, sector);
            assert!(layout.contains(sector, centre), "{edge:?} {}", item.label);
            let bounds = Rectangle::new(Point::new(item.x, item.y), Size::new(item.w, item.h));
            assert!(bounds.expand(EPS).contains(centre), "{edge:?} {}", item.label);
        }
    }
}

#[test]
fn reading_order_mirrors() {
    let first = |edge, rtl| {
        let model = Bar::all().dial(edge, SCREENS[0], rtl);
        let (_, sector) = members(&model, 0).into_iter().find(|(id, _)| id == "type:all").unwrap();
        mid(ring(&model), sector)
    };
    let hub = |edge| ring(&Bar::all().dial(edge, SCREENS[0], false)).hub;
    assert!(first(LighthouseEdge::Bottom, false).x < hub(LighthouseEdge::Bottom).x);
    assert!(first(LighthouseEdge::Bottom, true).x > hub(LighthouseEdge::Bottom).x);
    assert!(first(LighthouseEdge::Top, false).x < hub(LighthouseEdge::Top).x);
    assert!(first(LighthouseEdge::Top, true).x > hub(LighthouseEdge::Top).x);
    for edge in [LighthouseEdge::Left, LighthouseEdge::Right] {
        for rtl in [false, true] {
            assert!(first(edge, rtl).y < hub(edge).y, "{edge:?} {rtl}");
        }
    }
}

fn hit_bar<'a>(
    model: BarModel,
    pal: &'a crate::frontend::theme::Palette,
    cache: &'a iced::widget::canvas::Cache,
) -> FilterBar<'a> {
    filter_bar(model, BarVisualStyle::Wall, pal, cache)
}

#[test]
fn sector_hit_matches_straight() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = Bar { audio: true, ..Bar::all() };
    for edge in EDGES {
        for rtl in [false, true] {
            let flat = bar.straight(rtl);
            let dial = bar.dial(edge, SCREENS[0], rtl);
            let straight = hit_bar(flat.clone(), &pal, &cache);
            let ringed = hit_bar(dial.clone(), &pal, &cache);
            for (index, cell) in ring(&dial).cells.iter().enumerate() {
                let Some(sector) = *cell else { continue };
                let control = dial.items[index].edit_id();
                let centre = mid(ring(&dial), sector);
                let hit = ringed.hit(centre.x, centre.y).map(|hit| dial.items[hit].edit_id());
                assert_eq!(hit, Some(control.clone()), "{edge:?} {rtl}");
                let twin = &flat.items[index];
                let (x, y) = (twin.x + twin.w * 0.5, twin.y + twin.h * 0.5);
                let flat_hit = straight.hit(x, y).map(|hit| flat.items[hit].edit_id());
                assert_eq!(flat_hit, Some(control), "{edge:?} {rtl}");
            }
        }
    }
}

#[test]
fn hidden_rings_ignore_hits() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let model = Bar::all().dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let sector = ring(&model).cells.iter().flatten().next().copied().unwrap();
    let centre = mid(ring(&model), sector);
    let mut bar = hit_bar(model, &pal, &cache);
    bar.dial = Some(crate::frontend::ui::DialFace {
        dial: Dial::REST,
        reveal: 0.0,
        rank: 1,
        total: 1,
        folder: String::new(),
        flash: None,
    });
    assert_eq!(bar.hit(centre.x, centre.y), None);
    bar.dial.as_mut().unwrap().reveal = 1.0;
    assert!(bar.hit(centre.x, centre.y).is_some());
}

#[test]
fn footprint_stays_on_screen() {
    let bar = Bar { audio: true, tasks: vec![task()], theme: true, ..Bar::all() };
    for screen in SCREENS {
        for edge in EDGES {
            let mut model = bar.straight(false);
            let origin = ringify_bar(&mut model, &RingPlace { edge, screen, scale: 1.0 });
            let bounds = Rectangle::new(origin, Size::new(model.width, model.height));
            assert!(inside(bounds, screen), "{edge:?} {bounds:?}");
            for item in &model.items {
                let rect = Rectangle::new(
                    Point::new(origin.x + item.x, origin.y + item.y),
                    Size::new(item.w, item.h),
                );
                assert!(inside(rect, screen), "{edge:?} {} {rect:?}", item.label);
            }
        }
    }
}

#[test]
fn leftovers_sit_beyond_hub() {
    let bar = Bar { tasks: vec![task()], theme: true, ..Bar::all() };
    for screen in SCREENS {
        for edge in EDGES {
            let model = bar.dial(edge, screen, false);
            let layout = ring(&model);
            let block = layout.block.unwrap();
            assert!(clear_of_hub(layout, block), "{edge:?}");
            assert!(inside(block, screen));
            let straight: Vec<_> = model
                .items
                .iter()
                .zip(&layout.cells)
                .filter(|(_, cell)| cell.is_none())
                .map(|(item, _)| item)
                .collect();
            assert!(straight.iter().any(|item| item.notice.is_some()));
            for item in straight {
                let rect = Rectangle::new(Point::new(item.x, item.y), Size::new(item.w, item.h));
                assert!(block.expand(EPS).contains(rect.center()), "{edge:?} {}", item.label);
            }
            let (x, y) = model.swatch_at.unwrap();
            assert!(block.expand(EPS).contains(Point::new(x, y)));
        }
    }
}

#[test]
fn tips_stay_outside_hub() {
    for screen in SCREENS {
        for edge in EDGES {
            let model = Bar { audio: true, ..Bar::all() }.dial(edge, screen, false);
            let layout = ring(&model);
            for (item, cell) in model.items.iter().zip(&layout.cells) {
                let Some(sector) = *cell else { continue };
                if !item.nerd {
                    continue;
                }
                let size = Size::new(item.edit_title().len() as f32 * TIP.text, TIP.height);
                let rect = layout.tip_rect(sector, size, Size::new(screen[0], screen[1]));
                assert!(clear_of_hub(layout, rect), "{edge:?} {}", item.edit_title());
                assert!(inside(rect, screen));
            }
        }
    }
}

#[test]
fn menus_sit_beside_hub() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let options: Vec<String> = (0..20).map(|index| format!("/walls/folder{index}")).collect();
    for screen in SCREENS {
        for edge in EDGES {
            let bar = Bar { folders: options.clone(), menu: Some(MenuKind::Folders), ..Bar::all() };
            let model = bar.dial(edge, screen, false);
            let layout = ring(&model).clone();
            let mut menu = hit_bar(model, &pal, &cache);
            menu.menu_open = true;
            menu.folder_options = &options;
            let rect = menu.menu_rect().unwrap();
            assert!(inside(rect, screen), "{edge:?} {rect:?}");
            assert!(clear_of_hub(&layout, rect), "{edge:?} {rect:?}");
            assert_eq!(menu.active_menu(), Some(MenuKind::Folders));
        }
    }
}

#[test]
fn menus_clear_theme() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let options: Vec<String> = (0..20).map(|index| format!("/walls/folder{index}")).collect();
    let places = SCREENS.into_iter().flat_map(|screen| EDGES.map(|edge| (screen, edge)));
    for (screen, edge) in places {
        for (rtl, kind) in [false, true]
            .into_iter()
            .flat_map(|rtl| [MenuKind::Backends, MenuKind::Folders].map(|kind| (rtl, kind)))
        {
            let bar = Bar { folders: options.clone(), menu: Some(kind), theme: true, ..Bar::all() };
            let model = bar.dial(edge, screen, rtl);
            let layout = ring(&model).clone();
            let block = layout.block.unwrap();
            let mut menu = hit_bar(model, &pal, &cache);
            menu.menu_open = kind == MenuKind::Folders;
            menu.backend_menu_open = kind == MenuKind::Backends;
            menu.backend_options = vec![("iris", "theme-backend-iris"); BACKENDS];
            menu.folder_options = &options;
            let rect = menu.menu_rect().unwrap();
            let at = format!("{edge:?} {screen:?} {rtl} {kind:?} {rect:?} {block:?}");
            assert!(inside(rect, screen), "{at}");
            assert!(clear_of_hub(&layout, rect), "{at}");
            assert!(rect.intersection(&block).is_none(), "{at}");
        }
    }
}

#[test]
fn motion_settles() {
    for band in 0..=DIAL.bands.len() {
        assert_eq!(MOTION.progress(0.0, band, 1.0), 0.0);
        assert_eq!(MOTION.progress(1.0, band, 1.0), 1.0);
        assert_eq!(MOTION.progress(1.0, band, 0.0), 0.0);
    }
    assert!(MOTION.progress(0.5, 0, 1.0) > 1.0);
    let model = Bar::all().dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let pose = ring(&model).pose(1.0, &Dial::REST);
    assert!((pose.outer - ring(&model).outer()).abs() < EPS);
    assert_eq!(pose.rise, 0.0);
    let hub = Hub { rings: 0.0, sink: 1.0, ..Hub::REST };
    let closed = ring(&model).pose(1.0, &Dial { hub, ..Dial::REST });
    assert!((closed.outer - (DIAL.core + DIAL.rim_pad)).abs() < EPS);
    let layout = ring(&model);
    let sunk = layout.outer() + MOTION.rise_pad * layout.scale;
    assert!((closed.rise - sunk).abs() < EPS, "{}", closed.rise);
    assert!((layout.outer() - DIAL.reach() * layout.scale).abs() < EPS);
}

#[test]
fn ring_click_presses() {
    use iced::widget::canvas::Program;
    use iced::{Event, mouse};
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let click = |model: BarModel, at: Point| {
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(model.width, model.height));
        let bar = hit_bar(model, &pal, &cache);
        let mut state = BarState::default();
        let action = bar.update(&mut state, &press, bounds, mouse::Cursor::Available(at));
        action.and_then(|action| action.into_inner().0)
    };
    let dial = Bar::all().dial(LighthouseEdge::Bottom, SCREENS[0], false);
    let (index, sector) = ring(&dial)
        .cells
        .iter()
        .enumerate()
        .find_map(|(index, cell)| cell.map(|sector| (index, sector)))
        .unwrap();
    let centre = mid(ring(&dial), sector);
    let pressed = click(dial, centre);
    assert!(matches!(pressed, Some(BarIntent::Press(cell, _)) if cell == index));
    let flat = Bar::all().straight(false);
    let item = &flat.items[index];
    let at = Point::new(item.x + item.w * 0.5, item.y + item.h * 0.5);
    assert!(matches!(click(flat, at), Some(BarIntent::Activate(_))));
}
