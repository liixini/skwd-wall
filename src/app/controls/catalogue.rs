use std::borrow::Cow;

use skwd_config::keys::{general, keybind, niri, selector, theme, wallpaper};
use wall_proto::rpc;

use super::function::{Effect, Filter, Function, Gap, Proof, Surface, Trigger};
use super::{panels, settings};
use crate::app::App;
use crate::app::overlay::Overlay;
use crate::contracts::daemon::TaskControl;
use crate::contracts::picker::KEY_BINDINGS;
use crate::domain::input::InputAction;
use crate::frontend::ui::{BACKEND_MENU, BackControl, BarAction, Clause, FOLDER_MENU};
use crate::infrastructure::handoff::Handoff;

pub(crate) const CARD_FACE: &str = "face";

pub(crate) fn key_name(action: InputAction) -> &'static str {
    KEY_BINDINGS
        .iter()
        .find(|descriptor| descriptor.action == action)
        .and_then(|descriptor| descriptor.path.strip_prefix(keybind::PREFIX))
        .expect("action binding")
}

pub(crate) const fn key_effect(action: InputAction) -> Effect {
    match action {
        InputAction::Select | InputAction::Apply | InputAction::RandomApply => {
            Effect::Daemon(rpc::WALL_APPLY)
        }
        InputAction::Flip | InputAction::Reveal => Effect::Opens(Overlay::Detail),
        InputAction::Favourite => Effect::Daemon(rpc::WALL_SET_FAVOURITE),
        InputAction::Effects | InputAction::Studio => Effect::Opens(Overlay::Effects),
        InputAction::ColourStudio => Effect::Opens(Overlay::ColourStudio),
        InputAction::Widgets => Effect::Widgets,
        InputAction::LayoutStudio => Effect::Arrange,
        InputAction::SceneProperties => Effect::Opens(Overlay::SceneProperties),
        InputAction::Playlists => Effect::Opens(Overlay::Playlists),
        InputAction::Settings => Effect::Opens(Overlay::Settings),
        InputAction::Help => Effect::Opens(Overlay::Help),
        InputAction::ThemePanel => Effect::Opens(Overlay::ThemeBar),
        InputAction::TagCloud => Effect::Opens(Overlay::TagCloud),
        InputAction::TagMode => Effect::Opens(Overlay::TagMode),
        InputAction::FilterBar => Effect::FilterBar,
        InputAction::Peek => Effect::Peek,
        InputAction::FolderPrev | InputAction::FolderNext | InputAction::FolderToggle => {
            Effect::Filter(Filter::Folder)
        }
        InputAction::ShowHidden => Effect::Filter(Filter::Hidden),
        InputAction::ColorPrev | InputAction::ColorNext => Effect::Filter(Filter::Colour),
        InputAction::TypePrev | InputAction::TypeNext => Effect::Filter(Filter::Kind),
        InputAction::SortPrev | InputAction::SortNext => Effect::Filter(Filter::Sort),
        InputAction::NavLeft
        | InputAction::NavRight
        | InputAction::NavUp
        | InputAction::NavDown
        | InputAction::PageBack
        | InputAction::PageForward
        | InputAction::JumpFirst
        | InputAction::JumpLast => Effect::Selection,
        InputAction::ModePrev | InputAction::ModeNext => {
            Effect::Config(Cow::Borrowed(selector::DISPLAY_MODE))
        }
        InputAction::Autocomplete | InputAction::SearchMode => Effect::Search,
        InputAction::RandomRotate => Effect::Config(Cow::Borrowed(general::RANDOM_ROTATE)),
        InputAction::Downloads => Effect::Opens(Overlay::Browser),
        InputAction::SourceWallhaven
        | InputAction::SourceSteam
        | InputAction::SourceUnsplash
        | InputAction::SourcePexels
        | InputAction::SourceYoutube
        | InputAction::SourceBing => Effect::Source,
    }
}

pub(crate) const fn bar_effect(action: &BarAction) -> Effect {
    match action {
        BarAction::SetType { .. } => Effect::Filter(Filter::Kind),
        BarAction::Sort(_) => Effect::Filter(Filter::Sort),
        BarAction::Orient(_) => Effect::Filter(Filter::Orientation),
        BarAction::Resolution(_) => Effect::Filter(Filter::Resolution),
        BarAction::Favs => Effect::Filter(Filter::Favourites),
        BarAction::Color(_) => Effect::Filter(Filter::Colour),
        BarAction::ShowHidden => Effect::Filter(Filter::Hidden),
        BarAction::FolderToggle | BarAction::Clause(Clause::Folder) => {
            Effect::Opens(Overlay::FoldersMenu)
        }
        BarAction::Settings => Effect::Opens(Overlay::Settings),
        BarAction::Stash => Effect::Stash,
        BarAction::Download => Effect::Opens(Overlay::Browser),
        BarAction::Playlists => Effect::Opens(Overlay::Playlists),
        BarAction::ColourStudio => Effect::Opens(Overlay::ColourStudio),
        BarAction::Widgets => Effect::Widgets,
        BarAction::Random => Effect::Config(Cow::Borrowed(general::RANDOM_ROTATE)),
        BarAction::TagCloud => Effect::Opens(Overlay::TagCloud),
        BarAction::ThemePanel => Effect::Opens(Overlay::ThemeBar),
        BarAction::Audio => Effect::Config(Cow::Borrowed(wallpaper::MUTE)),
        BarAction::AudioPanel => Effect::Opens(Overlay::AudioPanel),
        BarAction::TaskControl { .. } => Effect::Daemon(rpc::TASK_CONTROL),
        BarAction::ThemeBackendToggle => Effect::Opens(Overlay::BackendsMenu),
        BarAction::ThemeOpt(..) => Effect::Daemon(rpc::WALL_RETHEME),
        BarAction::ThemePinSettings => Effect::Config(Cow::Borrowed(theme::WALLPAPER_PROFILES)),
        BarAction::Clause(_) => Effect::Opens(Overlay::ClauseMenu),
    }
}

