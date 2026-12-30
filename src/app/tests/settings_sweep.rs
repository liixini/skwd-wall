use super::functions::{Outcome, Sweep, in_mode, observe, picker, send};
use super::*;
use crate::app::controls::{self, Effect, Function, Proof};
use crate::contracts::picker::Mode as DisplayMode;
use crate::frontend::arrange::{OBJECT_SWITCH, TOPIC_SWITCH};
use crate::frontend::headless::Session;
use crate::frontend::settings::control_id::{
    EDITOR_INSTANCE, Named, SURFACE, WHEEL_INSTANCE, row_controls,
};
use crate::frontend::settings::{Control, Row, SettingsMsg};
use crate::frontend::ui::probe::Probed;
use iced::{Point, Size, mouse};
use std::collections::BTreeSet;

const SCREEN: (f32, f32) = (1920.0, 2160.0);
const SETTLE: usize = (crate::frontend::settings::SETTINGS_MOTION.open_ms
    / FRAME_STEP.as_millis() as f32) as usize
    + 1;
const DRAG: f32 = 16.0;
const DRAG_STEPS: usize = 4;
const TYPED: &str = "7";
const LAYOUT_OUTPUT: &str = "DP-1";
const TRACE: &str = "SKWD_SWEEP_TRACE";
const CAPTURED: &str = "j";
const DEPTH: usize = 4;
const REVEAL_STEPS: usize = 60;
const REVEAL_LINES: f32 = 2.0;
const SURVEY_QUIET: usize = 3;
const REDRAWS: usize = 12;
const REDRAW_STEP: Duration = Duration::from_millis(80);
const SURVEY_TOP: f32 = 400.0;

fn screen() -> Size {
    Size::new(SCREEN.0, SCREEN.1)
}

pub(super) fn settle(app: &mut App) {
    app.scene.viewport = SCREEN;
    run_frames(app, SETTLE);
}

pub(super) fn opened(mode: DisplayMode, place: &str, section: usize) -> App {
    let mut app = if mode == DisplayMode::Slices { picker() } else { in_mode(mode) };
    app.scene.viewport = SCREEN;
    app.runtime_state.gpu.picker.pinned = true;
    app.config.select_layout_output(
        Some(String::from(LAYOUT_OUTPUT)),
        skwd_config::picker_layout::Size { width: SCREEN.0, height: SCREEN.1 },
    );
    let _ = update(&mut app, Message::ToggleSettings);
    let _ = update(&mut app, Message::SetSettingsTab(place.to_owned()));
    settle(&mut app);
    let Some(id) = app.place_source().place(place).sections.get(section).map(|found| found.id)
    else {
        return app;
    };
    if app.panels.settings.open_section != Some(id) {
        let _ = update(&mut app, Message::Settings(SettingsMsg::ToggleSection(section)));
        settle(&mut app);
    }
    app
}

pub(super) struct Harness {
    pub(super) app: App,
    session: Session,
    clock: Instant,
}

impl Harness {
    pub(super) fn over(app: App) -> Self {
        let mut harness = Self { app, session: Session::default(), clock: Instant::now() };
        harness.redraw();
        harness
    }

    fn redraw(&mut self) {
        let away = Point::new(-1.0, -1.0);
        let mut steps = Vec::new();
        for _ in 0..REDRAWS {
            self.clock += REDRAW_STEP;
            let frame = iced::Event::Window(iced::window::Event::RedrawRequested(self.clock));
            steps.push((away, frame));
        }
        let (messages, _) =
            self.session.gesture(screen(), crate::app::view::view_single(&self.app), &steps);
        for message in messages {
            send(&mut self.app, message);
        }
    }

    pub(super) fn probe(&mut self) -> Vec<Probed> {
        self.session.probe(screen(), crate::app::view::view_single(&self.app))
    }

