use super::*;
use crate::app::update::arrange::placement;
use crate::domain::strand::Rect;
use crate::frontend::arrange::{ArrangeMsg, Object, StudioMsg, Target};
use crate::frontend::settings::{ActionId, SettingsMsg};
use crate::frontend::strand::tokens::FRAME;
use skwd_config::picker_layout::Size;

const LOWEST: (f32, f32) = (1366.0, 768.0);
const DESIGN: (f32, f32) = (1920.0, 1080.0);
const SETTLE: usize = 150;
const OUT: &str = "SKWD_REACH_OUT";
const LARGE: f32 = 1.5;

fn edit(app: &mut App, message: ArrangeMsg) {
    let _ = update(app, Message::Arrange(message));
    refresh_arrange_outputs(app);
}

fn settle(app: &mut App) {
    run_frames(app, SETTLE);
}

fn open_at(viewport: (f32, f32), scale: f32) -> App {
    let mut app = test_app();
    app.scene.viewport = viewport;
    app.config.set_key(skwd_config::keys::general::UI_SCALE, json!(scale));
    app.config.select_layout_output(
        Some(String::from("DP-1")),
        Size { width: viewport.0, height: viewport.1 },
    );
    app.runtime_state.picker_output = Some(String::from("DP-1"));
    app.daemon.output_statuses = vec![crate::contracts::daemon::OutputStatus {
        name: String::from("DP-1"),
        target: String::from("DP-1"),
        connected: true,
        width: viewport.0 as i32,
        height: viewport.1 as i32,
        logical_width: viewport.0 as i32,
        logical_height: viewport.1 as i32,
        ..crate::contracts::daemon::OutputStatus::default()
    }];
    edit(&mut app, ArrangeMsg::Begin);
    settle(&mut app);
    app
}

