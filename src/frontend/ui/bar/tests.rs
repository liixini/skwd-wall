#![cfg(test)]

use super::dial::TIP_OUTLINE;
use super::plate::{Outline, outline_rect};
use super::{
    BarAction, BarAudio, BarInput, BarModel, BarShow, MenuKind, build_bar, edit_id, mirror_model,
    next_orient, next_resolution, orient_label, resolution_label,
};
use crate::domain::library::filter::{Filters, ResolutionPreset};
use iced::{Point, Rectangle, Size};

const MENU_MARGIN: f32 = 40.0;
const MENU_INSET: f32 = 4.0;
const BACKING_INSET: f32 = 14.0;
const FAINTEST_LIFT: u8 = 24;

fn input<'a>(filters: &'a Filters, show: &'a BarShow) -> BarInput<'a> {
    BarInput {
        filters,
        folders: &[],
        show,
        theme: None,
        tasks: &[],
        menu: None,
        audio: BarAudio::Hidden,
        downloads: false,
        random_on: false,
        menu_up: false,
        scale: 1.0,
        max_width: 0.0,
        facets: None,
    }
}

fn has_download(downloads_enabled: bool) -> bool {
    let filters = Filters::default();
    let model = build_bar(BarInput {
        audio: BarAudio::Playing,
        downloads: downloads_enabled,
        ..input(&filters, &BarShow::all())
    });
    model.items.iter().any(|item| matches!(item.action, Some(BarAction::Download)))
}

#[test]
fn download_hidden() {
    assert!(!has_download(false));
}

#[test]
fn analysis_progress_off_bar() {
    let filters = Filters::default();
    let model = build_bar(input(&filters, &BarShow::all()));
    assert!(!model.items.iter().any(|item| item.label.contains("estimating ETA")));
}

#[test]
fn task_notice_progress() {
    let mut task =
        crate::contracts::daemon::TaskStatus::running("semantic-index", "index", "Building index");
    task.progress = 270;
    task.total = 43_576;
    task.capabilities.pause = true;
    task.capabilities.stop = true;
    let tasks = [&task];
    let model =
        build_bar(BarInput { tasks: &tasks, ..input(&Filters::default(), &BarShow::all()) });
    let notice = model.items.iter().find(|item| item.notice.is_some()).expect("task notice");
    assert_eq!(notice.label, "Index · Running · 270/43576");
    let progress =
        notice.notice.as_ref().expect("notice metadata").progress.expect("known progress");
    assert!((progress - 270.0 / 43_576.0).abs() < f32::EPSILON);
    assert!(model.items.iter().any(|item| matches!(
        item.action,
        Some(BarAction::TaskControl { action: crate::contracts::daemon::TaskControl::Pause, .. })
    )));
    assert!(model.items.iter().any(|item| matches!(
        item.action,
        Some(BarAction::TaskControl { action: crate::contracts::daemon::TaskControl::Stop, .. })
    )));
}

#[test]
fn finished_task_no_progress() {
    let mut task =
        crate::contracts::daemon::TaskStatus::running("scan", "scan", "Scanning wallpapers");
    task.state = crate::contracts::daemon::TaskState::Completed;
    task.progress = 42;
    task.total = 42;
    let tasks = [&task];
    let model =
        build_bar(BarInput { tasks: &tasks, ..input(&Filters::default(), &BarShow::all()) });
    let notice = model.items.iter().find_map(|item| item.notice.as_ref()).expect("task notice");
    assert!(notice.progress.is_none());
}

#[test]
fn task_names_localised() {
    let cases = [
        ("recolour", "settings-library-recolour"),
        (wall_proto::scene_clip::TASK, "settings-library-live-previews"),
    ];
    for (id, key) in cases {
        let task = crate::contracts::daemon::TaskStatus::running(id, id, "raw");
        let model =
            build_bar(BarInput { tasks: &[&task], ..input(&Filters::default(), &BarShow::all()) });
        let item = model.items.iter().find(|item| item.notice.is_some()).expect("task notice");
        assert!(item.label.starts_with(crate::i18n::tr(key)), "{}", item.label);
    }
}

#[test]
fn failed_clips_counted() {
    let wire = serde_json::json!({
        "id": wall_proto::scene_clip::TASK, "kind": "scene-clips", "label": "raw",
        "state": "failed", "progress": 3, "total": 3, "ready": 2, "failed": 1
    });
    let task = crate::infrastructure::rpc_results::decode_task_status(&wire).unwrap();
    let model =
        build_bar(BarInput { tasks: &[&task], ..input(&Filters::default(), &BarShow::all()) });
    let item = model.items.iter().find(|item| item.notice.is_some()).expect("task notice");
    let failed = crate::i18n::tr_args!("status-task-failed", count => 1);
    assert!(item.label.contains(&failed), "{}", item.label);
}

#[test]
fn bar_wraps() {
    let filters = Filters::default();
    let wide = build_bar(BarInput {
        audio: BarAudio::Playing,
        downloads: true,
        ..input(&filters, &BarShow::all())
    });
    let narrow = build_bar(BarInput {
        audio: BarAudio::Playing,
        downloads: true,
        max_width: 300.0,
        ..input(&filters, &BarShow::all())
    });
    assert!(wide.width > 300.0);
    assert!(narrow.width <= 300.0 + 0.01);
    assert!(narrow.height > wide.height);
    assert!(narrow.items.iter().any(|item| item.y > 0.0));
}

#[test]
fn split_icon_label() {
    let (icon, name, arrow) = super::split_icon_label("\u{f024b} anime/seasonal \u{25be}");
    assert_eq!(icon, "\u{f024b}");
    assert_eq!(name, "anime/seasonal");
    assert_eq!(arrow, "\u{25be}");
    let (i2, n2, a2) = super::split_icon_label("\u{f024b} seasonal");
    assert_eq!((i2, n2, a2), ("\u{f024b}", "seasonal", ""));
    let (i3, n3, a3) = super::split_icon_label("solo");
    assert_eq!((i3, n3, a3), ("solo", "", ""));
    let (i4, n4, a4) = super::split_icon_label("\u{f024b} seasonal \u{25b4}");
    assert_eq!((i4, n4, a4), ("\u{f024b}", "seasonal", "\u{25b4}"));
}

#[test]
fn folder_menu_up() {
    let folders = ["", "*", "anime", "cars"].map(String::from);
    let make = |menu_up| {
        build_bar(BarInput {
            folders: &folders,
            menu: Some(MenuKind::Folders),
            max_width: 9999.0,
            menu_up,
            ..input(&Filters::default(), &BarShow::all())
        })
    };
    let down = make(false);
    let up = make(true);
    assert_eq!(down.height, up.height);
    let rows_bottom = down.items.iter().map(|item| item.y + item.h).fold(0.0f32, f32::max);
    let menu_h = down.height - rows_bottom;
    assert!(menu_h > 0.0);
    for (down_item, up_item) in down.items.iter().zip(&up.items) {
        assert!((up_item.y - down_item.y - menu_h).abs() < 0.01);
    }
    assert!(down.items.iter().any(|item| item.label.contains(super::DROP_ARROW)));
    assert!(up.items.iter().any(|item| item.label.contains(super::DROP_ARROW_UP)));
    assert!(up.menu_up && !down.menu_up);
}

