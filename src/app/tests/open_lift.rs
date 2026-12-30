use futures_channel::mpsc::UnboundedReceiver;

use super::crescents::nest_app;
use super::handover::{applies, develop, start, tracked};
use super::*;
use crate::contracts::daemon::NO_TRANSITION;
use crate::contracts::settings::keys::selector::{
    BIAS_EXIT, CRESCENTS_EXIT, LIGHTHOUSE_EXIT, OPEN_ON_CURRENT, START_POSITION,
};
use crate::domain::library::catalog::WallpaperKind;
use crate::infrastructure::runtime::Wake;

const FULLSCREEN: [&str; 3] = ["lighthouse", "crescents", "bias"];
const WALLS: usize = 8;
const APPLIED: usize = 5;
const LIFTED: [u32; WALLS] = [5, 0, 1, 2, 3, 4, 6, 7];
const SORTED: [u32; WALLS] = [0, 1, 2, 3, 4, 5, 6, 7];
const EXIT_FRAMES: usize = 40;
const NEWEST: [u32; WALLS] = [7, 6, 5, 4, 3, 2, 1, 0];

struct Rig {
    app: App,
    now: Instant,
    rx: UnboundedReceiver<Wake>,
    dir: tempfile::TempDir,
}

impl Rig {
    fn new(mode: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, rx) = nest_app(&dir, "static", mode, WALLS);
        edit_catalog(&mut app, |catalog| {
            for (at, item) in catalog.items.iter_mut().enumerate() {
                item.mtime = at as i64;
                if at % 2 == 0 {
                    item.kind = WallpaperKind::Video;
                }
            }
        });
        let applied = &app.library_session.library.catalog().items[APPLIED];
        let path = applied.path.clone();
        app.daemon.output_statuses[0].path = path;
        Self { app, now: Instant::now(), rx, dir }
    }

    fn opened(mode: &str) -> Self {
        let mut rig = Self::new(mode);
        rig.app.open_on_applied();
        rig.tick();
        rig
    }

    fn tick(&mut self) {
        tick_frames(&mut self.app, &mut self.now, 2);
    }

    fn send(&mut self, message: Message) {
        let _ = update(&mut self.app, message);
        self.tick();
    }

    fn list(&self) -> &[u32] {
        &self.app.library_session.filtered
    }

    fn picked(&self) -> u32 {
        self.list()[self.app.scene.current]
    }
}

#[test]
fn applied_opens_first() {
    for mode in FULLSCREEN {
        let rig = Rig::opened(mode);
        assert_eq!(rig.list(), LIFTED, "{mode}");
        assert_eq!(rig.app.scene.current, 0, "{mode}");
    }
}

#[test]
fn steps_follow_sort() {
    for mode in FULLSCREEN {
        for (key, want) in [(Message::KeyNext, 0), (Message::KeyPrev, 7)] {
            let mut rig = Rig::opened(mode);
            rig.send(key);
            tick_frames(&mut rig.app, &mut rig.now, 90);
            assert_eq!(rig.picked(), want, "{mode}");
        }
    }
}

#[test]
fn resort_starts_first() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetSort(String::from("date")));
        assert_eq!(rig.list(), NEWEST, "{mode}");
        assert_eq!(rig.picked(), 7, "{mode}");
    }
}

#[test]
fn resort_after_steps() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::KeyNext);
        rig.send(Message::SetSort(String::from("date")));
        assert_eq!((rig.app.scene.current, rig.picked()), (0, 7), "{mode}");
    }
}

#[test]
fn swaps_start_first() {
    for swap in ["classic", "page", "grow"] {
        let mut rig = Rig::opened("lighthouse");
        rig.app.config.set_key(skwd_config::keys::selector::LIGHTHOUSE_SWAP, json!(swap));
        rig.app.snap_layout();
        rig.send(Message::SetSort(String::from("date")));
        assert_eq!(rig.picked(), 7, "{swap}");
    }
}

#[test]
fn filter_keeps_lift() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetTypeFilter(String::from("static")));
        assert_eq!(rig.list(), [5, 1, 3, 7], "{mode}");
        assert_eq!(rig.picked(), 5, "{mode}");
    }
}