fn rect(app: &App, target: Target) -> Rect {
    let rect = placement::rect(app, target);
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

fn framed(rect: Rect) -> Rect {
    rect.padded(FRAME.widget_pad + FRAME.gem * FRAME.gem_grow)
}

#[test]
fn floats_clear_panel() {
    let mut faults = Vec::new();
    for language in crate::i18n::LANGUAGES {
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(language.tag, || {
            for scale in [1.0, LARGE] {
                let app = open_at(LOWEST, scale);
                let found = [
                    ("arrange", rect(&app, Target::Arrange)),
                    ("swatch", rect(&app, Target::Swatch)),
                    ("search", rect(&app, Target::Search)),
                ];
                for (index, (name, one)) in found.iter().enumerate() {
                    for (other, two) in &found[index + 1..] {
                        if framed(*one).overlaps(framed(*two)) {
                            faults.push(format!("{} x{scale}: {name} on {other}", language.tag));
                        }
                    }
                }
            }
        });
    }
    assert!(faults.is_empty(), "{} faults\n{}", faults.len(), faults.join("\n"));
}

fn shoot(app: &mut App, out: &str, name: &str) {
    std::sync::Arc::make_mut(&mut app.scene.render).vis = 1.0;
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let path = format!("{out}/{name}.png");
    let app = &*app;
    crate::frontend::headless::capture(size, crate::frontend::ui::UI_FONT, &path, || {
        crate::app::view::view_single(app)
    });
}

const FILES: &str = "SKWD_REACH_FILES";
const STYLES: [(&str, &str, Option<(&str, bool)>); 7] = [
    ("slices", "slices", None),
    ("hand", "hand", None),
    ("sandy", "sandy", None),
    ("wall-round", "wall", Some(("round", true))),
    ("wall-separate", "wall", Some(("round", false))),
    ("lighthouse", "lighthouse", None),
    ("bias", "bias", None),
];

fn land(app: &mut App, rx: &mut Wakes) {
    run_frames(app, SETTLE);
    while app.scene.sharp_in_flight() {
        let wake = super::sharp_wake(rx);
        let _ = update(app, Message::Daemon(wake));
    }
    run_frames(app, SETTLE);
}

type Wakes = futures_channel::mpsc::UnboundedReceiver<crate::infrastructure::runtime::Wake>;

fn shelved(list: &str) -> (App, Wakes) {
    let (mut app, rx) = super::bias_render::library(list, LOWEST);
    app.config.set_screen_width(LOWEST.0);
    let thumbs = list.lines().filter_map(|line| line.split('\t').nth(2));
    edit_catalog(&mut app, |catalog| {
        for (item, thumb) in catalog.items.iter_mut().zip(thumbs) {
            thumb.clone_into(&mut item.thumb);
        }
    });
    app.refilter();
    app.daemon.current_wallpaper_art =
        list.lines().next().and_then(|line| line.split('\t').next()).map(str::to_owned);
    (app, rx)
}

fn staged(list: &str, mode: &str, corners: Option<(&str, bool)>) -> App {
    let (mut app, mut rx) = shelved(list);
    let _ = update(&mut app, Message::SetViewMode(mode.into()));
    if let Some((style, same)) = corners {
        let keys = skwd_config::corners::GRID;
        app.config.set_key(keys.style, json!(style));
        app.config.set_key(keys.all, json!(10));
        app.config.set_key(keys.same, json!(same));
        for (at, key) in keys.values.into_iter().enumerate() {
            app.config.set_key(key, json!(4 + 8 * at));
        }
    }
    app.apply_layout();
    land(&mut app, &mut rx);
    edit(&mut app, ArrangeMsg::Begin);
    land(&mut app, &mut rx);
    app
}

const BANDS: [ActionId; 2] =
    [ActionId::CreateResolutionPresetBand("fhd"), ActionId::CreateResolutionPresetBand("4k")];
const OBJECTS: [(&str, Object, Option<&str>); 6] = [
    ("bar", Object::Bar, None),
    ("bar-buttons", Object::Bar, Some("button")),
    ("bar-sizes", Object::Bar, Some("size")),
    ("search-panel", Object::Search, None),
    ("transitions", Object::Transitions, None),
    ("transitions-ready", Object::Transitions, Some("ready")),
];

#[test]
#[ignore = "manual offscreen render of Layout"]
fn render_studio() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    for tag in ["en-US", "ar-SA"] {
        let language = crate::i18n::LANGUAGES.iter().find(|language| language.tag == tag).unwrap();
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(tag, || {
            for (name, mode, corners) in STYLES {
                let mut app = staged(&list, mode, corners);
                shoot(&mut app, &out, &format!("{tag}-{name}"));
                if corners.is_some() {
                    let query = crate::i18n::tr("studio-card-corners").to_owned();
                    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Search(query)));
                    settle(&mut app);
                    shoot(&mut app, &out, &format!("{tag}-{name}-corners"));
                }
            }
            let mut app = staged(&list, "slices", None);
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Search(String::from("round"))));
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-search"));
            for (name, object, query) in OBJECTS {
                let mut app = staged(&list, "slices", None);
                edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(object)));
                for band in BANDS.iter().filter(|_| object == Object::Bar) {
                    let _ = update(&mut app, Message::Settings(SettingsMsg::Run(band.clone())));
                }
                if let Some(query) = query {
                    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Search(query.to_owned())));
                }
                settle(&mut app);
                shoot(&mut app, &out, &format!("{tag}-{name}"));
            }
        });
    }
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    crate::i18n::with_language("en-US", || {
        let mut app = open_at(DESIGN, 1.0);
        let picker = placement::rect(&app, Target::Picker);
        let from = [picker.x + 1.0, picker.center().y];
        edit(&mut app, ArrangeMsg::Pointer(crate::frontend::arrange::Pointer::Press(from)));
        edit(
            &mut app,
            ArrangeMsg::Pointer(crate::frontend::arrange::Pointer::Move([
                from[0] - 200.0,
                from[1] + 60.0,
            ])),
        );
        settle(&mut app);
        shoot(&mut app, &out, "en-US-design-drag");
        edit(
            &mut app,
            ArrangeMsg::Pointer(crate::frontend::arrange::Pointer::Release([
                from[0] - 200.0,
                from[1] + 60.0,
            ])),
        );
        settle(&mut app);
        shoot(&mut app, &out, "en-US-design");
    });
}

