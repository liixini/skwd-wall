#[cfg(test)]
#[path = "wallpapers_tests.rs"]
mod tests;

use std::collections::HashSet;

use crate::contracts::settings::drawing::{self, Phase};
use crate::contracts::settings::transitions;
use crate::contracts::settings::{SettingsSource, keys};
use crate::i18n::{text, tr, tr_args};

use super::category::{APP, DISPLAYS, INTEGRATIONS, PLAYBACK, TRANSITIONS};
use super::library::PACK_INVALID;
use super::pages::selected_reason;
use super::places::{
    Asleep, Bind, Choice, LIST_KEY, PlaceSource, SUMMARY_JOINER, bind, checks, column, listed,
    looked, marked, note, noted, park, pointed, rows, spoken, take, warned,
};
use super::tables::{SHADER_FAMILY_KEY, transition_name};
use super::tabs::{
    Counted, Detection, RuntimeStatus, asleep_rows, detection, niri_rows, plasma_lock_rows,
    take_card, take_control_paths,
};
use super::{
    ActionId, Cell, Control, Group, GroupKind, Look, Note, Notice, Row, Say, Section, SectionId,
    Span, Trim,
};

use keys::drawing as draw;
use keys::paper;
use keys::playback;
use keys::transition;
use keys::we_render as scenes;

pub(super) const BORROWED: [&str; 3] =
    [keys::performance::GPU_DEVICE, paper::VIDEO_MULTI_PROCESS, paper::SOFTWARE_VIDEO_DECODE];

pub(super) const DISPLAY_LIST: &str = "settings-tab-displays";
pub(super) const PLAY: &str = "settings-wallpapers-play";
pub(crate) const MOTION: &str = "settings-section-wallpaper-transitions";
pub(super) const AWWW: &str = "settings-section-awww-transition";
pub(crate) const PREPARATION: &str = "settings-wallpapers-preparation";
pub(super) const SOUND: &str = "settings-wallpapers-sound";
pub(super) const PAUSE: &str = "settings-playback-pause-title";
pub(super) const PLASMA: &str = "settings-wallpapers-plasma";
pub(super) const NIRI: &str = "settings-wallpapers-niri";

const DISPLAYS_CARD: &str = "settings-displays-card";
const ENGINE_CARD: &str = "settings-section-display";
const AUDIO_CARD: &str = "settings-section-audio";
const SCENES_CARD: &str = "settings-section-workshop-rendering";
const MOTION_CARD: &str = "settings-section-wallpaper-transitions";
const SAND_CARD: &str = "settings-section-transition-performance";
const DRAWING_CARD: &str = "settings-drawing-card";
pub(super) const MOTION_TITLE: &str = "settings-transitions-transitions-card";

const DISPLAYS_DESC: &str = "settings-wallpapers-displays-desc";
const DISPLAYS_SAY: &str = "settings-wallpapers-displays-say";
const LOCK_TITLE: &str = "settings-wallpapers-lock";
const LOCK_HINT: &str = "settings-wallpapers-lock-only";
const PLAY_DESC: &str = "settings-wallpapers-play-desc";
const PLAY_SAY: &str = "settings-wallpapers-play-say";
const LAYER_BACKGROUND: &str = "settings-wallpapers-layer-background";
const GPU_HINT: &str = "settings-wallpapers-gpu-hint";
const TIMEOUT_HINT: &str = "settings-wallpapers-timeout-hint";
const ANIMATED: &str = "settings-wallpapers-animated";
const SCENES_TITLE: &str = "settings-wallpapers-scenes";
const SCENES_HINT: &str = "settings-wallpapers-scenes-hint";
const PARTICLES_HINT: &str = "settings-wallpapers-particles-hint";
const MOTION_DESC: &str = "settings-wallpapers-transitions-desc";
const MOTION_SAY: &str = "settings-wallpapers-transitions-kept";
const MOTION_OFF: &str = "settings-wallpapers-transitions-off";
const MOTION_OFF_FOOT: &str = "settings-wallpapers-transitions-off-foot";
const PREVIEW: &str = "settings-transitions-preview-card";
const PREPARED_PREVIEW: &str = "settings-wallpapers-preview-prepared";
const PREVIEW_TITLE: &str = "settings-transitions-show-preview-label";
const PREVIEW_HINT: &str = "settings-wallpapers-preview-hint";
pub(super) const PRIMARY_BLANK: &str = "settings-wallpapers-primary-blank";
const AWWW_DESC: &str = "settings-wallpapers-awww-desc";
const AWWW_SAY: &str = "settings-wallpapers-awww-say";
const AWWW_NONE: &str = "settings-wallpapers-awww-none";
const AWWW_NO_TYPE: &str = "settings-wallpapers-awww-no-type";
const WAVE_TITLE: &str = "settings-wallpapers-wave";
const WAVE_HINT: &str = "settings-wallpapers-wave-hint";
const POSITION_HINT: &str = "settings-wallpapers-position-hint";
const BEZIER_HINT: &str = "settings-wallpapers-bezier-hint";
const BEZIER_BLANK: &str = "settings-wallpapers-bezier-blank";
const INVERT_HINT: &str = "settings-wallpapers-invert-hint";
const PREPARATION_DESC: &str = "settings-wallpapers-preparation-desc";
const PREPARATION_SAY: &str = "settings-wallpapers-preparation-say";
const COUNTING: &str = "settings-wallpapers-preparation-counting";
const UNCOUNTED: &str = "settings-wallpapers-preparation-uncounted";
const DRAWING_BLOCKED: &str = "settings-wallpapers-drawing-blocked";
const PLAN: &str = "settings-wallpapers-plan";
const STANDS_IN: &str = "settings-wallpapers-preview-stands-in";
pub(crate) const PREPARING: &str = "settings-wallpapers-preparing";
const PREPARE: &str = "settings-wallpapers-prepare";
const PREPARE_NOW: &str = "settings-wallpapers-prepare-now";
pub(crate) const PACK: &str = "settings-drawing-pack-label";
const PACK_BLANK: &str = "settings-wallpapers-pack-blank";
const CACHE: &str = "settings-drawing-cache-label";
const UNAVAILABLE: &str = "settings-drawing-unavailable-label";
const PROGRESS: &str = "settings-drawing-progress-label";
const DEVICE_HINT: &str = "settings-wallpapers-device-hint";
const MEMORY_HINT: &str = "settings-wallpapers-memory-hint";
const DEVICE_GPU_HINT: &str = "settings-wallpapers-device-gpu-hint";
const MEMORY_GPU_HINT: &str = "settings-wallpapers-memory-gpu-hint";
const MEMORY_INTEGRATED: &str = "settings-wallpapers-memory-integrated";
const DEVICE_CPU_HINT: &str = "settings-wallpapers-device-cpu-hint";
const MEMORY_CPU_HINT: &str = "settings-wallpapers-memory-cpu-hint";
const PACK_GPU: &str = "settings-wallpapers-pack-gpu";
const PACK_LIGHT: &str = "settings-wallpapers-pack-light";
const PACK_ACTION: &str = "settings-drawing-pack-action";
pub(super) const NO_GPU_SAY: &str = "settings-wallpapers-no-gpu-say";
const NO_GPU_FOUND: &str = "settings-wallpapers-no-gpu-found";
const NO_GPU_CHOOSE: &str = "settings-wallpapers-no-gpu-choose";
const NO_GPU_TITLE: &str = "settings-wallpapers-no-gpu-title";
pub(crate) const PROCESSOR: &str = "settings-wallpapers-processor";
const PROCESSOR_HINT: &str = "settings-wallpapers-processor-hint";
const SLOW_SAY: &str = "settings-wallpapers-slow-say";
const SLOW_MEMORY: &str = "settings-wallpapers-slow-memory";
const SLOW_CORES: &str = "settings-wallpapers-slow-cores";
const SLOW_UNKNOWN: &str = "settings-wallpapers-slow-unknown";
const SLOW_MEMORY_FIX: &str = "settings-wallpapers-slow-memory-fix";
const SLOW_CORES_FIX: &str = "settings-wallpapers-slow-cores-fix";
const SLOW_UNKNOWN_FIX: &str = "settings-wallpapers-slow-unknown-fix";
const SLOW_CONTACT: &str = "settings-wallpapers-slow-contact";
const GB_TENTHS: u64 = 10;
const DISCORD: &str = "https://discord.gg/cgxy8EEVmz";
const LIGHT: &str = "settings-wallpapers-light";
const LIGHT_HINT: &str = "settings-wallpapers-light-hint";
const LIGHT_INSTALLED: &str = "settings-wallpapers-light-installed";
const SWITCH: &str = "drawing-upgrade-switch";
const FILES_DESC: &str = "settings-wallpapers-files-desc";
const PREPARING_SAY: &str = "settings-wallpapers-preparing-say";
const SCOPE_SELECTED_PHRASE: &str = "settings-wallpapers-scope-selected-phrase";
const SCOPE_VIEW_PHRASE: &str = "settings-wallpapers-scope-view-phrase";
const SOUND_DESC: &str = "settings-wallpapers-sound-desc";
const SOUND_SAY: &str = "settings-wallpapers-sound-say";
const SOUND_MUTED: &str = "settings-wallpapers-sound-muted";
const VOLUME_HEADING: &str = "settings-wallpapers-volume";
const OTHER_APPS: &str = "settings-wallpapers-other-apps";
const PAUSE_DESC: &str = "settings-wallpapers-pause-desc";
const PAUSE_SAY: &str = "settings-wallpapers-pause-say";
const PAUSE_BLIND: &str = "settings-wallpapers-pause-blind";
const PAUSE_APPS: &str = "settings-wallpapers-pause-apps";
const PAUSE_NONE: &str = "settings-wallpapers-pause-none";
const PAUSE_RULES: &str = "settings-wallpapers-pause-rules";
const PROCESS_HINT: &str = "settings-wallpapers-process-hint";
const PROCESS_ACTION: &str = "settings-wallpapers-process-action";
const PROCESS_BLANK: &str = "settings-wallpapers-process-blank";
const RESUME_HINT: &str = "settings-wallpapers-resume-hint";
const SCOPE_ALL: &str = "settings-wallpapers-scope-all";
const SCOPE_DISPLAY: &str = "settings-wallpapers-scope-display";
const PLASMA_DESC: &str = "settings-wallpapers-plasma-desc";
const PLASMA_SAY: &str = "settings-wallpapers-plasma-say";
const PLASMA_LEFT: &str = "settings-wallpapers-plasma-left";
const PLASMA_STATIC: &str = "settings-wallpapers-plasma-static";
const PLASMA_FOLLOW: &str = "settings-wallpapers-plasma-follow";
const PLASMA_OFF_ROW: &str = "settings-wallpapers-plasma-off-row";
const IMAGE_HINT: &str = "settings-wallpapers-image-hint";
const IMAGE_BLANK: &str = "settings-wallpapers-image-blank";
const DYNAMIC_HINT: &str = "settings-wallpapers-dynamic-hint";
const NIRI_DESC: &str = "settings-wallpapers-niri-desc";
const NIRI_SAY: &str = "settings-wallpapers-niri-say";
const NIRI_OFF: &str = "settings-wallpapers-niri-off";
const SOURCE: &str = "settings-wallpapers-source";
const LOOK: &str = "settings-wallpapers-look";
const SOURCE_BLANK: &str = "settings-wallpapers-source-blank";
const BLUR: &str = "settings-wallpapers-blur";
const RADII: &str = "settings-wallpapers-radii";
const RADII_HINT: &str = "settings-wallpapers-radii-hint";
const DIM_HINT: &str = "settings-wallpapers-dim-hint";
const RULE: &str = "settings-niri-rule-label";

