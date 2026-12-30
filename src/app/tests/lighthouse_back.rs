use super::*;
use crate::contracts::picker::LighthouseEdge;
use crate::domain::input::{InputAction, InputMap, MouseButton};
use crate::frontend::scene::lighthouse::{DEG, EdgeFrame, FOLD};
use crate::frontend::ui::{BackControl, DIAL};

const WALLS: usize = 12;
const SCREENS: [(f32, f32); 2] = [(1366.0, 768.0), (768.0, 1366.0)];
const EDGES: [LighthouseEdge; 4] =
    [LighthouseEdge::Bottom, LighthouseEdge::Right, LighthouseEdge::Top, LighthouseEdge::Left];
const SETTLE: usize = 200;
const STARTED: usize = 3;
const BESIDE: f32 = 40.0 * DEG;

struct Rig {
    app: App,
    now: Instant,
}

fn rig(edge: LighthouseEdge, screen: (f32, f32)) -> Rig {
    rig_named(edge, screen, |idx| format!("w{idx:02}"))
}

fn rig_named(edge: LighthouseEdge, screen: (f32, f32), name: impl Fn(usize) -> String) -> Rig {
    let mut app = test_app();
    let walls: Vec<Value> = (0..WALLS)
        .map(|idx| {
            let kind = if idx % 3 == 2 { "video" } else { "static" };
            let file = format!("{}.png", name(idx));
            let mut item = wall(&file, kind, idx as i64, 0);
            item["key"] = json!(format!("{kind}:{file}"));
            item["path"] = json!(format!("/wall/{file}"));
            item
        })
        .collect();
    seed(&mut app, &walls);
    app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_EDGE, json!(edge.as_key()));
    app.scene.viewport = screen;
    let _ = update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    let now = Instant::now();
    app.runtime_state.clock.pin(now);
    let mut rig = Rig { app, now };
    rig.frames(SETTLE);
    rig
}

impl Rig {
    fn frames(&mut self, count: usize) {
        let (width, height) = self.app.scene.viewport;
        for _ in 0..count {
            self.now = self.now.max(self.app.runtime_state.clock.now()) + FRAME_STEP;
            frame(&mut self.app, self.now, width, height);
        }
    }

    fn frame(&self) -> EdgeFrame {
        let (width, height) = self.app.scene.viewport;
        EdgeFrame::new(self.app.scene.xp.lighthouse.edge, [width, height])
    }

    fn beam(&self, angle: f32) -> (f32, f32) {
        let (width, height) = self.app.scene.viewport;
        let frame = self.frame();
        let hub = DIAL.reach() * self.app.scene.xp.lighthouse.scale;
        let [x, y] = frame.along(angle, (hub + frame.depth([width, height])) * 0.5);
        (x, y)
    }

    fn click(&mut self, (x, y): (f32, f32), button: MouseButton) {
        let _ = update(&mut self.app, Message::Click(x, y, button));
    }

    fn open(&mut self) {
        self.click(self.beam(0.0), MouseButton::Right);
        self.frames(SETTLE);
    }
}

fn docked(rig: &Rig) {
    let scene = &rig.app.scene;
    let (width, height) = scene.viewport;
    let back = scene.render.back.as_ref().expect("back placed");
    let [hx, hy] = rig.frame().origin;
    let (left, top) = (back.cx - back.hw, back.cy - back.hh);
    let (right, bottom) = (back.cx + back.hw, back.cy + back.hh);
    assert!(left >= 0.0 && top >= 0.0 && right <= width && bottom <= height, "inside");
    let near = (hx - hx.clamp(left, right)).hypot(hy - hy.clamp(top, bottom));
    assert!(near >= DIAL.reach() * scene.xp.lighthouse.scale, "clears hub {near}");
}

#[test]
fn right_click_opens() {
    for screen in SCREENS {
        for edge in EDGES {
            let mut rig = rig(edge, screen);
            rig.open();
            assert!(rig.app.scene.flip_open(), "{edge:?} {screen:?}");
            assert_eq!(rig.app.scene.flipped(), Some(rig.app.scene.current));
            assert!(rig.app.scene.render.hits.is_empty(), "{edge:?} hits");
            docked(&rig);
        }
    }
}

