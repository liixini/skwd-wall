use super::*;
use crate::app::controls::{self, Effect, Field, Filter, Function, Proof, Published};
use crate::app::overlay::Overlay;
use crate::app::update::arrange::{opened_cards, spot_of};
use crate::app::view::BarExtent;
use crate::contracts::picker::Mode as DisplayMode;
use crate::domain::input::{InputAction, KeyId, KeySpec, Mods, MouseButton, Trigger};
use crate::frontend::arrange::{OBJECT_SWITCH, Object, TOPIC_SWITCH};
use crate::frontend::browser::BrowserMsg;
use crate::frontend::colour_studio::{Edit, Hit, Phase, Row, StudioMsg};
use crate::frontend::settings::control_id::action_name;
use crate::frontend::settings::{ActionId, SHADER_FAMILY_KEY, SettingsMsg, page};
use crate::frontend::ui::probe::Gesture;
use crate::infrastructure::handoff::{self, Handoff};
use iced::Task;
use iced::futures::{FutureExt, StreamExt};
use iced::widget::canvas::Program;
use skwd_config::keys::{filter_bar, selector};
use skwd_palette::studio::Area;
use std::collections::BTreeSet;

pub(super) const SETTLE_FRAMES: usize = 150;
const DRAIN_WAITS: usize = 4;
const STUDIO_DRAG: f32 = 40.0;
const STUDIO_DRAG_STEPS: usize = 4;
const STRAND_FRAMES: usize = 12;
const STRAND_DRAG: (f32, f32) = (40.0, 10.0);
const STRAND_TICK: f32 = 1.0 / 60.0;
const STRAND_OUTPUT: [f32; 2] = [1600.0, 900.0];
const NARROW_OUTPUT: [f32; 2] = [768.0, 1366.0];

const FIELDS: [Field; 12] = [
    Field::Expanded,
    Field::Section,
    Field::Tab,
    Field::KeysLit,
    Field::KeyMove,
    Field::Profile,
    Field::SemanticImport,
    Field::WeatherReview,
    Field::Sddm,
    Field::FolderUndo,
    Field::Modal,
    Field::Layout,
];

const FILTERS: [Filter; 8] = [
    Filter::Colour,
    Filter::Kind,
    Filter::Folder,
    Filter::Hidden,
    Filter::Favourites,
    Filter::Sort,
    Filter::Orientation,
    Filter::Resolution,
];

fn filter(filters: &crate::domain::library::filter::Filters, part: Filter) -> String {
    match part {
        Filter::Colour => filters.color.to_string(),
        Filter::Kind => filters.kind.clone(),
        Filter::Folder => filters.folder.clone(),
        Filter::Hidden => filters.reveal.to_string(),
        Filter::Favourites => filters.favourites_only.to_string(),
        Filter::Sort => filters.sort.clone(),
        Filter::Orientation => filters.orient.clone(),
        Filter::Resolution => filters.resolution.clone(),
    }
}

