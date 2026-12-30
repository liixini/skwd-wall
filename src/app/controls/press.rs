use std::borrow::Cow;

use skwd_config::keys::{display, theme, widgets};
use wall_proto::rpc;

use super::function::{Effect, Field};
use crate::app::Message;
use crate::app::overlay::Overlay;
use crate::domain::strand::Item;
use crate::frontend::audio_panel::AudioMsg;
use crate::frontend::browser::{BrowserIntent, BrowserMsg};
use crate::frontend::colour_studio::StudioMsg;
use crate::frontend::effects::{CropAction, EffectsMsg};
use crate::frontend::playlists::{CardPickerMsg, PlMsg, TransitionChooserMsg};
use crate::frontend::scene_properties::ScenePropMsg;
use crate::frontend::schedule_editor::SchedMsg;
use crate::frontend::settings::SettingsMsg;
use crate::frontend::settings::control_id::variant_name;
use crate::frontend::strand::Hit;
use crate::frontend::tagcloud::{TagIntent, TagMsg};
use crate::frontend::theme_designer::ThemeMsg;
use crate::frontend::ui::HelpIntent;
use crate::frontend::ui::probe::{ControlTag, Gesture, Pressable};
use crate::infrastructure::handoff::Handoff;

const PART: char = '.';

pub(crate) struct Press {
    pub(crate) name: String,
    pub(crate) part: Option<String>,
    pub(crate) effect: Effect,
}

impl Press {
    pub(crate) fn tag(self) -> ControlTag {
        let tag = ControlTag::named(self.name);
        match self.part {
            Some(part) => tag.instance(part),
            None => tag,
        }
    }
}

type Control = (Option<String>, Effect);
type Pressed = Option<Control>;

fn path(path: &[u16]) -> String {
    path.iter().map(u16::to_string).collect::<Vec<_>>().join(&PART.to_string())
}

fn named(value: &impl std::fmt::Display) -> Option<String> {
    let text = value.to_string();
    (!text.is_empty()).then_some(text)
}

fn nested(
    rule: impl std::fmt::Display,
    at: &[u16],
    tail: impl std::fmt::Display,
) -> Option<String> {
    let parts: Vec<String> = std::iter::once(rule.to_string())
        .chain(at.iter().map(u16::to_string))
        .chain(std::iter::once(tail.to_string()))
        .filter(|part| !part.is_empty())
        .collect();
    named(&parts.join(&PART.to_string()))
}

fn joined(head: impl std::fmt::Display, tail: impl std::fmt::Display) -> Option<String> {
    let tail = tail.to_string();
    if tail.is_empty() {
        return named(&head);
    }
    named(&format!("{head}{PART}{tail}"))
}

fn panel(part: Option<String>) -> Control {
    (part, Effect::Panel)
}

fn daemon(part: Option<String>, method: &'static str) -> Control {
    (part, Effect::Daemon(method))
}

fn config(part: Option<String>, path: &'static str) -> Control {
    (part, Effect::Config(Cow::Borrowed(path)))
}

fn closes(overlay: Overlay) -> Control {
    (None, Effect::Opens(overlay))
}

fn mixer(msg: &AudioMsg) -> Pressed {
    match msg {
        AudioMsg::MonMute(output, _) | AudioMsg::MonVolume(output, _) => {
            Some(daemon(named(output), rpc::WALL_SET_AUDIO))
        }
        AudioMsg::MonPause(output, _) => Some(daemon(named(output), rpc::WALL_SET_PAUSED)),
        AudioMsg::VolumeStep(_) | AudioMsg::MonVolumeRelease(_) => None,
    }
}

