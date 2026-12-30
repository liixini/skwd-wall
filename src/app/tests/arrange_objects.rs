use super::*;
use crate::app::update::arrange::placement;
use crate::contracts::settings::SettingsSource;
use crate::frontend::arrange::{ArrangeMsg, Object, StudioMsg, Target};
use crate::frontend::settings::{ActionId, SHADER_FAMILY_KEY, SettingsMsg, StudioCard};
use skwd_config::keys::{drawing, filter_bar as bar, selector, semantic, transition};

const SETTLE: usize = 240;
const SCREEN: (f32, f32) = (1366.0, 768.0);

fn open(object: Object) -> App {
    let mut app = app_from(json!({ "components": { "wallpaperSelector": {} } }));
    app.scene.viewport = SCREEN;
    let _ = update(&mut app, Message::Arrange(ArrangeMsg::Begin));
    run_frames(&mut app, SETTLE);
    studio(&mut app, StudioMsg::Object(object));
    app
}

fn set(app: &mut App, message: SettingsMsg) {
    let _ = update(app, Message::Settings(message));
}

fn typed(app: &mut App, path: &str, value: &str) {
    set(app, SettingsMsg::Input(path.to_owned(), value.to_owned()));
    set(app, SettingsMsg::Commit);
}

fn studio(app: &mut App, message: StudioMsg) {
    let _ = update(app, Message::Arrange(ArrangeMsg::Studio(message)));
}

fn cards(app: &App) -> &[StudioCard] {
    &app.panels.arrange.as_ref().unwrap().editor.studio.cards
}

fn titles(app: &App) -> Vec<&str> {
    cards(app).iter().map(|card| card.title.as_str()).collect()
}

fn found<'a>(app: &'a App, path: &str) -> &'a crate::frontend::settings::StudioSetting {
    let mut settings = cards(app).iter().flat_map(|card| &card.settings);
    settings.find(|setting| setting.row.control.path() == Some(path)).expect("setting")
}

fn switched(app: &App, path: &str) -> bool {
    found(app, path).row.control.switched_on().expect("switch")
}

fn changes(app: &App) -> usize {
    app.panels.arrange.as_ref().unwrap().changes
}

fn bands(app: &App) -> usize {
    SettingsSource::array_len(&app.config, bar::RESOLUTION_PRESETS)
}

#[test]
fn objects_list_cards() {
    for (object, expected) in [
        (Object::Bar, vec!["Look", "Placement", "Buttons", "Order on the bar", "Size filter"]),
        (Object::Search, vec!["Panel", "Placement", "Find by description"]),
        (
            Object::Transitions,
            vec![
                "Change effect",
                "Getting wallpapers ready",
                "Drawing",
                "Effect colours of every transition",
                "Screens",
                "Advanced",
            ],
        ),
    ] {
        let app = open(object);
        assert_eq!(titles(&app), expected);
    }
}

#[test]
fn bar_offset_redraws() {
    let mut app = open(Object::Bar);
    let before = placement::rect(&app, Target::Bar);
    typed(&mut app, bar::OFFSET_X, "-40");
    assert_eq!(app.config.num_path(bar::OFFSET_X), -40.0);
    assert_eq!(placement::rect(&app, Target::Bar).x, before.x - 40.0);
    assert_eq!(changes(&app), 1);
}

#[test]
fn bar_offset_clamps() {
    let mut app = open(Object::Bar);
    typed(&mut app, bar::OFFSET_Y, "1900");
    let rect = placement::rect(&app, Target::Bar);
    assert!(rect.y + rect.height <= SCREEN.1, "{rect:?}");
    let stored = app.config.num_path(bar::OFFSET_Y);
    assert!(stored < 1900.0 && f64::from(rect.y) <= f64::from(SCREEN.1), "{stored}");
    typed(&mut app, bar::OFFSET_Y, "1950");
    assert_eq!(app.config.num_path(bar::OFFSET_Y), stored);
}

