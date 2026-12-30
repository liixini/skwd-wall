use std::time::Instant;

use super::*;
use crate::app::view::{BarExtent, filter_bar_geometry};

const SCREEN: (f32, f32) = (1280.0, 720.0);
const LARGE: (f32, f32) = (1920.0, 1080.0);
const SETTLE_FRAMES: usize = 90;
const SLACK: f32 = 0.5;
const WALL_GAP: f32 = 8.0;
const GLIDE_DIVISOR: f32 = 4.0;
const THIN_THUMB: f64 = 200.0;

#[derive(Debug)]
struct Row {
    fade: f32,
    cols: usize,
    bar: (f32, f32),
    grid: (f32, f32),
}

fn step(app: &mut App, now: &mut Instant, size: (f32, f32)) -> Row {
    *now = (*now).max(app.runtime_state.clock.now()) + FRAME_STEP;
    frame(app, *now, size.0, size.1);
    let (_, bar) = filter_bar_geometry(app, size.0, size.1, BarExtent::Expanded);
    let cols = app.scene.grid_capacity().0;
    let (centre, _) = app.scene.wall_composition_center();
    let centre = if crate::i18n::is_rtl() { size.0 - centre } else { centre };
    let width = app.scene.gp.span_w(cols);
    Row {
        fade: app.chrome.filter_bar_fade(),
        cols,
        bar: (bar.x, bar.x + bar.width),
        grid: (centre - width * 0.5, centre + width * 0.5),
    }
}

fn wall_app(size: (f32, f32)) -> (App, Instant) {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!("vertical"));
    app.chrome.filter_bar_vertical = true;
    let _ = update(&mut app, Message::Viewport(size.0, size.1));
    let _ = update(&mut app, Message::SetViewMode(String::from("wall")));
    (app, Instant::now())
}

fn settle(app: &mut App, now: &mut Instant, size: (f32, f32)) -> Row {
    let mut last = step(app, now, size);
    for _ in 0..SETTLE_FRAMES {
        last = step(app, now, size);
    }
    last
}

impl Row {
    fn centre(&self) -> f32 {
        (self.grid.0 + self.grid.1) * 0.5
    }
}

fn assert_glides(rows: &[Row], shown: &Row, size: (f32, f32), case: &str) {
    let limit = (shown.bar.1 - shown.bar.0 + WALL_GAP) / GLIDE_DIVISOR;
    let fading: Vec<&Row> = rows.iter().filter(|row| row.fade > 0.0).collect();
    for (frame, row) in fading.iter().enumerate() {
        let at = format!("{case} frame {frame} fade {}", row.fade);
        assert_eq!(row.cols, shown.cols, "{at}");
        assert!(row.bar.1 <= row.grid.0 + SLACK, "{at} overlap {:?} {:?}", row.bar, row.grid);
        assert!(row.grid.1 <= size.0 + SLACK && row.grid.0 >= -SLACK, "{at} off {:?}", row.grid);
    }
    let walk = |rows: &[&Row], value: fn(&Row) -> f32, name: &str| {
        let steps: Vec<(f32, bool)> = rows
            .windows(2)
            .map(|pair| (value(pair[1]) - value(pair[0]), pair[0].cols == pair[1].cols))
            .collect();
        let rising = steps.iter().all(|(step, _)| *step >= -SLACK);
        let falling = steps.iter().all(|(step, _)| *step <= SLACK);
        assert!(rising || falling, "{case} {name} not monotonic {steps:?}");
        let glide = steps.iter().filter(|(_, same)| *same);
        assert!(glide.clone().all(|(step, _)| step.abs() <= limit), "{case} {name} {steps:?}");
    };
    let every: Vec<&Row> = rows.iter().collect();
    walk(&every, Row::centre, "centre");
    walk(&fading, |row| row.bar.0, "bar");
}

#[test]
fn wall_cols_hold_fade() {
    for thumb in [None, Some(THIN_THUMB)] {
        let (mut app, mut now) = wall_app(SCREEN);
        if let Some(width) = thumb {
            app.config.set_key(skwd_config::keys::selector::GRID_THUMB_WIDTH, json!(width));
            let _ = update(&mut app, Message::Viewport(SCREEN.0, SCREEN.1));
        }
        let shown = settle(&mut app, &mut now, SCREEN);
        let hide = |app: &mut App| app.chrome.set_filter_bar(false);
        let hover_leave = |app: &mut App| {
            app.chrome.set_filter_bar(false);
            app.chrome.track_filter_hover(true);
            app.chrome.track_filter_hover(false);
        };
        for (name, leave) in [
            ("hide", &hide as &dyn Fn(&mut App)),
            ("hover leave", &hover_leave as &dyn Fn(&mut App)),
        ] {
            app.chrome.set_filter_bar(true);
            let _ = settle(&mut app, &mut now, SCREEN);
            leave(&mut app);
            let rows: Vec<Row> =
                (0..SETTLE_FRAMES).map(|_| step(&mut app, &mut now, SCREEN)).collect();
            assert!(rows.iter().any(|row| row.fade > 0.0 && row.fade < 1.0), "{name} never faded");
            assert_glides(&rows, &shown, SCREEN, &format!("{thumb:?} {name}"));
        }
        let _ = settle(&mut app, &mut now, SCREEN);
        app.chrome.set_filter_bar(true);
        let rows: Vec<Row> = (0..SETTLE_FRAMES).map(|_| step(&mut app, &mut now, SCREEN)).collect();
        assert_glides(&rows, &shown, SCREEN, &format!("{thumb:?} show"));
    }
}

#[test]
fn resize_recomputes_rail() {
    let (mut app, mut now) = wall_app(LARGE);
    let _ = settle(&mut app, &mut now, LARGE);
    let row = step(&mut app, &mut now, SCREEN);
    let settled = settle(&mut app, &mut now, SCREEN);
    assert_eq!(row.cols, settled.cols);
    assert!(row.bar.1 <= row.grid.0 + SLACK && row.grid.1 <= SCREEN.0 + SLACK, "{row:?}");
}

#[test]
fn placed_bar_keeps_cols() {
    let mut app = test_app();
    app.config.set_key(skwd_config::keys::filter_bar::POSITION_ENABLED, json!(true));
    app.config.set_key(skwd_config::keys::filter_bar::POSITION_X, json!(60.0));
    app.config.set_key(skwd_config::keys::filter_bar::POSITION_Y, json!(60.0));
    app.chrome.filter_bar_vertical = true;
    let _ = update(&mut app, Message::Viewport(SCREEN.0, SCREEN.1));
    let _ = update(&mut app, Message::SetViewMode(String::from("wall")));
    assert_eq!(app.scene.grid_capacity().0, app.scene.gp.cols);
}