fn field(app: &App, field: Field) -> String {
    let settings = &app.panels.settings;
    match field {
        Field::Expanded => {
            let mut open: Vec<String> = settings.expanded_details.iter().cloned().collect();
            open.extend(
                settings
                    .bar_reveals
                    .iter()
                    .filter(|(_, reveal)| reveal.target > 0.5)
                    .map(|(id, _)| id.clone()),
            );
            open.sort();
            format!("{open:?}")
        }
        Field::Section => format!("{:?}", settings.open_section),
        Field::Tab => settings.tab.clone(),
        Field::KeysLit => format!("{:?}", settings.keys_lit),
        Field::KeyMove => format!("{:?}", settings.keys_moved.is_some()),
        Field::Profile => format!("{}", settings.profile),
        Field::SemanticImport => format!("{:?}", settings.model_task),
        Field::WeatherReview => format!("{:?}", settings.weather_review_category),
        Field::Sddm => format!("{} {:?}", settings.sddm_checking, settings.sddm_themes),
        Field::FolderUndo => format!("{}", settings.folder_undo.is_some()),
        Field::Modal => {
            format!("{:?}", crate::app::helpers::modal::shown(app).map(|ask| &ask.title))
        }
        Field::Layout => format!("{:?}", app.config.saved_layouts_view()),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Seen {
    overlays: Vec<Overlay>,
    widgets: bool,
    arrange: Option<(usize, usize, Option<String>, Vec<String>, Object, usize)>,
    filters: Vec<String>,
    selection: (usize, Option<usize>),
    filter_bar: bool,
    peek: Option<iced::keyboard::Key>,
    stashed: bool,
    search: (String, String),
    source: Option<String>,
    settings: String,
    fields: Vec<String>,
    armed: Option<String>,
    config: Value,
    panels: String,
}

fn panels(app: &App) -> String {
    let panels = &app.panels;
    let tags = &app.tags;
    let theme = &app.theme;
    format!(
        "{:?}",
        (
            (&panels.playlists, &panels.card_picker, &panels.transition_chooser, &panels.audio),
            (&panels.effects, &panels.schedule, &panels.theme_designer, &panels.scene_properties),
            app.source_browser.browser.as_ref(),
            (&tags.input, &tags.card_locked, tags.card_drawer_open, tags.matching_tags_open),
            (tags.sort_az, &app.library_session.filters),
            (&theme.audition_backend, theme.audition_loading, &theme.audition_previews),
            &panels.settings.bar_reveals,
            panels.colour_studio.as_ref().map(|studio| {
                format!(
                    "{:?}",
                    (
                        &studio.model,
                        (studio.group, studio.row, studio.view),
                        (&studio.naming, &studio.picking, &studio.areas),
                        (studio.saved.len(), studio.applied.is_some(), studio.pop_open()),
                    )
                )
            }),
            panels.studio_restore.is_some(),
            panels.strand.as_ref().map(|strand| {
                format!(
                    "{:?}",
                    (
                        strand.snapshot(),
                        strand.selection.id,
                        strand.spool.open,
                        strand.history.index()
                    )
                )
            }),
        )
    )
}

pub(super) fn seen(app: &App) -> Seen {
    Seen {
        overlays: Overlay::ALL.into_iter().filter(|ov| app.overlay_open(*ov)).collect(),
        widgets: app.panels.strand.is_some(),
        arrange: app.panels.arrange.as_ref().map(|session| {
            (
                session.history.index(),
                session.history.entries().len(),
                session.editor.selected().map(|target| format!("{target:?}")),
                session.editor.plates().into_iter().map(|(id, _)| id).collect(),
                session.editor.studio.object,
                session.editor.studio.topic(),
            )
        }),
        filters: FILTERS
            .into_iter()
            .map(|part| filter(&app.library_session.filters, part))
            .collect(),
        selection: (app.scene.current, app.scene.flipped()),
        filter_bar: app.chrome.filter_bar_shown(),
        peek: app.input.peek.clone(),
        stashed: app.runtime_state.stashed,
        search: (format!("{:?}", app.tags.search_mode), app.tags.tag_search.clone()),
        source: app.source_browser.browser.as_ref().map(|browser| browser.source.key().to_owned()),
        settings: format!(
            "{:?}",
            (
                &app.panels.settings.tab,
                app.panels.settings.open,
                app.panels.settings.open_section,
                app.panels.settings.pop,
                app.panels.settings.edit,
                &app.panels.settings.armed,
                app.panels.settings.input_edit.is_some(),
                app.panels.settings.keybind_capture.is_some(),
                &app.panels.settings.expanded_details,
                app.panels.settings.process_picker_open,
            )
        ),
        fields: FIELDS.into_iter().map(|which| field(app, which)).collect(),
        armed: app
            .panels
            .settings
            .armed
            .as_ref()
            .map(crate::frontend::settings::control_id::action_name),
        config: app.config.root().clone(),
        panels: panels(app),
    }
}

pub(super) struct Outcome {
    pub(super) before: Seen,
    pub(super) after: Seen,
    calls: Vec<String>,
    handed: Vec<Handoff>,
    units: usize,
}

fn flat(prefix: &str, value: &Value, out: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(map) => {
            for (key, nested) in map {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                flat(&path, nested, out);
            }
        }
        other => out.push((prefix.to_owned(), other.clone())),
    }
}

impl Outcome {
    fn changed_config(&self) -> Vec<String> {
        let (mut before, mut after) = (Vec::new(), Vec::new());
        flat("", &self.before.config, &mut before);
        flat("", &self.after.config, &mut after);
        let mut changed: Vec<String> = after
            .iter()
            .filter(|entry| !before.contains(entry))
            .chain(before.iter().filter(|entry| !after.contains(entry)))
            .map(|(path, _)| path.clone())
            .collect();
        changed.dedup();
        changed
    }

    fn downloads(&self) -> bool {
        self.calls.iter().any(|call| {
            [
                wall_proto::rpc::SOURCE_DOWNLOAD,
                wall_proto::rpc::WALLHAVEN_DOWNLOAD,
                wall_proto::rpc::STEAM_DOWNLOAD,
            ]
            .contains(&call.as_str())
        })
    }

    pub(super) fn silent(&self) -> bool {
        self.before == self.after
            && self.calls.is_empty()
            && self.handed.is_empty()
            && self.units == 0
    }

    pub(super) fn config_at(&self, path: &str) -> bool {
        skwd_config::get(&self.before.config, path) != skwd_config::get(&self.after.config, path)
    }

    pub(super) fn shows(&self, effect: &Effect) -> bool {
        let (before, after) = (&self.before, &self.after);
        match effect {
            Effect::Opens(overlay) => {
                before.overlays.contains(overlay) != after.overlays.contains(overlay)
            }
            Effect::Widgets => before.widgets != after.widgets,
            Effect::Arrange => {
                before.arrange != after.arrange
                    || self.calls.iter().any(|call| call == wall_proto::rpc::WALL_OUTPUTS)
            }
            Effect::Daemon(method) => self.calls.iter().any(|call| call == method),
            Effect::Filter(part) => {
                let at = FILTERS.iter().position(|known| known == part).expect("listed filter");
                before.filters[at] != after.filters[at]
            }
            Effect::Selection => before.selection != after.selection,
            Effect::Config(path) => self.config_at(path),
            Effect::Setting(path) | Effect::Choice(path) => self.config_at(path),
            Effect::FilterBar => before.filter_bar != after.filter_bar,
            Effect::Peek => before.peek != after.peek,
            Effect::Stash => before.stashed != after.stashed,
            Effect::Handoff(handoff) => self.handed.contains(handoff),
            Effect::Field(which) => {
                let at = FIELDS.iter().position(|known| known == which).expect("listed field");
                before.fields[at] != after.fields[at]
            }
            Effect::Arms(action) => {
                before.armed != after.armed && after.armed.as_deref() == Some(action.as_str())
            }
            Effect::Source => before.source != after.source,
            Effect::Search => before.search != after.search,
            Effect::Panel => before.panels != after.panels,
            Effect::Download => self.downloads(),
            Effect::Obtain => {
                self.downloads()
                    || self.calls.iter().any(|call| call == wall_proto::rpc::WALL_APPLY)
            }
            Effect::Unknown => false,
        }
    }
}

pub(super) fn observe(app: &mut App, press: impl FnOnce(&mut App) -> usize) -> Outcome {
    drain_calls(app);
    handoff::take();
    let before = seen(app);
    let units = press(app);
    let calls = drain_calls(app).into_iter().map(|(method, _)| method).collect();
    Outcome { before, after: seen(app), calls, handed: handoff::take(), units }
}

fn clipboard_use(task: Task<Message>) -> Option<Handoff> {
    let mut stream = iced_runtime::task::into_stream(task)?;
    let mut used = None;
    let mut waits = 0;
    while waits < DRAIN_WAITS {
        match stream.next().now_or_never() {
            Some(Some(iced_runtime::Action::Clipboard(action))) => match action {
                iced_runtime::clipboard::Action::Write { .. } => used = Some(Handoff::CopyText),
                iced_runtime::clipboard::Action::Read { .. } => used = Some(Handoff::PasteText),
            },
            Some(Some(_)) => {}
            Some(None) => break,
            None => waits += 1,
        }
    }
    used
}

pub(super) fn send(app: &mut App, message: Message) -> usize {
    let task = update(app, message);
    let units = task.units();
    if let Some(used) = clipboard_use(task) {
        handoff::intercepted(used);
    }
    units
}

pub(super) fn settle(app: &mut App) {
    let mut now = app.runtime_state.clock.now();
    tick_frames(app, &mut now, SETTLE_FRAMES);
}

fn library() -> Vec<Value> {
    let mut scene = wall("scene", "we", 50, 4);
    scene["we_id"] = json!("2057951800");
    vec![
        static_wall("a", 10),
        static_wall("b", 20),
        wall("c", "video", 30, 3),
        scene,
        static_wall("e", 60),
    ]
}

fn sources() -> Value {
    json!({
        "sources": {
            "unsplash": {"enabled": true, "accessKey": "key"},
            "pexels": {"enabled": true, "apiKey": "key"},
            "youtube": {"enabled": true},
            "bing": {"enabled": true}
        },
        "filterBar": {"show": {"colourStudio": true, "widgets": true}},
        "library": {"profile": "public", "profiles": [{"id": "public", "name": "Public"}]}
    })
}

pub(super) fn picker() -> App {
    let mut app = app_from(sources());
    let mut walls = library();
    walls.push(static_wall("hidden", 70));
    seed(&mut app, &walls);
    edit_catalog(&mut app, |catalog| {
        for item in &catalog.items.clone() {
            catalog.tags.insert(item.key.clone(), vec![String::from("nature")]);
        }
        catalog.hidden.insert(String::from("static:hidden"));
    });
    app.refilter_from_start();
    let mut task = crate::contracts::daemon::TaskStatus::running("task", "optimize", "Optimize");
    task.capabilities.pause = true;
    app.daemon.tasks.replace([task]);
    app.panels.audio_active = true;
    app.runtime_state.overlay = Some(iced::window::Id::unique());
    app.scene.mode = Mode::Slices;
    app.chrome.set_filter_bar(true);
    settle(&mut app);
    app
}

fn refined() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
    let _ = update(&mut app, Message::SetSort(String::from("name")));
    let _ = update(&mut app, Message::SetResolution(String::from("3840x2160")));
    let _ = update(&mut app, Message::ToggleShowHidden);
    settle(&mut app);
    assert!(app.library_session.filtered.is_empty(), "refined view");
    app
}