fn effects(msg: &EffectsMsg) -> Pressed {
    match msg {
        EffectsMsg::Select(id) | EffectsMsg::SetNum(id, _) | EffectsMsg::SetStr(id, _) => {
            Some(panel(named(id)))
        }
        EffectsMsg::SetChoice(id, value) => Some(panel(joined(id, value))),
        EffectsMsg::ToggleSaved
        | EffectsMsg::MonitorToggleAll
        | EffectsMsg::SrcMute(_)
        | EffectsMsg::SrcVolume(_) => Some(panel(None)),
        EffectsMsg::Crop(CropAction::Aspect(Some([wide, high]))) => Some(panel(joined(
            variant_name(&CropAction::Aspect(None)),
            format!("{wide}{PART}{high}"),
        ))),
        EffectsMsg::Crop(action) => Some(panel(Some(variant_name(action)))),
        EffectsMsg::MonitorToggle(output) => Some(panel(named(output))),
        EffectsMsg::Apply => Some(daemon(None, rpc::EFFECTS_COMMIT)),
        EffectsMsg::MonitorLock(output, _) => Some(config(named(output), display::OUTPUT_LOCKS)),
        EffectsMsg::MonitorTheme(output) => Some(config(named(output), display::THEME_OUTPUT)),
        EffectsMsg::MonitorApplySelected => Some(daemon(None, rpc::WALL_APPLY)),
        EffectsMsg::ActivitySelect(activity) => Some(daemon(named(activity), rpc::WALL_OUTPUTS)),
        EffectsMsg::Preview | EffectsMsg::MonitorHover(_) => None,
    }
}

fn playlists(msg: &PlMsg) -> Control {
    match msg {
        PlMsg::Browse(id) => panel(id.as_ref().and_then(named)),
        PlMsg::Select(id) => daemon(named(id), rpc::PLAYLIST_MEMBERS),
        PlMsg::EditPlaylists => daemon(None, rpc::WALL_OUTPUTS),
        PlMsg::Search(_) | PlMsg::NewInput(_) | PlMsg::FilterHelp(_) | PlMsg::OpenPicker => {
            panel(None)
        }
        PlMsg::NewSubmit => daemon(None, rpc::PLAYLIST_CREATE),
        PlMsg::EditName(_) | PlMsg::EditDwell(_) | PlMsg::EditSource(_) => {
            daemon(None, rpc::PLAYLIST_UPDATE)
        }
        PlMsg::SetProp(_, field, value) => daemon(joined(field, value), rpc::PLAYLIST_UPDATE),
        PlMsg::ColorPick(_, bucket) => daemon(named(bucket), rpc::PLAYLIST_UPDATE),
        PlMsg::ToggleFolder(_, folder) => daemon(named(folder), rpc::PLAYLIST_UPDATE),
        PlMsg::MoveMember(_, key, delta) => daemon(joined(key, delta), rpc::PLAYLIST_MOVE),
        PlMsg::RemoveMember(_, key) => daemon(named(key), rpc::PLAYLIST_REMOVE),
        PlMsg::Delete(id) => daemon(named(id), rpc::PLAYLIST_DELETE),
        PlMsg::ToggleOutput(output, _) => daemon(named(output), rpc::PLAYLIST_ASSIGN),
        PlMsg::ToggleAll(_) => daemon(None, rpc::PLAYLIST_ASSIGN),
        PlMsg::Stop(id) => daemon(named(id), rpc::PLAYLIST_STOP),
        PlMsg::PlayNow(id) => daemon(named(id), rpc::PLAYLIST_ASSIGN),
    }
}

fn card_picker(msg: &CardPickerMsg) -> Control {
    match msg {
        CardPickerMsg::Close => closes(Overlay::CardPicker),
        CardPickerMsg::Toggle(id) => daemon(named(id), rpc::PLAYLIST_TOGGLE),
        CardPickerMsg::NewInput(_) => panel(None),
        CardPickerMsg::NewSubmit => daemon(None, rpc::PLAYLIST_CREATE),
    }
}

fn transition_chooser(msg: &TransitionChooserMsg) -> Control {
    match msg {
        TransitionChooserMsg::Close => closes(Overlay::TransitionChooser),
        TransitionChooserMsg::Pin(key) => daemon(key.map(str::to_owned), rpc::TRANSITION_PIN),
    }
}