const LOCKS: [&str; 3] = ["none", "one", "some"];
const DETECTING: &str = "detecting";
const COVERAGE_STATES: [&str; 3] = ["empty", "stale", "ready"];
const STEP_HINT: &str = "settings-paper-awww-step-desc";
const LAYER_SLOT: Bind<'_> = Bind::new("layer", paper::WALLPAPER_LAYER);
const SCOPE_SLOT: Bind<'_> = Bind::new("scope", playback::FULLSCREEN_SCOPE);
const MODE_SLOT: Bind<'_> = Bind::new("mode", keys::plasma::LOCK_SCREEN_MODE);
const BACKEND_SLOT: Bind<'_> = Bind::new("backend", paper::ENGINE);
const FILL_SLOT: Bind<'_> = Bind::new("fill", keys::display::FILL_MODE);
pub(super) const VOLUME_SLOT: Bind<'_> = Bind::new("volume", keys::wallpaper::VOLUME);
const DIM_SLOT: Bind<'_> = Bind::new("dim", keys::niri::BACKDROP_DIM);
const IMAGE_SLOT: Bind<'_> =
    Bind { blank: Some(IMAGE_BLANK), ..Bind::new("image", keys::plasma::LOCK_SCREEN_IMAGE) };
const AWWW_SLOTS: [Bind<'_>; 3] = [
    Bind::new("type", paper::AWWW_TRANSITION_TYPE),
    Bind::new("filter", paper::AWWW_FILTER),
    Bind::new("duration", paper::AWWW_TRANSITION_DURATION_MS),
];

const CUT: Choice = Choice { arg: "cut", values: ["no", "yes"] };
const DUCKS: Choice = Choice { arg: "duck", values: ["no", "yes"] };
const BLIND: Choice = Choice { arg: "blind", values: ["some", "all"] };
const LISTED: Choice = Choice { arg: "apps", values: ["no", "yes"] };
const BATTERY: Choice = Choice { arg: "battery", values: ["no", "yes"] };
const AUTOMATIC: Choice = Choice { arg: "auto", values: ["no", "yes"] };
const SCOPE_ARG: &str = "scope";
const SCENES_AS: Choice = Choice { arg: "scenes", values: ["poster", "live"] };
const BLURRED: Choice = Choice { arg: "blur", values: ["no", "yes"] };
const RECOLOURED: Choice = Choice { arg: "auto", values: ["no", "yes"] };
const DIM_CELL: usize = 2;
const STATE_ARG: &str = "state";
const NAMES_ARG: &str = "names";
const KIND_ARG: &str = "kind";
const RULES_ARG: &str = "rules";
const SHOWN_ARG: &str = "source";
const BACKGROUND: &str = "background";
const RANDOM: &str = transitions::RANDOM;
const NONE: &str = transitions::NONE;
const REASON_ARG: &str = "reason";
const PLAYED_ARG: &str = "played";
const WANTED_ARG: &str = "wanted";
const SHADER_ARG: &str = "shader";
const OTHERWISE_ARG: &str = "otherwise";
const READY_ARG: &str = "ready";
const TOTAL_ARG: &str = "total";
const STALE_ARG: &str = "stale";
const SIDES_ARG: &str = "sides";
const SIDES_BOTH: &str = "settings-wallpapers-sides-both";
const SIDES_DRAWING: &str = "settings-wallpapers-sides-drawing";
const SIDES_SUBJECT_FIRST: &str = "settings-wallpapers-sides-subject-first";
const SHADED: &str = "shader";
const EFFECT_ARG: &str = "effect";
const LIVE: &str = "live";
const STATIC: &str = "static";
const FOLLOW: &str = "follow";
const OFF: &str = "off";
const STATIONARY: &str = "stationary";
const SCOPE_DISPLAY_VALUE: &str = "display";
const FOLLOWED: &str = "current";
const OWN: &str = "own";
const NIRI_PREFIX: &str = "niri.";
const AWWW_PREFIX: &str = "paper.awww";

