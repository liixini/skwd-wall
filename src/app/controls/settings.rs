use skwd_config::keys::{
    display, drawing, filter_bar, integrations, library, playback, post_processing, selector,
    semantic, theme,
};
use wall_proto::rpc;

use super::function::{Effect, Field, Function, Gap, Proof, Surface, Trigger};
use super::modes::InMode;
use crate::app::App;
use crate::app::overlay::Overlay;
use crate::contracts::picker::{KEY_BINDINGS, Mode};
use crate::contracts::settings::LockScreenTarget;
use crate::domain::input::InputAction;
use crate::frontend::arrange::{OBJECT_SWITCH, TOPIC_SWITCH};
use crate::frontend::display_control::DisplayControl;
use crate::frontend::settings::control_id::{Named, action_name, row_controls};
use crate::frontend::settings::{
    ActionId, Control, LAYOUT_NAME_KEY, PREMADE_KEY, Place, PlaceSource, WEATHER_REVIEW_KEY,
    folder_draft,
};
use crate::infrastructure::handoff::Handoff;

const NESTED_SCROLL: &[&str] = &[];
const CONDITIONAL: &[&str] = &["wallpapers-preparation.drawing:selected"];
const PAGE_RENDERER: &[&str] = &[
    "library-folders-and-profiles.open-section.2",
    "library-folders-and-profiles.select-profile.1",
    "library-folders-and-profiles.library.profileFilter",
];

pub(crate) const UNREACHED: [(Gap, &[&str]); 3] = [
    (Gap::NestedScroll, NESTED_SCROLL),
    (Gap::Conditional, CONDITIONAL),
    (Gap::PageRenderer, PAGE_RENDERER),
];

pub(crate) struct SettingControl {
    pub(crate) id: String,
    pub(crate) effect: Effect,
    pub(crate) gap: Option<Gap>,
}

fn nav_keys_path() -> &'static str {
    KEY_BINDINGS
        .iter()
        .find(|descriptor| descriptor.action == InputAction::NavLeft)
        .map(|descriptor| descriptor.path)
        .expect("nav binding")
}

fn setting(path: &str) -> Effect {
    Effect::Setting(path.to_owned())
}