fn focus(app: &mut App, name: &str) {
    let index = app
        .library_session
        .filtered
        .iter()
        .position(|&store| app.library_session.library.catalog().items[store as usize].name == name)
        .expect("fixture wallpaper");
    app.scene.set_current(index, app.library_session.filtered.len());
    settle(app);
}

fn flipped(name: &str) -> App {
    let mut app = picker();
    focus(&mut app, name);
    let _ = update(&mut app, Message::KeyFlip);
    settle(&mut app);
    app
}

fn crowded() -> App {
    let mut app = picker();
    edit_catalog(&mut app, |catalog| {
        let tags = (0..24).map(|idx| format!("tag{idx}")).collect();
        catalog.tags.insert(String::from("static:a"), tags);
    });
    focus(&mut app, "a");
    let _ = update(&mut app, Message::KeyFlip);
    settle(&mut app);
    app
}

fn planned() -> App {
    let mut app = flipped("a");
    let key = app.flipped_pin_key().map(str::to_owned).expect("flipped card");
    app.adopt_drawing_status(wall_proto::drawing::Status {
        key: key.clone(),
        pack: wall_proto::drawing::PackState::Available,
        ..Default::default()
    });
    app.adopt_plan(key, None);
    settle(&mut app);
    app
}

fn modifiers(mods: Mods) -> keyboard::Modifiers {
    let mut out = keyboard::Modifiers::empty();
    out.set(keyboard::Modifiers::CTRL, mods.ctrl);
    out.set(keyboard::Modifiers::ALT, mods.alt);
    out.set(keyboard::Modifiers::SHIFT, mods.shift);
    out
}

fn key(id: &KeyId) -> keyboard::Key {
    use keyboard::key::Named;
    match id {
        KeyId::Char(text) => keyboard::Key::Character(text.as_str().into()),
        KeyId::Left => keyboard::Key::Named(Named::ArrowLeft),
        KeyId::Right => keyboard::Key::Named(Named::ArrowRight),
        KeyId::Up => keyboard::Key::Named(Named::ArrowUp),
        KeyId::Down => keyboard::Key::Named(Named::ArrowDown),
        KeyId::Enter => keyboard::Key::Named(Named::Enter),
        KeyId::Tab => keyboard::Key::Named(Named::Tab),
        KeyId::Home => keyboard::Key::Named(Named::Home),
        KeyId::End => keyboard::Key::Named(Named::End),
        KeyId::PageUp => keyboard::Key::Named(Named::PageUp),
        KeyId::PageDown => keyboard::Key::Named(Named::PageDown),
    }
}

const US_SHIFTED: [(&str, &str); 4] = [("?", "/"), ("!", "1"), ("+", "="), ("_", "-")];

fn delivered(spec: &KeySpec) -> (keyboard::Key, keyboard::Modifiers, Option<keyboard::Key>) {
    let held = modifiers(spec.mods);
    if let KeyId::Char(text) = &spec.id
        && let Some((_, base)) = US_SHIFTED.iter().find(|(shifted, _)| shifted == text)
    {
        let base = keyboard::Key::Character((*base).into());
        return (base, held | keyboard::Modifiers::SHIFT, Some(key(&spec.id)));
    }
    (key(&spec.id), held, None)
}

fn centre(control: &Published) -> (f32, f32) {
    let [x, y, w, h] = control.bounds;
    (x + w * 0.5, y + h * 0.5)
}

fn find<'a>(map: &'a [Published], function: &str) -> Option<&'a Published> {
    map.iter().find(|control| control.function == function && control.enabled)
}

fn current_face(app: &App) -> Option<Published> {
    let id = format!("{}.{}", controls::Surface::Card.id(controls::CARD_FACE), app.scene.current);
    controls::published(app).into_iter().find(|control| control.id == id)
}

fn press_trigger(app: &mut App, trigger: &Trigger) -> usize {
    match trigger {
        Trigger::Key(spec) => {
            let (base, held, modified) = delivered(spec);
            send(app, Message::KeyPressed(base, held, modified))
        }
        Trigger::Mouse(spec) => {
            let Some(face) = current_face(app) else {
                return 0;
            };
            let (x, y) = centre(&face);
            let _ = update(app, Message::SetMods(spec.mods));
            let units = send(app, Message::Click(x, y, spec.button));
            let _ = update(app, Message::PointerUp);
            let _ = update(app, Message::SetMods(Mods::NONE));
            units
        }
    }
}

fn prepare_key(app: &mut App, action: InputAction) {
    match action {
        InputAction::Autocomplete => {
            let _ = update(app, Message::OpenTagCloud);
            let _ = update(app, Message::Tag(TagMsg::QueryInput(String::from("nat"))));
        }
        InputAction::SearchMode => {
            let _ = update(app, Message::OpenTagCloud);
        }
        InputAction::SceneProperties => focus(app, "scene"),
        InputAction::Reveal => {
            app.scene.mode = Mode::Hand;
            settle(app);
        }
        InputAction::FolderToggle => {
            app.library_session.filters.folder = String::from("/wp/sub");
        }
        InputAction::NavUp | InputAction::NavDown => {
            app.scene.mode = Mode::Collection;
            let count = app.library_session.filtered.len();
            app.scene.set_current(count / 2, count);
            settle(app);
        }
        InputAction::NavLeft
        | InputAction::NavRight
        | InputAction::PageBack
        | InputAction::PageForward
        | InputAction::JumpFirst
        | InputAction::JumpLast => {
            let count = app.library_session.filtered.len();
            app.scene.set_current(count / 2, count);
            settle(app);
        }
        InputAction::SourceWallhaven
        | InputAction::SourceSteam
        | InputAction::SourceUnsplash
        | InputAction::SourcePexels
        | InputAction::SourceYoutube
        | InputAction::SourceBing => {
            let _ = update(app, Message::ToggleDownloads);
            let away = if action == InputAction::SourceBing { Source::Steam } else { Source::Bing };
            let _ = update(app, Message::Browser(BrowserMsg::SwitchSource(away)));
        }
        _ => {}
    }
}