const PAUSE_WINDOWS: [(&str, &str); 4] = [
    (playback::FULLSCREEN, "settings-wallpapers-rule-fullscreen"),
    (playback::MAXIMIZED, "settings-wallpapers-rule-maximised"),
    (playback::FOCUSED, "settings-wallpapers-rule-focused"),
    (keys::niri::FULL_WIDTH_PAUSE, "settings-wallpapers-rule-full-width"),
];
const NIRI_BLURS: [&str; 3] = [
    keys::niri::BACKDROP_BLUR_STATIC,
    keys::niri::BACKDROP_BLUR_VIDEO,
    keys::niri::BACKDROP_BLUR_WE,
];
const NIRI_RADII: [&str; 3] = [
    keys::niri::BACKDROP_BLUR_STATIC_RADIUS,
    keys::niri::BACKDROP_BLUR_VIDEO_RADIUS,
    keys::niri::BACKDROP_BLUR_WE_RADIUS,
];

pub(super) fn compose(source: &PlaceSource<'_>) -> Vec<Section> {
    let cfg = source.cfg;
    let mut playback = source.cards(PLAYBACK);
    let mut motion = source.cards(TRANSITIONS);
    let mut sections =
        vec![displays(source), play(source, &mut playback), transitions(source, &mut motion)];
    let awww_rows = take_card(&mut motion, text(AWWW));
    if !awww_rows.is_empty() {
        sections.push(awww(cfg, awww_rows));
    }
    sections.extend(preparation(source, take_card(&mut motion, text(DRAWING_CARD))));
    sections.push(sound(source, take_card(&mut playback, text(AUDIO_CARD))));
    sections.push(pause(source, take_card(&mut playback, text(PAUSE))));
    sections.push(plasma(cfg));
    if cfg.is_niri() {
        sections.push(niri(source));
    }
    sections
}

pub(super) fn asleep(sections: &[Section], source: &PlaceSource<'_>) -> Vec<Asleep> {
    let mut seen: HashSet<String> = sections
        .iter()
        .flat_map(Section::rows)
        .filter_map(|row| row.control.path().map(str::to_string))
        .collect();
    asleep_rows(source.cfg, source.themes)
        .into_iter()
        .filter(|row| row.control.path().is_some_and(|path| seen.insert(path.to_string())))
        .filter_map(|row| {
            let wakes = wakes(row.control.path()?)?;
            Some(Asleep { row, wakes })
        })
        .collect()
}

fn wakes(path: &str) -> Option<&'static str> {
    match path {
        transition::PREVIEW_FPS => Some(transition::PREVIEW),
        transition::DURATION_MS => Some(transition::PRESET_TIMING),
        transition::PRESET_TIMING
        | transition::SHADER
        | transition::OTHERWISE
        | transition::SAND_QUALITY => Some(SHADER_FAMILY_KEY),
        scenes::FPS | scenes::SCALING | scenes::DISABLE_PARTICLES => Some(keys::features::STEAM),
        keys::niri::OVERVIEW_ONLY_PLAYBACK => Some(keys::niri::OVERVIEW_MODE),
        keys::niri::FULL_WIDTH_PAUSE => Some(playback::FULLSCREEN),
        keys::plasma::LOCK_SCREEN_IMAGE | keys::plasma::LOCK_SCREEN_DYNAMIC => {
            Some(keys::plasma::LOCK_SCREEN_MODE)
        }
        _ if path.starts_with(AWWW_PREFIX) => Some(paper::ENGINE),
        _ if path.starts_with(NIRI_PREFIX) => Some(keys::niri::OVERVIEW_BACKDROP),
        _ => None,
    }
}

fn headed(rows: Vec<Row>, title: &str, hint: Option<&str>) -> Vec<Row> {
    rows.into_iter()
        .map(|row| {
            let desc = [row.title.as_str(), row.desc.as_str()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let note = hint.map_or(Note::Quiet, |hint| Note::Own(hint.to_string()));
            let own_title = Some(row.title).filter(|own| !own.is_empty());
            Row {
                title: title.to_string(),
                desc,
                look: Look { note, own_title, ..row.look },
                control: row.control,
            }
        })
        .collect()
}

pub(super) fn blanked(rows: Vec<Row>, blank: &'static str) -> Vec<Row> {
    rows.into_iter()
        .map(|row| Row { look: Look { blank: Some(tr(blank).to_string()), ..row.look }, ..row })
        .collect()
}

fn phrased(slot: Bind<'static>, key: Option<&'static str>) -> Bind<'static> {
    Bind { blank: key, ..slot }
}

fn notes(section: &mut Section, lines: &[String]) {
    if !lines.is_empty() {
        section.say.notes.push(lines.join(SUMMARY_JOINER));
    }
}

fn displays(source: &PlaceSource<'_>) -> Section {
    let mut cards = source.cards(DISPLAYS);
    let mut pool = take_card(&mut cards, text(DISPLAYS_CARD));
    let head = take_control_paths(&mut pool, &[keys::display::FILL_MODE]);
    let (mut live, mut gone, mut plain, mut locked) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for Row { title, desc, control, look } in pool {
        let Control::StackBar { summary, rows: mut inner, .. } = control else {
            plain.push(Row { title, desc, control, look });
            continue;
        };
        let lead = take(&mut inner, |control| matches!(control, Control::Screen(_)));
        let connected = lead
            .iter()
            .any(|row| matches!(&row.control, Control::Screen(screen) if screen.connected));
        let hint = if summary.is_empty() { desc } else { [desc, summary].join(SUMMARY_JOINER) };
        let lock = take(&mut inner, |control| matches!(control, Control::Toggle { .. }));
        if lock.iter().any(|row| row.control.switched_on() == Some(true)) {
            locked.push(title.clone());
        }
        let placement = take(&mut inner, |control| matches!(control, Control::Chips { .. }));
        let rows = if connected { &mut live } else { &mut gone };
        rows.extend(lead);
        rows.extend(headed(placement, &title, Some(&hint)));
        rows.extend(inner);
        rows.extend(headed(lock, &tr_args!(LOCK_TITLE, name => title.as_str()), None));
    }
    let detecting = !source.runtime.connected && source.runtime.statuses.is_empty();
    let state = match locked.len() {
        _ if detecting => DETECTING,
        0 => LOCKS[0],
        1 => LOCKS[1],
        _ => LOCKS[2],
    };
    let names: Vec<&str> = locked.iter().map(String::as_str).collect();
    let names = if names.is_empty() { String::new() } else { listed(LIST_KEY, &names) };
    live.extend(gone);
    let tabled = !live.is_empty();
    let table = Group {
        note: Some(tr(LOCK_HINT).to_string()),
        ..Group::new(GroupKind::Displays, None, live)
    };
    let section = Section {
        head,
        groups: vec![if tabled { table } else { column(None, plain) }],
        span: if tabled { Span::Full } else { Span::Column },
        ..Section::new(SectionId::new(DISPLAYS, DISPLAY_LIST), tr(DISPLAY_LIST), tr(DISPLAYS_DESC))
    };
    spoken(section, |section| {
        bind(section, DISPLAYS_SAY, &[FILL_SLOT], &[(STATE_ARG, state), (NAMES_ARG, &names)])
    })
}