pub(crate) const fn back_effect(control: BackControl) -> Effect {
    match control {
        BackControl::Favourite => Effect::Daemon(rpc::WALL_SET_FAVOURITE),
        BackControl::Hide => Effect::Daemon(rpc::WALL_SET_HIDDEN),
        BackControl::Tag(_) => Effect::Daemon(rpc::WALL_UPDATE_TAGS),
        BackControl::TagOverflow | BackControl::AddTag => Effect::Opens(Overlay::TagEditing),
        BackControl::Playlist => Effect::Opens(Overlay::CardPicker),
        BackControl::Effects => Effect::Opens(Overlay::Effects),
        BackControl::Transition => Effect::Opens(Overlay::TransitionChooser),
        BackControl::TransitionText => Effect::Opens(Overlay::TransitionText),
        BackControl::Prepare => Effect::Daemon(rpc::DRAWING_PREPARE),
        BackControl::ResetThumbnail => Effect::Daemon(rpc::WALL_RESET_THUMBNAIL),
        BackControl::Reveal => Effect::Handoff(Handoff::Reveal),
        BackControl::CopyImage => Effect::Handoff(Handoff::CopyImage),
        BackControl::CopyPath => Effect::Handoff(Handoff::CopyPath),
        BackControl::SceneProperties => Effect::Opens(Overlay::SceneProperties),
        BackControl::Overview => Effect::Config(Cow::Borrowed(niri::BACKDROP)),
        BackControl::Delete => Effect::Daemon(rpc::WALL_REMOVE),
    }
}

fn bar_samples() -> [BarAction; 24] {
    [
        BarAction::SetType { key: "", next: String::new() },
        BarAction::Sort(String::new()),
        BarAction::Orient(String::new()),
        BarAction::Resolution(String::new()),
        BarAction::Favs,
        BarAction::Color(0),
        BarAction::FolderToggle,
        BarAction::ShowHidden,
        BarAction::Settings,
        BarAction::Stash,
        BarAction::Download,
        BarAction::Playlists,
        BarAction::ColourStudio,
        BarAction::Widgets,
        BarAction::Random,
        BarAction::TagCloud,
        BarAction::ThemePanel,
        BarAction::Audio,
        BarAction::AudioPanel,
        BarAction::TaskControl { id: String::new(), action: TaskControl::Pause },
        BarAction::ThemeBackendToggle,
        BarAction::ThemeOpt("", ""),
        BarAction::ThemePinSettings,
        BarAction::Clause(Clause::Colour),
    ]
}

fn row(surface: Surface, name: &str, trigger: Trigger, effect: Effect, proof: Proof) -> Function {
    Function { id: surface.id(name), surface, trigger, live: None, effect, proof }
}

pub(crate) fn catalogue(app: &App) -> Vec<Function> {
    let keys = InputAction::ALL.into_iter().map(|action| {
        let triggers = app.input.bindings.triggers(action);
        let proof = if triggers.is_empty() { Proof::Unpressed(Gap::Unbound) } else { Proof::Swept };
        let mut function =
            row(Surface::Key, key_name(action), Trigger::Key(action), key_effect(action), proof);
        function.live = Some(crate::domain::input::binding_config(triggers));
        function
    });
    let bar = bar_samples().into_iter().map(|action| {
        row(Surface::Bar, action.function(), Trigger::Press, bar_effect(&action), Proof::Swept)
    });
    let menus = [
        (FOLDER_MENU, Effect::Filter(Filter::Folder)),
        (BACKEND_MENU, Effect::Config(Cow::Borrowed(theme::POLICY))),
    ]
    .into_iter()
    .map(|(name, effect)| row(Surface::Bar, name, Trigger::Press, effect, Proof::Swept));
    let face = row(Surface::Card, CARD_FACE, Trigger::Press, Effect::Selection, Proof::Swept);
    let back = BackControl::ALL.into_iter().map(|control| {
        row(Surface::Card, control.name(), Trigger::Press, back_effect(control), Proof::Swept)
    });
    keys.chain(bar)
        .chain(menus)
        .chain([face])
        .chain(back)
        .chain(settings::functions(app))
        .chain(panels::functions())
        .collect()
}