fn scene_properties(msg: &ScenePropMsg) -> Pressed {
    match msg {
        ScenePropMsg::Close => Some(closes(Overlay::SceneProperties)),
        ScenePropMsg::Toggle(name) | ScenePropMsg::ColourCommit(name) => {
            Some(daemon(named(name), rpc::WALL_SET_WE_PROPERTY))
        }
        ScenePropMsg::Choose(name, value) => {
            Some(daemon(joined(name, value), rpc::WALL_SET_WE_PROPERTY))
        }
        ScenePropMsg::Slide(name, _)
        | ScenePropMsg::ColourInput(name, _)
        | ScenePropMsg::EditNumber(name)
        | ScenePropMsg::ToggleGroup(name) => Some(panel(named(name))),
        ScenePropMsg::ColourSlide(name, channel, _) => Some(panel(joined(name, channel))),
        ScenePropMsg::Fps(fps) => Some(panel(fps.and_then(|fps| named(&fps)))),
        ScenePropMsg::FieldInput(name, _) | ScenePropMsg::EditShortcut(name) => {
            Some(panel(named(name)))
        }
        ScenePropMsg::FpsSlide(_)
        | ScenePropMsg::ShortcutPath(_)
        | ScenePropMsg::ShortcutArguments(_)
        | ScenePropMsg::ShortcutCancel
        | ScenePropMsg::PresetClose
        | ScenePropMsg::PresetName(_)
        | ScenePropMsg::DefaultRestore => Some(panel(None)),
        ScenePropMsg::DefaultScope(everywhere) => Some(panel(named(everywhere))),
        ScenePropMsg::SharePaste => Some((None, Effect::Handoff(Handoff::PasteText))),
        ScenePropMsg::OpenLink(_) => Some((None, Effect::Field(Field::Modal))),
        ScenePropMsg::ShortcutKind(kind) => Some(panel(named(&variant_name(kind)))),
        ScenePropMsg::ShortcutConfirm(step) => {
            Some((named(&variant_name(step)), Effect::Field(Field::Modal)))
        }
        ScenePropMsg::Reset | ScenePropMsg::ShortcutClear => {
            Some(daemon(None, rpc::WALL_SET_WE_PROPERTY))
        }
        ScenePropMsg::ClearFile(name) => Some(daemon(named(name), rpc::WALL_SET_WE_PROPERTY)),
        ScenePropMsg::PickTexture(name) => {
            Some((named(name), Effect::Handoff(Handoff::ChooseFile)))
        }
        ScenePropMsg::PickShortcutPath => Some((None, Effect::Handoff(Handoff::ChooseFile))),
        ScenePropMsg::RevealTexture(name) => Some((named(name), Effect::Handoff(Handoff::Reveal))),
        ScenePropMsg::PresetOpen(view) => Some(panel(named(&variant_name(view)))),
        ScenePropMsg::DefaultToggle(idx) => Some(panel(named(idx))),
        ScenePropMsg::PresetSave => Some(daemon(None, rpc::WALL_SAVE_WE_PRESET)),
        ScenePropMsg::PresetDelete(name) => Some(daemon(named(name), rpc::WALL_DELETE_WE_PRESET)),
        ScenePropMsg::PresetLoad(name) | ScenePropMsg::WorkshopLoad(name) => {
            Some(daemon(named(name), rpc::WALL_LOAD_WE_PRESET))
        }
        ScenePropMsg::ShareApply => Some(daemon(None, rpc::WALL_LOAD_WE_PRESET)),
        ScenePropMsg::DefaultApply => Some(daemon(None, rpc::WALL_SET_WE_DEFAULTS)),
        ScenePropMsg::ShareCopy(form) => {
            Some((named(&variant_name(form)), Effect::Handoff(Handoff::CopyText)))
        }
        ScenePropMsg::Commit(_)
        | ScenePropMsg::FieldCommit
        | ScenePropMsg::PresetOverwrite
        | ScenePropMsg::SharePasted(_)
        | ScenePropMsg::FpsCommit
        | ScenePropMsg::TextureChosen(..)
        | ScenePropMsg::ShortcutPathChosen(_)
        | ScenePropMsg::ShortcutAllowed(_)
        | ScenePropMsg::LinkAllowed(_)
        | ScenePropMsg::LinkOpened(_) => None,
    }
}

