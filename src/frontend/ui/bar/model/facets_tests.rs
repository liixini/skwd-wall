use super::super::super::BarVisualStyle;
use super::super::super::tests::filter_bar;
use super::super::builder::{build_bar, mirror_model};
use super::super::types::{BarAudio, BarFacets, BarInput, BarModel, BarShow};
use super::{FACETS, FacetsLayout, Group, Look, facet_axes};
use crate::contracts::daemon::{TaskCapabilities, TaskStatus};
use crate::domain::library::filter::{FacetCounts, Filters, ResolutionPreset};
use crate::frontend::ui::BarAction;

fn preset(label: &str, from: (i64, i64)) -> ResolutionPreset {
    ResolutionPreset {
        label: label.into(),
        orientation: String::from("wide"),
        from_width: from.0,
        from_height: from.1,
        to_width: None,
        to_height: None,
    }
}

fn show() -> BarShow {
    let mut show = BarShow::all();
    show.resolution_presets =
        vec![preset("4K", (3840, 2160)), preset("QHD", (2560, 1440)), preset("FHD", (1920, 1080))];
    show
}

fn counts() -> FacetCounts {
    FacetCounts {
        total: 224,
        kinds: vec![224, 191, 29, 4],
        shapes: vec![224, 0],
        sizes: vec![10, 109, 224],
        colours: vec![14, 20, 2, 2, 2, 6, 16, 48, 8, 3, 5, 5, 93],
        ..FacetCounts::default()
    }
}

struct Spec<'a> {
    filters: Filters,
    theme: Option<&'a crate::frontend::ui::ThemeBar>,
    tasks: &'a [&'a TaskStatus],
    max_width: f32,
    hidden: Vec<String>,
}

impl Default for Spec<'_> {
    fn default() -> Self {
        Self {
            filters: Filters::default(),
            theme: None,
            tasks: &[],
            max_width: 0.0,
            hidden: Vec::new(),
        }
    }
}

fn faceted(spec: &Spec<'_>) -> BarModel {
    let mut show = show();
    show.hidden_buttons.clone_from(&spec.hidden);
    let axes = facet_axes(&show, &[]);
    let counts = counts();
    let folders = ["*", "/walls/anime"].map(String::from);
    build_bar(BarInput {
        filters: &spec.filters,
        folders: &folders,
        show: &show,
        theme: spec.theme,
        tasks: spec.tasks,
        menu: None,
        audio: BarAudio::Playing,
        downloads: true,
        random_on: false,
        menu_up: false,
        scale: 1.0,
        max_width: spec.max_width,
        facets: Some(BarFacets { axes: &axes, counts: &counts, style: BarVisualStyle::Facets }),
    })
}

fn layout(model: &BarModel) -> &FacetsLayout {
    model.facets.as_ref().expect("facets")
}

fn labelled<'a>(model: &'a BarModel, label: &str) -> (usize, &'a super::super::types::BarItem) {
    model.items.iter().enumerate().find(|(_, item)| item.label == label).expect(label)
}

#[test]
fn groups_in_order() {
    let model = faceted(&Spec::default());
    let groups: Vec<Group> = layout(&model).cells.iter().flatten().map(|cell| cell.group).collect();
    let mut sorted = groups.clone();
    sorted.sort();
    assert_eq!(groups, sorted);
    let mut kinds = groups.clone();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            Group::Kind,
            Group::Shape,
            Group::Size,
            Group::Folder,
            Group::Sort,
            Group::Pick,
            Group::Colour,
            Group::Tools
        ]
    );
    let dividers = layout(&model).rules.iter().filter(|rule| rule.width < rule.height).count();
    assert_eq!(dividers, kinds.len() - 1);
}

#[test]
fn cells_fill_plate() {
    let model = faceted(&Spec::default());
    let plate = layout(&model).plate;
    assert_eq!(plate.height, FACETS.plate.height);
    for (item, cell) in model.items.iter().zip(&layout(&model).cells) {
        if cell.is_some() {
            assert_eq!((item.y, item.h), (plate.y, plate.height), "{}", item.label);
            assert!(item.x >= plate.x + FACETS.plate.pad - 0.01, "{}", item.label);
            assert!(item.x + item.w <= plate.x + plate.width - FACETS.plate.pad + 0.01);
        }
    }
}