#[test]
fn random_chip_state() {
    let on = build_bar(BarInput { random_on: true, ..input(&Filters::default(), &BarShow::all()) });
    let chip = on
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Random)))
        .expect("random chip on");
    assert!(chip.active);
    let mut show = BarShow::all();
    show.random = false;
    let hidden = bar_with(&show);
    assert!(!hidden.items.iter().any(|item| matches!(item.action, Some(BarAction::Random))));
    let off = bar_with(&BarShow::all());
    let chip = off
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Random)))
        .expect("random chip off");
    assert!(!chip.active);
}

#[test]
fn folder_depth_leaf() {
    assert_eq!(super::folder_depth("anime", &[]), 0);
    assert_eq!(super::folder_depth("anime/seasonal", &[]), 1);
    assert_eq!(super::folder_depth("anime/seasonal/2024", &[]), 2);
    assert_eq!(super::folder_leaf("anime/seasonal/2024"), "2024");
    assert_eq!(super::folder_leaf("anime"), "anime");
}

#[test]
fn folder_root_labels() {
    let roots = ["/first/photos", "/second/photos", "/first/photos/nested"].map(str::to_string);
    assert_eq!(super::folder_depth("/first/photos", &roots), 0);
    assert_eq!(super::folder_depth("/first/photos/nested", &roots), 0);
    assert_eq!(super::folder_depth("/first/photos/nested/deep", &roots), 1);
    assert_eq!(super::menu::folder_label("/first/photos", &roots), "first/photos");
    assert_eq!(super::menu::folder_label("/second/photos", &roots), "second/photos");
    assert_eq!(super::menu::folder_label("/first/photos/nested/deep", &roots), "deep");
    assert_eq!(
        super::menu::folder_short_label(
            "/first/photos/nested/deep",
            &["/second/photos/nested/deep".into(), "/first/photos/nested/deep".into()]
        ),
        "first/photos/nested/deep"
    );
}

#[test]
fn download_shown() {
    assert!(has_download(true));
}

fn bar() -> super::BarModel {
    build_bar(BarInput { audio: BarAudio::Playing, ..input(&Filters::default(), &BarShow::all()) })
}

fn bar_with(show: &BarShow) -> super::BarModel {
    build_bar(BarInput { audio: BarAudio::Playing, ..input(&Filters::default(), show) })
}

#[test]
fn edit_titles_explain_buttons() {
    let model = bar();
    let title = |id: &str| {
        model.items.iter().find(|item| item.edit_id().as_deref() == Some(id)).unwrap().edit_title()
    };
    assert_eq!(title(edit_id::TYPE_STATIC), crate::i18n::tr("settings-filter-type-images"));
    assert_eq!(title(edit_id::ORIENT), crate::i18n::tr("settings-filter-show-shape-label"));
    assert_eq!(title(edit_id::AUDIO_PANEL), crate::i18n::tr("audio-mixer-heading"));
    assert_eq!(
        title(edit_id::COLOR_CLEAR),
        crate::frontend::ui::swatch_title(edit_id::COLOR_CLEAR_INDEX)
    );
    assert!(model.items.iter().filter(|item| item.hideable()).all(|item| {
        let title = item.edit_title();
        !title.is_empty()
            && !title.chars().any(|character| ('\u{e000}'..='\u{f8ff}').contains(&character))
    }));
}

#[test]
fn vertical_bar_columns() {
    let mut model = bar();
    super::verticalize_bar(&mut model, 140.0, 1.0);
    assert!(model.height <= 140.0);
    assert!(model.items.windows(2).any(|pair| pair[1].x > pair[0].x));
    assert!(model.items.iter().all(|item| item.y + item.h <= model.height + 0.01));
}

#[test]
fn rail_holds_slant() {
    for rtl in [false, true] {
        let mut model = ltr_model(bar());
        if rtl {
            let extent = model.width;
            mirror_model(&mut model, true, extent, 1.0);
        }
        super::verticalize_bar(&mut model, 140.0, 1.0);
        for item in &model.items {
            assert!(item.x >= -0.01, "{rtl} left {}", item.x);
            assert!(item.x + item.w <= model.width + 0.01, "{rtl} right {}", item.x + item.w);
        }
    }
}

#[test]
fn type_chip_gating() {
    let all = bar_with(&BarShow::all());
    let count = |model: &super::BarModel, key: &str| {
        model
            .items
            .iter()
            .filter(
                |item| matches!(&item.action, Some(BarAction::SetType { next, .. }) if next == key),
            )
            .count()
    };
    assert_eq!(count(&all, "video"), 1);
    assert_eq!(count(&all, "we"), 1);
    assert_eq!(count(&all, "shader"), 0);

    let mut show = BarShow::all();
    show.types.retain(|kind| *kind != "video" && *kind != "we");
    let trimmed = bar_with(&show);
    assert_eq!(count(&trimmed, "video"), 0);
    assert_eq!(count(&trimmed, "we"), 0);
    assert_eq!(count(&trimmed, "static"), 1);
    assert_eq!(count(&trimmed, ""), 1);
}

#[test]
fn sort_gating() {
    let count = |model: &super::BarModel, mode: &str| {
        model
            .items
            .iter()
            .filter(|item| matches!(&item.action, Some(BarAction::Sort(sort)) if sort == mode))
            .count()
    };
    let all = bar_with(&BarShow::all());
    assert_eq!(count(&all, "date"), 1);
    assert_eq!(count(&all, "recent"), 1);
    assert_eq!(count(&all, "applied"), 0);

    let mut show = BarShow::all();
    show.sorts.retain(|mode| *mode != "date");
    let trimmed = bar_with(&show);
    assert_eq!(count(&trimmed, "date"), 0);
    assert_eq!(count(&trimmed, "color"), 1);
}

#[test]
fn no_wallpaper_count() {
    let counted =
        |label: &str| !label.is_empty() && label.chars().all(|ch| ch.is_ascii_digit() || ch == '/');
    assert!(!bar().items.iter().any(|item| counted(&item.label)));
}

#[test]
fn theme_mode_buttons() {
    let theme = super::ThemeBar {
        backend: String::from("skwd-iris"),
        mode: String::from("dark"),
        ..Default::default()
    };
    let model = theme_bar_model(&theme);
    let modes: Vec<_> = model
        .items
        .iter()
        .filter(|item| matches!(item.action, Some(BarAction::ThemeOpt("theme.mode", _))))
        .collect();
    assert_eq!(modes.len(), 3);
    assert_eq!(modes.iter().filter(|item| item.active).count(), 1);
    assert!(
        modes
            .iter()
            .find(|item| matches!(item.action, Some(BarAction::ThemeOpt(_, "dark"))))
            .is_some_and(|item| item.active)
    );
}