fn schedule(msg: &SchedMsg) -> Pressed {
    let saves = |part| daemon(part, rpc::SCHEDULE_RELOAD);
    match msg {
        SchedMsg::Close => Some(closes(Overlay::ScheduleEditor)),
        SchedMsg::SetEnabled(enabled) => Some(saves(named(enabled))),
        SchedMsg::AddRule => Some(saves(None)),
        SchedMsg::SetRuleEnabled(rule, _)
        | SchedMsg::RemoveRule(rule)
        | SchedMsg::ResetCondition(rule) => Some(saves(named(rule))),
        SchedMsg::ToggleRuleOptions(rule)
        | SchedMsg::DragStart(rule)
        | SchedMsg::NameInput(rule, _)
        | SchedMsg::SetInput(rule, _) => Some(panel(named(rule))),
        SchedMsg::Mode(rule, mode) => Some(saves(joined(rule, mode))),
        SchedMsg::EditNode(rule, at)
        | SchedMsg::EditAdd(rule, at)
        | SchedMsg::TextBlock(rule, at, _) => Some(panel(joined(rule, path(at)))),
        SchedMsg::RemoveNode(rule, at) => Some(saves(joined(rule, path(at)))),
        SchedMsg::AddBlock(rule, at, kind) => Some(saves(nested(rule, at, kind))),
        SchedMsg::AddGroup(rule, at, flag)
        | SchedMsg::SetGroupOperator(rule, at, flag)
        | SchedMsg::SetNegated(rule, at, flag) => Some(saves(nested(rule, at, flag))),
        SchedMsg::ToggleVal(rule, at, value)
        | SchedMsg::BlockChoice(rule, at, value)
        | SchedMsg::Comparison(rule, at, value) => Some(saves(nested(rule, at, value))),
        SchedMsg::TimePart(rule, at, which, value) => {
            Some(panel(nested(rule, at, joined(which, value).unwrap_or_default())))
        }
        SchedMsg::Submit | SchedMsg::DragOver(_) | SchedMsg::DragEnd => None,
    }
}

fn designer(msg: &ThemeMsg) -> Pressed {
    match msg {
        ThemeMsg::DesignClose => Some(closes(Overlay::ThemeDesigner)),
        ThemeMsg::LoadCurrent => Some(daemon(None, rpc::THEME_CURRENT)),
        ThemeMsg::SaveWallpaper | ThemeMsg::ToggleWallpaper(_) => {
            Some(config(None, theme::WALLPAPER_PROFILES))
        }
        ThemeMsg::SaveTheme | ThemeMsg::SaveApply => Some(config(None, theme::SAVED_THEMES)),

        ThemeMsg::Variant(dark) => Some(panel(named(dark))),
        ThemeMsg::RoleSelect(role) => Some(panel(named(role))),
        ThemeMsg::Recent(name)
        | ThemeMsg::Preset(name)
        | ThemeMsg::LoadSaved(name)
        | ThemeMsg::DeleteSaved(name) => Some(panel(named(name))),
        ThemeMsg::RoleFilter(_)
        | ThemeMsg::Hue(_)
        | ThemeMsg::SV(..)
        | ThemeMsg::HexInput(_)
        | ThemeMsg::HexSubmit
        | ThemeMsg::SeedGen
        | ThemeMsg::NameInput(_)
        | ThemeMsg::Reset
        | ThemeMsg::ResetColour => Some(panel(None)),
        ThemeMsg::BackendMenu
        | ThemeMsg::Option(..)
        | ThemeMsg::DragEnd
        | ThemeMsg::ToggleWallpaperSettings => None,
    }
}

fn tags(msg: &TagMsg) -> Pressed {
    match msg {
        TagMsg::Submit => Some(daemon(None, rpc::WALL_UPDATE_TAGS)),
        TagMsg::Remove(index) => Some(daemon(named(index), rpc::WALL_UPDATE_TAGS)),
        TagMsg::QueryInput(_) => Some((None, Effect::Search)),
        TagMsg::SearchMode(mode) => Some((Some(variant_name(mode)), Effect::Search)),
        TagMsg::CloudClick(tag, exclude) => Some(panel(joined(tag, exclude))),
        TagMsg::MatchMode(any) => Some(panel(named(any))),
        TagMsg::SortAz(sorted) => Some(panel(named(sorted))),
        TagMsg::InputChanged(_)
        | TagMsg::ToggleCardDrawer
        | TagMsg::CloseCardDrawer
        | TagMsg::ToggleMatchingTags => Some(panel(None)),
        TagMsg::CycleSearchMode | TagMsg::CloudScroll(_) | TagMsg::Autocomplete => None,
    }
}

