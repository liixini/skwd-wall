use super::*;
use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;

const OUTPUT: &str = "DP-1";

fn opened(kind: &str, applied: &str) -> App {
    let mut app = test_app();
    seed(
        &mut app,
        &[wall("a.png", kind, 1, 0), wall("b.png", kind, 2, 0), wall("c.png", kind, 3, 0)],
    );
    app.scene.viewport = (1280.0, 720.0);
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    edit_catalog(&mut app, |catalog| {
        for item in &mut catalog.items {
            item.path = format!("/wp/{}", item.name);
            item.we_id.clone_from(&item.name);
        }
    });
    app.runtime_state.picker_output = Some(OUTPUT.into());
    let media = if kind == "we" { MediaKind::WallpaperEngine } else { MediaKind::Static };
    let path = app
        .library_session
        .library
        .catalog()
        .items
        .iter()
        .find(|item| item.name.starts_with(applied))
        .map_or_else(|| format!("/elsewhere/{applied}"), |item| item.path.clone());
    app.daemon.output_statuses = vec![OutputStatus {
        name: OUTPUT.into(),
        kind: media,
        path,
        we_id: format!("{applied}.png"),
        width: 8,
        height: 4,
        logical_width: 8,
        logical_height: 4,
        ..Default::default()
    }];
    app
}

fn picked(app: &App) -> String {
    let store = app.library_session.filtered[app.scene.current];
    app.library_session.library.catalog().items[store as usize].name.clone()
}

#[test]
fn opens_on_applied() {
    let mut app = opened("static", "c");
    app.open_on_applied();
    assert!(picked(&app).starts_with('c'), "{}", picked(&app));
}

#[test]
fn late_output_opens() {
    let mut app = opened("static", "c");
    app.runtime_state.picker_output = None;
    app.scene.begin_open_fade();
    app.open_on_applied();
    assert!(!picked(&app).starts_with('c'), "{}", picked(&app));
    crate::app::warm::sync_output(&mut app, Some(OUTPUT.into()));
    assert!(picked(&app).starts_with('c'), "{}", picked(&app));
}

#[test]
fn late_output_sharpens() {
    let mut app = opened("static", "b");
    app.runtime_state.picker_output = None;
    app.scene.begin_open_fade();
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 2);
    assert!(app.runtime_state.sharp.is_none());
    crate::app::warm::sync_output(&mut app, Some(OUTPUT.into()));
    tick_frames(&mut app, &mut now, 2);
    assert!(app.runtime_state.sharp.is_some());
}

#[test]
fn unknown_keeps_start() {
    let mut app = opened("static", "zz");
    let before = app.scene.current;
    app.open_on_applied();
    assert_eq!(app.scene.current, before);
}

#[test]
fn filtered_keeps_start() {
    let mut app = opened("static", "c");
    let store = app.library_session.filtered.remove(2);
    assert!(app.library_session.library.catalog().items[store as usize].name.starts_with('c'));
    let before = app.scene.current;
    app.open_on_applied();
    assert_eq!(app.scene.current, before);
}

#[test]
fn asks_sharp_at_open() {
    let mut app = opened("static", "b");
    app.open_on_applied();
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 1);
    assert!(app.runtime_state.sharp.is_some());
}

#[test]
fn scene_stays_thumbnail() {
    let mut app = opened("we", "b");
    app.open_on_applied();
    assert!(picked(&app).starts_with('b'), "{}", picked(&app));
    let mut now = Instant::now();
    tick_frames(&mut app, &mut now, 3);
    assert!(app.runtime_state.sharp.is_none());
    assert!(app.scene.exit_deadline().is_none());
}

fn rests(app: &mut App) {
    let mut now = Instant::now();
    tick_frames(app, &mut now, 120);
    assert!(app.scene.exit_deadline().is_none(), "deadline left");
    assert!(!app.scene.is_animating(), "still animating");
}

#[test]
fn empty_filter_idles() {
    let mut app = opened("static", "b");
    let _ = update(&mut app, Message::SetFolder(String::from("nowhere")));
    assert!(app.library_session.filtered.is_empty());
    app.scene.begin_open_fade();
    rests(&mut app);
}

#[test]
fn videos_idle() {
    let mut app = opened("video", "b");
    app.open_on_applied();
    rests(&mut app);
}

#[test]
fn opens_settle_idle() {
    for kind in ["static", "video", "we"] {
        for applied in ["a", "c", "zz"] {
            let mut app = opened(kind, applied);
            app.scene.begin_open_fade();
            app.open_on_applied();
            rests(&mut app);
        }
    }
}

#[test]
fn steps_keep_choice() {
    let mut app = opened("static", "c");
    let _ = update(&mut app, Message::KeyNext);
    let chosen = app.scene.current;
    app.open_on_applied();
    assert_eq!(app.scene.current, chosen);
    assert!(!app.runtime_state.opened_on_applied);
}