    pub(super) fn feed(&mut self, steps: &[(Point, iced::Event)]) -> usize {
        let (messages, _) =
            self.session.gesture(screen(), crate::app::view::view_single(&self.app), steps);
        let units = messages.into_iter().map(|message| send(&mut self.app, message)).sum();
        settle(&mut self.app);
        self.redraw();
        units
    }

    pub(super) fn wheel(&mut self, at: Point, lines: f32) {
        let _wheel = crate::frontend::components::wheel_test_guard();
        let wheel = iced::Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: lines },
        });
        self.feed(&[(at, moved(at)), (at, wheel)]);
    }

    fn page(found: &[Probed]) -> Point {
        found
            .iter()
            .filter_map(|item| item.viewport)
            .max_by(|left, right| {
                (left.width * left.height).total_cmp(&(right.width * right.height))
            })
            .map_or(Point::new(SCREEN.0 * 0.5, SCREEN.1 * 0.5), |viewport| viewport.center())
    }

    pub(super) fn reveal(&mut self, instance: &str) -> Option<Probed> {
        if let Some(found) =
            self.probe().into_iter().find(|item| item.instance == instance && item.visible)
        {
            return Some(found);
        }
        let top = Self::page(&self.probe());
        self.wheel(top, SURVEY_TOP);
        for _ in 0..REVEAL_STEPS {
            let all = self.probe();
            let found = all.iter().find(|item| item.instance == instance).cloned();
            if let Some(found) = found.as_ref().filter(|found| found.visible) {
                return Some(found.clone());
            }
            let inner = found
                .and_then(|found| found.viewport.map(|viewport| (found.bounds, viewport)))
                .filter(|(_, viewport)| viewport.width > 0.0 && viewport.height > 0.0);
            match inner {
                Some((bounds, viewport)) => {
                    let at = viewport.center();
                    let lines = if bounds.center().y > at.y { -REVEAL_LINES } else { REVEAL_LINES };
                    self.wheel(at, lines);
                }
                None => self.wheel(Self::page(&all), -REVEAL_LINES),
            }
        }
        None
    }

    fn survey(&mut self) -> Vec<Probed> {
        let top = Self::page(&self.probe());
        self.wheel(top, SURVEY_TOP);
        let mut seen: Vec<Probed> = Vec::new();
        let mut quiet = 0;
        for _ in 0..REVEAL_STEPS {
            let all = self.probe();
            let before = seen.len();
            for item in &all {
                if !seen.iter().any(|known| known.instance == item.instance) {
                    seen.push(item.clone());
                }
            }
            quiet = if seen.len() == before { quiet + 1 } else { 0 };
            if quiet >= SURVEY_QUIET {
                break;
            }
            self.wheel(Self::page(&all), -REVEAL_LINES);
        }
        seen
    }
}

pub(super) fn centre(probe: &Probed) -> Point {
    probe.bounds.center()
}

pub(super) fn moved(at: Point) -> iced::Event {
    iced::Event::Mouse(mouse::Event::CursorMoved { position: at })
}

pub(super) fn pressed() -> iced::Event {
    iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

pub(super) fn released() -> iced::Event {
    iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

pub(super) fn click(app: &mut Harness, at: Point) -> usize {
    app.feed(&[(at, moved(at)), (at, pressed()), (at, released())])
}

fn drag(app: &mut Harness, at: Point, by: f32) -> usize {
    let mut steps = vec![(at, moved(at)), (at, pressed())];
    for step in 1..=DRAG_STEPS {
        let to = Point::new(at.x, at.y + by * step as f32 / DRAG_STEPS as f32);
        steps.push((to, moved(to)));
    }
    let end = Point::new(at.x, at.y + by);
    steps.push((end, released()));
    app.feed(&steps)
}

pub(super) fn typed(app: &mut Harness, at: Point, trim: bool) -> usize {
    let key = |key: keyboard::Key, text: Option<&str>| {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: text.map(Into::into),
            repeat: false,
        })
    };
    let digit = keyboard::Key::Character(TYPED.into());
    let enter = keyboard::Key::Named(keyboard::key::Named::Enter);
    let mut steps = vec![(at, moved(at)), (at, pressed()), (at, released())];
    if trim {
        let erase = keyboard::Key::Named(keyboard::key::Named::Backspace);
        steps.push((at, key(erase, None)));
    }
    steps.push((at, key(digit, Some(TYPED))));
    steps.push((at, key(enter, None)));
    app.feed(&steps)
}