#[test]
fn filtered_lift_ends() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetTypeFilter(String::from("video")));
        assert_eq!((rig.list(), rig.picked()), (&[0, 2, 4, 6][..], 0), "{mode}");
        rig.send(Message::SetTypeFilter(String::new()));
        assert_eq!(rig.list(), SORTED, "{mode}");
    }
}

#[test]
fn filter_keeps_step() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        let count = rig.list().len();
        rig.app.scene.set_current(4, count);
        tick_frames(&mut rig.app, &mut rig.now, 90);
        assert_eq!(rig.picked(), 3, "{mode}");
        rig.send(Message::SetTypeFilter(String::from("static")));
        assert_eq!(rig.picked(), 3, "{mode}");
    }
}

#[test]
fn search_starts_best() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        let items = &rig.app.library_session.library.catalog().items;
        let ranked = [6, 2, 5].map(|store: usize| items[store].key.clone());
        rig.app.tags.search_mode = SearchMode::Describe;
        rig.app.tags.semantic.search = String::from("forest");
        rig.app.tags.semantic.ranked = ranked.to_vec();
        rig.app.tags.semantic.resolved = true;
        rig.app.refilter_semantic_from_start();
        rig.tick();
        assert_eq!((rig.list(), rig.picked()), (&[6, 2, 5][..], 6), "{mode}");
    }
}

#[test]
fn switch_off_sorts() {
    for mode in FULLSCREEN {
        for (start, want) in [("beginning", 0), ("applied", 2)] {
            let mut rig = Rig::new(mode);
            let key = rig.app.library_session.library.catalog().items[2].key.clone();
            rig.app.config.set_key(OPEN_ON_CURRENT, json!(false));
            rig.app.config.set_key(START_POSITION, json!(start));
            rig.app.config.save_state(skwd_config::keys::selector::LAST_APPLIED_KEY, json!(key));
            rig.app.library_session.selection_restored = false;
            rig.app.restore_start_position();
            rig.app.open_on_applied();
            rig.tick();
            assert_eq!(rig.list(), SORTED, "{mode} {start}");
            assert_eq!(rig.picked(), want, "{mode} {start}");
        }
    }
}

#[test]
fn other_modes_sort() {
    let rig = Rig::opened("slices");
    assert_eq!(rig.list(), SORTED);
}

#[test]
fn mode_change_sorts() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetViewMode(String::from("slices")));
        assert_eq!((rig.list(), rig.picked()), (&SORTED[..], 5), "{mode}");
    }
}

#[test]
fn mode_return_keeps() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetViewMode(String::from("slices")));
        rig.send(Message::KeyNext);
        tick_frames(&mut rig.app, &mut rig.now, 90);
        let stepped = rig.picked();
        assert_ne!(stepped, 5, "{mode}");
        rig.send(Message::SetViewMode(String::from(mode)));
        assert_eq!((rig.list(), rig.picked()), (&SORTED[..], stepped), "{mode}");
    }
}

#[test]
fn new_wall_sorts() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        let new = wall("new.png", "static", 0, 0);
        rig.app.on_event(wall_proto::ev::CACHED, &new);
        rig.tick();
        assert_eq!(rig.list(), [5, 0, 8, 1, 2, 3, 4, 6, 7], "{mode}");
        assert_eq!(rig.picked(), 5, "{mode}");
    }
}

#[test]
fn removal_keeps_step() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        let count = rig.list().len();
        rig.app.scene.set_current(4, count);
        rig.tick();
        let items = &rig.app.library_session.library.catalog().items;
        let (gone, stepped) = (items[1].key.clone(), items[3].key.clone());
        rig.app.on_event(wall_proto::ev::REMOVED, &json!({"key": gone}));
        rig.tick();
        let items = &rig.app.library_session.library.catalog().items;
        assert_eq!(items[rig.picked() as usize].key, stepped, "{mode}");
    }
}

#[test]
fn removal_keeps_lift() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        remove(&mut rig, 1);
        ticked(&mut rig, 300);
        assert_eq!(rig.list(), [4, 0, 1, 2, 3, 5, 6], "{mode}");
        assert_eq!(rig.app.scene.current, 0, "{mode}");
    }
}