struct Fixture<'a> {
    name: &'a str,
    build: fn() -> App,
    quiet: &'a [&'a str],
}

const ACTIVE_FILTERS: &[&str] = &["bar.type:all", "bar.sort:color"];
const STUDIO_QUIET: &[&str] =
    &["colour-studio.mode.dark", "colour-studio.open-group.image", "colour-studio.pick.tonal"];
const VIEW_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.row.view",
    "colour-studio.choose.view.0",
];
const TUNE_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.row.fine-tune",
    "colour-studio.choose.fine-tune.4",
];
const WARMTH_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.row.warmth",
];
const SHADE_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.row.shade",
    "colour-studio.shade.0",
];
const COMPARE_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.row.compare",
];
const PICKING_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.area",
    "colour-studio.row.view",
];
const STRAND_QUIET: &[&str] = &["strand.behind", "strand.bead.0.0"];
const BEHIND_QUIET: &[&str] = &["strand.behind"];
const SAVED_QUIET: &[&str] = &[
    "colour-studio.mode.dark",
    "colour-studio.open-group.image",
    "colour-studio.pick.tonal",
    "colour-studio.pick-saved.0",
];

#[derive(Default)]
pub(super) struct Sweep {
    pub(super) pressed: BTreeSet<String>,
    pub(super) instances: std::collections::BTreeMap<String, usize>,
    failures: Vec<String>,
}

impl Sweep {
    pub(super) fn judge(&mut self, row: &Function, label: &str, outcome: &Outcome) {
        self.verdict(row, label, outcome, outcome.shows(&row.effect));
    }

    pub(super) fn verdict(&mut self, row: &Function, label: &str, outcome: &Outcome, shown: bool) {
        self.pressed.insert(row.id.clone());
        let failure = if outcome.silent() {
            String::from("pressing it changed nothing")
        } else if shown {
            return;
        } else {
            format!(
                "expected {} {:?}, saw calls {:?}, config {:?}, handed {:?}",
                row.effect.kind(),
                row.effect.target(),
                outcome.calls,
                outcome.changed_config(),
                outcome.handed
            )
        };
        self.fail(label, &failure);
    }

    pub(super) fn fail(&mut self, label: &str, failure: &str) {
        self.failures.push(format!("{label}: {failure}"));
    }

    pub(super) fn report(&self) -> &[String] {
        &self.failures
    }

    fn keys(&mut self, rows: &[Function]) {
        for action in InputAction::ALL {
            let id = controls::Surface::Key.id(controls::key_name(action));
            let Some(row) = rows.iter().find(|row| row.id == id && row.proof == Proof::Swept)
            else {
                continue;
            };
            let bindings = picker().input.bindings.triggers(action).to_vec();
            for (slot, trigger) in bindings.iter().enumerate() {
                let mut app = picker();
                prepare_key(&mut app, action);
                let outcome = observe(&mut app, |app| press_trigger(app, trigger));
                self.judge(row, &format!("{id}[{slot}]"), &outcome);
            }
        }
    }

    fn published(&mut self, rows: &[Function], fixture: &Fixture) {
        let Fixture { name, build, quiet } = fixture;
        let first = build();
        let current = current_face(&first).map(|face| face.id);
        for control in controls::published(&first) {
            let label = format!("{name}/{}", control.id);
            let Some(row) = rows.iter().find(|row| row.id == control.function) else {
                self.fail(&label, "published without a catalogue row");
                continue;
            };
            if row.proof != Proof::Swept || current.as_ref() == Some(&control.id) {
                continue;
            }
            if !control.enabled {
                let mut app = build();
                if falls_through(&app, &control) {
                    self.fail(&label, "disabled, but the press falls through");
                }
                let outcome = observe(&mut app, |app| press(app, &control));
                if !outcome.silent() {
                    self.fail(&label, "disabled, but pressing it acted");
                }
                continue;
            }
            let mut app = build();
            let Some(fresh) =
                controls::published(&app).into_iter().find(|item| item.id == control.id)
            else {
                self.fail(&label, "not published again");
                continue;
            };
            let outcome = observe(&mut app, |app| press(app, &fresh));
            if quiet.contains(&control.id.as_str()) {
                self.pressed.insert(row.id.clone());
                if outcome.shows(&row.effect) {
                    self.fail(&label, "declared without effect here, but it acted");
                }
                continue;
            }
            self.judge(row, &label, &outcome);
        }
    }
}

fn press_studio(app: &mut App, control: &Published) -> usize {
    let (x, y) = centre(control);
    let at = iced::Point::new(x, y);
    let mouse = |event| iced::widget::canvas::Event::Mouse(event);
    let mut steps = vec![(at, mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)))];
    let mut end = at;
    if control.gesture == Gesture::Drag {
        for step in 1..=STUDIO_DRAG_STEPS {
            let share = step as f32 / STUDIO_DRAG_STEPS as f32;
            end = iced::Point::new(x + STUDIO_DRAG * share, y + STUDIO_DRAG * share);
            steps.push((end, mouse(iced::mouse::Event::CursorMoved { position: end })));
        }
    }
    steps.push((end, mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))));
    let (width, height) = app.scene.viewport;
    let bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(width, height));
    let (palette, scale) = (app.theme.palette, app.config.ui_scale());
    let mut input = crate::frontend::colour_studio::Input::default();
    let mut units = 0;
    for (at, event) in steps {
        let message = app
            .panels
            .colour_studio
            .as_ref()
            .and_then(|studio| studio.pointer(&palette, scale, &mut input, &event, bounds, at));
        if let Some(message) = message {
            units += send(app, message);
        }
    }
    units
}

