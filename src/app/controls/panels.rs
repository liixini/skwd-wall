use super::function::{Effect, Function, Gap, Proof, Surface, Trigger};
use super::press::press;
use crate::app::{Message, SearchMode};
use crate::domain::scene_properties::ShortcutKind;
use crate::domain::strand::Item;
use crate::domain::studio::{Group, ModeChoice};
use crate::frontend::audio_panel::AudioMsg;
use crate::frontend::browser::{BrowserMsg, Source};
use crate::frontend::colour_studio::{Knob, Phase, Row, StudioMsg};
use crate::frontend::effects::{CropAction, EffectsMsg};
use crate::frontend::playlists::{CardPickerMsg, PlMsg, TransitionChooserMsg};
use crate::frontend::scene_properties::{PresetView, ScenePropMsg, ShareForm, ShortcutStep};
use crate::frontend::schedule_editor::SchedMsg;
use crate::frontend::settings::SettingsMsg;
use crate::frontend::strand::{Hit, Tool};
use crate::frontend::tagcloud::TagMsg;
use crate::frontend::theme_designer::ThemeMsg;
use skwd_palette::studio::Area;

pub(crate) const ARRANGE_PLATE: &str = "plate";

fn text() -> String {
    String::new()
}

fn help() -> Vec<Message> {
    vec![Message::ToggleHelp]
}

fn audition() -> Vec<Message> {
    vec![
        Message::ThemeAuditionSelect { backend: text(), key: text(), value: text() },
        Message::ThemeAuditionBackend(text()),
        Message::CloseThemeAudition,
    ]
}

fn card_picker() -> Vec<Message> {
    [
        CardPickerMsg::Close,
        CardPickerMsg::Toggle(0),
        CardPickerMsg::NewInput(text()),
        CardPickerMsg::NewSubmit,
    ]
    .into_iter()
    .map(Message::CardPicker)
    .collect()
}

fn chooser() -> Vec<Message> {
    [TransitionChooserMsg::Close, TransitionChooserMsg::Pin(None)]
        .into_iter()
        .map(Message::TransitionChooser)
        .collect()
}

fn playlists() -> Vec<Message> {
    let mut messages: Vec<Message> = [
        PlMsg::Browse(None),
        PlMsg::OpenPicker,
        PlMsg::EditPlaylists,
        PlMsg::Search(text()),
        PlMsg::FilterHelp(false),
        PlMsg::Select(0),
        PlMsg::NewInput(text()),
        PlMsg::NewSubmit,
        PlMsg::EditName(text()),
        PlMsg::EditDwell(text()),
        PlMsg::EditSource(text()),
        PlMsg::SetProp(0, text(), text()),
        PlMsg::ColorPick(0, 0),
        PlMsg::ToggleFolder(0, text()),
        PlMsg::MoveMember(0, text(), 0),
        PlMsg::RemoveMember(0, text()),
        PlMsg::Delete(0),
        PlMsg::ToggleOutput(text(), 0),
        PlMsg::ToggleAll(0),
        PlMsg::Stop(0),
        PlMsg::PlayNow(0),
    ]
    .into_iter()
    .map(Message::Pl)
    .collect();
    messages.push(Message::ClosePlaylists);
    messages
}