fn action_effect(id: &ActionId) -> Effect {
    match id {
        ActionId::OpenStudio(_) => Effect::Arrange,
        ActionId::MoveBarButton(..) => setting(filter_bar::BUTTON_ORDER),
        ActionId::SetThemeTarget(..) => setting(theme::TARGETS),
        ActionId::SetLockScreen(LockScreenTarget::Sddm, _) | ActionId::ChooseSddmTheme(_) => {
            Effect::Field(Field::Sddm)
        }
        ActionId::SetLockScreen(..) => Effect::Daemon(rpc::LOCKSCREEN_SET),
        ActionId::RefreshAppThemes => Effect::Daemon(rpc::THEME_APPS),
        ActionId::SetAppTheme(..)
        | ActionId::AdoptAppTheme(_)
        | ActionId::ConfirmAppTheme(..)
        | ActionId::RefreshAppTheme(_) => Effect::Daemon(rpc::THEME_APP_SET),
        ActionId::CustomizeAppTheme(..) => Effect::Daemon(rpc::THEME_APP_CUSTOMIZE),
        ActionId::CopyAppThemeTemplate(_)
        | ActionId::CopyLayerRule
        | ActionId::CopyProfileCommand(..) => Effect::Handoff(Handoff::CopyText),
        ActionId::ChooseDrawingPack | ActionId::ChooseLighterPack => {
            Effect::Handoff(Handoff::ChooseFile)
        }
        ActionId::UseProcessor | ActionId::ReviewAppTheme(_) => Effect::Field(Field::Modal),
        ActionId::ConfirmProcessor => setting(drawing::CPU_CONFIRMED),
        ActionId::ExportConfiguration => Effect::Handoff(Handoff::SaveFile),
        ActionId::ChooseFolder(..) | ActionId::ImportConfiguration => {
            Effect::Handoff(Handoff::ChooseFolder)
        }
        ActionId::OutdoorCredits(_) => Effect::Handoff(Handoff::Reveal),
        ActionId::PrepareDrawing | ActionId::PrepareAllDrawings => {
            Effect::Daemon(rpc::DRAWING_PREPARE)
        }
        ActionId::CancelDrawing => Effect::Daemon(rpc::DRAWING_CANCEL),
        ActionId::PauseDrawing => Effect::Daemon(rpc::DRAWING_PAUSE),
        ActionId::ResumeDrawing => Effect::Daemon(rpc::DRAWING_RESUME),
        ActionId::PreviewDrawing => Effect::Daemon(rpc::DRAWING_PREVIEW),
        ActionId::CaptureWeThumbnails => Effect::Daemon(rpc::WALL_CAPTURE_THUMBNAILS),
        ActionId::GenerateLivePreviews => Effect::Daemon(rpc::SCENE_CLIP_PREPARE),
        ActionId::RecomputeColors => Effect::Daemon(rpc::WALL_RECOMPUTE_COLORS),
        ActionId::RefreshBackdrop => Effect::Daemon(rpc::WALL_REFRESH_OVERVIEW_BACKDROP),
        ActionId::RefreshWeather => Effect::Daemon(rpc::WALL_WEATHER_REFRESH),
        ActionId::ResumeWeather | ActionId::OutdoorResume(_) => {
            Effect::Daemon(rpc::WALL_WEATHER_RESUME)
        }
        ActionId::FollowOutdoors(_) => Effect::Daemon(rpc::WALL_WEATHER_FOLLOW),
        ActionId::OutdoorNext(_) => Effect::Daemon(rpc::WALL_WEATHER_NEXT),
        ActionId::OutdoorExclude { .. } => Effect::Daemon(rpc::WALL_WEATHER_EXCLUDE),
        ActionId::OutdoorPin(_) => Effect::Daemon(rpc::WALL_WEATHER_PIN),
        ActionId::ForgetMonitor(_) => Effect::Daemon(rpc::WALL_FORGET_MONITOR),
        ActionId::GenerateBugReport => Effect::Daemon(rpc::STATUS_BUG_REPORT),
        ActionId::ReviewWeather(_) => Effect::Field(Field::WeatherReview),
        ActionId::AddPostCommand | ActionId::RemovePostCommand(_) => setting(post_processing::LIST),
        ActionId::AddIntegration | ActionId::RemoveIntegration(_) => setting(integrations::LIST),
        ActionId::AddResolutionPreset
        | ActionId::RemoveResolutionPreset(_)
        | ActionId::CreateResolutionPresetBand(_) => setting(filter_bar::RESOLUTION_PRESETS),
        ActionId::AddSemanticModel | ActionId::RemoveSemanticModel(_) => setting(semantic::MODELS),
        ActionId::ImportSemanticModel => Effect::Field(Field::SemanticImport),
        ActionId::AddFolder(kind) | ActionId::RemoveFolder(kind, _) => setting(kind.key()),
        ActionId::ToggleSmbFolder(_) => setting(library::SMB_FOLDERS),
        ActionId::UndoFolderRemove => Effect::Field(Field::FolderUndo),
        ActionId::NewProfile | ActionId::CopyProfile => setting(library::PROFILES),
        ActionId::ActivateProfile(_) => setting(library::PROFILE),
        ActionId::SelectProfile(_) => Effect::Field(Field::Profile),
        ActionId::FoldTree(..) => Effect::Field(Field::Expanded),
        ActionId::OpenSection(_) => Effect::Field(Field::Section),
        ActionId::OpenScheduleEditor => Effect::Opens(Overlay::ScheduleEditor),
        ActionId::OpenThemeDesigner => Effect::Opens(Overlay::ThemeDesigner),
        ActionId::ChooseRunningProcess => setting(playback::PROCESSES),
        ActionId::SetNavKeys(_) => setting(nav_keys_path()),
        ActionId::LightKey(_) => Effect::Field(Field::KeysLit),
        ActionId::UndoKeyMove => Effect::Field(Field::KeyMove),
        ActionId::OpenPlace { .. } => Effect::Field(Field::Tab),
        ActionId::ResetSetting(change) => setting(&change.path),
        ActionId::UndoLast => Effect::Unknown,
        ActionId::RevertLayout => Effect::Field(Field::Layout),
        ActionId::SaveLayout
        | ActionId::SaveLayoutAs
        | ActionId::SaveThenLayout(_)
        | ActionId::DropThenLayout(_) => setting(crate::contracts::settings::SAVED_LAYOUTS),
        ActionId::ClearCache
        | ActionId::DetachDrawingPack
        | ActionId::ClearDrawingCache
        | ActionId::ClearCacheSide(_)
        | ActionId::OptimizeImages
        | ActionId::ResetKeybinds
        | ActionId::DeleteSemanticModel(_)
        | ActionId::DeleteActiveSemanticModel
        | ActionId::DeleteProfile(_)
        | ActionId::DeleteLayout
        | ActionId::ResetEverything => Effect::Arms(action_name(id)),
    }
}