fn press_strand(app: &mut App, control: &Published) -> usize {
    let (x, y) = centre(control);
    let at = iced::Point::new(x, y);
    let mouse = |event| iced::widget::canvas::Event::Mouse(event);
    let mut steps = vec![(at, mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)))];
    let mut end = at;
    if control.gesture == Gesture::Drag {
        for step in 1..=STUDIO_DRAG_STEPS {
            let share = step as f32 / STUDIO_DRAG_STEPS as f32;
            end = iced::Point::new(x + STRAND_DRAG.0 * share, y + STRAND_DRAG.1 * share);
            steps.push((end, mouse(iced::mouse::Event::CursorMoved { position: end })));
        }
    }
    steps.push((end, mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))));
    let mut units = 0;
    for (at, event) in steps {
        let message = app.panels.strand.as_ref().and_then(|strand| strand.pointer(&event, at));
        if let Some(message) = message {
            units += send(app, message);
        }
        run_frames(app, STRAND_FRAMES);
    }
    units
}

fn press(app: &mut App, control: &Published) -> usize {
    let (x, y) = centre(control);
    if control.function.starts_with(&controls::Surface::Strand.id("")) {
        return press_strand(app, control);
    }
    if control.function.starts_with(&controls::Surface::ColourStudio.id("")) {
        return press_studio(app, control);
    }
    if control.function.starts_with(&controls::Surface::Bar.id("")) {
        return press_bar(app, x, y);
    }
    if control.function.starts_with(&controls::Surface::Arrange.id("")) {
        let at = app
            .panels
            .arrange
            .as_ref()
            .map_or([x, y], |session| session.editor.stage_point([x, y]));
        for pointer in [
            crate::frontend::arrange::Pointer::Press(at),
            crate::frontend::arrange::Pointer::Release(at),
        ] {
            let _ = update(
                app,
                Message::Arrange(crate::frontend::arrange::ArrangeMsg::Pointer(pointer)),
            );
        }
        settle_arrange(app);
        return 0;
    }
    send(app, Message::Click(x, y, MouseButton::Left))
}

fn bar_press(
    app: &App,
    x: f32,
    y: f32,
) -> (Option<crate::frontend::ui::BarIntent>, iced::event::Status) {
    let (width, height) = app.scene.viewport;
    let geometry = crate::app::view::filter_bar_geometry(app, width, height, BarExtent::Expanded);
    let (program, bounds) = crate::app::view::filter_bar_program(app, width, height, geometry);
    let mut state = <crate::frontend::ui::FilterBar<'_> as Program<
        crate::frontend::ui::BarIntent,
    >>::State::default();
    let event = iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
    let cursor = iced::mouse::Cursor::Available(iced::Point::new(x, y));
    program.update(&mut state, &event, bounds, cursor).map_or(
        (None, iced::event::Status::Ignored),
        |action| {
            let (intent, _, status) = action.into_inner();
            (intent, status)
        },
    )
}

fn press_bar(app: &mut App, x: f32, y: f32) -> usize {
    let (intent, _) = bar_press(app, x, y);
    intent.map_or(0, |intent| send(app, crate::app::view::bar_intent_message(intent)))
}

fn falls_through(app: &App, control: &Published) -> bool {
    let (x, y) = centre(control);
    control.function.starts_with(&controls::Surface::Bar.id(""))
        && bar_press(app, x, y).1 != iced::event::Status::Captured
}

fn with_folder_menu() -> App {
    let mut app = picker();
    app.library_session.folder_options =
        vec![String::from(crate::domain::library::filter::ALL_WALLPAPERS), String::from("/wp/sub")];
    let _ = update(&mut app, Message::FolderMenuToggle);
    app
}

fn spoken() -> App {
    let mut app = picker();
    app.config.set_key(skwd_config::keys::filter_bar::VISUAL_STYLE, json!("sentence"));
    app
}

fn spoken_colours() -> App {
    let mut app = spoken();
    let _ = update(&mut app, Message::ClauseMenu(crate::frontend::ui::Clause::Colour));
    app
}

fn with_theme_bar() -> App {
    let mut app = picker();
    let _ = update(&mut app, Message::ToggleThemePanel);
    settle(&mut app);
    app
}

fn with_backend_menu() -> App {
    let mut app = with_theme_bar();
    let _ =
        update(&mut app, Message::Theme(crate::frontend::theme_designer::ThemeMsg::BackendMenu));
    app
}

fn settle_arrange(app: &mut App) {
    for _ in 0..SETTLE_FRAMES {
        crate::app::update::arrange::tick(app, 1.0 / 60.0);
    }
}

fn with_folder_set() -> App {
    let mut app = with_folder_menu();
    app.library_session.filters.folder = String::from("/wp/sub");
    app
}

fn studio() -> App {
    let mut app = super::colour_studio::loaded(true);
    super::colour_studio::stripes(&mut app);
    settle(&mut app);
    app
}

fn studied(messages: &[StudioMsg]) -> App {
    let mut app = studio();
    for message in messages {
        let _ = update(&mut app, Message::Studio(message.clone()));
        settle(&mut app);
    }
    app
}

fn studio_row(row: Row) -> App {
    studied(&[StudioMsg::Row(row), StudioMsg::Hover(Some(Hit::Tab(row)))])
}

fn strand() -> App {
    let mut app = picker();
    super::strand::two_widgets(&mut app);
    settle(&mut app);
    app
}

fn strand_with(
    output: [f32; 2],
    offsets: &[[f32; 2]],
    prep: fn(&mut crate::frontend::strand::Strand),
) -> App {
    let widget = |offset| paper_control::Widget {
        face: paper_control::Face::Clock(paper_control::ClockStyle::Aperture),
        depth: paper_control::Depth::Behind,
        pin: paper_control::Pin { anchor: [0.0, 0.0], offset },
        height: Some(0.2),
        output: None,
    };
    let mut app = picker();
    let mut strand = crate::frontend::strand::Strand::new(output, 1.0, None);
    strand.adopt(
        offsets.iter().map(|offset| widget(*offset)).collect(),
        crate::frontend::strand::scenery_tests::scenery(),
        None,
    );
    for _ in 0..SETTLE_FRAMES {
        strand.tick(STRAND_TICK);
    }
    let id = strand.snapshot()[0].id;
    strand.select(id);
    prep(&mut strand);
    for _ in 0..SETTLE_FRAMES {
        strand.tick(STRAND_TICK);
    }
    app.panels.strand = Some(strand);
    drain_calls(&app);
    app
}

fn arranging() -> App {
    let mut app = picker();
    app.config.set_key(skwd_config::keys::selector::DISPLAY_MODE, serde_json::json!("wall"));
    app.apply_layout();
    app.config.select_layout_output(
        Some(String::from("DP-1")),
        skwd_config::picker_layout::Size { width: 1280.0, height: 720.0 },
    );
    let _ = update(&mut app, Message::Arrange(crate::frontend::arrange::ArrangeMsg::Begin));
    settle_arrange(&mut app);
    app
}