fn scene_properties() -> Vec<Message> {
    [
        ScenePropMsg::Close,
        ScenePropMsg::Toggle(text()),
        ScenePropMsg::Choose(text(), 0),
        ScenePropMsg::Slide(text(), 0.0),
        ScenePropMsg::EditNumber(text()),
        ScenePropMsg::FieldInput(text(), text()),
        ScenePropMsg::PickTexture(text()),
        ScenePropMsg::RevealTexture(text()),
        ScenePropMsg::ClearFile(text()),
        ScenePropMsg::EditShortcut(text()),
        ScenePropMsg::ShortcutKind(ShortcutKind::File),
        ScenePropMsg::ShortcutPath(text()),
        ScenePropMsg::ShortcutArguments(text()),
        ScenePropMsg::PickShortcutPath,
        ScenePropMsg::ShortcutConfirm(ShortcutStep::Apply),
        ScenePropMsg::ShortcutClear,
        ScenePropMsg::ShortcutCancel,
        ScenePropMsg::OpenLink(text()),
        ScenePropMsg::ToggleGroup(text()),
        ScenePropMsg::ColourInput(text(), text()),
        ScenePropMsg::ColourSlide(text(), 0, 0.0),
        ScenePropMsg::ColourCommit(text()),
        ScenePropMsg::Fps(None),
        ScenePropMsg::FpsSlide(0),
        ScenePropMsg::Reset,
        ScenePropMsg::PresetOpen(PresetView::Load),
        ScenePropMsg::PresetClose,
        ScenePropMsg::PresetName(text()),
        ScenePropMsg::PresetSave,
        ScenePropMsg::PresetLoad(text()),
        ScenePropMsg::PresetDelete(text()),
        ScenePropMsg::WorkshopLoad(text()),
        ScenePropMsg::ShareCopy(ShareForm::Json),
        ScenePropMsg::SharePaste,
        ScenePropMsg::ShareApply,
        ScenePropMsg::DefaultToggle(0),
        ScenePropMsg::DefaultRestore,
        ScenePropMsg::DefaultScope(true),
        ScenePropMsg::DefaultApply,
    ]
    .into_iter()
    .map(Message::SceneProps)
    .collect()
}

fn mixer() -> Vec<Message> {
    vec![
        Message::Audio(AudioMsg::MonMute(text(), false)),
        Message::Audio(AudioMsg::MonVolume(text(), 0)),
        Message::Audio(AudioMsg::MonPause(text(), false)),
        Message::ToggleAudioPanel,
    ]
}

fn tag_cloud() -> Vec<Message> {
    let mut messages: Vec<Message> = [
        TagMsg::QueryInput(text()),
        TagMsg::SearchMode(SearchMode::Tags),
        TagMsg::CloudClick(text(), false),
        TagMsg::MatchMode(false),
        TagMsg::SortAz(false),
        TagMsg::ToggleMatchingTags,
    ]
    .into_iter()
    .map(Message::Tag)
    .collect();
    messages.extend([Message::ClearTags, Message::OpenTagCloud]);
    messages
}

fn tag_editor() -> Vec<Message> {
    [
        TagMsg::InputChanged(text()),
        TagMsg::Remove(0),
        TagMsg::ToggleCardDrawer,
        TagMsg::CloseCardDrawer,
    ]
    .into_iter()
    .map(Message::Tag)
    .collect()
}

fn schedule() -> Vec<Message> {
    [
        SchedMsg::Close,
        SchedMsg::SetEnabled(false),
        SchedMsg::SetRuleEnabled(0, false),
        SchedMsg::ToggleRuleOptions(0),
        SchedMsg::AddRule,
        SchedMsg::RemoveRule(0),
        SchedMsg::DragStart(0),
        SchedMsg::EditNode(0, Vec::new()),
        SchedMsg::EditAdd(0, Vec::new()),
        SchedMsg::NameInput(0, text()),
        SchedMsg::SetInput(0, text()),
        SchedMsg::AddBlock(0, Vec::new(), 0),
        SchedMsg::AddGroup(0, Vec::new(), false),
        SchedMsg::RemoveNode(0, Vec::new()),
        SchedMsg::ToggleVal(0, Vec::new(), text()),
        SchedMsg::TimePart(0, Vec::new(), 0, text()),
        SchedMsg::TextBlock(0, Vec::new(), text()),
        SchedMsg::BlockChoice(0, Vec::new(), text()),
        SchedMsg::Comparison(0, Vec::new(), text()),
        SchedMsg::SetGroupOperator(0, Vec::new(), false),
        SchedMsg::SetNegated(0, Vec::new(), false),
        SchedMsg::ResetCondition(0),
        SchedMsg::Mode(0, text()),
    ]
    .into_iter()
    .map(Message::Sched)
    .collect()
}