#[test]
fn long_title_wraps() {
    let title = |idx: usize| {
        format!("{}-{idx:02}", ["bing-OHR.NavajoSandstone_EN-US9496261234"; 3].join("_"))
    };
    let mut rig = rig_named(LighthouseEdge::Left, SCREENS[1], title);
    rig.open();
    let back = rig.app.scene.render.back.clone().expect("back placed");
    let layout = crate::frontend::ui::back_layout(&back);
    assert!(layout.title_lines.len() > 1, "{:?}", layout.title_lines);
    assert!(layout.title_lines.iter().all(|line| !line.contains('…')));
    assert_eq!(layout.title_lines.concat(), *back.title);
}

#[test]
fn right_click_steers() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let before = rig.app.scene.current;
    rig.click(rig.beam(BESIDE), MouseButton::Right);
    rig.frames(SETTLE);
    assert_ne!(rig.app.scene.current, before);
    assert!(!rig.app.scene.flip_open());
    assert!(rig.app.scene.render.back.is_none());
}

#[test]
fn reopens_from_here() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    rig.click(rig.beam(0.0), MouseButton::Right);
    rig.frames(STARTED);
    let closing = dims(&rig)[0][3];
    rig.click(rig.beam(0.0), MouseButton::Right);
    rig.frames(1);
    let opening = dims(&rig)[0][3];
    assert!(closing < opening && opening - closing < FOLD.dim * 0.1, "{closing} {opening}");
}

impl Rig {
    fn edit_tags(&mut self) {
        let back = self.app.scene.render.back.clone().expect("back placed");
        let (x, y, width, height) = crate::frontend::ui::back_layout(&back)
            .controls()
            .into_iter()
            .find_map(|(control, rect)| (control == BackControl::AddTag).then_some(rect))
            .expect("add tag");
        self.click((x + width * 0.5, y + height * 0.5), MouseButton::Left);
        self.frames(SETTLE);
        assert!(self.app.tags.editing);
    }
}

#[test]
fn tag_edit_reopens() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    rig.edit_tags();
    rig.click(rig.beam(0.0), MouseButton::Right);
    rig.frames(STARTED);
    rig.click(rig.beam(0.0), MouseButton::Right);
    assert!(rig.app.scene.flip_open());
    assert!(!rig.app.tags.editing);
}

#[test]
fn close_ends_edit() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    rig.edit_tags();
    let _ = update(
        &mut rig.app,
        Message::Tag(crate::frontend::tagcloud::TagMsg::InputChanged(String::from("dusk"))),
    );
    rig.click(rig.beam(0.0), MouseButton::Right);
    rig.frames(SETTLE);
    assert!(!rig.app.tags.editing);
    let tags = &rig.app.library_session.library.catalog().tags;
    assert!(tags.values().any(|tags| tags == &["dusk"]));
    let _ = update(&mut rig.app, Message::KeyFlip);
    assert!(rig.app.scene.flip_open());
}

#[test]
fn bound_flip_toggles() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.app.input.bindings =
        InputMap::from_bindings([(InputAction::Flip, String::from("middle-click"))]);
    rig.click(rig.beam(0.0), MouseButton::Middle);
    rig.frames(SETTLE);
    assert!(rig.app.scene.flip_open());
    rig.click(rig.beam(0.0), MouseButton::Middle);
    assert!(!rig.app.scene.flip_open());
}

#[test]
fn flip_key_toggles() {
    let mut rig = rig(LighthouseEdge::Left, SCREENS[0]);
    let _ = update(&mut rig.app, Message::KeyFlip);
    rig.frames(SETTLE);
    assert!(rig.app.scene.flip_open());
    let _ = update(&mut rig.app, Message::KeyFlip);
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
    assert!(rig.app.scene.render.back.is_none());
    assert!(!rig.app.scene.render.hits.is_empty());
}

#[test]
fn escape_closes() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    assert!(rig.app.scene.flip_open());
    let _ = update(&mut rig.app, Message::Exit);
    assert!(!rig.app.scene.flip_open());
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
    assert!(!rig.app.scene.render.hits.is_empty());
}