const HIT: &str = "frames per second";
const TALL: (f32, f32) = (1366.0, 2400.0);
const SHOWN: [&str; 3] = ["en-US", "ar-SA", "ja-JP"];

fn custom_colours(app: &mut App) {
    use paper_control::transitions::PHOTO_CUTOUT;
    use skwd_config::keys::transition;
    let shader = SettingsMsg::Pick(transition::SHADER.to_owned(), PHOTO_CUTOUT.to_owned());
    let _ = update(app, Message::Settings(shader));
    let source = skwd_config::colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE);
    let _ = update(app, Message::Settings(SettingsMsg::Pick(source, String::from("custom"))));
}

#[test]
#[ignore = "manual offscreen render of search routing and translated Layout"]
fn render_routes() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    for tag in SHOWN {
        let language = crate::i18n::LANGUAGES.iter().find(|language| language.tag == tag).unwrap();
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(tag, || {
            let (mut app, mut rx) = shelved(&list);
            land(&mut app, &mut rx);
            let _ = update(&mut app, Message::ToggleSettings);
            let _ = update(&mut app, Message::Settings(SettingsMsg::SearchOpen));
            let query = if tag == SHOWN[0] {
                HIT.to_owned()
            } else {
                crate::i18n::tr("studio-row-frame-rate").to_owned()
            };
            let _ = update(&mut app, Message::Settings(SettingsMsg::SearchInput(query)));
            let hit =
                app.panels.settings.search_results.iter().position(|hit| hit.studio.is_some());
            app.panels.settings.search_at = hit;
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-search-hit"));
            let activate = SettingsMsg::Key(crate::frontend::settings::SettingsKey::Activate);
            let _ = update(&mut app, Message::Settings(activate));
            land(&mut app, &mut rx);
            shoot(&mut app, &out, &format!("{tag}-search-opened"));
            let mut app = staged(&list, "slices", None);
            shoot(&mut app, &out, &format!("{tag}-inspector-picker"));
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Transitions)));
            custom_colours(&mut app);
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-transitions-custom"));
        });
    }
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
}

fn pick(app: &mut App, path: &str, value: &str) {
    let _ = update(app, Message::Settings(SettingsMsg::Pick(path.to_owned(), value.to_owned())));
}

fn found_card(app: &mut App, card: &'static str) {
    let query = crate::i18n::tr(card).to_owned();
    edit(app, ArrangeMsg::Studio(StudioMsg::Search(query)));
    settle(app);
}

fn gpu_first(app: &mut App) {
    app.daemon.drawing = Some(wall_proto::drawing::Status {
        pack: wall_proto::drawing::PackState::Available,
        policy: wall_proto::drawing::PackPolicy { gpu_first: true, ..Default::default() },
        ..Default::default()
    });
}

fn fallback_colours(app: &mut App) {
    use paper_control::transitions::SUNLIT_ARCADE;
    use skwd_config::keys::{drawing, transition};
    let drawn = crate::contracts::settings::transitions::DRAWING;
    app.config.set_key(transition::SHADER, json!(drawn));
    app.config.set_key(transition::OTHERWISE, json!(SUNLIT_ARCADE));
    app.config.set_key(drawing::SCOPE, json!(drawing::SCOPE_VIEW));
    app.theme.colors = None;
}