#[test]
fn item_contains_skew() {
    let item = super::BarItem {
        enabled: true,
        x: 100.0,
        y: 0.0,
        w: 50.0,
        h: 20.0,
        skew: 10.0,
        label: String::new(),
        nerd: false,
        text_size: 11.0,
        swatch: None,
        notice: None,
        active: false,
        action: None,
        z: 0,
    };
    assert!(!super::item_contains(&item, 109.0, 0.0));
    assert!(super::item_contains(&item, 111.0, 0.0));
    assert!(super::item_contains(&item, 149.0, 0.0));
    assert!(!super::item_contains(&item, 151.0, 0.0));
    assert!(super::item_contains(&item, 101.0, 20.0));
    assert!(!super::item_contains(&item, 141.0, 20.0));
    assert!(super::item_contains(&item, 139.0, 20.0));
    assert!(!super::item_contains(&item, 125.0, -0.1));
    assert!(!super::item_contains(&item, 125.0, 20.1));
}

#[test]
fn theme_sub_bar() {
    let theme = super::ThemeBar {
        backend: String::from("matugen"),
        scheme: String::from("scheme-content"),
        color_index: 2,
        ..Default::default()
    };
    let base = build_bar(BarInput {
        audio: BarAudio::Playing,
        max_width: 1600.0,
        ..input(&Filters::default(), &BarShow::all())
    });
    let with_theme = build_bar(BarInput {
        audio: BarAudio::Playing,
        max_width: 1600.0,
        theme: Some(&theme),
        ..input(&Filters::default(), &BarShow::all())
    });
    assert!(with_theme.height > base.height);
    assert!(with_theme.width > base.width);
    let primary_offset = (with_theme.width - base.width) * 0.5;
    for (closed, open) in base.items.iter().zip(&with_theme.items) {
        assert!((open.x - closed.x - primary_offset).abs() < 0.01);
        assert!((open.y - closed.y).abs() < 0.01);
    }
    let toggle = with_theme
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::ThemeBackendToggle)))
        .expect("backend chip");
    let first_row_bottom = with_theme
        .items
        .iter()
        .filter(|item| item.y == 0.0)
        .map(|item| item.h)
        .fold(0.0f32, f32::max);
    assert!(toggle.y >= first_row_bottom);
    let schemes: Vec<_> = with_theme
        .items
        .iter()
        .filter(|item| matches!(item.action, Some(BarAction::ThemeOpt("matugen.schemeType", _))))
        .collect();
    assert_eq!(schemes.len(), 9);
    assert_eq!(schemes.iter().filter(|item| item.active).count(), 1);
    let sources: Vec<_> = with_theme
        .items
        .iter()
        .filter(|item| matches!(item.action, Some(BarAction::ThemeOpt("matugen.colorIndex", _))))
        .collect();
    assert_eq!(sources.len(), 4);
    assert!(
        sources.iter().find(|item| item.active).is_some_and(|item| item.label == "3"),
        "index 2 = chip 3"
    );
    assert!(with_theme.swatch_at.is_some());
    for item in &with_theme.items {
        assert!(item.x + item.w <= 1600.0 + 0.01);
    }
    let off = super::ThemeBar { backend: String::from("off"), ..Default::default() };
    let plain = theme_bar_model(&off);
    assert!(!plain.items.iter().any(|item| matches!(item.action, Some(BarAction::ThemeOpt(_, _)))));

    let iris = super::ThemeBar {
        backend: String::from("skwd-iris"),
        style: String::from("pastel"),
        iris_scheme: String::from("tonal-spot"),
        ..Default::default()
    };
    let iris_bar = theme_bar_model(&iris);
    let opt_count = |bar: &super::BarModel, key: &str| {
        bar.items
            .iter()
            .filter(|item| matches!(item.action, Some(BarAction::ThemeOpt(k, _)) if k == key))
            .count()
    };
    assert_eq!(opt_count(&iris_bar, "theme.style"), 4);
    assert_eq!(opt_count(&iris_bar, "theme.scheme"), 9);
    assert_eq!(
        iris_bar
            .items
            .iter()
            .filter(|item| {
                matches!(item.action, Some(BarAction::ThemeOpt("theme.style", _)) if item.active)
            })
            .count(),
        1
    );

    let wallust = super::ThemeBar { backend: String::from("skwd-wallust"), ..Default::default() };
    let wallust_bar = theme_bar_model(&wallust);
    assert_eq!(opt_count(&wallust_bar, "theme.style"), 4);
    assert_eq!(opt_count(&wallust_bar, "theme.scheme"), 0);
}

fn theme_bar_model(theme: &super::ThemeBar) -> super::BarModel {
    build_bar(BarInput {
        audio: BarAudio::Playing,
        max_width: 1600.0,
        theme: Some(theme),
        ..input(&Filters::default(), &BarShow::all())
    })
}

#[test]
fn backend_option_chips() {
    let opts = |model: &super::BarModel, key: &str| {
        model
            .items
            .iter()
            .filter(|item| matches!(item.action, Some(BarAction::ThemeOpt(k, _)) if k == key))
            .count()
    };
    let actives = |model: &super::BarModel, key: &str| {
        model
            .items
            .iter()
            .filter(|item| {
                item.active && matches!(item.action, Some(BarAction::ThemeOpt(k, _)) if k == key)
            })
            .count()
    };
    let wallust = theme_bar_model(&super::ThemeBar {
        backend: String::from("wallust"),
        wallust_palette: String::from("softdark"),
        wallust_colorspace: String::from("lab"),
        ..Default::default()
    });
    assert_eq!(opts(&wallust, "theme.wallustPalette"), 6);
    assert_eq!(opts(&wallust, "theme.wallustColorspace"), 4);
    assert_eq!(actives(&wallust, "theme.wallustPalette"), 1);
    let pywal = theme_bar_model(&super::ThemeBar {
        backend: String::from("pywal"),
        pywal_saturate: String::new(),
        ..Default::default()
    });
    assert_eq!(opts(&pywal, "theme.pywalSaturate"), 5);
    assert_eq!(actives(&pywal, "theme.pywalSaturate"), 1);
    let noctalia = theme_bar_model(&super::ThemeBar {
        backend: String::from("noctalia"),
        noctalia_scheme: String::from("vibrant"),
        noctalia_pure_black: true,
        ..Default::default()
    });
    assert_eq!(opts(&noctalia, "theme.noctaliaScheme"), 10);
    assert_eq!(actives(&noctalia, "theme.noctaliaScheme"), 1);
    assert_eq!(actives(&noctalia, "theme.noctaliaPureBlack"), 1);
    let dms = theme_bar_model(&super::ThemeBar {
        backend: String::from("dms"),
        scheme: String::from("scheme-tonal-spot"),
        ..Default::default()
    });
    assert_eq!(opts(&dms, "matugen.schemeType"), 8);
    assert_eq!(opts(&dms, "matugen.colorIndex"), 4);
}