#[test]
fn hidden_lift_ends() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        crate::app::helpers::toggle_hidden(&mut rig.app, 0);
        rig.tick();
        assert_eq!((rig.list(), rig.picked()), (&[0, 1, 2, 3, 4, 6, 7][..], 0), "{mode}");
    }
}

#[test]
fn emptied_lift_ends() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.send(Message::SetTypeFilter(String::from("we")));
        assert!(rig.list().is_empty(), "{mode}");
        rig.send(Message::SetTypeFilter(String::new()));
        assert_eq!((rig.list(), rig.picked()), (&SORTED[..], 0), "{mode}");
    }
}

#[test]
fn failed_search_keeps() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        rig.app.tags.semantic.error = Some(String::from("offline"));
        for want in [5, 0] {
            rig.app.refilter_semantic_from_start();
            tick_frames(&mut rig.app, &mut rig.now, 90);
            assert_eq!((rig.list(), rig.picked()), (&LIFTED[..], want), "{mode}");
            rig.send(Message::KeyNext);
        }
    }
}

#[test]
fn resort_beats_refresh() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        let _ = update(&mut rig.app, Message::SetSort(String::from("date")));
        rig.app.refilter();
        rig.tick();
        assert_eq!(rig.picked(), 7, "{mode}");
    }
}

fn remove(rig: &mut Rig, store: usize) {
    let key = rig.app.library_session.library.catalog().items[store].key.clone();
    rig.app.on_event(wall_proto::ev::REMOVED, &json!({"key": key}));
}

fn stored(rig: &Rig) -> usize {
    rig.app.library_session.library.catalog().items.len()
}

fn ticked(rig: &mut Rig, frames: usize) {
    tick_frames(&mut rig.app, &mut rig.now, frames);
    rig.app.flush_deferred();
}

#[test]
fn removal_replays_filter() {
    for mode in ["crescents", "bias"] {
        for gone in [5, 1] {
            let mut rig = Rig::opened(mode);
            ticked(&mut rig, 180);
            assert!(!rig.app.scene.is_animating(), "{mode}");
            remove(&mut rig, gone);
            ticked(&mut rig, 2);
            assert!(rig.app.scene.nest_replaying(), "{mode} {gone}");
            assert!(!rig.list().contains(&(gone as u32)), "{mode} {gone}");
            assert_eq!(stored(&rig), WALLS, "{mode} {gone}");
            ticked(&mut rig, 300);
            assert!(!rig.app.scene.is_animating(), "{mode} {gone}");
            assert_eq!((stored(&rig), rig.list().len()), (WALLS - 1, WALLS - 1), "{mode} {gone}");
        }
    }
}

#[test]
fn removals_add_up() {
    let mut rig = Rig::opened("bias");
    ticked(&mut rig, 180);
    remove(&mut rig, 1);
    ticked(&mut rig, 5);
    remove(&mut rig, 2);
    ticked(&mut rig, 5);
    assert_eq!((stored(&rig), rig.list()), (WALLS, &[5, 0, 3, 4, 6, 7][..]));
    rig.app.scene.toggle_flip(2);
    ticked(&mut rig, 300);
    assert_eq!((stored(&rig), rig.list()), (WALLS - 2, &[3, 0, 1, 2, 4, 5][..]));
    ticked(&mut rig, 2);
    assert!(rig.app.scene.flip_open() && !rig.app.scene.nest_replaying());
}

#[test]
fn returned_wall_stays() {
    let mut rig = Rig::opened("bias");
    ticked(&mut rig, 180);
    let item = &rig.app.library_session.library.catalog().items[1];
    let (key, name) = (item.key.clone(), item.name.clone());
    remove(&mut rig, 1);
    ticked(&mut rig, 5);
    rig.app.on_event(wall_proto::ev::CACHED, &wall(&name, "static", 0, 0));
    ticked(&mut rig, 300);
    let items = &rig.app.library_session.library.catalog().items;
    assert!(items.iter().any(|item| item.key == key || item.name == name));
    assert_eq!(rig.list().len(), WALLS);
}