#[test]
#[ignore = "manual offscreen render of the picker visuals that left settings"]
fn render_visuals() {
    use skwd_config::keys::{filter_bar, motion, selector};
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    for tag in SHOWN {
        let language = crate::i18n::LANGUAGES.iter().find(|language| language.tag == tag).unwrap();
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(tag, || {
            let mut app = staged(&list, "slices", None);
            pick(&mut app, motion::LAUNCH_SPEED, "slow");
            found_card(&mut app, "studio-card-opening");
            shoot(&mut app, &out, &format!("{tag}-opening"));
            let mut app = staged(&list, "slices", None);
            let framed = selector::FRAME_ENABLED.to_owned();
            let _ = update(&mut app, Message::Settings(SettingsMsg::Toggle(framed, true)));
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-placement"));
            found_card(&mut app, "studio-card-placement");
            shoot(&mut app, &out, &format!("{tag}-placement-rows"));
            let mut app = staged(&list, "hand", None);
            pick(&mut app, filter_bar::STYLE_HAND, "hex");
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Bar)));
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-bar-look"));
            let mut app = staged(&list, "hand", None);
            found_card(&mut app, "studio-card-opening");
            shoot(&mut app, &out, &format!("{tag}-hand"));
            let mut app = staged(&list, "sandy", None);
            found_card(&mut app, "studio-card-size");
            shoot(&mut app, &out, &format!("{tag}-sandy"));
            let mut app = staged(&list, "slices", None);
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Search)));
            let fixed = selector::TAG_CLOUD_POSITION_ENABLED.to_owned();
            let _ = update(&mut app, Message::Settings(SettingsMsg::Toggle(fixed, true)));
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-search-spot"));
            let mut app = staged(&list, "slices", None);
            gpu_first(&mut app);
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Transitions)));
            found_card(&mut app, "studio-card-advanced");
            shoot(&mut app, &out, &format!("{tag}-memory"));
            let mut app = staged(&list, "slices", None);
            fallback_colours(&mut app);
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Transitions)));
            settle(&mut app);
            shoot(&mut app, &out, &format!("{tag}-colours"));
            found_card(&mut app, "studio-card-ready");
            shoot(&mut app, &out, &format!("{tag}-ready"));
            let mut app = staged(&list, "slices", None);
            app.scene.viewport = TALL;
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Bar)));
            found_card(&mut app, "studio-card-buttons");
            shoot(&mut app, &out, &format!("{tag}-bar-order"));
            let mut app = staged(&list, "slices", None);
            custom_colours(&mut app);
            pick(&mut app, skwd_config::keys::transition::SHADER, "crossfade");
            edit(&mut app, ArrangeMsg::Studio(StudioMsg::Object(Object::Transitions)));
            for (card, name) in [
                ("studio-card-drawing", "drawing"),
                ("studio-card-every-colours", "every-colours"),
                ("studio-card-screens", "screens"),
            ] {
                found_card(&mut app, card);
                shoot(&mut app, &out, &format!("{tag}-{name}"));
            }
        });
    }
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
}

#[test]
#[ignore = "requires Vulkan adapter"]
fn headless_requests_bc() {
    let bc = wgpu::Features::TEXTURE_COMPRESSION_BC;
    let offered = bc | wgpu::Features::DEPTH_CLIP_CONTROL;
    assert_eq!(crate::frontend::headless::features(offered, true), bc);
    assert_eq!(crate::frontend::headless::features(offered, false), wgpu::Features::empty());
    assert_eq!(
        crate::frontend::headless::features(wgpu::Features::empty(), true),
        wgpu::Features::empty()
    );
}

#[test]
#[ignore = "manual offscreen render of saved layouts in the Style card"]
fn render_layouts() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    crate::i18n::with_language("en-US", || {
        let mut app = staged(&list, "slices", None);
        let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SaveLayoutAs)));
        refresh_arrange_outputs(&mut app);
        settle(&mut app);
        shoot(&mut app, &out, "style-saved");
        let count = skwd_config::keys::selector::VISIBLE_COUNT.to_owned();
        let _ = update(&mut app, Message::Settings(SettingsMsg::Input(count, String::from("9"))));
        let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
        refresh_arrange_outputs(&mut app);
        settle(&mut app);
        shoot(&mut app, &out, "style-changed");
        let premade = crate::frontend::settings::PREMADE_KEY.to_owned();
        let _ = update(&mut app, Message::Settings(SettingsMsg::Pick(premade, String::from("1"))));
        settle(&mut app);
        shoot(&mut app, &out, "style-modal");
    });
    crate::i18n::with_language("en-US", || {
        crate::i18n::with_pseudo(|| {
            let mut app = staged(&list, "slices", None);
            let _ = update(&mut app, Message::Settings(SettingsMsg::Run(ActionId::SaveLayoutAs)));
            refresh_arrange_outputs(&mut app);
            settle(&mut app);
            shoot(&mut app, &out, "pseudo-style");
        });
    });
}