fn designer() -> Vec<Message> {
    [
        ThemeMsg::LoadCurrent,
        ThemeMsg::SaveWallpaper,
        ThemeMsg::ToggleWallpaper(false),
        ThemeMsg::Variant(false),
        ThemeMsg::DesignClose,
        ThemeMsg::RoleSelect(0),
        ThemeMsg::RoleFilter(text()),
        ThemeMsg::Hue(0.0),
        ThemeMsg::SV(0.0, 0.0),
        ThemeMsg::HexInput(text()),
        ThemeMsg::HexSubmit,
        ThemeMsg::Recent(text()),
        ThemeMsg::Preset(text()),
        ThemeMsg::SeedGen,
        ThemeMsg::NameInput(text()),
        ThemeMsg::Reset,
        ThemeMsg::ResetColour,
        ThemeMsg::SaveTheme,
        ThemeMsg::SaveApply,
        ThemeMsg::LoadSaved(text()),
        ThemeMsg::DeleteSaved(text()),
    ]
    .into_iter()
    .map(Message::Theme)
    .collect()
}

fn effects() -> Vec<Message> {
    let mut messages: Vec<Message> = [
        EffectsMsg::Select(text()),
        EffectsMsg::SetNum(text(), 0.0),
        EffectsMsg::SetStr(text(), text()),
        EffectsMsg::SetChoice(text(), text()),
        EffectsMsg::ToggleSaved,
        EffectsMsg::Apply,
        EffectsMsg::Crop(CropAction::Open),
    ]
    .into_iter()
    .map(Message::Effects)
    .collect();
    messages.push(Message::ToggleEffects);
    messages
}

fn displays() -> Vec<Message> {
    let mut messages: Vec<Message> = [
        EffectsMsg::MonitorToggle(text()),
        EffectsMsg::MonitorToggleAll,
        EffectsMsg::MonitorLock(text(), false),
        EffectsMsg::MonitorTheme(text()),
        EffectsMsg::MonitorApplySelected,
        EffectsMsg::ActivitySelect(text()),
        EffectsMsg::SrcMute(false),
        EffectsMsg::SrcVolume(0),
    ]
    .into_iter()
    .map(Message::Effects)
    .collect();
    messages.extend([
        Message::MonFill(text(), text()),
        Message::Audio(AudioMsg::MonMute(text(), false)),
        Message::Audio(AudioMsg::MonVolume(text(), 0)),
        Message::Audio(AudioMsg::MonPause(text(), false)),
        Message::Settings(SettingsMsg::BackgroundPicker(text())),
        Message::Settings(SettingsMsg::BackgroundMode(text(), text())),
        Message::Settings(SettingsMsg::BackgroundColor(text(), text())),
        Message::ToggleEffects,
    ]);
    messages
}

fn workshop() -> Vec<Message> {
    let mut messages: Vec<Message> = [
        BrowserMsg::SwitchSource(Source::Wallhaven),
        BrowserMsg::SearchInput(text()),
        BrowserMsg::SetSort(text()),
        BrowserMsg::SteamFilter(text(), text()),
        BrowserMsg::SteamTag(text(), false),
        BrowserMsg::CatalogFilter(text(), text()),
        BrowserMsg::SetTopRange(text()),
        BrowserMsg::SetAtleast(text()),
        BrowserMsg::SetAtmost(text()),
        BrowserMsg::SetRatios(text()),
        BrowserMsg::SetMaxDuration(text()),
        BrowserMsg::ToggleResExact,
        BrowserMsg::SetCollection(text()),
        BrowserMsg::ClipStart(text()),
        BrowserMsg::ClipLen(text()),
        BrowserMsg::TogglePurity(0),
        BrowserMsg::ToggleCategory(0),
        BrowserMsg::SetColor(0),
        BrowserMsg::Download(text()),
        BrowserMsg::Apply(text()),
        BrowserMsg::OpenPreview(0),
        BrowserMsg::ClosePreview,
        BrowserMsg::CopyWorkshopId(text()),
        BrowserMsg::SelectPreview(0),
        BrowserMsg::RetryPreview,
        BrowserMsg::RetryDetails,
        BrowserMsg::OpenWorkshop,
        BrowserMsg::OpenCreator,
        BrowserMsg::OpenVideo(0),
        BrowserMsg::ToggleDescription,
    ]
    .into_iter()
    .map(Message::Browser)
    .collect();
    messages.push(Message::CloseBrowser);
    messages
}

