use super::{ActionId, Control, Row};
use crate::frontend::display_control::DisplayControl;
use crate::frontend::ui::probe::ControlTag;

pub const SURFACE: &str = "settings";
pub const EDITOR_INSTANCE: &str = "editor";
pub const WHEEL_INSTANCE: &str = "wheel";
pub const CHECKS_INSTANCE: &str = "checks";
pub const MENU_INSTANCE: &str = "menu";
pub const LIMIT_INSTANCE: &str = "limit";
const APP_THEME: &str = "app-theme";
const DISPLAY_COLOURS: &str = "display-colours";
const DISPLAY_AUDIO: &str = "display-audio";
const DISPLAY_PLAYBACK: &str = "display-playback";
const JOINER: char = '-';
const PART: char = '.';
const VARIANT_END: [char; 3] = ['(', ' ', '{'];

fn kebab(text: &str) -> String {
    let mut name = String::new();
    for ch in text.chars() {
        if ch.is_ascii_uppercase() {
            if !name.is_empty() && !name.ends_with(JOINER) {
                name.push(JOINER);
            }
            name.push(ch.to_ascii_lowercase());
        } else if ch.is_alphanumeric() || ch == PART {
            name.push(ch);
        } else if !name.is_empty() && !name.ends_with(JOINER) {
            name.push(JOINER);
        }
    }
    name.trim_end_matches(JOINER).to_owned()
}

fn debugged(value: &impl std::fmt::Debug) -> String {
    kebab(&format!("{value:?}"))
}

fn distinguishing(action: &ActionId) -> Option<String> {
    match action {
        ActionId::SetThemeTarget(target, _) | ActionId::LightKey(target) => {
            Some((*target).to_owned())
        }
        ActionId::CreateResolutionPresetBand(band) | ActionId::ReviewWeather(band) => {
            Some((*band).to_owned())
        }
        ActionId::SetLockScreen(target, _) => Some(debugged(target)),
        ActionId::MoveBarButton(id, shift) => Some(format!("{id}{PART}{}", debugged(shift))),
        ActionId::ChooseSddmTheme(theme) => theme.clone(),
        ActionId::SetAppTheme(index, _)
        | ActionId::AdoptAppTheme(index)
        | ActionId::ConfirmAppTheme(index, ..)
        | ActionId::ReviewAppTheme(index)
        | ActionId::RefreshAppTheme(index)
        | ActionId::CopyAppThemeTemplate(index) => Some(index.to_string()),
        ActionId::CustomizeAppTheme(index, part) => Some(format!("{index}{PART}{part}")),
        ActionId::SelectProfile(index)
        | ActionId::OpenSection(index)
        | ActionId::ToggleSmbFolder(index) => Some(index.to_string()),
        ActionId::RemovePostCommand(index)
        | ActionId::DeleteProfile(index)
        | ActionId::CopyProfileCommand(index, _)
        | ActionId::RemoveIntegration(index)
        | ActionId::RemoveSemanticModel(index)
        | ActionId::DeleteSemanticModel(index)
        | ActionId::RemoveResolutionPreset(index) => Some(index.to_string()),
        ActionId::AddFolder(kind) => Some(kind.key().to_owned()),
        ActionId::ChooseFolder(kind, index) => {
            Some(index.map_or_else(
                || kind.key().to_owned(),
                |index| format!("{}{PART}{index}", kind.key()),
            ))
        }
        ActionId::RemoveFolder(kind, index) => Some(format!("{}{PART}{index}", kind.key())),
        ActionId::ActivateProfile(name)
        | ActionId::FoldTree(name, _)
        | ActionId::OutdoorNext(name)
        | ActionId::OutdoorPin(name)
        | ActionId::OutdoorResume(name)
        | ActionId::OutdoorCredits(name)
        | ActionId::ForgetMonitor(name)
        | ActionId::OpenStudio(name) => Some(name.clone()),
        ActionId::OutdoorExclude { output, .. } => Some(output.clone()),
        ActionId::SetNavKeys(keys) => Some(debugged(keys)),
        ActionId::ClearCacheSide(side) => Some(debugged(side)),
        ActionId::OpenPlace { place, setting } => Some(
            setting
                .map_or_else(|| (*place).to_owned(), |setting| format!("{place}{PART}{setting}")),
        ),
        ActionId::ResetSetting(change) => Some(change.path.clone()),
        ActionId::RefreshAppThemes
        | ActionId::ClearCache
        | ActionId::ChooseDrawingPack
        | ActionId::ChooseLighterPack
        | ActionId::UseProcessor
        | ActionId::ConfirmProcessor
        | ActionId::DetachDrawingPack
        | ActionId::PrepareDrawing
        | ActionId::PrepareAllDrawings
        | ActionId::CancelDrawing
        | ActionId::PauseDrawing
        | ActionId::ResumeDrawing
        | ActionId::ClearDrawingCache
        | ActionId::PreviewDrawing
        | ActionId::CaptureWeThumbnails
        | ActionId::GenerateLivePreviews
        | ActionId::RecomputeColors
        | ActionId::OptimizeImages
        | ActionId::RefreshBackdrop
        | ActionId::CopyLayerRule
        | ActionId::AddPostCommand
        | ActionId::UndoFolderRemove
        | ActionId::NewProfile
        | ActionId::CopyProfile
        | ActionId::AddIntegration
        | ActionId::ExportConfiguration
        | ActionId::ImportConfiguration
        | ActionId::ImportSemanticModel
        | ActionId::AddSemanticModel
        | ActionId::DeleteActiveSemanticModel
        | ActionId::AddResolutionPreset
        | ActionId::OpenScheduleEditor
        | ActionId::RefreshWeather
        | ActionId::ResumeWeather
        | ActionId::FollowOutdoors(_)
        | ActionId::OpenThemeDesigner
        | ActionId::ChooseRunningProcess
        | ActionId::GenerateBugReport
        | ActionId::ResetKeybinds
        | ActionId::UndoKeyMove
        | ActionId::ResetEverything
        | ActionId::UndoLast
        | ActionId::SaveLayout
        | ActionId::SaveLayoutAs
        | ActionId::RevertLayout
        | ActionId::DeleteLayout
        | ActionId::SaveThenLayout(_)
        | ActionId::DropThenLayout(_) => None,
    }
}