fn play(source: &PlaceSource<'_>, playback: &mut Vec<(super::Card, Vec<Row>)>) -> Section {
    let cfg = source.cfg;
    let mut pool = take_card(playback, text(ENGINE_CARD));
    let mut scene_rows = take_card(playback, text(SCENES_CARD));
    let mut borrowed: Vec<_> = source.cards(APP).into_iter().flat_map(|(_, rows)| rows).collect();
    let mut engine = rows(&mut borrowed, &[(keys::performance::GPU_DEVICE, Some(GPU_HINT))]);
    engine.extend(rows(&mut pool, &[(paper::LOAD_TIMEOUT_SECONDS, Some(TIMEOUT_HINT))]));
    engine.extend(rows(
        &mut borrowed,
        &[(paper::VIDEO_MULTI_PROCESS, None), (paper::SOFTWARE_VIDEO_DECODE, None)],
    ));
    let head = take_control_paths(&mut pool, &[paper::ENGINE, paper::WALLPAPER_LAYER]);
    let mut animated = headed(
        take_control_paths(&mut scene_rows, &[scenes::FPS]),
        tr(SCENES_TITLE),
        Some(tr(SCENES_HINT)),
    );
    animated.extend(looked(rows(&mut scene_rows, &[(scenes::SCALING, None)]), Cell::Beside));
    animated.extend(rows(&mut scene_rows, &[(scenes::DISABLE_PARTICLES, Some(PARTICLES_HINT))]));
    animated.extend(noted(pool, None));
    let section = Section {
        head,
        groups: vec![column(None, engine), column(Some(ANIMATED), animated)],
        ..Section::new(SectionId::new(PLAYBACK, PLAY), tr(PLAY), tr(PLAY_DESC))
    };
    let layer = cfg.text(paper::WALLPAPER_LAYER);
    let background = (layer.is_empty() || layer == BACKGROUND).then_some(LAYER_BACKGROUND);
    let layer = phrased(LAYER_SLOT, background);
    spoken(section, |section| bind(section, PLAY_SAY, &[BACKEND_SLOT, layer], &[]))
}

fn fallback_notes(source: &PlaceSource<'_>, chosen: &str) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(plan) = source.runtime.plan.filter(|plan| plan.played.played != plan.played.wanted)
    {
        let played = &plan.played;
        let mut args = fluent::FluentArgs::new();
        args.set(REASON_ARG, played.reason.label());
        args.set(PLAYED_ARG, transition_name(&played.played));
        args.set(WANTED_ARG, transition_name(&played.wanted));
        let (arg, value) = CUT.pick(played.played == NONE);
        args.set(arg, value);
        lines.push(crate::i18n::format(PLAN, &args));
    }
    let needy = transitions::needs_of(chosen) != transitions::Needs::Nothing;
    if needy && source.runtime.coverage.is_some() {
        lines.push(covered(source.runtime));
    }
    lines
}

fn broken(played: &transitions::Played) -> bool {
    use transitions::Reason;
    let failed = matches!(played.reason, Reason::SourceUnavailable | Reason::Failed);
    failed && played.played != played.wanted
}

fn stand_in(cfg: &dyn SettingsSource, chosen: &str) -> Option<String> {
    let needy = transitions::needs_of(chosen) != transitions::Needs::Nothing;
    if !needy || !cfg.flag_default_true(transition::PREVIEW) {
        return None;
    }
    if transitions::needs_of(chosen) == transitions::Needs::Analysis {
        return Some(tr(PREPARED_PREVIEW).to_string());
    }
    let otherwise = cfg.text(transition::OTHERWISE);
    let mut args = fluent::FluentArgs::new();
    args.set(SHADER_ARG, transition_name(chosen));
    args.set(OTHERWISE_ARG, transition_name(&otherwise));
    let (arg, value) = CUT.pick(otherwise == NONE);
    args.set(arg, value);
    Some(crate::i18n::format(STANDS_IN, &args))
}

fn transitions(source: &PlaceSource<'_>, cards: &mut Vec<(super::Card, Vec<Row>)>) -> Section {
    let cfg = source.cfg;
    let mut pool = take_card(cards, text(MOTION_CARD));
    pool.extend(take_card(cards, text(SAND_CARD)));
    let master = take_control_paths(&mut pool, &[transition::ENABLED]).pop();
    let on = master.as_ref().and_then(|row| row.control.switched_on()).unwrap_or(true);
    let chosen = cfg.text(transition::SHADER);
    let mut preview = headed(
        take_control_paths(&mut pool, &[transition::PREVIEW]),
        tr(PREVIEW_TITLE),
        Some(tr(PREVIEW_HINT)),
    );
    let preview_rate = take_control_paths(&mut pool, &[transition::PREVIEW_FPS]);
    preview.extend(looked(noted(preview_rate, None), Cell::Joined));
    let stage = take(&mut pool, |control| matches!(control, Control::Preview));
    let random = chosen.is_empty() || chosen == RANDOM;
    let kind = if random { RANDOM } else { SHADED };
    let effect = transition_name(&chosen);
    let id = SectionId::new(TRANSITIONS, MOTION);
    let mut preview_group = column(Some(PREVIEW), preview);
    preview_group.note = stand_in(cfg, &chosen);
    let mut section = Section {
        master,
        head: vec![pointed(SHADER_FAMILY_KEY)],
        groups: vec![preview_group, column(None, stage)],
        ..Section::new(id, tr(MOTION_TITLE), tr(MOTION_DESC))
    };
    let mut lines = fallback_notes(source, &chosen);
    if !on {
        let parked: Vec<_> = std::mem::take(&mut section.groups)
            .into_iter()
            .flat_map(|group| group.rows)
            .filter(|row| {
                !matches!(row.control, Control::Segment | Control::Preview | Control::Static)
            })
            .collect();
        section.head.extend(parked);
        section.foot = Some(tr(MOTION_OFF_FOOT).to_string());
        let mut section =
            spoken(section, |_| Some(Say { text: tr(MOTION_OFF).to_string(), ..Say::default() }));
        park(&mut section, transition::ENABLED, |_| true);
        notes(&mut section, &lines);
        return section;
    }
    if source.runtime.plan.is_some_and(|plan| broken(&plan.played)) {
        let line = lines.remove(0);
        return warned(section, line, lines);
    }
    let mut section = spoken(section, |section| {
        bind(
            section,
            MOTION_SAY,
            &super::places::NO_SLOTS,
            &[(KIND_ARG, kind), (EFFECT_ARG, &effect)],
        )
    });
    notes(&mut section, &lines);
    section
}