fn studio() -> Vec<Message> {
    [
        StudioMsg::Close,
        StudioMsg::Apply,
        StudioMsg::Undo,
        StudioMsg::SaveAs,
        StudioMsg::Save,
        StudioMsg::CancelSave,
        StudioMsg::CancelPick,
        StudioMsg::ClearArea,
        StudioMsg::Mode(ModeChoice::Dark),
        StudioMsg::OpenGroup(Group::ALL[0]),
        StudioMsg::Pick(text()),
        StudioMsg::PickSaved(0),
        StudioMsg::Row(Row::View),
        StudioMsg::Step(Row::View, 0, false),
        StudioMsg::Choose(Row::View, 0),
        StudioMsg::Slide(Knob::Warmth, 0.0, Phase::Down),
        StudioMsg::Shade(0),
        StudioMsg::Compare,
        StudioMsg::Split(0.0, Phase::Down),
        StudioMsg::Drag(Area { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 }, Phase::Down),
    ]
    .into_iter()
    .map(Message::Studio)
    .collect()
}

type Samples = fn() -> Vec<Message>;

const PANELS: [(Surface, Samples, Proof); 15] = [
    (Surface::Help, help, Proof::SweptGpu),
    (Surface::ThemeAudition, audition, Proof::SweptGpu),
    (Surface::CardPicker, card_picker, Proof::SweptGpu),
    (Surface::TransitionChooser, chooser, Proof::SweptGpu),
    (Surface::Playlists, playlists, Proof::SweptGpu),
    (Surface::SceneProperties, scene_properties, Proof::SweptGpu),
    (Surface::Mixer, mixer, Proof::SweptGpu),
    (Surface::TagCloud, tag_cloud, Proof::SweptGpu),
    (Surface::TagEditor, tag_editor, Proof::SweptGpu),
    (Surface::Schedule, schedule, Proof::SweptGpu),
    (Surface::ThemeDesigner, designer, Proof::SweptGpu),
    (Surface::Effects, effects, Proof::SweptGpu),
    (Surface::Displays, displays, Proof::SweptGpu),
    (Surface::Workshop, workshop, Proof::SweptGpu),
    (Surface::ColourStudio, studio, Proof::Swept),
];

fn row(surface: Surface, message: &Message, proof: Proof) -> Option<Function> {
    let press = press(message)?;
    Some(Function {
        id: surface.id(&press.name),
        surface,
        trigger: Trigger::Press,
        live: None,
        effect: press.effect,
        proof,
    })
}

fn strand() -> impl Iterator<Item = Function> {
    let tools = Tool::ALL.into_iter().map(Hit::Tool);
    let items = [Item::Kind(0), Item::Group(0), Item::Bead(0, 0), Item::Cancel, Item::Done]
        .into_iter()
        .map(Hit::Item);
    tools.chain(items).chain([Hit::Gem(0), Hit::Undo, Hit::Widget(0)]).map(|hit| {
        let (press, _) = super::press::strand(&hit);
        let folded = matches!(hit, Hit::Item(Item::Kind(_) | Item::Group(_)));
        Function {
            id: Surface::Strand.id(&press.name),
            surface: Surface::Strand,
            trigger: Trigger::Press,
            live: None,
            effect: press.effect,
            proof: if folded { Proof::Unpressed(Gap::Conditional) } else { Proof::Swept },
        }
    })
}

pub(crate) fn functions() -> impl Iterator<Item = Function> {
    let arrange = Function {
        id: Surface::Arrange.id(ARRANGE_PLATE),
        surface: Surface::Arrange,
        trigger: Trigger::Press,
        live: None,
        effect: Effect::Arrange,
        proof: Proof::Swept,
    };
    let panels = PANELS.into_iter().flat_map(|(surface, samples, proof)| {
        samples().into_iter().filter_map(move |message| row(surface, &message, proof))
    });
    std::iter::once(arrange).chain(panels).chain(strand())
}