#[test]
fn bar_left_needs_free() {
    let mut app = open(Object::Bar);
    let reason = found(&app, bar::POSITION_X).reason.clone();
    assert_eq!(reason.as_deref(), Some("turn on Place bar independently"));
    set(&mut app, SettingsMsg::Toggle(bar::POSITION_ENABLED.to_owned(), true));
    assert!(found(&app, bar::POSITION_X).reason.is_none());
}

#[test]
fn buttons_grouped() {
    let app = open(Object::Bar);
    let buttons = &cards(&app)[2];
    let heads: Vec<&str> =
        buttons.settings.iter().filter_map(|setting| setting.head.as_deref()).collect();
    assert_eq!(heads, ["Filters", "Sort", "Actions", "Display"]);
    let named: Vec<&str> =
        buttons.settings.iter().map(|setting| setting.row.title.as_str()).collect();
    for name in ["Images", "Videos", "Wallpaper Engine", "All", "Newest", "Folder filter"] {
        assert!(named.contains(&name), "{name}");
    }
}

#[test]
fn button_switch_hides() {
    let mut app = open(Object::Bar);
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_RANDOM.to_owned(), false));
    assert!(!app.config.filter_show("random"));
    assert!(!switched(&app, bar::SHOW_RANDOM));
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_RANDOM.to_owned(), true));
    assert!(app.config.filter_show("random"));
}

#[test]
fn hidden_button_returns() {
    let mut app = open(Object::Bar);
    app.config.set_key(bar::HIDDEN_BUTTONS, json!("favourites,random"));
    studio(&mut app, StudioMsg::Object(Object::Bar));
    assert!(!switched(&app, bar::SHOW_FAVOURITES));
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_FAVOURITES.to_owned(), true));
    assert_eq!(app.config.filter_bar_hidden_buttons(), ["random"]);
    assert!(switched(&app, bar::SHOW_FAVOURITES));
}

#[test]
fn legacy_colours_return() {
    let mut app = open(Object::Bar);
    let swatches: Vec<String> = (0..12).map(|at| format!("color:{at}")).collect();
    app.config.set_key(bar::SHOW_COLORS, json!(false));
    app.config.set_key(bar::HIDDEN_BUTTONS, json!(format!("{},color:clear", swatches.join(","))));
    studio(&mut app, StudioMsg::Object(Object::Bar));
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_COLORS.to_owned(), true));
    assert!(app.config.filter_show("colors"));
    assert!(app.config.filter_bar_hidden_buttons().is_empty());
}

#[test]
fn type_chip_switch() {
    let mut app = open(Object::Bar);
    let path = format!("{}video", crate::contracts::settings::SHOW_TYPE_PREFIX);
    set(&mut app, SettingsMsg::Toggle(path.clone(), false));
    assert!(!app.config.flag_default_true(&path));
    assert!(!switched(&app, &path));
}

#[test]
fn size_bands_edit() {
    let mut app = open(Object::Bar);
    let start = bands(&app);
    set(&mut app, SettingsMsg::Run(ActionId::CreateResolutionPresetBand("custom")));
    assert_eq!(bands(&app), start + 1);
    let name = format!("{}.{start}.label", bar::RESOLUTION_PRESETS);
    assert!(found(&app, &name).head.is_some());
    typed(&mut app, &name, "Wide screens");
    assert_eq!(app.config.str_path(&name), "Wide screens");
    let sizes = cards(&app).iter().find(|card| card.key == "studio-card-sizes").cloned();
    let said = sizes.expect("sizes").settings[0].row.title.clone();
    assert!(said.contains("Wide screens"), "{said}");
    set(&mut app, SettingsMsg::Run(ActionId::RemoveResolutionPreset(start as u16)));
    assert_eq!(bands(&app), start);
}