fn studio_fixtures() -> [Fixture<'static>; 1] {
    [Fixture { name: "studio", build: studio, quiet: STUDIO_QUIET }]
}

fn strand_fixtures() -> [Fixture<'static>; 16] {
    [
        Fixture { name: "strand", build: strand, quiet: STRAND_QUIET },
        Fixture {
            name: "strand-stacked",
            build: || strand_with(STRAND_OUTPUT, &[[100.0, 100.0], [140.0, 120.0]], |_| {}),
            quiet: BEHIND_QUIET,
        },
        Fixture {
            name: "strand-removed",
            build: || {
                strand_with(STRAND_OUTPUT, &[[100.0, 100.0], [400.0, 300.0]], |strand| {
                    strand.act(crate::frontend::strand::Tool::Remove);
                })
            },
            quiet: &[],
        },
        Fixture {
            name: "strand-narrow",
            build: || strand_with(NARROW_OUTPUT, &[[20.0, 100.0]], |_| {}),
            quiet: STRAND_QUIET,
        },
        Fixture {
            name: "strand-top",
            build: || {
                strand_with(STRAND_OUTPUT, &[[100.0, 100.0], [140.0, 120.0]], |strand| {
                    strand.select(strand.snapshot()[1].id);
                })
            },
            quiet: BEHIND_QUIET,
        },
        Fixture { name: "studio-view", build: || studio_row(Row::View), quiet: VIEW_QUIET },
        Fixture { name: "studio-tune", build: || studio_row(Row::FineTune), quiet: TUNE_QUIET },
        Fixture { name: "studio-warmth", build: || studio_row(Row::Warmth), quiet: WARMTH_QUIET },
        Fixture { name: "studio-shade", build: || studio_row(Row::Shade), quiet: SHADE_QUIET },
        Fixture {
            name: "studio-compare",
            build: || studio_row(Row::Compare),
            quiet: COMPARE_QUIET,
        },
        Fixture {
            name: "studio-split",
            build: || studied(&[StudioMsg::Compare]),
            quiet: STUDIO_QUIET,
        },
        Fixture {
            name: "studio-naming",
            build: || {
                studied(&[StudioMsg::SaveAs, StudioMsg::Name(Edit::Insert(String::from("Mine")))])
            },
            quiet: STUDIO_QUIET,
        },
        Fixture {
            name: "studio-picking",
            build: || studied(&[StudioMsg::StartPick]),
            quiet: PICKING_QUIET,
        },
        Fixture {
            name: "studio-area",
            build: || {
                let corner = Area { left: 0.1, top: 0.1, right: 0.1, bottom: 0.1 };
                let far = Area { left: 0.6, top: 0.7, right: 0.6, bottom: 0.7 };
                let mut app = studied(&[
                    StudioMsg::StartPick,
                    StudioMsg::Drag(corner, Phase::Down),
                    StudioMsg::Drag(far, Phase::Drag),
                    StudioMsg::Drag(far, Phase::Up),
                ]);
                let pending: Vec<u64> = app.daemon.pending.keys().copied().collect();
                for id in pending {
                    respond(&mut app, id, super::colour_studio::snapshot());
                }
                for message in [StudioMsg::Apply, StudioMsg::StartPick] {
                    let _ = update(&mut app, Message::Studio(message));
                    settle(&mut app);
                }
                app
            },
            quiet: PICKING_QUIET,
        },
        Fixture {
            name: "studio-applied",
            build: || studied(&[StudioMsg::Apply]),
            quiet: STUDIO_QUIET,
        },
        Fixture {
            name: "studio-saved",
            build: || {
                studied(&[
                    StudioMsg::SaveAs,
                    StudioMsg::Name(Edit::Insert(String::from("Mine"))),
                    StudioMsg::Save,
                ])
            },
            quiet: SAVED_QUIET,
        },
    ]
}

#[test]
fn every_control_presses() {
    crate::infrastructure::runtime::set_niri(true);
    let rows = controls::catalogue(&picker());
    let mut sweep = Sweep::default();
    sweep.keys(&rows);
    let fixtures = [
        Fixture { name: "picker", build: picker, quiet: ACTIVE_FILTERS },
        Fixture { name: "refined", build: refined, quiet: &[] },
        Fixture { name: "folder-menu", build: with_folder_menu, quiet: &["bar.folder-menu.0"] },
        Fixture { name: "folder-set", build: with_folder_set, quiet: &["bar.folder-menu.1"] },
        Fixture { name: "theme-bar", build: with_theme_bar, quiet: ACTIVE_FILTERS },
        Fixture { name: "backend-menu", build: with_backend_menu, quiet: &[] },
        Fixture { name: "flipped-scene", build: || flipped("scene"), quiet: ACTIVE_FILTERS },
        Fixture { name: "crowded", build: crowded, quiet: ACTIVE_FILTERS },
        Fixture { name: "planned", build: planned, quiet: ACTIVE_FILTERS },
        Fixture { name: "flipped-video", build: || flipped("c"), quiet: ACTIVE_FILTERS },
        Fixture { name: "arranging", build: arranging, quiet: &[] },
        Fixture { name: "sentence", build: spoken, quiet: &[] },
        Fixture { name: "sentence-colours", build: spoken_colours, quiet: &["bar.colour.0"] },
    ];
    for fixture in fixtures.iter().chain(&studio_fixtures()).chain(&strand_fixtures()) {
        sweep.published(&rows, fixture);
    }
    let missed: Vec<_> = rows
        .iter()
        .filter(|row| row.proof == Proof::Swept && !sweep.pressed.contains(&row.id))
        .map(|row| row.id.as_str())
        .collect();
    let failures = sweep.report();
    assert!(failures.is_empty() && missed.is_empty(), "{failures:#?}\nnever pressed: {missed:#?}");
}

#[test]
fn studio_needs_wallpaper() {
    let function = controls::Surface::Bar.id(crate::frontend::ui::edit_id::COLOUR_STUDIO);
    let button = |app: &App| {
        controls::published(app)
            .into_iter()
            .find(|control| control.function == function)
            .expect("studio button")
    };
    let empty = button(&refined());
    assert!(!empty.enabled);
    assert_eq!(empty.reason.as_deref(), Some("no-wallpaper"));
    let shown = button(&picker());
    assert!(shown.enabled);
    assert_eq!(shown.reason, None);
}