#[test]
fn counts_label_cells() {
    let model = faceted(&Spec::default());
    let cells = &layout(&model).cells;
    for (label, count) in [("ALL", 224), ("PIC", 191), ("VID", 29), ("WE", 4), ("QHD", 109)] {
        let (index, _) = labelled(&model, label);
        assert_eq!(cells[index].as_ref().unwrap().count, Some(count), "{label}");
    }
    let (tall, item) = labelled(&model, crate::i18n::tr("filter-bar-orient-tall"));
    assert_eq!(cells[tall].as_ref().unwrap().count, Some(0));
    assert!(!item.enabled);
    let folder =
        model.items.iter().position(|item| matches!(item.action, Some(BarAction::FolderToggle)));
    assert_eq!(cells[folder.unwrap()].as_ref().unwrap().count, Some(224));
}

#[test]
fn active_shape_counts_total() {
    let filters = Filters { orient: String::from("landscape"), ..Filters::default() };
    let model = faceted(&Spec { filters, ..Spec::default() });
    let (wide, item) = labelled(&model, crate::i18n::tr("filter-bar-orient-wide"));
    assert!(item.active);
    assert!(matches!(&item.action, Some(BarAction::Orient(next)) if next.is_empty()));
    assert_eq!(layout(&model).cells[wide].as_ref().unwrap().count, Some(224));
}

#[test]
fn histogram_sqrt_scale() {
    let model = faceted(&Spec::default());
    let bars: Vec<Look> = layout(&model)
        .cells
        .iter()
        .flatten()
        .filter(|cell| cell.group == Group::Colour)
        .map(|cell| cell.look)
        .collect();
    assert_eq!(bars.len(), 13);
    assert_eq!(bars[12], Look::Bar { swatch: 12, fill: Some(1.0) });
    let Look::Bar { fill: Some(azure), .. } = bars[7] else { panic!("azure") };
    assert!((azure - (48.0f32 / 93.0).sqrt()).abs() < 1e-6);
    let baseline = layout(&model).rules.iter().find(|rule| rule.width > rule.height);
    let span = 13.0 * FACETS.bars.pitch;
    assert_eq!(baseline.map(|rule| rule.width), Some(span));
}

#[test]
fn keeps_every_button() {
    let folders = ["*", "/walls/anime"].map(String::from);
    let plain = build_bar(BarInput {
        filters: &Filters::default(),
        folders: &folders,
        show: &show(),
        theme: None,
        tasks: &[],
        menu: None,
        audio: BarAudio::Playing,
        downloads: true,
        random_on: false,
        menu_up: false,
        scale: 1.0,
        max_width: 0.0,
        facets: None,
    });
    let ids = |model: &BarModel| {
        let mut ids: Vec<String> =
            model.items.iter().filter_map(super::super::types::BarItem::edit_id).collect();
        ids.sort();
        ids.dedup();
        ids
    };
    assert_eq!(ids(&faceted(&Spec::default())), ids(&plain));
}

#[test]
fn hidden_buttons_drop() {
    let hidden = ["orient", "sort:date", "color:3", "audio-panel"].map(String::from).to_vec();
    let model = faceted(&Spec { hidden: hidden.clone(), ..Spec::default() });
    for item in &model.items {
        assert!(!item.edit_id().is_some_and(|id| hidden.contains(&id)), "{}", item.label);
    }
}

#[test]
fn narrow_wraps_rows() {
    let wide = faceted(&Spec::default());
    let narrow = faceted(&Spec { max_width: wide.width * 0.6, ..Spec::default() });
    let plate = layout(&narrow).plate;
    assert!(plate.height >= FACETS.plate.height * 2.0);
    assert!(narrow.width <= wide.width * 0.6);
    for (item, cell) in narrow.items.iter().zip(&layout(&narrow).cells) {
        if cell.is_some() {
            assert!(item.x + item.w <= plate.x + plate.width, "{}", item.label);
        }
    }
}

#[test]
fn tasks_under_plate() {
    let task = TaskStatus {
        capabilities: TaskCapabilities { pause: true, resume: false, stop: true },
        progress: 94,
        total: 224,
        ..TaskStatus::running("semantic-tags", "semantic-tags", "Tags")
    };
    let tasks = [&task];
    let model = faceted(&Spec { tasks: &tasks, ..Spec::default() });
    let plate = layout(&model).plate;
    let line: Vec<_> = model.items.iter().filter(|item| item.is_task()).collect();
    assert_eq!(line.len(), 3);
    let right = line.iter().map(|item| item.x + item.w).fold(0.0, f32::max);
    assert!((right - (plate.x + plate.width)).abs() < 0.01);
    for item in &line {
        let centre = item.y + item.h * 0.5;
        assert!((centre - plate.height - FACETS.task.below).abs() < 0.01, "{}", item.label);
    }
    assert!(model.height >= plate.height + FACETS.task.below);
}