pub fn variant_name(value: &impl std::fmt::Debug) -> String {
    let debug = format!("{value:?}");
    kebab(debug.split(VARIANT_END).next().unwrap_or_default())
}

pub fn action_name(action: &ActionId) -> String {
    let name = variant_name(action);
    distinguishing(action).map_or(name.clone(), |part| format!("{name}{PART}{}", kebab(&part)))
}

fn display_name(control: &DisplayControl) -> String {
    let (kind, target) = match control {
        DisplayControl::Colours { target, .. } => (DISPLAY_COLOURS, target),
        DisplayControl::Audio { target, .. } => (DISPLAY_AUDIO, target),
        DisplayControl::Playback { target, .. } => (DISPLAY_PLAYBACK, target),
    };
    format!("{kind}{PART}{target}")
}

pub fn control_name(control: &Control) -> Option<String> {
    match control {
        Control::Toggle { path, .. }
        | Control::Colour { path, .. }
        | Control::Number { path, .. }
        | Control::TextField { path, .. }
        | Control::Resolution { path, .. }
        | Control::KeyBinding { path, .. }
        | Control::Dropdown { path, .. }
        | Control::Chips { path, .. } => Some(path.clone()),
        Control::ToggleAction { id, .. } | Control::ActionBtn { id, .. } => Some(action_name(id)),
        Control::Details { id, .. } | Control::StackBar { id, .. } => Some(id.clone()),
        Control::AppTheme { index, .. } => Some(format!("{APP_THEME}{PART}{index}")),
        Control::Display(display) => Some(display_name(display)),
        Control::ActionChips { .. }
        | Control::Fold { .. }
        | Control::Segment
        | Control::Static
        | Control::Code { .. }
        | Control::Preview
        | Control::Screen(_) => None,
    }
}

pub fn tag(control: &Control) -> Option<ControlTag> {
    control_name(control).map(|name| ControlTag::new(SURFACE, name))
}

pub fn action_tag(action: &ActionId) -> ControlTag {
    ControlTag::new(SURFACE, action_name(action))
}

pub struct Named {
    pub name: String,
    pub gap: bool,
    pub control: Control,
    #[cfg(test)]
    pub identity: String,
}

fn single_choice(control: &Control) -> bool {
    match control {
        Control::Dropdown { options, .. } => options.len() < 2,
        Control::Chips { options, disabled, .. } => {
            options.iter().filter(|(value, _)| !disabled.contains(value)).count() < 2
        }
        _ => false,
    }
}

#[cfg(test)]
fn identity(control: &Control) -> String {
    match control {
        Control::ToggleAction { id, .. } | Control::ActionBtn { id, .. } => {
            format!("{:?}", id.steady())
        }
        other => {
            other.path().map_or_else(|| control_name(other).unwrap_or_default(), str::to_owned)
        }
    }
}

pub fn row_controls(row: &Row, out: &mut Vec<Named>) {
    if let Control::ActionChips { items } = &row.control {
        out.extend(items.iter().map(|(id, label)| Named {
            name: action_name(id),
            gap: false,
            control: Control::ActionBtn { id: id.clone(), label: label.clone() },
            #[cfg(test)]
            identity: format!("{:?}", id.steady()),
        }));
        return;
    }
    if let Some(name) = control_name(&row.control) {
        out.push(Named {
            name,
            gap: single_choice(&row.control),
            control: row.control.clone(),
            #[cfg(test)]
            identity: identity(&row.control),
        });
    }
    if let Control::Details { rows, .. } | Control::StackBar { rows, .. } = &row.control {
        for nested in rows {
            row_controls(nested, out);
        }
    }
}