#[test]
fn first_edit_counts_one() {
    let mut app = open_at(LOWEST, 1.0);
    let before = crate::app::update::arrange::snapshot(&app);
    assert!(app.config.layout_outputs().is_empty());
    let _ = update(
        &mut app,
        Message::Settings(SettingsMsg::Input(
            skwd_config::keys::filter_bar::OFFSET_X.to_owned(),
            String::from("-40"),
        )),
    );
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    assert_eq!(app.panels.arrange.as_ref().unwrap().changes, 1);
    edit(&mut app, ArrangeMsg::Studio(StudioMsg::Cancel));
    settle(&mut app);
    assert!(app.panels.arrange.is_none());
    assert_eq!(crate::app::update::arrange::snapshot(&app), before);
}

fn native(app: &mut App) {
    let hex = |raw| crate::frontend::theme::parse_hex(raw).expect("hex");
    let palette = &mut app.theme.palette;
    palette.primary = hex("#bfe3fa");
    palette.primary_text = hex("#0c1115");
    palette.surface = hex("#0d1114");
    palette.surface_text = hex("#e9eef2");
    palette.surface_container = hex("#141a1f");
    palette.background = hex("#10161b");
    palette.outline = hex("#93a0aa");
    palette.error = hex("#f29a84");
}

const TOPICS: [(&str, Object, &str); 23] = [
    ("picker-size", Object::Picker, "studio-card-size"),
    ("picker-style", Object::Picker, "studio-card-style"),
    ("picker-placement", Object::Picker, "studio-card-placement"),
    ("picker-cards", Object::Picker, "studio-card-cards"),
    ("picker-previews", Object::Picker, "studio-card-previews"),
    ("picker-corners", Object::Picker, "studio-card-corners"),
    ("picker-opening", Object::Picker, "studio-card-opening"),
    ("picker-movement", Object::Picker, "studio-card-movement"),
    ("picker-flip", Object::Picker, "studio-card-flip"),
    ("bar-look", Object::Bar, "studio-card-bar-look"),
    ("bar-placement", Object::Bar, "studio-card-placement"),
    ("bar-buttons", Object::Bar, "studio-card-buttons"),
    ("bar-order", Object::Bar, "studio-group-order"),
    ("bar-sizes", Object::Bar, "studio-card-sizes"),
    ("search-panel", Object::Search, "studio-card-search-panel"),
    ("search-placement", Object::Search, "studio-card-placement"),
    ("search-describe", Object::Search, "studio-card-describe"),
    ("trans-change", Object::Transitions, "studio-card-change"),
    ("trans-ready", Object::Transitions, "studio-card-ready"),
    ("trans-drawing", Object::Transitions, "studio-card-drawing"),
    ("trans-colours", Object::Transitions, "studio-card-every-colours"),
    ("trans-screens", Object::Transitions, "studio-card-screens"),
    ("trans-advanced", Object::Transitions, "studio-card-advanced"),
];
const SANDY_TOPICS: [&str; 6] = ["sand", "swap", "ring", "quality", "size", "movement"];

fn topic_at(app: &mut App, object: Object, key: &str) {
    edit(app, ArrangeMsg::Studio(StudioMsg::Object(object)));
    let cards = &app.panels.arrange.as_ref().unwrap().editor.studio.cards;
    let at = cards.iter().position(|card| card.key == key).expect(key);
    edit(app, ArrangeMsg::Studio(StudioMsg::Topic(at)));
    settle(app);
}