#[test]
fn bar_reset_defaults() {
    let mut app = open(Object::Bar);
    typed(&mut app, bar::OFFSET_X, "-30");
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_RANDOM.to_owned(), false));
    app.config.set_key(bar::HIDDEN_BUTTONS, json!("favourites"));
    studio(&mut app, StudioMsg::Reset);
    assert_eq!(app.config.num_path(bar::OFFSET_X), 0.0);
    assert!(app.config.filter_show("random"));
    assert!(app.config.filter_bar_hidden_buttons().is_empty());
}

#[test]
fn bar_cancel_restores() {
    let mut app = open(Object::Bar);
    typed(&mut app, bar::OFFSET_X, "-30");
    set(&mut app, SettingsMsg::Toggle(bar::SHOW_RANDOM.to_owned(), false));
    assert_eq!(changes(&app), 2);
    studio(&mut app, StudioMsg::Cancel);
    run_frames(&mut app, SETTLE);
    assert_eq!(app.config.num_path(bar::OFFSET_X), 0.0);
    assert!(app.config.filter_show("random"));
}

#[test]
fn search_width_redraws() {
    let mut app = open(Object::Search);
    typed(&mut app, selector::TAG_CLOUD_WIDTH, "400");
    assert_eq!(app.config.num_path(selector::TAG_CLOUD_WIDTH), 400.0);
    let width = placement::rect(&app, Target::Search).width;
    typed(&mut app, selector::TAG_CLOUD_WIDTH, "700");
    assert!(placement::rect(&app, Target::Search).width > width);
}

#[test]
fn search_offset_clamps() {
    let mut app = open(Object::Search);
    typed(&mut app, selector::TAG_CLOUD_OFFSET_X, "-1900");
    assert_eq!(placement::rect(&app, Target::Search).x, 0.0);
    assert!(app.config.num_path(selector::TAG_CLOUD_OFFSET_X) > -1900.0);
}

#[test]
fn looks_at_needs_describe() {
    let mut app = open(Object::Search);
    assert!(found(&app, semantic::INDEX_PROFILE).reason.is_none());
    set(&mut app, SettingsMsg::Toggle(semantic::ENABLED.to_owned(), false));
    let reason = found(&app, semantic::INDEX_PROFILE).reason.clone();
    assert_eq!(reason.as_deref(), Some("turn on Find by describing a wallpaper"));
}

#[test]
fn effect_pick_plays() {
    let mut app = open(Object::Transitions);
    assert!(!app.wants_transition_preview());
    set(&mut app, SettingsMsg::Pick(SHADER_FAMILY_KEY.to_owned(), String::from("fade")));
    let shader = app.config.str_path(transition::SHADER);
    assert_eq!(crate::contracts::settings::transitions::family_of(&shader).key(), "fade");
    assert!(app.wants_transition_preview());
    studio(&mut app, StudioMsg::Object(Object::Picker));
    assert!(!app.wants_transition_preview());
}

#[test]
fn play_starts_transition() {
    let mut app = open(Object::Transitions);
    studio(&mut app, StudioMsg::Play);
    assert!(app.wants_transition_preview());
}

#[test]
fn play_runs_once() {
    let mut app = open(Object::Transitions);
    let _ = crate::infrastructure::handoff::take();
    studio(&mut app, StudioMsg::Play);
    assert!(app.studio_plays());
    run_frames(&mut app, 1);
    let handed = crate::infrastructure::handoff::take();
    assert!(handed.contains(&crate::infrastructure::handoff::Handoff::TransitionPreview));
    assert!(!app.studio_plays());
    assert!(app.panels.transition_preview.handle.is_none());
}

#[test]
fn preview_fills_stage() {
    let mut app = open(Object::Transitions);
    let [wide, high] = crate::app::update::arrange::preview_size(&app).expect("studio open");
    let stage = crate::frontend::arrange::stage(
        [SCREEN.0, SCREEN.1],
        &app.panels.arrange.as_ref().unwrap().editor.studio,
        app.config.ui_scale(),
    );
    let [width, height] = stage.desktop([SCREEN.0, SCREEN.1]);
    assert_eq!([wide, high], [width.round() as u32, height.round() as u32]);
    studio(&mut app, StudioMsg::Panel);
    let [wider, _] = crate::app::update::arrange::preview_size(&app).expect("studio open");
    assert!(wider > wide);
}