fn awww(cfg: &dyn SettingsSource, mut pool: Vec<Row>) -> Section {
    let head = take_control_paths(&mut pool, &AWWW_SLOTS.map(|slot| slot.path));
    let left = rows(
        &mut pool,
        &[
            (paper::AWWW_TRANSITION_FPS, None),
            (paper::AWWW_TRANSITION_STEP, Some(STEP_HINT)),
            (paper::AWWW_TRANSITION_ANGLE, None),
        ],
    );
    let mut right = headed(
        take_control_paths(&mut pool, &[paper::AWWW_TRANSITION_WAVE_WIDTH]),
        tr(WAVE_TITLE),
        Some(tr(WAVE_HINT)),
    );
    right.extend(looked(
        rows(&mut pool, &[(paper::AWWW_TRANSITION_WAVE_HEIGHT, None)]),
        Cell::Joined,
    ));
    right.extend(rows(&mut pool, &[(paper::AWWW_TRANSITION_POS, Some(POSITION_HINT))]));
    right.extend(blanked(
        rows(&mut pool, &[(paper::AWWW_TRANSITION_BEZIER, Some(BEZIER_HINT))]),
        BEZIER_BLANK,
    ));
    right.extend(rows(&mut pool, &[(paper::AWWW_INVERT_Y, Some(INVERT_HINT))]));
    let section = Section {
        head,
        groups: vec![column(None, left), column(None, right)],
        ..Section::new(SectionId::new(PLAYBACK, AWWW), tr(AWWW), tr(AWWW_DESC))
    };
    let current = cfg.text(paper::AWWW_TRANSITION_TYPE);
    if current == NONE {
        let slot = phrased(AWWW_SLOTS[0], Some(AWWW_NO_TYPE));
        let mut section = spoken(section, |section| bind(section, AWWW_NONE, &[slot], &[]));
        park(&mut section, paper::AWWW_TRANSITION_TYPE, |_| true);
        return section;
    }
    spoken(section, |section| bind(section, AWWW_SAY, &AWWW_SLOTS, &[]))
}

struct Hints {
    files: Option<&'static str>,
    device: &'static str,
    memory: &'static str,
}

const GPU_HINTS: Hints =
    Hints { files: Some(PACK_GPU), device: DEVICE_GPU_HINT, memory: MEMORY_GPU_HINT };
const PROCESSOR_HINTS: Hints =
    Hints { files: None, device: DEVICE_CPU_HINT, memory: MEMORY_CPU_HINT };
const LIGHT_HINTS: Hints =
    Hints { files: Some(PACK_LIGHT), device: DEVICE_HINT, memory: MEMORY_HINT };
const PLAIN_HINTS: Hints = Hints { files: None, ..LIGHT_HINTS };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Readiness {
    Unknown,
    Gpu,
    NoGpu,
    Processor,
    Light,
    Broken,
    Slow(drawing::CpuTimeout),
}

impl Readiness {
    const fn hints(self) -> &'static Hints {
        match self {
            Self::Gpu | Self::NoGpu => &GPU_HINTS,
            Self::Processor | Self::Slow(_) => &PROCESSOR_HINTS,
            Self::Light => &LIGHT_HINTS,
            Self::Unknown | Self::Broken => &PLAIN_HINTS,
        }
    }

    fn said(self, runtime: RuntimeStatus<'_>, lines: &[String]) -> Say {
        let (text, notes) = match self {
            Self::NoGpu => (
                tr(NO_GPU_SAY).to_string(),
                vec![tr(NO_GPU_FOUND).into(), tr(NO_GPU_CHOOSE).into()],
            ),
            Self::Broken => (
                tr(PACK_INVALID).to_string(),
                runtime.drawing.and_then(|status| status.error.clone()).into_iter().collect(),
            ),
            Self::Slow(timeout) => {
                let [cause, fix] = slow_lines(timeout.cause);
                (
                    tr_args!(SLOW_SAY, seconds => timeout.limit_seconds),
                    vec![cause, fix, tr_args!(SLOW_CONTACT, link => DISCORD)],
                )
            }
            Self::Unknown | Self::Gpu | Self::Processor | Self::Light => {
                let line = lines.join(SUMMARY_JOINER);
                let notes = Some(line).filter(|line| !line.is_empty()).into_iter().collect();
                return Say { text: covered(runtime), notes, ..Say::default() };
            }
        };
        Say { text, notes, warns: true, ..Say::default() }
    }
}

fn readiness(status: Option<&drawing::Status>, cfg: &dyn SettingsSource) -> Readiness {
    let Some(status) = status else { return Readiness::Unknown };
    if let Some(timeout) = status.cpu_timeout {
        return Readiness::Slow(timeout);
    }
    let confirmed = cfg.flag(draw::CPU_CONFIRMED);
    if status.policy.issue == Some(drawing::PackIssue::GpuRequired) && !confirmed {
        return Readiness::NoGpu;
    }
    let refused = status.pack == drawing::PackState::Invalid && status.policy.issue.is_none();
    if refused && status.phase != Phase::Checking {
        return Readiness::Broken;
    }
    if status.pack != drawing::PackState::Available {
        return Readiness::Unknown;
    }
    if !status.policy.gpu_first {
        return Readiness::Light;
    }
    if chose_processor(cfg) { Readiness::Processor } else { Readiness::Gpu }
}

pub(super) fn memory_hint(source: &PlaceSource<'_>) -> String {
    let status = source.runtime.drawing;
    let ready = readiness(status, source.cfg);
    let hint = tr(ready.hints().memory);
    if !status.is_some_and(|status| status.policy.gpu_first) || chose_processor(source.cfg) {
        return hint.to_owned();
    }
    let integrated = tr_args!(MEMORY_INTEGRATED, memory => drawing::CPU_CUTOUT_PEAK_GB);
    [hint, integrated.as_str()].join(SUMMARY_JOINER)
}

fn slow_lines(cause: drawing::SlowCause) -> [String; 2] {
    let (line, fix) = match cause {
        drawing::SlowCause::LowMemory { free_mib, check_mib, .. } => {
            let [free, needed] = short_memory_gb(free_mib, check_mib);
            (tr_args!(SLOW_MEMORY, free => free, needed => needed), SLOW_MEMORY_FIX)
        }
        drawing::SlowCause::FewCores { cores } => (
            tr_args!(SLOW_CORES, cores => cores, minimum => drawing::CPU_MIN_CORES),
            SLOW_CORES_FIX,
        ),
        drawing::SlowCause::TimeLimit => (tr(SLOW_UNKNOWN).to_string(), SLOW_UNKNOWN_FIX),
    };
    [line, tr(fix).into()]
}

fn short_memory_gb(free_mib: u64, check_mib: u64) -> [f64; 2] {
    let free = free_mib * GB_TENTHS / drawing::MIB_PER_GIB;
    let needed = (check_mib * GB_TENTHS).div_ceil(drawing::MIB_PER_GIB);
    [free, needed].map(|tenths| tenths as f64 / GB_TENTHS as f64)
}