fn control_of(app: &App, place: &crate::frontend::settings::Place, name: &str) -> Option<Control> {
    fn walk(row: &Row, name: &str) -> Option<Control> {
        let mut named = Vec::new();
        row_controls(row, &mut named);
        if named.iter().any(|Named { name: own, .. }| own == name) {
            if let Control::Details { rows, .. } | Control::StackBar { rows, .. } = &row.control
                && let Some(found) = rows.iter().find_map(|nested| walk(nested, name))
            {
                return Some(found);
            }
            return Some(row.control.clone());
        }
        None
    }
    let ctx = app.page_ctx();
    let placed = place.sections.iter().find_map(|section| {
        let paged = crate::frontend::settings::page_rows(section.id, &ctx);
        section.rows().chain(&paged).find_map(|row| walk(row, name))
    });
    let spoken = || {
        let lead = place.lead.as_ref()?;
        lead.say.rows().filter_map(|at| lead.row(at)).find_map(|row| walk(row, name))
    };
    placed.or_else(spoken).or_else(|| {
        let session = app.panels.arrange.as_ref()?;
        if name == OBJECT_SWITCH || name == TOPIC_SWITCH {
            return Some(Control::Static);
        }
        let cards = &session.editor.studio.cards;
        cards.iter().flat_map(|card| &card.settings).find_map(|setting| walk(&setting.row, name))
    })
}

fn dials(control: &Control) -> bool {
    match control {
        Control::Number { .. } | Control::Resolution { .. } => true,
        Control::TextField { path, .. } => crate::frontend::settings::scrubs_text(path),
        _ => false,
    }
}

fn stored(app: &App, path: Option<&str>) -> Option<Value> {
    path.and_then(|path| skwd_config::get(app.config.root(), path).cloned())
}

fn suffixed(probe: &Probed, suffix: &str) -> bool {
    probe.instance.strip_suffix(suffix).is_some_and(|head| head.ends_with('.'))
}

fn drive(app: &mut Harness, probe: &Probed, control: &Control) -> usize {
    let at = centre(probe);
    if suffixed(probe, EDITOR_INSTANCE) {
        return typed(app, at, matches!(control, Control::Resolution { .. }));
    }
    if suffixed(probe, WHEEL_INSTANCE) {
        let (from, to) = (Point::new(at.x - DRAG, at.y), Point::new(at.x + DRAG, at.y));
        return app.feed(&[
            (from, moved(from)),
            (from, pressed()),
            (to, moved(to)),
            (to, released()),
        ]);
    }
    if let Control::KeyBinding { .. } = control {
        let units = click(app, at);
        let bound = keyboard::Key::Character(CAPTURED.into());
        let units = units
            + send(&mut app.app, Message::KeyPressed(bound, keyboard::Modifiers::empty(), None));
        settle(&mut app.app);
        return units;
    }
    if !dials(control) || probe.instance != probe.function {
        return click(app, at);
    }
    let before = stored(&app.app, control.path());
    let units = drag(app, at, -DRAG);
    if stored(&app.app, control.path()) != before {
        return units;
    }
    let Some(again) = app.reveal(&probe.instance) else {
        return units;
    };
    units + drag(app, centre(&again), DRAG)
}

struct Target {
    recipe: Vec<String>,
    probe: Probed,
}

fn staged(mode: DisplayMode, place: &str, section: usize, recipe: &[String]) -> Option<Harness> {
    let mut harness = Harness::over(opened(mode, place, section));
    for step in recipe {
        let found = harness.reveal(step)?;
        let current = harness.app.place_source().place(place);
        let control = control_of(&harness.app, &current, &found.function)?;
        drive(&mut harness, &found, &control);
    }
    Some(harness)
}