fn browser(msg: &BrowserMsg) -> Pressed {
    match msg {
        BrowserMsg::SwitchSource(source) => Some((named(&source.key()), Effect::Source)),
        BrowserMsg::SetSort(value)
        | BrowserMsg::SetTopRange(value)
        | BrowserMsg::SetAtleast(value)
        | BrowserMsg::SetAtmost(value)
        | BrowserMsg::SetRatios(value)
        | BrowserMsg::SetMaxDuration(value)
        | BrowserMsg::SetCollection(value) => Some(panel(named(value))),
        BrowserMsg::SteamFilter(kind, value) | BrowserMsg::CatalogFilter(kind, value) => {
            Some(panel(joined(kind, value)))
        }
        BrowserMsg::SteamTag(tag, exclude) => Some(panel(joined(tag, exclude))),
        BrowserMsg::TogglePurity(index) | BrowserMsg::ToggleCategory(index) => {
            Some(panel(named(index)))
        }
        BrowserMsg::SetColor(colour) => Some(panel(named(colour))),
        BrowserMsg::OpenPreview(index) | BrowserMsg::SelectPreview(index) => {
            Some(panel(named(index)))
        }
        BrowserMsg::SearchInput(_)
        | BrowserMsg::ClipStart(_)
        | BrowserMsg::ClipLen(_)
        | BrowserMsg::ToggleResExact
        | BrowserMsg::ClosePreview
        | BrowserMsg::RetryPreview
        | BrowserMsg::RetryDetails
        | BrowserMsg::ToggleDescription => Some(panel(None)),
        BrowserMsg::Download(id) => Some((named(id), Effect::Download)),
        BrowserMsg::Apply(id) => Some((named(id), Effect::Obtain)),
        BrowserMsg::CopyWorkshopId(id) => Some((named(id), Effect::Handoff(Handoff::CopyText))),
        BrowserMsg::OpenWorkshop | BrowserMsg::OpenCreator => {
            Some((None, Effect::Handoff(Handoff::OpenLink)))
        }
        BrowserMsg::OpenVideo(index) => Some((named(index), Effect::Handoff(Handoff::OpenLink))),
        BrowserMsg::SearchSubmit | BrowserMsg::WallInput(_) => None,
    }
}

fn studio(msg: &StudioMsg) -> Pressed {
    match msg {
        StudioMsg::Close => Some(closes(Overlay::ColourStudio)),
        StudioMsg::Save => Some(config(None, theme::STUDIO_SAVED)),
        StudioMsg::OpenGroup(group) => Some(panel(Some(variant_name(group)))),
        StudioMsg::Pick(key) => Some(panel(named(key))),
        StudioMsg::PickSaved(index) => Some(panel(named(index))),
        StudioMsg::Row(row) | StudioMsg::Step(row, ..) => Some(panel(Some(variant_name(row)))),
        StudioMsg::Choose(row, index) => Some(panel(joined(variant_name(row), index))),
        StudioMsg::Slide(knob, ..) => Some(panel(Some(variant_name(knob)))),
        StudioMsg::Shade(step) => Some(panel(named(step))),
        StudioMsg::Mode(mode) => Some(panel(Some(variant_name(mode)))),
        StudioMsg::Apply
        | StudioMsg::Undo
        | StudioMsg::SaveAs
        | StudioMsg::CancelSave
        | StudioMsg::CancelPick
        | StudioMsg::ClearArea
        | StudioMsg::Compare
        | StudioMsg::Split(..)
        | StudioMsg::Drag(..) => Some(panel(None)),
        StudioMsg::Notch(..)
        | StudioMsg::Reset(_)
        | StudioMsg::Scroll(..)
        | StudioMsg::SchemeStep(_)
        | StudioMsg::Hover(_)
        | StudioMsg::Press(_)
        | StudioMsg::Name(_)
        | StudioMsg::StartPick
        | StudioMsg::SkipIntro => None,
    }
}

fn background(msg: &SettingsMsg) -> Pressed {
    match msg {
        SettingsMsg::BackgroundPicker(output) => Some(panel(named(output))),
        SettingsMsg::BackgroundMode(output, mode) => {
            Some(config(joined(output, mode), display::BACKGROUND_MODES))
        }
        SettingsMsg::BackgroundColor(output, _) => {
            Some(config(named(output), display::BACKGROUND_COLORS))
        }
        _ => None,
    }
}