fn chose_processor(cfg: &dyn SettingsSource) -> bool {
    cfg.flag(draw::CPU_CONFIRMED)
        && drawing::Device::parse(&cfg.text(draw::DEVICE)) == Some(drawing::Device::Cpu)
}

pub(crate) fn processor_cost(key: &str) -> String {
    tr_args!(key, memory => drawing::CPU_CUTOUT_PEAK_GB, seconds => drawing::CPU_CUTOUT_SECONDS)
}

fn ways(readiness: Readiness, light: bool) -> Vec<Row> {
    let boxed = |title: &str, desc: String, control: Control| Row {
        look: Look { notice: Some(Notice::Row), ..Look::default() },
        ..Row::of(title.to_string(), desc, control)
    };
    let button = |id, label: &str| Control::ActionBtn { id, label: label.to_string() };
    match readiness {
        Readiness::NoGpu => vec![
            boxed(tr(NO_GPU_TITLE), String::new(), Control::Static),
            boxed(
                tr(PROCESSOR),
                processor_cost(PROCESSOR_HINT),
                button(ActionId::UseProcessor, tr(PROCESSOR)),
            ),
            boxed(
                tr(LIGHT),
                tr_args!(
                    if light { LIGHT_INSTALLED } else { LIGHT_HINT },
                    memory => drawing::LIGHT_PACK_PEAK_GB
                ),
                button(ActionId::ChooseLighterPack, tr(if light { SWITCH } else { PACK_ACTION })),
            ),
        ],
        Readiness::Unknown
        | Readiness::Gpu
        | Readiness::Processor
        | Readiness::Light
        | Readiness::Broken
        | Readiness::Slow(_) => Vec::new(),
    }
}

struct Prepared {
    files: Vec<Row>,
    spare: Vec<Row>,
    prepare: Vec<Row>,
    running: Vec<Row>,
    preview: Vec<Row>,
}

pub(super) fn acted(pool: &mut Vec<Row>, wanted: impl Fn(&ActionId) -> bool) -> Vec<Row> {
    take(pool, |control| matches!(control, Control::ActionBtn { id, .. } if wanted(id)))
}

struct PrepareSpec<'a> {
    missing: bool,
    install: bool,
    path: &'a str,
    size: Option<&'a str>,
    kind: Option<&'a str>,
}

fn prepared(pool: &mut Vec<Row>, spec: &PrepareSpec<'_>) -> Prepared {
    let choose = acted(pool, |id| *id == ActionId::ChooseDrawingPack);
    let detach = acted(pool, |id| *id == ActionId::DetachDrawingPack);
    let (shown, spare) =
        if spec.missing || detach.is_empty() { (choose, detach) } else { (detach, choose) };
    let hint = match spec.size {
        Some(size) => [spec.path, size]
            .into_iter()
            .chain(spec.kind)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(SUMMARY_JOINER),
        None if spec.install => tr(super::DRAWING_PACK_INSTALL).to_string(),
        None => tr(PACK_BLANK).to_string(),
    };
    let files = headed(shown, tr(PACK), Some(&hint));
    let mut single = acted(pool, |id| *id == ActionId::PrepareDrawing);
    for row in &mut single {
        if let Control::ActionBtn { label, .. } = &mut row.control {
            *label = tr(PREPARE).to_string();
        }
    }
    let resume = acted(pool, |id| *id == ActionId::ResumeDrawing);
    let pause = acted(pool, |id| *id == ActionId::PauseDrawing);
    let cancel = acted(pool, |id| *id == ActionId::CancelDrawing);
    let mut running = resume;
    running.extend(pause);
    running.extend(cancel);
    let mut running = running.into_iter();
    let lead = running.next().map(|row| headed(vec![row], tr(PROGRESS), None));
    let mut rest = lead.unwrap_or_default();
    rest.extend(looked(noted(running.collect(), None), Cell::Joined));
    let preview =
        looked(noted(acted(pool, |id| *id == ActionId::PreviewDrawing), None), Cell::Value);
    Prepared { files, spare, prepare: single, running: rest, preview }
}

fn preparation(source: &PlaceSource<'_>, mut pool: Vec<Row>) -> [Section; 2] {
    let cfg = source.cfg;
    let status = source.runtime.drawing;
    let ready = readiness(status, cfg);
    let hints = ready.hints();
    let runtime = rows(&mut pool, &[(draw::DEVICE, Some(hints.device))]);
    let selection = take(&mut pool, |control| matches!(control, Control::StackBar { .. }));
    let statics = take(&mut pool, |control| matches!(control, Control::Static));
    let pack_state = status.map_or(drawing::PackState::Missing, |status| status.pack);
    let unusable = ready == Readiness::NoGpu;
    let missing = pack_state != drawing::PackState::Available && !unusable;
    let is_path = |row: &Row| status.is_some_and(|status| status.pack_path == row.title);
    let path_row = statics.iter().find(|row| is_path(row));
    let spec = PrepareSpec {
        missing,
        install: status.is_some_and(drawing::Status::pack_missing),
        path: path_row.map_or("", |row| row.title.as_str()),
        size: path_row.map(|row| row.desc.as_str()),
        kind: hints.files.map(tr),
    };
    let plan = prepared(&mut pool, &spec);
    let clear = acted(&mut pool, |id| *id == ActionId::ClearDrawingCache);
    let cache_row = statics.iter().find(|row| row.title == tr(CACHE));
    let cache_size = cache_row.map(|row| row.desc.as_str());
    let cache = if clear.is_empty() {
        cache_row.cloned().into_iter().collect()
    } else {
        headed(clear, tr(CACHE), cache_size)
    };
    let blocked = statics.iter().any(|row| row.title == tr(UNAVAILABLE));
    let mut lines = Vec::new();
    if !blocked && pack_state == drawing::PackState::Invalid {
        let pack = statics.iter().find(|row| row.title == tr(PACK));
        lines.extend(pack.map(|row| row.desc.clone()));
    }
    for row in &statics {
        let known = row.title == tr(PACK)
            || row.title == tr(CACHE)
            || row.title == tr(UNAVAILABLE)
            || is_path(row);
        if !known {
            lines.push(note(row));
        }
    }
    if source.runtime.drawing_selection.is_some() && selected_reason(source).is_none() {
        for row in &selection {
            if let Control::StackBar { summary, .. } = &row.control {
                lines.push([summary.as_str(), row.desc.as_str()].join(SUMMARY_JOINER));
            }
        }
    }
    let mut lines: Vec<_> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    let prepare_row = headed(plan.prepare, tr(PREPARE_NOW), Some(scope_phrase(cfg)));
    let mut left = plan.files;
    left.extend(runtime);
    left.extend(cache);
    let ways = ways(ready, status.is_some_and(|status| status.light_path.is_some()));
    let groups = if ways.is_empty() {
        vec![Group::new(GroupKind::Spread, None, left)]
    } else {
        vec![column(None, left), column(None, ways)]
    };
    let section = Section {
        head: plan.spare.into_iter().chain(selection).collect(),
        groups,
        undivided: true,
        ..Section::new(SectionId::new(TRANSITIONS, PREPARATION), tr(PACK), tr(FILES_DESC))
    };
    let used = cfg.text(transition::SHADER) == transitions::DRAWING
        || status.is_some_and(|status| status.pinned > 0);
    if used && blocked {
        lines.insert(0, tr(DRAWING_BLOCKED).to_string());
    }
    let mut files = spoken(section, |_| Some(ready.said(source.runtime, &lines)));
    park(&mut files, draw::DEVICE, |_| true);
    let mut work = prepare_row;
    work.extend(plan.running);
    work.extend(plan.preview);
    [files, preparing(source, work)]
}