fn settings_probes(harness: &mut Harness) -> Vec<Probed> {
    harness.probe().into_iter().filter(|item| item.surface == SURFACE).collect()
}

fn known_here(harness: &mut Harness, target: &str) -> Vec<String> {
    let found: Vec<String> = surveyed(harness).into_iter().map(|item| item.instance).collect();
    harness.reveal(target);
    found
}

fn surveyed(harness: &mut Harness) -> Vec<Probed> {
    harness.survey().into_iter().filter(|item| item.surface == SURFACE).collect()
}

fn sweep_section(
    sweep: &mut Sweep,
    rows: &[Function],
    mode: DisplayMode,
    place: &str,
    index: usize,
) {
    let mut base = Harness::over(opened(mode, place, index));
    let mut known: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<Target> = surveyed(&mut base)
        .into_iter()
        .filter(|probe| known.insert(probe.instance.clone()))
        .map(|probe| Target { recipe: Vec::new(), probe })
        .collect();
    let opened_rows = controls::catalogue(&base.app);
    let mut at = 0;
    while let Some(Target { recipe, probe }) = queue
        .get(at)
        .map(|target| Target { recipe: target.recipe.clone(), probe: target.probe.clone() })
    {
        at += 1;
        let id = controls::setting_id(place, &probe.instance);
        let function = controls::setting_id(place, &probe.function);
        let gapped = rows
            .iter()
            .chain(&opened_rows)
            .any(|row| row.id == function && row.proof != Proof::SweptGpu);
        let opens = rows
            .iter()
            .chain(&opened_rows)
            .any(|row| row.id == function && matches!(row.effect, Effect::Arrange));
        let repeat = mode != DisplayMode::Slices
            && !opens
            && sweep.instances.get(&id).is_some_and(|depth| *depth <= recipe.len());
        if repeat && std::env::var_os(TRACE).is_some() {
            println!("{mode:?} {id} skipped");
        }
        if probe.reason.is_some() || gapped || repeat {
            continue;
        }
        let Some(mut harness) = staged(mode, place, index, &recipe) else {
            sweep.fail(&id, "could not replay its opener");
            continue;
        };
        let replayed;
        let here = if recipe.is_empty() {
            &opened_rows
        } else {
            replayed = controls::catalogue(&harness.app);
            &replayed
        };
        let Some(row) = here.iter().find(|row| row.id == function) else {
            sweep.fail(&id, "published without a catalogue row");
            continue;
        };
        if row.proof != Proof::SweptGpu {
            continue;
        }
        if !ready(&mut harness, place, &probe, &row.effect) {
            sweep.fail(&id, "could not leave its current state");
            continue;
        }
        let current = harness.app.place_source().place(place);
        let Some(control) = control_of(&harness.app, &current, &probe.function) else {
            sweep.fail(&id, "no row control in this place");
            continue;
        };
        let before: BTreeSet<String> =
            known_here(&mut harness, &probe.instance).into_iter().collect();
        let Some(target) = harness.reveal(&probe.instance) else {
            sweep.fail(&id, "could not scroll into view");
            continue;
        };
        let was = displayed(&harness.app, &control);
        let mut app = std::mem::replace(&mut harness.app, test_app());
        let outcome: Outcome = observe(&mut app, |app| {
            harness.app = std::mem::replace(app, test_app());
            let units = drive(&mut harness, &target, &control);
            *app = std::mem::replace(&mut harness.app, test_app());
            units
        });
        harness.app = app;
        let found = surveyed(&mut harness);
        let after: BTreeSet<String> = found.iter().map(|item| item.instance.clone()).collect();
        let current = harness.app.place_source().place(place);
        let now = control_of(&harness.app, &current, &probe.function)
            .and_then(|control| displayed(&harness.app, &control));
        let press = Press {
            row,
            probe: &probe,
            was,
            now,
            before: &before,
            after: &after,
            outcome: &outcome,
        };
        let shown = press.shows(&control);
        if recipe.len() < DEPTH {
            let mut next = recipe.clone();
            next.push(probe.instance.clone());
            for item in found {
                if !before.contains(&item.instance) && known.insert(item.instance.clone()) {
                    queue.push(Target { recipe: next.clone(), probe: item });
                }
            }
        }
        if std::env::var_os(TRACE).is_some() {
            println!("{mode:?} {id} recipe {recipe:?} shown {shown}");
        }
        sweep.instances.insert(id.clone(), recipe.len());
        sweep.verdict(row, &id, &outcome, shown);
    }
}