#[test]
fn backend_menu_detected() {
    let all = crate::frontend::ui::backend_menu_options(None, "matugen");
    assert_eq!(all.len(), super::THEME_BACKENDS.len());
    let detected = vec![String::from("matugen"), String::from("noctalia")];
    let opts = crate::frontend::ui::backend_menu_options(Some(&detected), "matugen");
    let keys: Vec<&str> = opts.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["native", "static", "matugen", "noctalia", "off"]);
    let stranded = crate::frontend::ui::backend_menu_options(Some(&detected), "wallust");
    assert!(stranded.iter().any(|(key, _)| *key == "wallust"), "stranded backend stays");
}

#[test]
fn touchpad_audio_accumulates() {
    use iced::widget::canvas::Program;
    use iced::{Event, Point, Rectangle, Size, mouse};
    let _wheel = crate::frontend::components::wheel_test_guard();
    let model = build_bar(BarInput {
        audio: BarAudio::Playing,
        ..input(&Filters::default(), &BarShow::all())
    });
    let audio = model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Audio)))
        .expect("audio chip");
    let cursor =
        mouse::Cursor::Available(Point::new(audio.x + audio.w / 2.0, audio.y + audio.h / 2.0));
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(model.width, model.height));
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = super::FilterBar {
        model,
        hover: None,
        menu_open: false,
        backend_menu_open: false,
        backend: String::new(),
        backend_options: Vec::new(),
        menu_hover: None,
        folder_options: &[],
        folder_hidden: &[],
        folder_roots: &[],
        selected_folder: "",
        menu_scroll: 0.0,
        theme_swatch: &[],
        pal: &pal,
        cache: &cache,
        scale: 1.0,
        fade: 1.0,
        visual_style: super::BarVisualStyle::Slices,
        dial: None,
    };
    let pixels = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
        })
    };
    let mut state = super::BarState::default();
    let mut published = 0;
    for _ in 0..39 {
        let act = bar.update(&mut state, &pixels(1.0), bounds, cursor).expect("captured");
        let (msg, _, status) = act.into_inner();
        assert!(matches!(status, iced::event::Status::Captured));
        if msg.is_some() {
            published += 1;
        }
    }
    assert_eq!(published, 0, "39px under one line");
    let act = bar.update(&mut state, &pixels(2.0), bounds, cursor).expect("captured");
    let (msg, _, _) = act.into_inner();
    assert!(matches!(msg, Some(super::BarIntent::StepVolume(5))));
    state = super::BarState::default();
    let act = bar.update(&mut state, &pixels(-120.0), bounds, cursor).expect("captured");
    let (msg, _, _) = act.into_inner();
    assert!(matches!(msg, Some(super::BarIntent::StepVolume(-15))));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let mut fresh = super::BarState::default();
    let act = bar.update(&mut fresh, &wheel, bounds, cursor).expect("captured");
    let (msg, _, _) = act.into_inner();
    assert!(matches!(msg, Some(super::BarIntent::StepVolume(5))));
}

#[test]
fn menu_index_upward() {
    let folders: Vec<String> = (0..16).map(|i| format!("folder{i}")).collect();
    let model = build_bar(BarInput {
        folders: &folders,
        menu: Some(MenuKind::Folders),
        max_width: 9999.0,
        menu_up: true,
        ..input(&Filters::default(), &BarShow::all())
    });
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let mut bar = super::FilterBar {
        model,
        hover: None,
        menu_open: true,
        backend_menu_open: false,
        backend: String::new(),
        backend_options: Vec::new(),
        menu_hover: None,
        folder_options: &folders,
        folder_hidden: &[],
        folder_roots: &[],
        selected_folder: "*",
        menu_scroll: 0.0,
        theme_swatch: &[],
        pal: &pal,
        cache: &cache,
        scale: 1.0,
        fade: 1.0,
        visual_style: super::BarVisualStyle::Slices,
        dial: None,
    };
    let rect = bar.menu_rect().expect("menu open");
    assert!(rect.y.abs() < 0.01);
    let below = rect.y + rect.height + 20.0;
    assert!(bar.menu_index_at(rect.x + 5.0, below).is_none());
    assert!(bar.menu_index_at(rect.x + 5.0, rect.y + rect.height * 0.5).is_some());
    let roots = ["/first/photos", "/second/photos"].map(str::to_string);
    bar.folder_options = &roots;
    bar.folder_roots = &roots;
    let label = super::menu::folder_label(&roots[0], &roots);
    let needed = super::super::misc::text_width(&label, 10.0, false);
    assert!(bar.menu_rect().unwrap().width > needed);
}

struct MenuShot {
    pixels: Vec<u8>,
    width: usize,
    panel: Rectangle,
    row: f32,
}

impl MenuShot {
    fn take(
        style: super::BarVisualStyle,
        folders: &[String],
        selected: &str,
        hover: Option<usize>,
    ) -> Self {
        let model = build_bar(BarInput {
            folders,
            menu: Some(MenuKind::Folders),
            max_width: 9999.0,
            ..input(&Filters::default(), &BarShow::all())
        });
        let screen = Size::new(model.width.ceil(), (model.height + MENU_MARGIN).ceil());
        let pal = crate::frontend::theme::Palette::default();
        let cache = iced::widget::canvas::Cache::new();
        let mut bar = filter_bar(model, style, &pal, &cache);
        bar.menu_open = true;
        bar.menu_hover = hover;
        bar.folder_options = folders;
        bar.selected_folder = selected;
        bar.menu_scroll = bar.menu_row_h() * 0.5;
        let pixels = crate::frontend::headless::render(
            screen,
            crate::frontend::ui::UI_FONT,
            (1, iced::mouse::Cursor::Unavailable),
            iced::Color::BLACK,
            || iced::widget::canvas(&bar).width(screen.width).height(screen.height).into(),
        );
        let panel = bar.menu_rect().expect("menu open");
        Self { pixels, width: screen.width as usize, panel, row: bar.menu_row_h() }
    }

    fn backing(&self, row: usize) -> &[u8] {
        let top = self.panel.y + MENU_INSET + row as f32 * self.row - self.row * 0.5;
        let y = (top + self.row * 0.5).max(self.panel.y + MENU_INSET);
        let x = self.panel.x + self.panel.width - BACKING_INSET;
        let at = (y as usize * self.width + x as usize) * 4;
        &self.pixels[at..at + 4]
    }

    fn unbacked(&self, other: &Self) -> usize {
        self.pixels
            .chunks(4)
            .zip(other.pixels.chunks(4))
            .filter(|(before, after)| before != after && before[..3] == [0; 3])
            .count()
    }