#[test]
fn fold_settles_idle() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    assert!(!rig.app.scene.is_animating());
    rig.click(rig.beam(0.0), MouseButton::Right);
    rig.frames(STARTED);
    assert!(rig.app.scene.is_animating());
    rig.frames(SETTLE);
    assert!(rig.app.scene.flip_open());
    assert!(!rig.app.scene.is_animating());
}

#[test]
fn no_detail_overlay() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    let (width, height) = rig.app.scene.viewport;
    let screen = [width * 0.5, height * 0.5, width * 0.5, height * 0.5];
    let render = &rig.app.scene.render;
    assert!(render.back.is_some());
    assert!(!render.overlay);
    assert!(
        render
            .instances
            .iter()
            .filter(|inst| inst.rect == screen)
            .all(|inst| inst.fill[3] == FOLD.dim)
    );
}

#[test]
fn filter_closes() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    assert!(rig.app.scene.flip_open());
    let _ = update(&mut rig.app, Message::SetTypeFilter(String::from("video")));
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
    assert!(rig.app.scene.render.back.is_none());
    assert!(!rig.app.scene.render.hits.is_empty());
}

fn flipped_key(rig: &Rig) -> String {
    let session = &rig.app.library_session;
    let slot = rig.app.scene.flipped().expect("flipped");
    session.library.catalog().items[session.filtered[slot] as usize].key.clone()
}

fn remove(rig: &mut Rig, key: &str) {
    rig.app.on_event("skwd.wall.removed", &json!({ "key": key }));
    rig.frames(1);
}

#[test]
fn refresh_snaps_shut() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    let key = flipped_key(&rig);
    remove(&mut rig, &key);
    assert!(rig.app.scene.flipped().is_none());
    assert!(rig.app.scene.render.back.is_none());
    assert!(!rig.app.scene.render.hits.is_empty());
}

#[test]
fn refresh_keeps_back() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let _ = update(&mut rig.app, Message::KeyNext);
    rig.frames(SETTLE);
    rig.open();
    let key = flipped_key(&rig);
    let session = &rig.app.library_session;
    assert_ne!(rig.app.scene.flipped(), Some(0));
    let other = session.library.catalog().items[session.filtered[0] as usize].key.clone();
    remove(&mut rig, &other);
    assert_eq!(flipped_key(&rig), key);
    assert!(!rig.app.scene.flip_open());
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
}

#[test]
fn back_click_picks() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_EXIT, json!("lamp"));
    rig.app.snap_layout();
    rig.open();
    drain_calls(&rig.app);
    let back = rig.app.scene.render.back.clone().expect("back placed");
    rig.click((back.cx, back.cy), MouseButton::Left);
    assert!(rig.app.scene.exiting());
    let calls = drain_calls(&rig.app);
    let (_, params) = calls.iter().find(|(method, _)| method == "wall.apply").expect("apply");
    assert_eq!(params["no_transition"], true);
}

fn dims(rig: &Rig) -> Vec<[f32; 4]> {
    let (width, height) = rig.app.scene.viewport;
    let screen = [width * 0.5, height * 0.5, width * 0.5, height * 0.5];
    rig.app
        .scene
        .render
        .instances
        .iter()
        .filter(|inst| inst.rect == screen)
        .map(|inst| inst.fill)
        .collect()
}

#[test]
fn back_dims_desktop() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    assert!(dims(&rig).is_empty());
    rig.open();
    let open = dims(&rig);
    assert_eq!(open.len(), 1);
    let [r, g, b, a] = open[0];
    assert_eq!([r, g, b], [0.0; 3], "darkens");
    assert!((a - FOLD.dim).abs() < 1e-4, "{open:?}");
    let _ = update(&mut rig.app, Message::Exit);
    rig.frames(SETTLE);
    assert!(dims(&rig).is_empty());
}