fn ready(harness: &mut Harness, place: &str, probe: &Probed, effect: &Effect) -> bool {
    let editing = format!("{}.{EDITOR_INSTANCE}", probe.instance);
    if settings_probes(harness).iter().any(|item| item.instance == editing) {
        let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
        send(&mut harness.app, Message::KeyPressed(escape, keyboard::Modifiers::empty(), None));
        settle(&mut harness.app);
        harness.redraw();
        return !settings_probes(harness).iter().any(|item| item.instance == editing);
    }
    let current = harness.app.place_source().place(place);
    let Some(control) = control_of(&harness.app, &current, &probe.function) else {
        return true;
    };
    let Some(away) = elsewhere(&control, probe).filter(|_| matches!(effect, Effect::Choice(_)))
    else {
        return true;
    };
    let Some(found) = harness.reveal(&away) else {
        return false;
    };
    drive(harness, &found, &control);
    if harness.reveal(&probe.instance).is_some() {
        return true;
    }
    let Some(head) = harness.reveal(&probe.function) else {
        return false;
    };
    drive(harness, &head, &control);
    harness.reveal(&probe.instance).is_some()
}

fn choices(control: &Control) -> Option<(&[(String, String)], &str, &[String])> {
    match control {
        Control::Dropdown { options, current, .. } => Some((options, current, &[])),
        Control::Chips { options, current, disabled, .. } => Some((options, current, disabled)),
        _ => None,
    }
}

fn elsewhere(control: &Control, probe: &Probed) -> Option<String> {
    let (options, current, disabled) = choices(control)?;
    if probe.instance != format!("{}.{current}", probe.function) {
        return None;
    }
    options
        .iter()
        .map(|(value, _)| value)
        .find(|value| *value != current && !disabled.contains(value))
        .map(|value| format!("{}.{value}", probe.function))
}

fn displayed(app: &App, control: &Control) -> Option<String> {
    match control {
        Control::Toggle { value, .. } | Control::ToggleAction { value, .. } => {
            Some(value.to_string())
        }
        Control::Colour { hex, .. } => Some(hex.clone()),
        Control::Dropdown { current, .. } | Control::Chips { current, .. } => Some(current.clone()),
        Control::Number { path, .. } => Some(app.config.num_path(path).to_string()),
        _ => None,
    }
}

const DAEMON_PICKS: [(&str, &str); 1] =
    [("weather.mode.outdoors", wall_proto::rpc::WALL_WEATHER_FOLLOW)];

struct Press<'a> {
    row: &'a Function,
    probe: &'a Probed,
    was: Option<String>,
    now: Option<String>,
    before: &'a BTreeSet<String>,
    after: &'a BTreeSet<String>,
    outcome: &'a Outcome,
}