    fn spilled(&self, other: &Self) -> usize {
        self.pixels
            .chunks(4)
            .zip(other.pixels.chunks(4))
            .enumerate()
            .filter(|(idx, (before, after))| {
                let at = Point::new((idx % self.width) as f32, (idx / self.width) as f32);
                before != after && !self.panel.contains(Point::new(at.x + 0.5, at.y + 0.5))
            })
            .count()
    }
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn menu_highlights_show() {
    let _held = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let folders: Vec<String> = (0..16).map(|idx| format!("folder{idx}")).collect();
    for style in [super::BarVisualStyle::Slices, super::BarVisualStyle::Hex] {
        let plain = MenuShot::take(style, &folders, "", None);
        for (name, row, selected, hover) in [
            ("selected", 2, folders[2].as_str(), None),
            ("hovered", 3, "", Some(3)),
            ("partial row", 0, folders[0].as_str(), None),
        ] {
            let marked = MenuShot::take(style, &folders, selected, hover);
            let lift = plain.backing(row).iter().zip(marked.backing(row));
            let lift = lift.map(|(before, after)| before.abs_diff(*after)).max();
            assert!(lift > Some(FAINTEST_LIFT), "{style:?} {name} hidden: {lift:?}");
            assert_eq!(plain.spilled(&marked), 0, "{style:?} {name} spills");
            assert_eq!(plain.unbacked(&marked), 0, "{style:?} {name} unbacked");
        }
    }
}

#[test]
fn audio_residue_resets() {
    use iced::widget::canvas::Program;
    use iced::{Event, Point, Rectangle, Size, mouse};
    let _wheel = crate::frontend::components::wheel_test_guard();
    let model = build_bar(BarInput {
        audio: BarAudio::Playing,
        ..input(&Filters::default(), &BarShow::all())
    });
    let center = |want: BarAction| {
        let chip = model
            .items
            .iter()
            .find(|item| {
                item.action
                    .as_ref()
                    .is_some_and(|act| std::mem::discriminant(act) == std::mem::discriminant(&want))
            })
            .expect("chip present");
        Point::new(chip.x + chip.w / 2.0, chip.y + chip.h / 2.0)
    };
    let audio = mouse::Cursor::Available(center(BarAction::Audio));
    let settings = mouse::Cursor::Available(center(BarAction::Settings));
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(model.width, model.height));
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = super::FilterBar {
        model,
        hover: None,
        menu_open: false,
        backend_menu_open: false,
        backend: String::new(),
        backend_options: Vec::new(),
        menu_hover: None,
        folder_options: &[],
        folder_hidden: &[],
        folder_roots: &[],
        selected_folder: "",
        menu_scroll: 0.0,
        theme_swatch: &[],
        pal: &pal,
        cache: &cache,
        scale: 1.0,
        fade: 1.0,
        visual_style: super::BarVisualStyle::Slices,
        dial: None,
    };
    let px = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
        })
    };
    let mut state = super::BarState::default();
    for _ in 0..39 {
        let _ = bar.update(&mut state, &px(1.0), bounds, audio);
    }
    let _ = bar.update(&mut state, &px(1.0), bounds, settings);
    let (msg, _, _) =
        bar.update(&mut state, &px(1.0), bounds, audio).expect("captured").into_inner();
    assert!(msg.is_none());
}

#[test]
fn theme_backends_canonical() {
    let ui: Vec<&str> = super::THEME_BACKENDS.iter().map(|(id, _)| *id).collect();
    let mut canonical: Vec<&str> = wall_proto::THEME_BACKENDS.to_vec();
    let mut shown = ui.clone();
    canonical.sort_unstable();
    shown.sort_unstable();
    assert_eq!(shown, canonical);
    assert!(super::THEME_BACKENDS.iter().all(|(_, label)| !label.is_empty()));
}

#[test]
fn control_colour_pairs() {
    use iced::Color;

    let palette = crate::frontend::theme::Palette {
        primary: Color::from_rgb8(1, 2, 3),
        primary_text: Color::from_rgb8(4, 5, 6),
        surface_text: Color::from_rgb8(7, 8, 9),
        surface_variant: Color::from_rgb8(10, 11, 12),
        surface_container: Color::from_rgb8(13, 14, 15),
        outline: Color::from_rgb8(16, 17, 18),
        hover: Color::from_rgb8(19, 20, 21),
        hover_text: Color::from_rgb8(22, 23, 24),
        ..crate::frontend::theme::Palette::default()
    };

    assert_eq!(super::view::control_text(&palette, true, false), palette.primary_text);
    assert_eq!(super::view::control_text(&palette, false, false), palette.surface_text);
    assert_eq!(super::view::control_background(&palette, true, false), palette.primary);
    assert_eq!(super::view::control_text(&palette, false, true), palette.hover_text);
    let resting = super::view::control_background(&palette, false, false);
    let hovered = super::view::control_background(&palette, false, true);
    let border = super::view::control_border(&palette, false, false);
    assert_eq!(
        (resting.r, resting.g, resting.b),
        (palette.surface_container.r, palette.surface_container.g, palette.surface_container.b,)
    );
    assert_eq!(
        (hovered.r, hovered.g, hovered.b),
        (palette.hover.r, palette.hover.g, palette.hover.b,)
    );
    assert_eq!(
        (border.r, border.g, border.b),
        (palette.outline.r, palette.outline.g, palette.outline.b)
    );
}

#[test]
fn orient_cycles_all_wide_tall() {
    assert_eq!(next_orient(""), "landscape");
    assert_eq!(next_orient("landscape"), "portrait");
    assert_eq!(next_orient("portrait"), "");
    assert_eq!(next_orient("bogus"), "landscape");
    assert_eq!(orient_label(""), "SHAPE");
    assert_eq!(orient_label("landscape"), "WIDE");
    assert_eq!(orient_label("portrait"), "TALL");
}

#[test]
fn visual_style_keys() {
    assert_eq!(super::BarVisualStyle::from_key("slices"), super::BarVisualStyle::Slices);
    assert_eq!(super::BarVisualStyle::from_key("hex"), super::BarVisualStyle::Hex);
    assert_eq!(super::BarVisualStyle::from_key("wall"), super::BarVisualStyle::Wall);
    assert_eq!(super::BarVisualStyle::from_key("sandy"), super::BarVisualStyle::Slices);
    assert_eq!(super::BarVisualStyle::from_key("unknown"), super::BarVisualStyle::Slices);
}

#[test]
fn resolution_chip_cycle() {
    let presets = vec![
        ResolutionPreset {
            label: "FHD".into(),
            orientation: "wide".into(),
            from_width: 1920,
            from_height: 1080,
            to_width: Some(2559),
            to_height: Some(1439),
        },
        ResolutionPreset {
            label: "4K".into(),
            orientation: "wide".into(),
            from_width: 3840,
            from_height: 2160,
            to_width: None,
            to_height: None,
        },
        ResolutionPreset {
            label: "FHD TALL".into(),
            orientation: "tall".into(),
            from_width: 1080,
            from_height: 1920,
            to_width: Some(1439),
            to_height: Some(2559),
        },
    ];
    assert_eq!(next_resolution("", &presets, ""), "wide:1920x1080..2559x1439");
    assert_eq!(
        next_resolution("wide:1920x1080..2559x1439", &presets, "landscape"),
        "wide:3840x2160.."
    );
    assert_eq!(next_resolution("wide:3840x2160..", &presets, "landscape"), "");
    assert_eq!(next_resolution("", &presets, "portrait"), "tall:1080x1920..1439x2559");
    assert_eq!(next_resolution("tall:1080x1920..1439x2559", &presets, "portrait"), "");
    assert_eq!(resolution_label("", &presets), "SIZE");
    assert_eq!(resolution_label("wide:3840x2160..", &presets), "4K");

    let mut show = BarShow::all();
    show.resolution_presets = presets;
    let model = bar_with(&show);
    let chip = model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::Resolution(_))))
        .expect("resolution chip");
    assert_eq!(chip.label, "SIZE");
    assert!(matches!(
        chip.action,
        Some(BarAction::Resolution(ref value)) if value == "wide:1920x1080..2559x1439"
    ));
}