#[test]
fn transitions_reset() {
    let mut app = open(Object::Transitions);
    let duration = app.config.num_path(transition::DURATION_MS);
    let shader = app.config.str_path(transition::SHADER);
    let battery = app.config.flag_default_config(drawing::ON_BATTERY);
    typed(&mut app, transition::DURATION_MS, "2400");
    set(&mut app, SettingsMsg::Toggle(drawing::ON_BATTERY.to_owned(), !battery));
    set(&mut app, SettingsMsg::Pick(SHADER_FAMILY_KEY.to_owned(), String::from("wipe")));
    assert_eq!(changes(&app), 3);
    studio(&mut app, StudioMsg::Reset);
    assert_eq!(app.config.num_path(transition::DURATION_MS), duration);
    assert_eq!(app.config.flag_default_config(drawing::ON_BATTERY), battery);
    assert_eq!(app.config.str_path(transition::SHADER), shader);
}

#[test]
fn colours_need_effect() {
    let mut app = open(Object::Transitions);
    set(&mut app, SettingsMsg::Pick(transition::SHADER.to_owned(), String::from("fade")));
    let colours = cards(&app)[0].settings.last().expect("colours").clone();
    assert_eq!(colours.row.title, "Effect colours");
    assert_eq!(colours.reason.as_deref(), Some("pick an effect with its own colours"));
}

#[test]
fn main_display_blank() {
    let app = open(Object::Transitions);
    let primary = found(&app, transition::SAND_PRIMARY);
    assert_eq!(primary.row.look.blank.as_deref(), Some("first available"));
}

#[test]
fn second_band_adds() {
    let mut app = open(Object::Bar);
    let start = bands(&app);
    set(&mut app, SettingsMsg::Run(ActionId::CreateResolutionPresetBand("fhd")));
    set(&mut app, SettingsMsg::Run(ActionId::CreateResolutionPresetBand("4k")));
    assert_eq!(bands(&app), start + 2);
}

fn exact(app: &App) -> crate::frontend::settings::StudioSetting {
    let change = &cards(app)[0].settings;
    let found =
        change.iter().find(|setting| setting.row.control.path() == Some(transition::SHADER));
    found.expect("exact effect").clone()
}

fn choices(setting: &crate::frontend::settings::StudioSetting) -> Vec<String> {
    match &setting.row.control {
        crate::frontend::settings::Control::Dropdown { options, .. } => {
            options.iter().map(|(value, _)| value.clone()).collect()
        }
        _ => Vec::new(),
    }
}

#[test]
fn exact_effect_writes() {
    let mut app = open(Object::Transitions);
    set(&mut app, SettingsMsg::Pick(SHADER_FAMILY_KEY.to_owned(), String::from("wipe")));
    studio(&mut app, StudioMsg::Object(Object::Picker));
    studio(&mut app, StudioMsg::Object(Object::Transitions));
    assert!(!app.wants_transition_preview());
    let exact = exact(&app);
    assert_eq!(exact.row.title, "Exact effect");
    assert_eq!(exact.row.control.path(), Some(transition::SHADER));
    let other = choices(&exact).into_iter().nth(1).expect("second effect");
    set(&mut app, SettingsMsg::Pick(transition::SHADER.to_owned(), other.clone()));
    assert_eq!(app.config.str_path(transition::SHADER), other);
    assert!(app.wants_transition_preview());
}