impl Press<'_> {
    fn reveals_own(&self) -> bool {
        let function = &self.probe.function;
        let own = format!("{function}.");
        self.after.iter().any(|item| {
            *item != self.probe.instance
                && !self.before.contains(item)
                && (item == function || item.starts_with(&own))
        })
    }

    fn shows(&self, control: &Control) -> bool {
        if self.reveals_own() {
            return true;
        }
        if let Some((_, method)) = DAEMON_PICKS.iter().find(|(id, _)| *id == self.probe.instance) {
            return self.outcome.shows(&Effect::Daemon(method));
        }
        let function = &self.probe.function;
        if let (Effect::Choice(_), Some((options, ..))) = (&self.row.effect, choices(control)) {
            let picked = options
                .iter()
                .find(|(value, _)| format!("{function}.{value}") == self.probe.instance);
            if let Some((value, _)) = picked {
                return self.now.as_deref() == Some(value.as_str());
            }
        }
        match &self.row.effect {
            Effect::Setting(path) | Effect::Choice(path) => {
                self.outcome.config_at(path) || self.was != self.now
            }
            effect => self.outcome.shows(effect),
        }
    }
}

fn place_ids(app: &App) -> std::collections::HashMap<&'static str, BTreeSet<String>> {
    let source = app.place_source();
    source
        .places()
        .into_iter()
        .map(|place| {
            let ids = controls::place_controls(app, &source, &place);
            (place.key, ids.into_iter().map(|control| control.id).collect())
        })
        .collect()
}

#[test]
#[ignore = "offscreen GPU sweep of every settings control"]
fn every_setting_presses() {
    crate::shell::use_bundled_fonts(crate::i18n::Script::Latin);
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let rows: Vec<Function> = controls::catalogue(&picker());
    let mut sweep = Sweep::default();
    let slices = place_ids(&picker());
    for mode in DisplayMode::ALL {
        let app = in_mode(mode);
        let places = app.place_source().places();
        let own = place_ids(&app);
        for place in places.iter().filter(|place| {
            mode == DisplayMode::Slices
                || own[place.key].iter().any(|id| !slices[place.key].contains(id))
        }) {
            for index in 0..place.sections.len() {
                let start = Instant::now();
                sweep_section(&mut sweep, &rows, mode, place.key, index);
                if std::env::var_os(TRACE).is_some() {
                    println!("{mode:?} {} {index} took {:?}", place.key, start.elapsed());
                }
            }
        }
    }
    let missed: Vec<_> = rows
        .iter()
        .filter(|row| row.id.starts_with(SURFACE))
        .filter(|row| row.proof == Proof::SweptGpu && !sweep.pressed.contains(&row.id))
        .map(|row| row.id.as_str())
        .collect();
    let page = crate::frontend::settings::page_key::LIBRARY_FOLDERS_AND_PROFILES;
    let states = format!("library.profiles.0.{}.", crate::frontend::settings::FOLDER_SEGMENT);
    let states = controls::setting_id(page, &states);
    assert!(sweep.pressed.iter().any(|id| id.starts_with(&states)), "folder states unpressed");
    let failures = sweep.report();
    assert!(
        failures.is_empty() && missed.is_empty(),
        "{failures:#?}\nnever pressed ({}): {missed:#?}",
        missed.len()
    );
}

#[test]
fn editor_publishes_folders() {
    use crate::frontend::settings::{PROFILES_EDITOR, page_key};
    let page = page_key::LIBRARY_FOLDERS_AND_PROFILES;
    let sections = picker().place_source().place(page).sections;
    let editor = sections.iter().position(|section| section.id == PROFILES_EDITOR).expect("editor");
    let app = opened(DisplayMode::Slices, page, editor);
    let source = app.place_source();
    let rows: Vec<_> = controls::place_controls(&app, &source, &source.place(page))
        .into_iter()
        .filter(|control| control.gap.is_none())
        .map(|control| control.id)
        .collect();
    let chips = |path: &str| controls::setting_id(page, path);
    for folder in &app.library_session.all_folders {
        let tag = crate::contracts::settings::folder_tag(folder);
        let path =
            format!("library.profiles.0.{}.{tag}", crate::frontend::settings::FOLDER_SEGMENT);
        assert!(rows.contains(&chips(&path)), "{folder}");
    }
    assert!(!app.library_session.all_folders.is_empty());
    assert!(rows.contains(&chips("library.profiles.0.workshop")));
}