fn leaving(mode: &str, exit: &str, steps: usize) -> (Rig, u32, u64) {
    let mut rig = Rig::opened(mode);
    for key in [LIGHTHOUSE_EXIT, CRESCENTS_EXIT, BIAS_EXIT] {
        rig.app.config.set_key(key, json!(exit));
    }
    rig.app.snap_layout();
    rig.app.runtime_state.mirror.dir = Some(rig.dir.path().to_path_buf());
    for _ in 0..steps {
        rig.send(Message::KeyNext);
    }
    tick_frames(&mut rig.app, &mut rig.now, 90);
    applies(&rig.app);
    let picked = rig.picked();
    rig.send(Message::ApplyCurrent);
    if exit == "picker" {
        develop(&mut rig.app, &mut rig.rx);
    }
    let id = tracked(&rig.app);
    (rig, picked, id)
}

#[test]
fn lifted_pick_leaves() {
    for mode in FULLSCREEN {
        for exit in ["home", "picker"] {
            for (steps, want) in [(0, LIFTED[0]), (1, LIFTED[1])] {
                let (mut rig, picked, id) = leaving(mode, exit, steps);
                assert_eq!(picked, want, "{mode} {exit}");
                let sent = applies(&rig.app);
                let path = &rig.app.library_session.library.catalog().items[want as usize].path;
                assert_eq!(sent.len(), 1, "{mode} {exit}");
                assert_eq!(sent[0]["path"], json!(path), "{mode} {exit}");
                assert!(sent[0]["transition_at_ms"].is_u64(), "{mode} {exit}");
                assert!(sent[0].get(NO_TRANSITION).is_none(), "{mode} {exit}");
                let pictured = sent[0].get("transition_from").is_some();
                assert_eq!(pictured, exit == "picker", "{mode} {exit}");
                tick_frames(&mut rig.app, &mut rig.now, EXIT_FRAMES);
                assert_eq!((rig.list(), rig.picked()), (&LIFTED[..], want), "{mode} {exit}");
                let gone = rig.app.scene.render.instances.is_empty();
                assert_eq!(gone, exit == "home", "{mode} {exit}");
                start(&mut rig.app, id, Duration::ZERO);
                awaited(&mut rig.rx, |wake| matches!(wake, Wake::Hide));
            }
        }
    }
}

#[test]
fn unpictured_pick_leaves_home() {
    for mode in FULLSCREEN {
        let mut rig = Rig::opened(mode);
        for key in [LIGHTHOUSE_EXIT, CRESCENTS_EXIT, BIAS_EXIT] {
            rig.app.config.set_key(key, json!("picker"));
        }
        rig.app.snap_layout();
        rig.app.runtime_state.mirror.dir = Some(rig.dir.path().to_path_buf());
        tick_frames(&mut rig.app, &mut rig.now, 90);
        applies(&rig.app);
        rig.send(Message::ApplyCurrent);
        let mut fade = rig.app.scene.chrome_fade();
        for _ in 0..EXIT_FRAMES * 2 {
            tick_frames(&mut rig.app, &mut rig.now, 1);
            let after = rig.app.scene.chrome_fade();
            assert!(after <= fade, "{mode} chrome back");
            fade = after;
        }
        let sent = applies(&rig.app);
        assert_eq!(sent.len(), 1, "{mode}");
        assert!(sent[0].get("transition_from").is_none(), "{mode}");
        assert!(rig.app.scene.exit_bare(), "{mode}");
        assert!(rig.app.scene.render.instances.is_empty(), "{mode}");
    }
}

#[test]
fn failed_pick_stays_lifted() {
    for mode in FULLSCREEN {
        for exit in ["home", "picker"] {
            let (mut rig, picked, id) = leaving(mode, exit, 0);
            tick_frames(&mut rig.app, &mut rig.now, EXIT_FRAMES / 2);
            reject_with_code(&mut rig.app, id, -1, "renderer crashed");
            tick_frames(&mut rig.app, &mut rig.now, EXIT_FRAMES);
            assert!(!rig.app.scene.exiting(), "{mode} {exit}");
            assert_eq!((rig.list(), rig.picked()), (&LIFTED[..], picked), "{mode} {exit}");
            rig.send(Message::KeyNext);
            tick_frames(&mut rig.app, &mut rig.now, 90);
            assert_eq!(rig.picked(), LIFTED[1], "{mode} {exit}");
        }
    }
}