#[test]
fn dropdown_chip_glyph_budget() {
    use crate::frontend::ui::theme_bar::ThemeBar as Bar;

    let scale = 1.0;
    let glyph = super::super::misc::glyph_width(10.0 * scale);
    let folders = ["", "*", "anime"].map(String::from);
    let filters = Filters { folder: String::from("anime"), ..Default::default() };
    let model = build_bar(BarInput {
        folders: &folders,
        scale,
        max_width: 9999.0,
        theme: Some(&Bar::default()),
        ..input(&filters, &BarShow::all())
    });
    let expected = |current: &str| {
        super::super::misc::text_width(current, 10.0 * scale, false) + 2.0 * glyph + 44.0 * scale
    };
    let folder = model
        .items
        .iter()
        .find(|item| item.label.contains("ANIME") && item.nerd)
        .expect("folder dropdown");
    assert!((folder.w - expected("ANIME")).abs() < 0.01);
    let backend = model
        .items
        .iter()
        .find(|item| item.label.starts_with('\u{f03d8}'))
        .expect("backend dropdown");
    assert!(backend.w >= super::super::misc::text_width("skwd", 10.0, false) + 2.0 * glyph);
    let (icon, name, arrow) = super::split_icon_label(&folder.label);
    assert_eq!((icon, name, arrow), ("\u{f024b}", "ANIME", super::DROP_ARROW));
    assert!((folder.w - super::super::misc::text_width(name, 10.0, false) - 44.0) / glyph == 2.0);
}

#[test]
fn skewed_bar_canvas_contains_every_item_tip() {
    for scale in [0.5, 1.0, 1.65, 2.0] {
        for max_width in [0.0, 320.0 * scale, 1600.0 * scale] {
            let model = build_bar(BarInput {
                audio: BarAudio::Playing,
                scale,
                downloads: true,
                max_width,
                ..input(&Filters::default(), &BarShow::all())
            });
            for item in &model.items {
                assert!(
                    item.x + item.w <= model.width + 0.01,
                    "item {} ends at {}, outside {} at scale {scale}, max width {max_width}",
                    item.label,
                    item.x + item.w,
                    model.width
                );
            }
            if max_width == 0.0 {
                let last = model.items.last().unwrap();
                assert!(last.skew > 0.0);
                assert!((model.width - last.x - last.w).abs() < 0.01);
            }
        }
    }
}

fn slat(x: f32, w: f32, skew: f32, z: i32) -> super::BarItem {
    super::BarItem {
        enabled: true,
        x,
        y: 0.0,
        w,
        h: 24.0,
        skew,
        label: String::new(),
        nerd: false,
        text_size: 10.0,
        swatch: None,
        notice: None,
        active: false,
        action: Some(BarAction::Favs),
        z,
    }
}

fn two_slats() -> BarModel {
    BarModel {
        items: vec![slat(0.0, 60.0, 10.0, 1), slat(50.0, 40.0, 10.0, 1)],
        width: 90.0,
        height: 24.0,
        menu_up: false,
        menu_visible_rows: 0,
        menu_slot: None,
        swatch_at: Some((20.0, 30.0)),
        rtl: false,
        ring: None,
        facets: None,
    }
}

#[test]
fn orders_individual_buttons() {
    let mut show = BarShow::all();
    show.order =
        ["stash", "sort:date", "color:clear", "type:we", "settings"].map(String::from).to_vec();
    let model = bar_with(&show);
    let ids: Vec<_> = model.items.iter().filter_map(super::BarItem::edit_id).collect();
    assert_eq!(&ids[..5], show.order);
    assert_eq!(ids.iter().filter(|id| *id == "type:we").count(), 1);
}

#[test]
fn studio_buttons_customize() {
    let mut show = BarShow::all();
    show.order = [edit_id::WIDGETS, edit_id::COLOUR_STUDIO].map(String::from).to_vec();
    let model = bar_with(&show);
    let ids: Vec<_> = model.items.iter().filter_map(super::BarItem::edit_id).collect();
    assert_eq!(&ids[..2], show.order);
    for (id, key) in
        [(edit_id::COLOUR_STUDIO, "keybind-colour-studio"), (edit_id::WIDGETS, "keybind-widgets")]
    {
        let item = model.items.iter().find(|item| item.edit_id().as_deref() == Some(id)).unwrap();
        assert!(item.hideable());
        assert_eq!(item.edit_title(), crate::i18n::tr(key));
    }

    show.hidden_buttons = vec![edit_id::WIDGETS.to_owned()];
    let hidden = bar_with(&show);
    assert!(!hidden.items.iter().any(|item| item.edit_id().as_deref() == Some(edit_id::WIDGETS)));
    assert!(
        hidden.items.iter().any(|item| item.edit_id().as_deref() == Some(edit_id::COLOUR_STUDIO))
    );
}

#[test]
fn hides_individual_buttons() {
    let mut show = BarShow::all();
    show.hidden_buttons = ["type:all", "sort:date", "color:3", "audio-panel", "settings", "stash"]
        .map(String::from)
        .to_vec();
    let model = bar_with(&show);
    let ids: Vec<_> = model.items.iter().filter_map(super::BarItem::edit_id).collect();
    for hidden in ["type:all", "sort:date", "color:3", "audio-panel"] {
        assert!(!ids.iter().any(|id| id == hidden));
    }
    for kept in ["type:static", "color:2", "color:4", "audio", "settings", "stash"] {
        assert!(ids.iter().any(|id| id == kept));
    }
    assert!(model.items.iter().all(|item| item.x + item.w <= model.width + 0.01));
}

#[test]
fn type_id_survives_selection() {
    let filters = Filters { kind: String::from("video"), ..Filters::default() };
    let model = build_bar(input(&filters, &BarShow::all()));
    let selected = model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::SetType { key: "video", .. })))
        .unwrap();
    assert_eq!(selected.edit_id().as_deref(), Some("type:video"));
}

#[test]
fn tasks_follow_ordered_buttons() {
    let mut show = BarShow::all();
    show.order = vec![String::from("stash"), String::from("settings")];
    let task = crate::contracts::daemon::TaskStatus::running("scan", "scan", "Scanning");
    let model = build_bar(BarInput {
        max_width: 180.0,
        tasks: &[&task],
        ..input(&Filters::default(), &show)
    });
    let ids: Vec<_> = model.items.iter().filter_map(super::BarItem::edit_id).collect();
    assert_eq!(&ids[..2], show.order);
    assert!(model.items.last().unwrap().notice.is_some());
    assert!(model.height > 24.0);
    assert!(model.items.iter().all(|item| item.x + item.w <= model.width + 0.01));
}