#[test]
fn studio_redraws_on_toggle() {
    let mut app = picker();
    let geometry = crate::app::view::filter_bar_geometry(&app, 1920.0, 1080.0, BarExtent::Expanded);
    let _ = crate::app::view::filter_bar_program(&app, 1920.0, 1080.0, geometry);
    assert!(app.chrome.bar.cache.studio_enabled());
    let _ = update(&mut app, Message::SetTypeFilter(String::from("static")));
    let _ = update(&mut app, Message::SetSort(String::from("name")));
    let _ = update(&mut app, Message::SetResolution(String::from("3840x2160")));
    let _ = update(&mut app, Message::ToggleShowHidden);
    settle(&mut app);
    let geometry = crate::app::view::filter_bar_geometry(&app, 1920.0, 1080.0, BarExtent::Expanded);
    let _ = crate::app::view::filter_bar_program(&app, 1920.0, 1080.0, geometry);
    assert!(!app.chrome.bar.cache.studio_enabled());
}

#[test]
fn catalogue_ids_unique() {
    let rows = controls::catalogue(&picker());
    let mut seen = BTreeSet::new();
    let doubled: Vec<_> =
        rows.iter().filter(|row| !seen.insert(row.id.as_str())).map(|row| &row.id).collect();
    assert!(doubled.is_empty(), "{doubled:?}");
    let gapped: Vec<_> = rows.iter().filter(|row| row.id.split('.').any(str::is_empty)).collect();
    assert!(gapped.is_empty(), "{gapped:?}");
}

#[test]
fn fps_ids_whole() {
    use crate::frontend::scene_properties::ScenePropMsg;
    use crate::frontend::ui::probe::Pressable;
    for fps in [None, Some(15)] {
        let tag = Message::SceneProps(ScenePropMsg::Fps(fps)).control().expect("fps tag");
        assert!(!tag.instance.ends_with('.'), "{}", tag.instance);
    }
}

#[test]
fn settings_ids_unique() {
    let app = picker();
    let ctx = app.page_ctx();
    let mut doubled = Vec::new();
    for place in app.place_source().places() {
        let mut named = Vec::new();
        for section in &place.sections {
            let paged = crate::frontend::settings::page_rows(section.id, &ctx);
            for row in section.rows().chain(&paged) {
                crate::frontend::settings::control_id::row_controls(row, &mut named);
            }
        }
        let mut owners: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        for control in named {
            let owner =
                owners.entry(control.name.clone()).or_insert_with(|| control.identity.clone());
            if *owner != control.identity {
                doubled.push(format!(
                    "{}.{} = {owner} and {}",
                    place.key, control.name, control.identity
                ));
            }
        }
    }
    assert!(doubled.is_empty(), "{doubled:#?}");
}

#[test]
fn functions_query_lists_catalogue() {
    let mut app = picker();
    let replies = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = replies.clone();
    let reply = crate::infrastructure::runtime::Reply::new(Box::new(move |text: &str| {
        sink.lock().unwrap().push(text.to_string());
    }));
    let query = crate::infrastructure::runtime::Wake::Query("functions".into(), reply);
    let _ = update(&mut app, Message::Daemon(query));
    let parsed: Value = serde_json::from_str(&replies.lock().unwrap()[0]).unwrap();
    let functions = parsed["functions"].as_array().unwrap();
    assert_eq!(functions.len(), controls::catalogue(&app).len());
    assert_eq!(functions[0]["id"], "key.select");
    assert_eq!(functions[0]["trigger"]["kind"], "key");
    assert_eq!(functions[0]["proof"]["status"], "swept");
}

#[test]
fn state_lists_controls() {
    let app = flipped("a");
    let parsed: Value = serde_json::from_str(&crate::app::update::ui_state_json(&app)).unwrap();
    let ids: Vec<_> = parsed["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|control| control["id"].as_str())
        .collect();
    assert!(ids.contains(&"card.delete"), "{ids:?}");
    assert!(ids.contains(&"card.favourite"), "{ids:?}");
}

#[test]
fn map_matches_click() {
    let app = flipped("a");
    let map = controls::published(&app);
    let delete = find(&map, "card.delete").expect("delete published");
    let mut app = app;
    let (x, y) = centre(delete);
    let _ = update(&mut app, Message::Click(x, y, MouseButton::Left));
    assert!(drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_REMOVE));
}

#[test]
fn controls_query_operates() {
    let mut app = picker();
    let reply = crate::infrastructure::runtime::Reply::new(Box::new(|_: &str| {}));
    let query = crate::infrastructure::runtime::Wake::Query("controls".into(), reply);
    assert!(update(&mut app, Message::Daemon(query)).units() > 0);
}

const PROBED_TABS: [&str; 2] = [page::PICKER_BEHAVIOUR, page::PICKER_FIND_BY_DESCRIPTION];

pub(super) fn in_mode(mode: DisplayMode) -> App {
    let mut app = picker();
    app.config.set_key(selector::DISPLAY_MODE, json!(mode.as_key()));
    app
}

fn unrowed(ids: impl Iterator<Item = String>) -> Vec<String> {
    let rows: BTreeSet<String> =
        controls::catalogue(&picker()).into_iter().map(|row| row.id).collect();
    ids.filter(|id| !rows.contains(id)).collect()
}

#[test]
fn modes_have_rows() {
    let missing: Vec<String> = DisplayMode::ALL
        .into_iter()
        .flat_map(|mode| {
            let app = in_mode(mode);
            let source = app.place_source();
            let ids = source
                .places()
                .into_iter()
                .flat_map(|place| controls::place_controls(&app, &source, &place))
                .map(|control| control.id);
            unrowed(ids)
        })
        .collect();
    assert_eq!(missing, Vec::<String>::new());
}

pub(super) fn press_instance(app: &mut App, instance: &str) {
    use super::settings_sweep::{moved, pressed, released};
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let view = || crate::app::view::view_single(app);
    let found = crate::frontend::headless::Session::default().probe(size, view());
    let probe = found.iter().find(|probe| probe.instance == instance).expect(instance);
    let at = probe.bounds.center();
    let steps = [(at, moved(at)), (at, pressed()), (at, released())];
    let (messages, _) = crate::frontend::headless::Session::default().gesture(size, view(), &steps);
    for message in messages {
        let _ = update(app, message);
    }
    settle(app);
}

fn probed(app: &App) -> Vec<Published> {
    let size = iced::Size::new(app.scene.viewport.0, app.scene.viewport.1);
    let found = crate::frontend::headless::Session::default()
        .probe(size, crate::app::view::view_single(app));
    controls::with_probed(app, found)
}