#[test]
fn exact_follows_family() {
    use crate::contracts::settings::transitions::family_of;
    let mut app = open(Object::Transitions);
    for family in ["fade", "wipe"] {
        set(&mut app, SettingsMsg::Pick(SHADER_FAMILY_KEY.to_owned(), family.to_owned()));
        let listed = choices(&exact(&app));
        assert!(!listed.is_empty(), "{family}");
        assert!(listed.iter().all(|shader| family_of(shader).key() == family), "{family}");
    }
}

#[test]
fn random_exact_inactive() {
    let mut app = open(Object::Transitions);
    set(&mut app, SettingsMsg::Pick(SHADER_FAMILY_KEY.to_owned(), String::from("random")));
    let exact = exact(&app);
    assert_eq!(exact.row.title, "Exact effect");
    assert_eq!(exact.reason.as_deref(), Some("random each time, pick an effect other than Random"));
}

#[test]
fn custom_colours_inline() {
    use paper_control::transitions::{PHOTO_CUTOUT, colourable};
    let mut app = open(Object::Transitions);
    set(&mut app, SettingsMsg::Pick(transition::SHADER.to_owned(), PHOTO_CUTOUT.to_owned()));
    let slots = colourable(PHOTO_CUTOUT).expect("colourable").slots;
    let tail = |app: &App| {
        let settings = &cards(app)[0].settings;
        settings[settings.len() - slots.len()..].to_vec()
    };
    for slot in tail(&app) {
        assert_eq!(slot.reason.as_deref(), Some("pick Custom effect colours"));
    }
    let source = crate::contracts::settings::colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE);
    set(&mut app, SettingsMsg::Pick(source, String::from("custom")));
    let pickers = tail(&app);
    assert!(pickers.iter().all(|slot| slot.reason.is_none()));
    let path = pickers[0].row.control.path().expect("picker").to_owned();
    let before = changes(&app);
    set(&mut app, SettingsMsg::Colour(path.clone(), String::from("#112233")));
    set(&mut app, SettingsMsg::ColourCommit(path.clone()));
    assert_eq!(app.config.str_path(&path).to_lowercase(), "#112233");
    assert!(changes(&app) > before);
}

#[test]
fn colour_closes_open_field() {
    use crate::frontend::settings::{Control, TokenSide, token_key};
    use paper_control::transitions::PHOTO_CUTOUT;
    let mut app = open(Object::Transitions);
    set(&mut app, SettingsMsg::Pick(transition::SHADER.to_owned(), PHOTO_CUTOUT.to_owned()));
    let source = crate::contracts::settings::colour_key(PHOTO_CUTOUT, transition::COLOR_SOURCE);
    set(&mut app, SettingsMsg::Pick(source, String::from("custom")));
    let controls: Vec<Control> =
        cards(&app)[0].settings.iter().map(|it| it.row.control.clone()).collect();
    let field = controls.iter().find_map(|control| match control {
        Control::Number { key, .. } => Some(key.clone()),
        _ => None,
    });
    let colour = controls.iter().find_map(|control| match control {
        Control::Colour { path, .. } => Some(path.clone()),
        _ => None,
    });
    let (field, colour) = (field.expect("number"), colour.expect("colour"));
    set(&mut app, SettingsMsg::EditToken(token_key(&field, 0, TokenSide::Body), field.clone()));
    assert!(app.panels.settings.edit.is_some());
    let wheel = token_key(&colour, 0, TokenSide::Body);
    set(&mut app, SettingsMsg::OpenPop(wheel));
    assert_eq!(app.panels.settings.edit, None);
    assert_eq!(app.panels.settings.pop, Some(wheel));
}

#[test]
fn order_names_sorts() {
    let app = open(Object::Bar);
    let order = cards(&app).iter().find(|card| card.key == "studio-group-order").expect("order");
    let titles: Vec<&str> = order.settings.iter().map(|row| row.row.title.as_str()).collect();
    assert!(titles.iter().any(|title| title.starts_with("Sort: ")), "{titles:?}");
    assert!(!titles.contains(&"Newest"), "{titles:?}");
}