#[test]
fn back_unfurls() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let hub = DIAL.reach() * rig.app.scene.xp.lighthouse.scale;
    let near = rig.frame().origin[1] - hub - FOLD.gap;
    rig.click(rig.beam(0.0), MouseButton::Right);
    let (mut waited, mut rose) = (false, false);
    for _ in 0..SETTLE {
        rig.frames(1);
        let render = &rig.app.scene.render;
        let Some(back) = render.back.as_ref() else { continue };
        let shown = back.unfurled.expect("unfurled rect");
        let pictured = render.instances.iter().any(|inst| inst.rect == shown);
        if back.progress == 0.0 {
            waited |= !dims(&rig).is_empty();
            assert!(!pictured, "picture before rise");
        } else if back.progress < 1.0 {
            rose = true;
            assert!(pictured, "picture clipped");
            assert!((shown[1] + shown[3] - near).abs() < 1e-3, "{shown:?} {near}");
            assert!(shown[3] < back.hh, "{shown:?}");
        }
    }
    assert!(waited && rose, "{waited} {rose}");
}

fn mid_rise(rig: &mut Rig) -> crate::frontend::scene::BackPanel {
    rig.click(rig.beam(0.0), MouseButton::Right);
    for _ in 0..SETTLE {
        rig.frames(1);
        if let Some(back) = rig.app.scene.render.back.as_ref()
            && back.progress > 0.0
            && back.progress < 1.0
        {
            return back.clone();
        }
    }
    panic!("no rise");
}

fn applies(rig: &Rig) -> bool {
    drain_calls(&rig.app).iter().any(|(method, _)| method == "wall.apply")
}

#[test]
fn unfurled_clip_blocks_clicks() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let back = mid_rise(&mut rig);
    let [cx, cy, hw, hh] = back.unfurled.expect("unfurled rect");
    let (card_x, card_y, card_width, _) = crate::frontend::ui::back_layout(&back).card;
    let point = (card_x + card_width * 0.5, card_y + 2.0);
    assert!(point.1 < cy - hh || point.1 > cy + hh || point.0 < cx - hw || point.0 > cx + hw);
    drain_calls(&rig.app);
    rig.click(point, MouseButton::Left);
    assert!(!applies(&rig));
    let mut rig = rig_after_rise();
    let back = rig.app.scene.render.back.clone().expect("back placed");
    let (card_x, card_y, card_width, _) = crate::frontend::ui::back_layout(&back).card;
    drain_calls(&rig.app);
    rig.click((card_x + card_width * 0.5, card_y + 2.0), MouseButton::Left);
    assert!(applies(&rig));
}

fn rig_after_rise() -> Rig {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    rig.open();
    rig
}

fn text_calls(rig: &Rig) -> Vec<Value> {
    drain_calls(&rig.app)
        .into_iter()
        .filter(|(method, _)| method == wall_proto::rpc::TRANSITION_TEXT)
        .map(|(_, params)| params)
        .collect()
}

fn edit_text(rig: &mut Rig) -> String {
    rig.open();
    let key = flipped_key(rig);
    let (x, y) = super::settings::text_plate(&rig.app);
    let task = update(&mut rig.app, Message::Click(x, y, MouseButton::Left));
    assert!(super::settings::focuses(task, &crate::app::card_text_input_id()));
    drain_calls(&rig.app);
    let _ = update(&mut rig.app, Message::CardTextInput(String::from("Dusk")));
    key
}

#[test]
fn back_edits_text() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let key = edit_text(&mut rig);
    assert!(rig.app.input_scopes().fields);
    let _ = update(&mut rig.app, Message::CardTextSubmit);
    assert_eq!(text_calls(&rig), [json!({ "key": key, "text": "Dusk" })]);
    assert!(rig.app.panels.card_text.is_none());
    assert!(rig.app.scene.flip_open());
}

#[test]
fn escape_drops_text_first() {
    let mut rig = rig(LighthouseEdge::Left, SCREENS[1]);
    edit_text(&mut rig);
    let _ = update(&mut rig.app, Message::Exit);
    assert!(rig.app.panels.card_text.is_none());
    assert!(rig.app.scene.flip_open());
    assert!(text_calls(&rig).is_empty());
    let _ = update(&mut rig.app, Message::Exit);
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
}

#[test]
fn right_click_saves_text() {
    let mut rig = rig(LighthouseEdge::Bottom, SCREENS[0]);
    let key = edit_text(&mut rig);
    let (x, y) = super::settings::text_plate(&rig.app);
    rig.click((x, y), MouseButton::Right);
    assert_eq!(text_calls(&rig), [json!({ "key": key, "text": "Dusk" })]);
    rig.frames(SETTLE);
    assert!(rig.app.scene.flipped().is_none());
}
