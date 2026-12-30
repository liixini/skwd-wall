use iced::Task;

use crate::app::{App, Message};
use crate::domain::input::MouseButton;
use crate::frontend::scene::layout::Mode;
use crate::frontend::tagcloud::TagMsg;

pub(in crate::app) fn allows(message: &Message) -> bool {
    crate::app::update::filters::reshapes(message)
        || crate::app::update::dispatcher::steps_cards(message)
        || matches!(
            message,
            Message::Arrange(_)
                | Message::Settings(_)
                | Message::Modal(_)
                | Message::GpuRestart(_)
                | Message::Daemon(
                    crate::infrastructure::runtime::Wake::Frame(_)
                        | crate::infrastructure::runtime::Wake::Ipc(_)
                        | crate::infrastructure::runtime::Wake::Decoded
                        | crate::infrastructure::runtime::Wake::Query(..)
                        | crate::infrastructure::runtime::Wake::Semantic(_)
                        | crate::infrastructure::runtime::Wake::HudTick
                        | crate::infrastructure::runtime::Wake::Desk { .. }
                        | crate::infrastructure::runtime::Wake::Display { .. }
                        | crate::infrastructure::runtime::Wake::Still { .. }
                        | crate::infrastructure::runtime::Wake::Sharp(..)
                        | crate::infrastructure::runtime::Wake::Footage(_)
                        | crate::infrastructure::runtime::Wake::Shown(_)
                        | crate::infrastructure::runtime::Wake::Compiled(_)
                        | crate::infrastructure::runtime::Wake::Graphics
                        | crate::infrastructure::runtime::Wake::WeAssets(..)
                        | crate::infrastructure::runtime::Wake::Saved
                )
                | Message::WindowOpened { .. }
                | Message::Viewport(..)
                | Message::MouseMoved(..)
                | Message::SetMods(_)
                | Message::PointerUp
                | Message::KeyPressed(..)
                | Message::KeyReleased(_)
                | Message::Exit
                | Message::BarHover(..)
                | Message::BarPress(..)
                | Message::ClauseMenu(_)
                | Message::FolderMenuToggle
                | Message::FolderMenuScroll(_)
                | Message::OpenTagCloud
                | Message::CloseTagCloud
                | Message::PaneWheel(..)
                | Message::PaneScrolled(..)
                | Message::Noop
                | Message::ControlsProbed(..)
                | Message::Tag(
                    TagMsg::CloudScroll(_)
                        | TagMsg::Autocomplete
                        | TagMsg::SortAz(_)
                        | TagMsg::ToggleMatchingTags
                )
        )
}

pub(in crate::app) fn click(app: &mut App, x: f32, y: f32, button: MouseButton) -> Task<Message> {
    if button != MouseButton::Left || app.menu_capturing() {
        return Task::none();
    }
    if let Some(index) =
        app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index)
    {
        if app.scene.mode == Mode::Collection {
            app.scene.select_collection(index, app.library_session.filtered.len());
        } else {
            app.scene.set_current(index, app.library_session.filtered.len());
        }
        app.retick();
    }
    Task::none()
}