fn stored(path: &str) -> Effect {
    if path == selector::HEX_ARC_INTENSITY_X10 {
        return setting(selector::HEX_ARC_INTENSITY);
    }
    if path == LAYOUT_NAME_KEY {
        return setting(crate::contracts::settings::SAVED_LAYOUTS);
    }
    folder_draft(path).map_or_else(|| setting(path), |kind| setting(kind.key()))
}

fn control_effect(control: &Control) -> Effect {
    match control {
        Control::Dropdown { path, .. } | Control::Chips { path, .. } => match path.as_str() {
            WEATHER_REVIEW_KEY => Effect::Field(Field::WeatherReview),
            PREMADE_KEY => setting(selector::DISPLAY_MODE),
            _ => Effect::Choice(path.clone()),
        },
        Control::ToggleAction { id, .. } | Control::ActionBtn { id, .. } => action_effect(id),
        Control::Details { .. } | Control::StackBar { .. } => Effect::Field(Field::Expanded),
        Control::AppTheme { .. } => Effect::Daemon(rpc::THEME_APP_SET),
        Control::Display(DisplayControl::Colours { .. }) => setting(display::THEME_OUTPUT),
        Control::Display(DisplayControl::Audio { .. }) => Effect::Daemon(rpc::WALL_SET_AUDIO),
        Control::Display(DisplayControl::Playback { .. }) => Effect::Daemon(rpc::WALL_SET_PAUSED),
        other => other.path().map_or(Effect::Unknown, stored),
    }
}

pub(crate) fn setting_id(place: &str, name: &str) -> String {
    Surface::Settings.id(&format!("{place}.{name}"))
}

pub(crate) fn place_controls(
    app: &App,
    source: &PlaceSource<'_>,
    place: &Place,
) -> Vec<SettingControl> {
    let mut named = Vec::new();
    let mut walks = None;
    let ctx = app.page_ctx();
    for section in &place.sections {
        let paged = crate::frontend::settings::page_rows(section.id, &ctx);
        for row in section.rows().chain(&paged) {
            row_controls(row, &mut named);
            if let Control::ActionBtn { id: ActionId::OpenStudio(path), .. } = &row.control {
                let every = path == selector::DISPLAY_MODE;
                let cards = if every {
                    crate::app::update::arrange::every_card(source)
                } else {
                    crate::app::update::arrange::opened_cards(source, path)
                };
                for setting in cards.iter().flat_map(|card| &card.settings) {
                    row_controls(&setting.row, &mut named);
                }
                walks = Some(walks.unwrap_or(false) || every);
            }
        }
    }
    if let Some(lead) = &place.lead {
        for row in lead.say.rows().filter_map(|at| lead.row(at)) {
            row_controls(row, &mut named);
        }
    }
    let mut seen = std::collections::HashSet::new();
    named
        .into_iter()
        .filter(|named| seen.insert(named.name.clone()))
        .map(|Named { name, gap, control, .. }| {
            let local = format!("{}.{name}", place.key);
            let unreached = UNREACHED
                .iter()
                .find(|(_, ids)| ids.contains(&local.as_str()))
                .map(|(gap, _)| *gap);
            SettingControl {
                id: setting_id(place.key, &name),
                effect: control_effect(&control),
                gap: unreached.or(gap.then_some(Gap::SingleChoice)),
            }
        })
        .chain(walks.into_iter().flat_map(|every| {
            [(OBJECT_SWITCH, !every), (TOPIC_SWITCH, false)].map(|(name, repeated)| {
                SettingControl {
                    id: setting_id(place.key, name),
                    effect: Effect::Arrange,
                    gap: repeated.then_some(Gap::Repeated),
                }
            })
        }))
        .collect()
}

pub(crate) fn functions(app: &App) -> Vec<Function> {
    let source = app.place_source();
    let mut seen = std::collections::HashSet::new();
    Mode::ALL
        .into_iter()
        .flat_map(|mode| {
            let shown = InMode { cfg: source.cfg, mode };
            let source = PlaceSource { cfg: &shown, ..source };
            source
                .places()
                .iter()
                .flat_map(|place| place_controls(app, &source, place))
                .collect::<Vec<_>>()
        })
        .filter(|control| seen.insert(control.id.clone()))
        .map(|control| Function {
            id: control.id,
            surface: Surface::Settings,
            trigger: Trigger::Press,
            live: None,
            effect: control.effect,
            proof: control.gap.map_or(Proof::SweptGpu, Proof::Unpressed),
        })
        .collect()
}