#[expect(clippy::too_many_lines, reason = "exhaustive message to control boundary")]
fn pressed(message: &Message) -> Option<(String, Pressed)> {
    let inner = |name: &dyn std::fmt::Debug, pressed: Pressed| Some((variant_name(&name), pressed));
    match message {
        Message::Audio(msg) => inner(msg, mixer(msg)),
        Message::Effects(msg) => inner(msg, effects(msg)),
        Message::Pl(msg) => inner(msg, Some(playlists(msg))),
        Message::CardPicker(msg) => inner(msg, Some(card_picker(msg))),
        Message::TransitionChooser(msg) => inner(msg, Some(transition_chooser(msg))),
        Message::SceneProps(msg) => inner(msg, scene_properties(msg)),
        Message::Sched(msg) => inner(msg, schedule(msg)),
        Message::Theme(msg) => inner(msg, designer(msg)),
        Message::Tag(msg) => inner(msg, tags(msg)),
        Message::Browser(msg) => inner(msg, browser(msg)),
        Message::Settings(msg) => inner(msg, background(msg)),
        Message::Studio(msg) => inner(msg, studio(msg)),
        Message::ToggleEffects => inner(message, Some(closes(Overlay::Effects))),
        Message::ToggleAudioPanel => inner(message, Some(closes(Overlay::AudioPanel))),
        Message::ClosePlaylists => inner(message, Some(closes(Overlay::Playlists))),
        Message::CloseThemeAudition => inner(message, Some(closes(Overlay::ThemeAudition))),
        Message::ToggleHelp => inner(message, Some(closes(Overlay::Help))),
        Message::CloseBrowser => inner(message, Some(closes(Overlay::Browser))),
        Message::OpenTagCloud => inner(message, Some(closes(Overlay::TagCloud))),
        Message::ClearTags => inner(message, Some(panel(None))),
        Message::MonFill(output, mode) => {
            inner(message, Some(config(joined(output, mode), display::FILL_MODES)))
        }
        Message::ThemeAuditionBackend(backend) => inner(message, Some(panel(named(backend)))),
        Message::ThemeAuditionSelect { backend, value, .. } => {
            inner(message, Some(daemon(joined(backend, value), rpc::WALL_RETHEME)))
        }
        Message::BrowserLinkOpened(_)
        | Message::Daemon(_)
        | Message::Arrange(_)
        | Message::WindowOpened { .. }
        | Message::WindowUnfocused
        | Message::Viewport(..)
        | Message::MouseMoved(..)
        | Message::MouseLeft
        | Message::Click(..)
        | Message::Grab { .. }
        | Message::Wheel(_)
        | Message::Swipe(_)
        | Message::Lift
        | Message::KeyPrev
        | Message::KeyNext
        | Message::KeyFavourite
        | Message::KeyFlip
        | Message::KeyReveal
        | Message::Peek(_)
        | Message::KeyEffects
        | Message::KeyStudio
        | Message::KeyColourStudio
        | Message::OpenWidgets
        | Message::Strand(_)
        | Message::GpuRestart(_)
        | Message::DrawingUpgrade(_)
        | Message::LayerNotice(_)
        | Message::Modal(_)
        | Message::StudioPixels(..)
        | Message::ApplyCurrent
        | Message::SetColorFilter(_)
        | Message::SetTypeFilter(_)
        | Message::SetFolder(_)
        | Message::CycleFolder { .. }
        | Message::ToggleFolder
        | Message::CycleType { .. }
        | Message::CycleSort { .. }
        | Message::CycleMode { .. }
        | Message::ToggleShowHidden
        | Message::SetSort(_)
        | Message::SetOrient(_)
        | Message::SetResolution(_)
        | Message::ToggleFavourites
        | Message::ToggleFilterBar
        | Message::BarHover(..)
        | Message::BarPress(..)
        | Message::FolderMenuToggle
        | Message::FolderMenuScroll(_)
        | Message::ClauseMenu(_)
        | Message::BarChoose(_)
        | Message::ToggleSettings
        | Message::Stash
        | Message::ToggleAudio
        | Message::ToggleThemePanel
        | Message::OpenThemeAudition
        | Message::TaskControl { .. }
        | Message::SetMods(_)
        | Message::PointerUp
        | Message::KeyPressed(..)
        | Message::KeyReleased(_)
        | Message::OpenSceneProps
        | Message::ResetThumbnail(_)
        | Message::RevealInFiles(_)
        | Message::Revealed(_)
        | Message::CopyWallpaper { .. }
        | Message::WallpaperCopied { .. }
        | Message::SetViewMode(_)
        | Message::SddmChoices(_)
        | Message::SddmSetup { .. }
        | Message::SddmRollback { .. }
        | Message::FolderChosen(..)
        | Message::ConfigurationExportChosen(..)
        | Message::ConfigurationExported(_)
        | Message::ConfigurationChosen(_)
        | Message::ConfigurationImported(..)
        | Message::SemanticModelImported(_)
        | Message::SemanticModelDeleted(..)
        | Message::DrawingPackChosen(_)
        | Message::SettingsPreviewAllocated(..)
        | Message::SetSettingsTab(_)
        | Message::KeyUp
        | Message::KeyDown
        | Message::KeyPage { .. }
        | Message::KeyEdge { .. }
        | Message::ToggleTagMode
        | Message::MassTagInput(_)
        | Message::CardTextInput(_)
        | Message::CardTextSubmit
        | Message::MassTagAdd(_)
        | Message::MassTagRemove(_)
        | Message::MassTagApply
        | Message::ToggleRandomRotate
        | Message::ApplyRandom
        | Message::CloseTagCloud
        | Message::PaneWheel(..)
        | Message::PaneScrolled(..)
        | Message::OpenSourceBrowser
        | Message::ToggleDownloads
        | Message::OpenBrowser(_)
        | Message::OpenPlaylists
        | Message::ControlsProbed(..)
        | Message::Noop
        | Message::Exit => None,
        #[cfg(target_os = "linux")]
        Message::AnchorChange { .. }
        | Message::SetInputRegion { .. }
        | Message::AnchorSizeChange { .. }
        | Message::LayerChange { .. }
        | Message::MarginChange { .. }
        | Message::SizeChange { .. }
        | Message::ExclusiveZoneChange { .. }
        | Message::KeyboardInteractivityChange { .. }
        | Message::VirtualKeyboardPressed { .. }
        | Message::NewLayerShell { .. }
        | Message::NewBaseWindow { .. }
        | Message::NewPopUp { .. }
        | Message::NewMenu { .. }
        | Message::NewInputPanel { .. }
        | Message::RemoveWindow(_)
        | Message::ForgetLastOutput => None,
    }
}