fn scope_phrase(cfg: &dyn SettingsSource) -> &'static str {
    tr(if cfg.text(draw::SCOPE) == draw::SCOPE_VIEW {
        SCOPE_VIEW_PHRASE
    } else {
        SCOPE_SELECTED_PHRASE
    })
}

fn preparing(source: &PlaceSource<'_>, work: Vec<Row>) -> Section {
    let cfg = source.cfg;
    let section = Section {
        groups: vec![column(None, work)],
        ..Section::new(SectionId::new(TRANSITIONS, PREPARING), tr(PREPARING), tr(PREPARATION_DESC))
    };
    let args = [
        (SCOPE_ARG, scope_phrase(cfg)),
        BATTERY.pick(cfg.flag(draw::ON_BATTERY)),
        AUTOMATIC.pick(cfg.flag(draw::AUTO_PREPARE)),
    ];
    spoken(section, |section| bind(section, PREPARING_SAY, &super::places::NO_SLOTS, &args))
}

fn covered(runtime: RuntimeStatus<'_>) -> String {
    let coverage = match runtime.coverage {
        None => return tr(COUNTING).to_string(),
        Some(Counted::Unavailable) => return tr(UNCOUNTED).to_string(),
        Some(Counted::Known(coverage)) => coverage,
    };
    let state = if coverage.total == 0 {
        COVERAGE_STATES[0]
    } else if coverage.stale > 0 {
        COVERAGE_STATES[1]
    } else {
        COVERAGE_STATES[2]
    };
    let mut args = fluent::FluentArgs::new();
    args.set(STATE_ARG, state);
    args.set(READY_ARG, coverage.ready);
    args.set(TOTAL_ARG, coverage.total);
    args.set(STALE_ARG, coverage.stale);
    let sides = match runtime.drawing.and_then(|status| status.exclude) {
        None => tr(SIDES_BOTH).to_string(),
        Some(drawing::CacheSide::Drawing) => tr(SIDES_SUBJECT_FIRST).to_string(),
        Some(drawing::CacheSide::SubjectFirst) => tr(SIDES_DRAWING).to_string(),
    };
    args.set(SIDES_ARG, sides);
    crate::i18n::format(PREPARATION_SAY, &args)
}

fn sound(source: &PlaceSource<'_>, mut pool: Vec<Row>) -> Section {
    let cfg = source.cfg;
    let head = take_control_paths(&mut pool, &[keys::wallpaper::VOLUME]);
    let statuses = take(&mut pool, |control| matches!(control, Control::Static));
    let mute = rows(&mut pool, &[(keys::wallpaper::MUTE, None)]);
    let duck = rows(&mut pool, &[(playback::MUTE_ON_OTHER_AUDIO, None)]);
    let echo = noted(head.clone(), None).into_iter().next();
    let mut volume = column(Some(VOLUME_HEADING), mute);
    volume.echoes = echo.map(|row| (0, row)).into_iter().collect();
    let section = Section {
        head,
        groups: vec![volume, column(Some(OTHER_APPS), duck)],
        ..Section::new(SectionId::new(PLAYBACK, SOUND), tr(SOUND), tr(SOUND_DESC))
    };
    let muted = cfg.flag(keys::wallpaper::MUTE);
    let told: Vec<String> = statuses.iter().map(note).collect();
    let deaf = source
        .runtime
        .playback
        .is_some_and(|status| !status.other_audio_supported && !status.audio_ducked);
    if deaf && !muted && !told.is_empty() {
        return warned(section, told.join(SUMMARY_JOINER), Vec::new());
    }
    let duck = DUCKS.pick(cfg.flag(playback::MUTE_ON_OTHER_AUDIO));
    let mut section = spoken(section, |section| {
        if muted {
            return Some(Say { text: tr(SOUND_MUTED).to_string(), ..Say::default() });
        }
        bind(section, SOUND_SAY, &[VOLUME_SLOT], &[duck])
    });
    if muted {
        park(&mut section, keys::wallpaper::MUTE, |_| true);
    }
    notes(&mut section, &told);
    section
}

fn state_line(row: &Row) -> String {
    let parts = [row.title.as_str(), row.desc.as_str()];
    parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(SUMMARY_JOINER)
}

fn pause(source: &PlaceSource<'_>, mut pool: Vec<Row>) -> Section {
    let cfg = source.cfg;
    let head = take_control_paths(&mut pool, &[playback::FULLSCREEN_SCOPE]);
    let statuses = take(&mut pool, |control| matches!(control, Control::Static));
    let windows = PAUSE_WINDOWS.map(|(path, _)| (path, None));
    let left = rows(&mut pool, &windows);
    let mut right = rows(&mut pool, &[(playback::PROCESS_ENABLED, None)]);
    let chooser = acted(&mut pool, |id| *id == ActionId::ChooseRunningProcess);
    let mut chooser = blanked(noted(chooser, Some(PROCESS_HINT)), PROCESS_BLANK);
    for row in &mut chooser {
        row.title = tr("settings-playback-processes").to_string();
        if let Control::ActionBtn { label, .. } = &mut row.control {
            *label = tr(PROCESS_ACTION).to_string();
        }
    }
    right.extend(chooser);
    right.extend(rows(&mut pool, &[(playback::RESUME_DELAY, Some(RESUME_HINT))]));
    let section = Section {
        head,
        groups: vec![column(None, left), column(None, right)],
        ..Section::new(SectionId::new(PLAYBACK, PAUSE), tr(PAUSE), tr(PAUSE_DESC))
    };
    let picked: Vec<_> = PAUSE_WINDOWS
        .iter()
        .filter(|(path, _)| {
            cfg.flag(path) && (*path != keys::niri::FULL_WIDTH_PAUSE || cfg.is_niri())
        })
        .map(|(_, rule)| tr(rule))
        .collect();
    let apps = cfg.flag(playback::PROCESS_ENABLED);
    let scope_value = cfg.text(playback::FULLSCREEN_SCOPE);
    let scope_key = if scope_value == SCOPE_DISPLAY_VALUE { SCOPE_DISPLAY } else { SCOPE_ALL };
    let slot = phrased(SCOPE_SLOT, Some(scope_key));
    let rules = match picked.as_slice() {
        [one] => (*one).to_string(),
        many => tr_args!(PAUSE_RULES, count => many.len()),
    };
    let blind = match source.runtime.playback.map(|status| detection(cfg, status)) {
        Some(Detection::Unavailable) => Some(true),
        Some(Detection::Partial) => Some(false),
        Some(Detection::Off | Detection::Ready) | None => None,
    };
    let mut told: Vec<String> = statuses.iter().map(state_line).collect();
    if let Some(all) = blind {
        let mut args = marked();
        for (arg, value) in [BLIND.pick(all), LISTED.pick(apps)] {
            args.set(arg, value);
        }
        let reason = told.drain(1..).collect();
        return warned(section, crate::i18n::format(PAUSE_BLIND, &args), reason);
    }
    let mut section = spoken(section, |section| {
        if !picked.is_empty() {
            let args = [(RULES_ARG, rules.as_str()), LISTED.pick(apps)];
            return bind(section, PAUSE_SAY, &[slot], &args);
        }
        let text = tr(if apps { PAUSE_APPS } else { PAUSE_NONE }).to_string();
        Some(Say { text, ..Say::default() })
    });
    if picked.is_empty() {
        park(&mut section, playback::FULLSCREEN, |_| true);
    }
    let running = source.runtime.playback.is_some_and(|status| !status.processes.is_empty());
    let applications = if running { told.split_off(1) } else { Vec::new() };
    notes(&mut section, &told);
    notes(&mut section, &applications);
    section
}

