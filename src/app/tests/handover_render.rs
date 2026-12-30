use std::sync::Arc;

use futures_channel::mpsc::UnboundedReceiver;

use super::bias_render::{FILES, library};
use super::handover::{start, tracked};
use super::*;
use crate::contracts::settings::keys::selector as sel;
use crate::infrastructure::runtime::Wake;

const OUT: &str = "SKWD_HANDOVER_OUT";
const DESIGN: (f32, f32) = (2560.0, 1440.0);
const REST: usize = 90;
const PICKED: usize = 1;
const TIMES: [u64; 9] = [0, 60, 120, 180, 250, 300, 360, 430, 540];
const MODES: [(&str, &str); 3] = [
    ("lighthouse", sel::LIGHTHOUSE_EXIT),
    ("crescents", sel::CRESCENTS_EXIT),
    ("bias", sel::BIAS_EXIT),
];

fn settle(app: &mut App, rx: &mut UnboundedReceiver<Wake>) {
    app.scene.viewport = DESIGN;
    run_frames(app, REST);
    while app.scene.sharp_in_flight() {
        let wake = sharp_wake(rx);
        let _ = update(app, Message::Daemon(wake));
    }
    run_frames(app, REST);
}

fn film(app: &mut App, out: &str) {
    Arc::make_mut(&mut app.scene.render).vis = 1.0;
    let app = &*app;
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    crate::frontend::headless::film(size, crate::frontend::ui::UI_FONT, out, || {
        crate::app::view::view_single(app)
    });
}

fn filled(path: &str, alpha: u8) -> bool {
    let frame = image::open(path).expect("frame").into_rgba8();
    frame.pixels().all(|pixel| pixel.0[3] == alpha)
}

#[test]
#[ignore = "manual offscreen render of the handover exits"]
fn render_handover() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let list = std::fs::read_to_string(files).expect("file list");
    for (mode, key) in MODES {
        for exit in ["home", "picker"] {
            let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
            let (mut app, mut rx) = library(&list, DESIGN);
            app.config.set_key(key, json!(exit));
            app.preview_resources.compiler = Arc::new(crate::contracts::rendering::Inline);
            app.runtime_state.mirror.dir = Some(out.clone().into());
            let _ = update(&mut app, Message::SetViewMode(mode.into()));
            let count = app.library_session.filtered.len();
            app.scene.set_current(PICKED, count);
            settle(&mut app, &mut rx);
            let rest = format!("{out}/{mode}-{exit}-rest.png");
            film(&mut app, &rest);
            let began = app.runtime_state.clock.now();
            let _ = update(&mut app, Message::ApplyCurrent);
            for at in TIMES {
                frame(&mut app, began + Duration::from_millis(at), DESIGN.0, DESIGN.1);
                film(&mut app, &format!("{out}/{mode}-{exit}-{at:03}.png"));
                if exit == "picker" && at == 0 {
                    let wake = awaited(&mut rx, |wake| matches!(wake, Wake::Portrait(..)));
                    let _ = update(&mut app, Message::Daemon(wake));
                }
            }
            assert!(filled(&rest, u8::MAX), "{mode} {exit} rest");
            let first = format!("{out}/{mode}-{exit}-000.png");
            assert!(filled(&first, u8::MAX), "{mode} {exit} start");
            if exit == "picker" {
                let picture = app.runtime_state.mirror.portrait.clone().expect("picture");
                image::open(picture.path())
                    .expect("portrait")
                    .save(format!("{out}/{mode}-portrait.png"))
                    .expect("png");
            }
            let id = tracked(&app);
            start(&mut app, id, Duration::ZERO);
            let gone = format!("{out}/{mode}-{exit}-gone.png");
            film(&mut app, &gone);
            assert!(filled(&gone, 0), "{mode} {exit} left");
        }
    }
}