pub(crate) fn strand(hit: &Hit) -> (Press, Gesture) {
    let (part, effect) = match hit {
        Hit::Tool(_) | Hit::Undo | Hit::Item(Item::Cancel) => (None, Effect::Panel),
        Hit::Gem(corner) => (named(corner), Effect::Panel),
        Hit::Widget(id) => (named(id), Effect::Panel),
        Hit::Item(Item::Done) => (None, Effect::Config(Cow::Borrowed(widgets::ITEMS))),
        Hit::Item(Item::Kind(kind) | Item::Group(kind) | Item::Extra(kind)) => {
            (named(kind), Effect::Panel)
        }
        Hit::Item(Item::Bead(kind, style)) => (joined(kind, style), Effect::Panel),
    };
    let name = match hit {
        Hit::Tool(tool) => variant_name(tool),
        Hit::Item(item) => variant_name(item),
        Hit::Gem(_) | Hit::Undo | Hit::Widget(_) => variant_name(hit),
    };
    let gesture = match hit {
        Hit::Gem(_) | Hit::Widget(_) => Gesture::Drag,
        Hit::Tool(_) | Hit::Undo | Hit::Item(_) => Gesture::Press,
    };
    (Press { name, part, effect }, gesture)
}

pub(crate) fn press(message: &Message) -> Option<Press> {
    let (name, pressed) = pressed(message)?;
    let (part, effect) = pressed?;
    Some(Press { name, part, effect })
}

impl Pressable for Message {
    fn control(&self) -> Option<ControlTag> {
        press(self).map(Press::tag)
    }
}

impl Pressable for HelpIntent {
    fn control(&self) -> Option<ControlTag> {
        crate::app::view::help_intent_message(*self).control()
    }
}

impl Pressable for TagIntent {
    fn control(&self) -> Option<ControlTag> {
        crate::app::view::tag_intent_message(self.clone()).control()
    }
}

impl Pressable for BrowserIntent {
    fn control(&self) -> Option<ControlTag> {
        crate::app::view::browser_intent_message(self.clone()).control()
    }
}