const SHOWN_EFFECT: &str = "polka-dots-curtain";
const LAYOUT: &str = "Evening";

fn staged_like_design(app: &mut App) {
    use skwd_config::corners::SLICES;
    use skwd_config::keys::{filter_bar, transition};
    app.config.set_key(transition::SHADER, json!(SHOWN_EFFECT));
    app.config.set_key(SLICES.style, json!("round"));
    app.config.set_key(SLICES.same, json!(true));
    app.config.set_key(SLICES.all, json!(16));
    let band = json!([{"label": "1440p", "orientation": "wide", "from": "2560x1440", "to": ""}]);
    app.config.set_key(filter_bar::RESOLUTION_PRESETS, band);
    let _ = update(app, Message::ToggleSettings);
    let name = SettingsMsg::Input(crate::frontend::settings::LAYOUT_NAME_KEY.into(), LAYOUT.into());
    let _ = update(app, Message::Settings(name));
    let _ = update(app, Message::Settings(SettingsMsg::Commit));
    let _ = update(app, Message::ToggleSettings);
}

fn designed(list: &str, mode: &str, changed: (&str, &str, &str)) -> App {
    let (path, before, after) = changed;
    let (mut app, mut rx) = shelved(list);
    native(&mut app);
    let _ = update(&mut app, Message::SetViewMode(mode.into()));
    app.config.set_key(path, json!(before.parse::<f64>().expect("number")));
    staged_like_design(&mut app);
    app.apply_layout();
    land(&mut app, &mut rx);
    edit(&mut app, ArrangeMsg::Begin);
    let _ =
        update(&mut app, Message::Settings(SettingsMsg::Input(path.to_owned(), after.to_owned())));
    let _ = update(&mut app, Message::Settings(SettingsMsg::Commit));
    land(&mut app, &mut rx);
    app
}

const SLANT: (&str, &str, &str) = (skwd_config::keys::selector::SKEW_OFFSET, "25", "40");
const STRANDS: (&str, &str, &str) = (skwd_config::keys::selector::SANDY_STRANDS, "18", "24");

#[test]
#[ignore = "manual offscreen render of the Layout design states"]
fn render_design() {
    let [out, files] = crate::infrastructure::tool_env::tool_env([OUT, FILES]);
    let list = std::fs::read_to_string(files).expect("file list");
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    crate::i18n::with_language("en-US", || {
        let mut app = designed(&list, "slices", SLANT);
        for (name, object, key) in TOPICS {
            topic_at(&mut app, object, key);
            shoot(&mut app, &out, &format!("A2-{name}-0"));
        }
        topic_at(&mut app, Object::Picker, "studio-card-size");
        edit(&mut app, ArrangeMsg::Studio(StudioMsg::Search(String::from("frame"))));
        settle(&mut app);
        shoot(&mut app, &out, "A2-Search-picker-size-0");
        edit(&mut app, ArrangeMsg::Studio(StudioMsg::Search(String::new())));
        edit(&mut app, ArrangeMsg::Studio(StudioMsg::Panel));
        settle(&mut app);
        shoot(&mut app, &out, "A2-Hidden-picker-size-1");
        edit(&mut app, ArrangeMsg::Studio(StudioMsg::Panel));
        let mut sandy = designed(&list, "sandy", STRANDS);
        for topic in SANDY_TOPICS {
            let key = format!("studio-card-{topic}");
            topic_at(&mut sandy, Object::Picker, &key);
            shoot(&mut sandy, &out, &format!("A2-Sandy-picker-{topic}-0"));
        }
        for (name, size, scale) in [
            ("large-2560", (2560.0, 1440.0), 1.0),
            ("portrait-1080", (1080.0, 1920.0), 1.0),
            ("scale-2", LOWEST, 2.0),
        ] {
            let mut app = open_at(size, scale);
            native(&mut app);
            topic_at(&mut app, Object::Picker, "studio-card-size");
            shoot(&mut app, &out, name);
        }
    });
}