fn ltr_model(mut model: BarModel) -> BarModel {
    if model.rtl {
        let extent = model.width;
        mirror_model(&mut model, true, extent, 1.0);
        model.rtl = false;
    }
    model
}

pub(super) fn filter_bar<'a>(
    model: BarModel,
    style: super::BarVisualStyle,
    pal: &'a crate::frontend::theme::Palette,
    cache: &'a iced::widget::canvas::Cache,
) -> super::FilterBar<'a> {
    super::FilterBar {
        model,
        hover: None,
        menu_open: false,
        backend_menu_open: false,
        backend: String::new(),
        backend_options: Vec::new(),
        menu_hover: None,
        folder_options: &[],
        folder_hidden: &[],
        folder_roots: &[],
        selected_folder: "",
        menu_scroll: 0.0,
        theme_swatch: &[],
        pal,
        cache,
        scale: 1.0,
        fade: 1.0,
        visual_style: style,
        dial: None,
    }
}

#[test]
fn mirror_model_ltr_is_identity() {
    let mut model = two_slats();
    mirror_model(&mut model, false, 90.0, 1.0);
    assert!(!model.rtl);
    assert_eq!(model.items[0].x, 0.0);
    assert_eq!(model.items[1].x, 50.0);
    assert_eq!(model.items[0].skew, 10.0);
    assert_eq!(model.swatch_at, Some((20.0, 30.0)));
}

#[test]
fn mirror_model_reverses_geometry() {
    let mut model = two_slats();
    mirror_model(&mut model, true, 90.0, 1.0);
    assert!(model.rtl);
    let first = &model.items[0];
    let second = &model.items[1];
    assert!((first.x + first.w - 90.0).abs() < 0.01, "first item hugs the right edge");
    assert!((second.x).abs() < 0.01, "last item hugs the left edge");
    assert!(second.x + second.w < first.x + first.w, "reading order runs right to left");
    assert_eq!(first.skew, -10.0);
    assert_eq!(second.skew, -10.0);
    assert_eq!(model.swatch_at, Some((90.0 - 20.0 - 84.0, 30.0)));
}

#[test]
fn mirrored_slat_contains_mirrored_points() {
    let ltr = slat(100.0, 50.0, 10.0, 0);
    let mut rtl = ltr.clone();
    rtl.x = 300.0 - rtl.x - rtl.w;
    rtl.skew = -rtl.skew;
    for (x, y) in
        [(109.0, 0.0), (111.0, 0.0), (149.0, 0.0), (151.0, 0.0), (101.0, 24.0), (141.0, 24.0)]
    {
        assert_eq!(super::item_contains(&ltr, x, y), super::item_contains(&rtl, 300.0 - x, y));
    }
    assert!(super::item_contains(&rtl, 151.0, 0.0));
    assert!(!super::item_contains(&rtl, 191.0, 0.0));
    assert!(super::item_contains(&rtl, 199.0, 24.0));
    assert!(!super::item_contains(&rtl, 159.0, 24.0));
}

#[test]
fn mirrored_hit_returns_same_item() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    for style in
        [super::BarVisualStyle::Slices, super::BarVisualStyle::Hex, super::BarVisualStyle::Wall]
    {
        let ltr = filter_bar(two_slats(), style, &pal, &cache);
        let mut mirrored = two_slats();
        mirror_model(&mut mirrored, true, 90.0, 1.0);
        let rtl = filter_bar(mirrored, style, &pal, &cache);
        for x in [5.0, 15.0, 30.0, 45.0, 52.0, 58.0, 70.0, 85.0] {
            for y in [1.0, 12.0, 23.0] {
                assert_eq!(ltr.hit(x, y), rtl.hit(90.0 - x, y), "{style:?} at {x},{y}");
            }
        }
    }
}

#[test]
fn mirrored_slat_corners() {
    let corners = super::view::slat_corners(10.0, 0.0, 50.0, 24.0, 10.0);
    assert_eq!(corners[0], iced::Point::new(10.0, 0.0));
    assert_eq!(corners[1], iced::Point::new(50.0, 0.0));
    assert_eq!(corners[2], iced::Point::new(60.0, 24.0));
    assert_eq!(corners[3], iced::Point::new(20.0, 24.0));
}

#[test]
fn mirrored_menu_anchors_right_edge() {
    let folders: Vec<String> = (0..3).map(|i| format!("folder{i}")).collect();
    let mut model = ltr_model(build_bar(BarInput {
        folders: &folders,
        menu: Some(MenuKind::Folders),
        max_width: 9999.0,
        ..input(&Filters::default(), &BarShow::all())
    }));
    let extent = model.width;
    mirror_model(&mut model, true, extent, 1.0);
    let anchor = model
        .items
        .iter()
        .find(|item| matches!(item.action, Some(BarAction::FolderToggle)))
        .expect("folder chip")
        .clone();
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let mut bar = filter_bar(model, super::BarVisualStyle::Slices, &pal, &cache);
    bar.menu_open = true;
    bar.folder_options = &folders;
    let rect = bar.menu_rect().expect("menu open");
    assert!((rect.x + rect.width - (anchor.x + anchor.w)).abs() < 0.01);
    assert!(rect.x >= 0.0);
}

#[test]
fn vertical_bar_mirrors_columns() {
    let mut ltr = ltr_model(bar());
    super::verticalize_bar(&mut ltr, 140.0, 1.0);
    let mut rtl = ltr_model(bar());
    let extent = rtl.width;
    mirror_model(&mut rtl, true, extent, 1.0);
    super::verticalize_bar(&mut rtl, 140.0, 1.0);
    assert_eq!(ltr.width, rtl.width);
    assert_eq!(ltr.height, rtl.height);
    assert!(rtl.items.iter().all(|item| item.skew <= 0.0));
    for (left, right) in ltr.items.iter().zip(&rtl.items) {
        assert_eq!(left.y, right.y);
        assert_eq!(left.w, right.w);
        assert!((right.x - (ltr.width - left.x - left.w)).abs() < 0.01);
    }
    assert!(rtl.items.windows(2).any(|pair| pair[1].x < pair[0].x));
}

#[test]
fn smart_choices_are_matugen_only() {
    for backend in ["matugen", "dms", "native"] {
        let theme = super::ThemeBar {
            backend: backend.into(),
            mode: "smart".into(),
            scheme: "scheme-smart".into(),
            ..Default::default()
        };
        let items = theme_bar_model(&theme).items;
        for (path, value) in [("theme.mode", "smart"), ("matugen.schemeType", "scheme-smart")] {
            let choice = items.iter().find(|item| {
                matches!(item.action,
                Some(BarAction::ThemeOpt(key, selected)) if key == path && selected == value)
            });
            assert_eq!(choice.is_some(), backend == "matugen");
            if let Some(choice) = choice {
                assert!(choice.active);
            }
        }
    }
}