#[test]
#[ignore = "offscreen GPU probe of the settings page"]
fn probed_settings_published() {
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    for mode in DisplayMode::ALL {
        for tab in PROBED_TABS {
            let mut app = in_mode(mode);
            let _ = update(&mut app, Message::ToggleSettings);
            let _ = update(&mut app, Message::SetSettingsTab(String::from(tab)));
            settle(&mut app);
            let map = probed(&app);
            let opener = ActionId::OpenStudio(selector::DISPLAY_MODE.to_owned());
            if tab == page::PICKER_BEHAVIOUR {
                let pointer = controls::setting_id(tab, &action_name(&opener));
                assert!(map.iter().any(|control| control.id == pointer), "{mode:?} {pointer}");
            }
            let prefix = controls::Surface::Settings.id("");
            let settings = map
                .into_iter()
                .filter(|control| control.function.starts_with(&prefix))
                .map(|control| control.function);
            assert_eq!(unrowed(settings), Vec::<String>::new(), "{mode:?} {tab}");
            if tab == page::PICKER_BEHAVIOUR {
                let _ = update(&mut app, Message::Settings(SettingsMsg::Run(opener)));
                settle(&mut app);
                for (object, path) in [
                    (Object::Bar, filter_bar::VISUAL_STYLE),
                    (Object::Transitions, SHADER_FAMILY_KEY),
                ] {
                    press_instance(&mut app, &format!("{OBJECT_SWITCH}.{}", object.key()));
                    let source = app.place_source();
                    let (_, at) = spot_of(&source, path).expect(path);
                    let card = opened_cards(&source, path)[at].key;
                    press_instance(&mut app, &format!("{TOPIC_SWITCH}.{}.{card}", object.key()));
                    let studio = controls::setting_id(tab, path);
                    let map = probed(&app);
                    assert!(map.iter().any(|control| control.id == studio), "{mode:?} {studio}");
                    let mut pointed = in_mode(mode);
                    let _ = update(&mut pointed, Message::ToggleSettings);
                    let _ = update(&mut pointed, Message::SetSettingsTab(String::from(tab)));
                    let open = ActionId::OpenStudio(path.to_owned());
                    let _ = update(&mut pointed, Message::Settings(SettingsMsg::Run(open)));
                    settle(&mut pointed);
                    let map = probed(&pointed);
                    assert!(
                        map.iter().any(|control| control.id == studio),
                        "{mode:?} opened {studio}"
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn rail_published_rtl() {
    let random = controls::Surface::Bar.id(crate::frontend::ui::edit_id::RANDOM);
    for locale in ["en-US", "fa-IR"] {
        crate::i18n::with_language(locale, || {
            let mut app = picker();
            app.config.set_key(skwd_config::keys::filter_bar::ORIENTATION, json!("vertical"));
            app.chrome.filter_bar_vertical = true;
            settle(&mut app);
            let map = controls::published(&app);
            let (x, y) = centre(find(&map, &random).expect("random"));
            let view = crate::app::view::view_single(&app);
            let pressed = super::view_clicks(view, app.scene.viewport, [x, y]);
            let toggled =
                pressed.iter().any(|message| matches!(message, Message::ToggleRandomRotate));
            assert!(toggled, "{locale} at {x},{y}: {pressed:?}");
        });
    }
}

#[test]
fn back_hidden_under_overlay() {
    let mut app = flipped("a");
    let _ = update(&mut app, Message::ToggleHelp);
    settle(&mut app);
    assert!(app.scene.render.back.is_some() && app.overlay_open(Overlay::Help));
    let pressable: Vec<_> = controls::published(&app)
        .into_iter()
        .filter(|control| control.enabled && control.visible)
        .map(|control| control.id)
        .collect();
    assert!(pressable.iter().all(|id| !id.starts_with("card.")), "{pressable:?}");
}

fn faces(app: &App) -> Vec<(usize, String)> {
    let prefix = format!("{}.", controls::Surface::Card.id(controls::CARD_FACE));
    controls::published(app)
        .into_iter()
        .filter_map(|control| {
            let slot = control.id.strip_prefix(&prefix)?.parse().ok()?;
            Some((slot, control.wallpaper.expect("face wallpaper")))
        })
        .collect()
}

#[test]
fn card_keys_follow_sort() {
    let mut app = picker();
    let before = faces(&app);
    let _ = update(&mut app, Message::SetSort(String::from("date")));
    settle(&mut app);
    let after = faces(&app);
    let catalog = app.library_session.library.catalog();
    for (slot, key) in &after {
        let source = app.library_session.filtered[*slot] as usize;
        assert_eq!(&catalog.items[source].key, key, "slot {slot}");
    }
    let moved = before
        .iter()
        .any(|(slot, key)| after.iter().any(|(again, same)| same == key && again != slot));
    assert!(moved, "{before:?} {after:?}");
}

#[test]
fn gap_ids_exist() {
    crate::infrastructure::runtime::set_niri(true);
    let mut app = picker();
    app.config.array_push(
        skwd_config::keys::integrations::LIST,
        json!({"name": "", "template": "", "output": ""}),
    );
    let rows = controls::catalogue(&app);
    let missing: Vec<_> = controls::UNREACHED
        .iter()
        .flat_map(|(_, ids)| ids.iter())
        .filter(|id| !rows.iter().any(|row| row.id == controls::Surface::Settings.id(id)))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

fn option_values(row: &crate::frontend::settings::Row, out: &mut Vec<String>) {
    use crate::frontend::settings::Control;
    match &row.control {
        Control::Dropdown { options, .. } | Control::Chips { options, .. } => {
            out.extend(options.iter().map(|(value, _)| value.clone()));
        }
        Control::Details { rows, .. } | Control::StackBar { rows, .. } => {
            for nested in rows {
                option_values(nested, out);
            }
        }
        _ => {}
    }
}

#[test]
fn option_tags_survive() {
    use crate::frontend::ui::probe::{ControlProbe, ControlTag};
    let app = picker();
    let ctx = app.page_ctx();
    let mut values =
        vec![String::from("a|b"), String::from("say \"hi\""), String::from("back\\slash")];
    for place in app.place_source().places() {
        for section in &place.sections {
            let paged = crate::frontend::settings::page_rows(section.id, &ctx);
            for row in section.rows().chain(&paged) {
                option_values(row, &mut values);
            }
        }
    }
    let tags: Vec<_> = values
        .iter()
        .map(|value| ControlTag::new(controls::Surface::Settings.key(), "path").instance(value))
        .collect();
    let mut probe = ControlProbe::default();
    for tag in &tags {
        tag.clone().announce(&mut probe, iced::Rectangle::default());
    }
    let found: Vec<_> = probe.found().into_iter().map(|item| item.instance).collect();
    let sent: Vec<_> = tags.into_iter().map(|tag| tag.instance).collect();
    assert!(sent.len() > 3, "settings options");
    assert_eq!(found, sent);
}