fn plasma(cfg: &dyn SettingsSource) -> Section {
    let mut pool = plasma_lock_rows(cfg);
    let mode = cfg.text(keys::plasma::LOCK_SCREEN_MODE);
    let mut head = take_control_paths(&mut pool, &[keys::plasma::LOCK_SCREEN_MODE]);
    let image = take_control_paths(&mut pool, &[keys::plasma::LOCK_SCREEN_IMAGE]);
    let image = blanked(image, IMAGE_BLANK);
    let echo = headed(
        image.clone(),
        &image.first().map_or_else(String::new, |row| row.title.clone()),
        Some(tr(IMAGE_HINT)),
    );
    let dynamic = rows(&mut pool, &[(keys::plasma::LOCK_SCREEN_DYNAMIC, Some(DYNAMIC_HINT))]);
    head.extend(image);
    head.append(&mut pool);
    let phrase = match mode.as_str() {
        OFF => Some(PLASMA_LEFT),
        STATIC => Some(PLASMA_STATIC),
        FOLLOW => Some(PLASMA_FOLLOW),
        _ => None,
    };
    let mode_slot = phrased(MODE_SLOT, phrase);
    let mut body = column(None, dynamic);
    if mode == OFF {
        body.rows.push(Row::of(tr(PLASMA_OFF_ROW).to_string(), String::new(), Control::Static));
    }
    body.echoes = echo.into_iter().next().map(|row| (0, row)).into_iter().collect();
    let body_empty = body.is_empty();
    let section = Section {
        head,
        groups: if body_empty { Vec::new() } else { vec![body] },
        ..Section::new(SectionId::new(INTEGRATIONS, PLASMA), tr(PLASMA), tr(PLASMA_DESC))
    };
    let live = SCENES_AS.pick(cfg.text(keys::plasma::LOCK_SCREEN_DYNAMIC) == LIVE);
    let mut slots = vec![mode_slot];
    if mode == STATIC {
        slots.push(IMAGE_SLOT);
    }
    let mut section = spoken(section, |section| {
        bind(section, PLASMA_SAY, &slots, &[live, (STATE_ARG, mode.as_str())])
    });
    park(&mut section, keys::plasma::LOCK_SCREEN_MODE, |row| {
        matches!(row.control, Control::ActionBtn { .. })
    });
    section
}

fn niri(source: &PlaceSource<'_>) -> Section {
    let cfg = source.cfg;
    let mut pool = niri_rows(cfg, source.themes);
    let master = take_control_paths(&mut pool, &[keys::niri::OVERVIEW_BACKDROP]).pop();
    let stationary = cfg.text(keys::niri::OVERVIEW_MODE) == STATIONARY;
    let dim = take_control_paths(&mut pool, &[keys::niri::BACKDROP_DIM]);
    let echo = noted(dim.clone(), Some(DIM_HINT)).into_iter().next();
    let code = take(&mut pool, |control| matches!(control, Control::Code { .. }));
    let statics = take(&mut pool, |control| matches!(control, Control::Static));
    let mut left = rows(&mut pool, &[(keys::niri::OVERVIEW_MODE, None)]);
    left.extend(rows(&mut pool, &[(keys::niri::BACKDROP_FOLLOW_WALLPAPER, None)]));
    let source_row = blanked(rows(&mut pool, &[(keys::niri::BACKDROP, None)]), SOURCE_BLANK);
    let refresh = noted(acted(&mut pool, |id| *id == ActionId::RefreshBackdrop), None);
    left.extend(if source_row.is_empty() {
        refresh
    } else {
        source_row.into_iter().chain(looked(refresh, Cell::Joined)).collect()
    });
    left.extend(headed(acted(&mut pool, |id| *id == ActionId::CopyLayerRule), tr(RULE), None));
    let blurs = take_control_paths(&mut pool, &NIRI_BLURS);
    let mut radii = take_control_paths(&mut pool, &NIRI_RADII);
    let mut radius_row = Vec::new();
    if !radii.is_empty() {
        let first = radii.remove(0);
        radius_row.extend(headed(vec![first], tr(RADII), Some(tr(RADII_HINT))));
        radius_row.extend(looked(noted(radii, None), Cell::Beside));
    }
    let mut right = checks(tr(BLUR), String::new(), blurs);
    right.extend(radius_row);
    let auto = rows(&mut pool, &[(keys::niri::BACKDROP_AUTO_THEME, None)]);
    let theme = noted(take_control_paths(&mut pool, &[keys::niri::BACKDROP_THEME]), None);
    let recolours = cfg.flag(keys::niri::BACKDROP_AUTO_THEME);
    let (theme, sleeping) = if recolours { (theme, Vec::new()) } else { (Vec::new(), theme) };
    right.extend(auto);
    right.extend(looked(theme, Cell::Joined));
    let mut look = column(Some(LOOK), right);
    look.echoes = echo.map(|row| (DIM_CELL, row)).into_iter().collect();
    let mut head = dim;
    head.extend(code);
    head.extend(sleeping);
    head.extend(noted(pool, None));
    let section = Section {
        master,
        head,
        groups: vec![column(Some(SOURCE), left), look],
        trim: Trim::Bottom,
        ..Section::new(SectionId::new(INTEGRATIONS, NIRI), tr(NIRI), tr(NIRI_DESC))
    };
    let shown = if stationary {
        STATIONARY
    } else if cfg.flag(keys::niri::BACKDROP_FOLLOW_WALLPAPER) {
        FOLLOWED
    } else {
        OWN
    };
    let blurred = BLURRED.pick(NIRI_BLURS.iter().any(|path| cfg.flag(path)));
    let recoloured = RECOLOURED.pick(!stationary && cfg.flag(keys::niri::BACKDROP_AUTO_THEME));
    let args = [(SHOWN_ARG, shown), blurred, recoloured];
    let off = section.switched_off();
    let mut section = spoken(section, |section| {
        if section.switched_off() {
            return Some(Say { text: tr(NIRI_OFF).to_string(), ..Say::default() });
        }
        bind(section, NIRI_SAY, &[DIM_SLOT], &args)
    });
    park(&mut section, keys::niri::OVERVIEW_BACKDROP, |row| {
        off || row.control.path() != Some(keys::niri::BACKDROP_DIM)
    });
    if !off {
        notes(&mut section, &statics.iter().map(|row| row.desc.clone()).collect::<Vec<_>>());
    }
    section
}