#[test]
fn hidden_toggle_after_folder() {
    let folders = [String::from("*"), String::from("/wp/anime")];
    for hidden in [None, Some(false), Some(true)] {
        let show = BarShow { hidden, ..BarShow::all() };
        let model = build_bar(BarInput {
            folders: &folders,
            audio: BarAudio::Playing,
            ..input(&Filters::default(), &show)
        });
        let folder = model
            .items
            .iter()
            .position(|item| matches!(item.action, Some(BarAction::FolderToggle)))
            .expect("folder item");
        let toggle = model
            .items
            .get(folder + 1)
            .filter(|item| matches!(item.action, Some(BarAction::ShowHidden)));
        assert_eq!(toggle.map(|item| item.active), hidden);
    }
}

#[test]
fn disabled_press_captured() {
    use iced::widget::canvas::Program;
    use iced::{Event, Point, Rectangle, Size, mouse};
    let mut model = bar();
    let index = model
        .items
        .iter()
        .position(|item| matches!(item.action, Some(BarAction::Settings)))
        .expect("settings chip");
    model.items[index].enabled = false;
    let chip = &model.items[index];
    let on_chip =
        mouse::Cursor::Available(Point::new(chip.x + chip.w / 2.0, chip.y + chip.h / 2.0));
    let background = mouse::Cursor::Available(Point::new(model.width + 50.0, 0.0));
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(model.width, model.height));
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = super::FilterBar {
        model,
        hover: None,
        menu_open: false,
        backend_menu_open: false,
        backend: String::new(),
        backend_options: Vec::new(),
        menu_hover: None,
        folder_options: &[],
        folder_hidden: &[],
        folder_roots: &[],
        selected_folder: "",
        menu_scroll: 0.0,
        theme_swatch: &[],
        pal: &pal,
        cache: &cache,
        scale: 1.0,
        fade: 1.0,
        visual_style: super::BarVisualStyle::Slices,
        dial: None,
    };
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let mut state = super::BarState::default();
    let (msg, _, status) =
        bar.update(&mut state, &press, bounds, on_chip).expect("captured").into_inner();
    assert!(msg.is_none());
    assert!(matches!(status, iced::event::Status::Captured));
    assert!(bar.update(&mut state, &press, bounds, background).is_none());
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: Point::ORIGIN });
    assert!(bar.update(&mut state, &moved, bounds, on_chip).is_none());
    assert_eq!(bar.mouse_interaction(&state, bounds, on_chip), mouse::Interaction::default());
}

#[test]
fn audio_states() {
    assert_eq!(BarAudio::new(false, true), BarAudio::Hidden);
    assert_eq!(BarAudio::new(false, false), BarAudio::Hidden);
    assert_eq!(BarAudio::new(true, true), BarAudio::Playing);
    assert_eq!(BarAudio::new(true, false), BarAudio::Muted);
}

const PLATE: Rectangle = Rectangle { x: 10.0, y: 20.0, width: 80.0, height: 30.0 };
const HAIRLINE: f32 = 1.0;

#[test]
fn tip_outline_flush() {
    assert_eq!(outline_rect(PLATE, TIP_OUTLINE), PLATE);
}

#[test]
fn plate_outline_inset() {
    let inset = HAIRLINE * 0.5;
    let expected = Rectangle::new(
        Point::new(PLATE.x + inset, PLATE.y + inset),
        Size::new(PLATE.width - HAIRLINE, PLATE.height - HAIRLINE),
    );
    assert_eq!(outline_rect(PLATE, Outline::Inset), expected);
}

fn tip_bar() -> BarModel {
    let folders = ["", "*", "anime", "cars"].map(String::from);
    build_bar(BarInput { folders: &folders, ..input(&Filters::default(), &BarShow::all()) })
}

fn tip_of(model: &BarModel, wanted: impl Fn(&BarAction) -> bool) -> Option<String> {
    let item = model.items.iter().find(|item| item.action.as_ref().is_some_and(&wanted));
    item.expect("item").tip()
}

#[test]
fn tips_name_icons() {
    let model = tip_bar();
    let favourites = tip_of(&model, |action| matches!(action, BarAction::Favs));
    assert_eq!(
        favourites.as_deref(),
        Some(crate::i18n::tr("settings-filter-show-favourites-label"))
    );
    assert!(tip_of(&model, |action| matches!(action, BarAction::Settings)).is_some());
    assert!(tip_of(&model, |action| matches!(action, BarAction::FolderToggle)).is_none());
    assert!(tip_of(&model, |action| matches!(action, BarAction::SetType { .. })).is_none());
    let swatch = model.items.iter().find(|item| item.swatch == Some(0)).expect("swatch");
    assert_eq!(swatch.tip(), Some(swatch.edit_title()));
}

#[test]
fn every_icon_tipped() {
    let model = build_bar(BarInput {
        audio: BarAudio::Playing,
        downloads: true,
        ..input(&Filters::default(), &BarShow::all())
    });
    let icons: Vec<_> =
        model.items.iter().filter(|item| item.nerd && !item.label.contains(' ')).collect();
    assert!(icons.len() > super::SORTS.len());
    for item in icons {
        let tip = item.tip().unwrap_or_default();
        let glyph =
            tip.chars().any(|ch| ('\u{e000}'..='\u{f8ff}').contains(&ch) || ch > '\u{effff}');
        assert!(!tip.is_empty() && !glyph, "{}", item.label);
    }
}

#[test]
fn tip_follows_hover() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let mut bar = filter_bar(tip_bar(), super::BarVisualStyle::Wall, &pal, &cache);
    assert!(bar.tip().is_none());
    let index =
        bar.model.items.iter().position(|item| matches!(item.action, Some(BarAction::Favs)));
    bar.hover = index;
    let control = bar.controls().into_iter().find(|control| control.name == edit_id::FAVOURITES);
    let (anchor, _, _) = bar.tip().expect("tip");
    assert_eq!(Some(anchor), control.map(|control| control.bounds));
    bar.menu_open = true;
    assert!(bar.tip().is_none());
    bar.menu_open = false;
    bar.fade = 0.0;
    assert!(bar.tip().is_none());
}

#[test]
fn leaving_clears_hover() {
    use iced::widget::canvas::Program;
    use iced::{Event, mouse};

    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let mut bar = filter_bar(tip_bar(), super::BarVisualStyle::Wall, &pal, &cache);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(bar.model.width, bar.model.height));
    let outside = mouse::Cursor::Available(Point::new(bar.model.width + 50.0, 0.0));
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: Point::ORIGIN });
    let left = Event::Mouse(mouse::Event::CursorLeft);
    let mut state = super::BarState::default();
    assert!(bar.update(&mut state, &moved, bounds, outside).is_none());
    bar.hover = Some(0);
    for event in [&moved, &left] {
        let (intent, _, _) =
            bar.update(&mut state, event, bounds, outside).expect("leave").into_inner();
        assert!(matches!(intent, Some(super::BarIntent::Hover(None, None))));
    }
}