#[test]
fn rtl_mirrors_plate() {
    let mut model = faceted(&Spec::default());
    let before = layout(&model).clone();
    let extent = model.width;
    let first = model.items[0].x;
    mirror_model(&mut model, true, extent, 1.0);
    let after = layout(&model);
    assert_eq!(after.plate.x, extent - before.plate.x - before.plate.width);
    let rule = (&before.rules[0], &after.rules[0]);
    assert_eq!(rule.1.x, extent - rule.0.x - rule.0.width);
    assert_eq!(model.items[0].x, extent - first - model.items[0].w);
}

#[test]
fn controls_named_once() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = filter_bar(faceted(&Spec::default()), BarVisualStyle::Facets, &pal, &cache);
    let mut names: Vec<String> = bar.controls().into_iter().map(|control| control.name).collect();
    let count = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count);
    assert!(names.iter().any(|name| name == "orient:portrait"));
}

#[test]
fn zero_cells_inert() {
    use iced::widget::canvas::Program;
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let model = faceted(&Spec::default());
    let (_, tall) = labelled(&model, crate::i18n::tr("filter-bar-orient-tall"));
    let at = iced::Point::new(tall.x + tall.w * 0.5, tall.y + tall.h * 0.5);
    let bar = filter_bar(model.clone(), BarVisualStyle::Facets, &pal, &cache);
    let bounds =
        iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(model.width, model.height));
    let press = iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
    let mut state = super::super::super::BarState::default();
    let action = bar.update(&mut state, &press, bounds, iced::mouse::Cursor::Available(at));
    let (message, _, _) = action.expect("captured").into_inner();
    assert!(message.is_none());
}

#[test]
fn reorder_keeps_cells() {
    use crate::frontend::animation::MotionProfile;
    let model = faceted(&Spec::default());
    let bar = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(model.width, model.height));
    let shapes: Vec<usize> = model
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| matches!(item.action, Some(BarAction::Orient(_))))
        .map(|(index, _)| index)
        .collect();
    let start = iced::Point::new(model.items[shapes[0]].x + 1.0, model.items[shapes[0]].y + 1.0);
    let profile = MotionProfile::default();
    let mut reorder = crate::frontend::ui::ReorderPreview::new(
        model.clone(),
        bar,
        shapes[0],
        start,
        false,
        1.0,
        profile,
    )
    .expect("reorder");
    let order = reorder.order();
    let mut unique = order.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), order.len());
    reorder.retarget(&model, bar);
    for _ in 0..240 {
        reorder.tick(1.0 / 60.0);
    }
    let drawn = reorder.edit_bar(BarVisualStyle::Facets, &[]);
    assert!(drawn.facets.is_some());
    for index in shapes {
        assert_eq!(drawn.items[index].x, model.items[index].x);
    }
}

#[test]
fn mirrored_hits_match() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let model = faceted(&Spec::default());
    let extent = model.width;
    let mut mirrored = model.clone();
    mirror_model(&mut mirrored, true, extent, 1.0);
    let ltr = filter_bar(model.clone(), BarVisualStyle::Facets, &pal, &cache);
    let rtl = filter_bar(mirrored, BarVisualStyle::Facets, &pal, &cache);
    for (index, item) in model.items.iter().enumerate().filter(|(_, item)| item.enabled) {
        let (x, y) = (item.x + item.w * 0.5, item.y + item.h * 0.5);
        assert_eq!(ltr.hit(x, y), Some(index), "{}", item.label);
        assert_eq!(rtl.hit(extent - x, y), Some(index), "{}", item.label);
    }
}

#[test]
fn theme_rows_below() {
    let theme =
        crate::frontend::ui::ThemeBar { backend: String::from("matugen"), ..Default::default() };
    let model = faceted(&Spec { theme: Some(&theme), ..Spec::default() });
    let layout = layout(&model);
    assert_eq!(layout.cells.len(), model.items.len());
    let bottom = layout.plate.y + layout.plate.height;
    let loose = model.items.iter().zip(&layout.cells).filter(|(_, cell)| cell.is_none());
    assert!(loose.clone().count() > 0);
    for (item, _) in loose {
        assert!(item.y >= bottom, "{}", item.label);
    }
}
