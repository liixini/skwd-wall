use iced::Task;
use serde_json::json;
use wall_proto::drawing::PackState;

use crate::domain::library::catalog::WallpaperKind;
use crate::frontend::scene::layout::Mode;
use crate::frontend::ui::{BackControl, back_covers, back_seen};

use super::super::overlay::Overlay;
use super::super::{
    App, Message, Pending, apply_task, begin_card_tag_edit, commit_pending_tag, open_effects,
    pick_task, remove_tag_at, toggle_card_tag_drawer, toggle_favourite, toggle_hidden,
};
use super::tags::tag_select_click;

pub(in crate::app) fn note_activity(app: &mut App) {
    app.input.last_activity = app.runtime_state.clock.now();
    app.scene.input_idle = false;
}

pub(super) fn mouse_moved(app: &mut App, x: f32, y: f32) -> Task<Message> {
    if app.detail_open() || app.menu_capturing() {
        return Task::none();
    }
    app.hover_filter_bar(x, y);
    if app.scene.last_mouse.is_none() {
        app.scene.last_mouse = Some((x, y));
        return Task::none();
    }
    note_activity(app);
    let moved = match app.scene.last_mouse {
        Some((lx, ly)) => (x - lx).abs() > 2.0 || (y - ly).abs() > 2.0,
        None => true,
    };
    if !moved {
        return Task::none();
    }
    app.scene.last_mouse = Some((x, y));
    app.scene.kb_nav = false;
    let hit = app.scene.render.hits.iter().find(|hit| hit.contains(x, y)).map(|hit| hit.index);
    let changed = hit != app.scene.hover;
    let selects = app.config.hover_selects();
    match app.scene.mode {
        Mode::Slices | Mode::Hex => {
            if selects && let Some(idx) = hit {
                app.scene.set_current(idx, app.library_session.filtered.len());
            }
            app.scene.hover = hit;
        }
        Mode::Sandy => {
            app.scene.hover = hit;
            let target = hit.filter(|_| selects);
            app.scene.sandy_pointer(x, y, target, app.library_session.filtered.len());
        }
        Mode::Hand => {
            app.scene.hover = hit;
            app.scene.hand_pointer(x, y, hit);
        }
        Mode::Depth
        | Mode::Grid
        | Mode::Collection
        | Mode::Lighthouse
        | Mode::Crescents
        | Mode::Bias => {
            app.scene.hover = hit;
        }
    }
    if changed {
        app.scene.touch();
        app.retick();
    }
    Task::none()
}

pub(super) fn grab(app: &mut App, from: (f32, f32), to: (f32, f32)) -> Task<Message> {
    if !app.hand_grabs() {
        return Task::none();
    }
    if !app.scene.hand_dragging() {
        app.scene.hand_drag_start(from.0, from.1);
    }
    mouse_moved(app, to.0, to.1)
}

fn card_is_static(app: &App, idx: usize) -> bool {
    app.library_session
        .filtered
        .get(idx)
        .and_then(|&si| app.library_session.library.catalog().items.get(si as usize))
        .is_some_and(|it| it.kind == WallpaperKind::Static)
}

pub(super) fn click(
    app: &mut App,
    x: f32,
    y: f32,
    button: crate::domain::input::MouseButton,
) -> Task<Message> {
    use crate::domain::input::{InputAction, MouseButton};
    if app.panels.arrange.is_some() {
        return super::arrange::live::click(app, x, y, button);
    }
    if app.panels.card_text.is_some() {
        let plate = app.scene.render.back.as_ref().and_then(|back| back_control_at(back, x, y));
        if button == MouseButton::Left && plate == Some(BackControl::TransitionText) {
            return iced::widget::operation::focus(crate::app::card_text_input_id());
        }
        crate::app::save_card_text(app);
    }
    if app.menu_capturing() && !app.tags.editing {
        return if button == MouseButton::Left {
            super::lifecycle::exit(app)
        } else {
            Task::none()
        };
    }
    note_activity(app);
    let hit_rect = app
        .scene
        .render
        .hits
        .iter()
        .find(|hit| hit.contains(x, y))
        .map(|hit| (hit.index, Some([hit.cx, hit.cy, hit.hw, hit.hh])));
    let hit = hit_rect.map(|(idx, _)| idx);
    let open = app.scene.flip_open();
    let back = app.scene.render.back.as_ref().filter(|back| open || back_seen(back));
    let on_back = back.map(|back| back_covers(back, x, y));
    let on_fold = !open && on_back == Some(true);
    let turned = !open && hit.is_some_and(|idx| app.scene.shows_back(idx));
    let inside = if open { on_back.unwrap_or(hit.is_some()) } else { on_fold || hit.is_some() };
    if app.hover_filter_bar(x, y) {
        return Task::none();
    }
    if button == MouseButton::Left && !inside {
        return super::lifecycle::exit(app);
    }
    if button == MouseButton::Left && (on_fold || turned) {
        return Task::none();
    }
    if button == MouseButton::Left && app.hand_grabs() {
        app.scene.hand_drag_start(x, y);
    }
    if app.tags.mode && button == MouseButton::Left {
        return tag_select_click(app, hit);
    }
    if let Some(fi) = app.scene.flipped().filter(|_| open) {
        if button == MouseButton::Left {
            return back_panel_click(app, fi, x, y);
        }
        if button == MouseButton::Right && remove_back_panel_tag(app, fi, x, y) {
            return Task::none();
        }
    }
    if app.detail_open() && button == MouseButton::Right {
        if app.tags.editing {
            app.close_overlay(Overlay::TagEditing);
        }
        app.scene.close_flip();
        app.retick();
        return Task::none();
    }
    let spec = crate::domain::input::MouseSpec { mods: app.input.mods, button };
    let Some(action) = app.input.bindings.lookup_mouse(spec, app.input_scopes()) else {
        return Task::none();
    };
    let target = hit_rect.filter(|_| !on_fold).or_else(|| {
        let turns = action == InputAction::Flip && (on_fold || app.scene.mode.fullscreen());
        let aimed = |idx| idx == app.acting() || !app.scene.flip_clocked();
        app.scene.flipped().filter(|&idx| turns && aimed(idx)).map(|idx| (idx, None))
    });
    run_action(app, action, target)
}

fn run_action(
    app: &mut App,
    action: crate::domain::input::InputAction,
    target: Option<(usize, Option<[f32; 4]>)>,
) -> Task<Message> {
    use crate::domain::input::InputAction;
    if !action.targets_card() {
        return super::update_inner(app, crate::app::input::action_message(action));
    }
    let Some((idx, rect)) = target else {
        return Task::none();
    };
    if app.tags.editing {
        commit_pending_tag(app);
    }
    app.tags.editing = false;
    app.tags.card_drawer_open = false;
    app.scene.set_tag_editing(false);
    match action {
        InputAction::Select => select_click(app, idx),
        InputAction::Apply => pick_task(app, idx),
        InputAction::Flip => flip_click(app, idx, rect),
        InputAction::Favourite => {
            toggle_favourite(app, idx);
            Task::none()
        }
        InputAction::Effects => {
            if app.panels.effects.is_none() {
                open_effects(app, idx, crate::frontend::effects::EffectsMode::Displays);
            }
            Task::none()
        }
        InputAction::Studio => open_studio(app, idx),
        InputAction::SceneProperties => {
            app.open_scene_properties();
            Task::none()
        }
        _ => Task::none(),
    }
}

pub(super) fn open_studio(app: &mut App, idx: usize) -> Task<Message> {
    if app.panels.effects.is_some() {
        return Task::none();
    }
    if card_is_static(app, idx) {
        open_effects(app, idx, crate::frontend::effects::EffectsMode::Studio);
    } else {
        app.show_toast(crate::i18n::tr("status-effects-static-only"));
        app.retick();
    }
    Task::none()
}

fn remove_back_panel_tag(app: &mut App, fi: usize, x: f32, y: f32) -> bool {
    let (Some(bp), Some(&si)) =
        (app.scene.render.back.clone(), app.library_session.filtered.get(fi))
    else {
        return false;
    };
    let lay = crate::frontend::ui::back_layout(&bp);
    let within = |rect| crate::frontend::ui::back_contains(&bp, &lay, rect, x, y);
    let Some(ti) = lay.tags.iter().position(|&rect| within(rect)) else {
        return false;
    };
    let key = app.library_session.library.catalog().items[si as usize].key.clone();
    remove_tag_at(app, &key, ti);
    true
}

fn select_click(app: &mut App, idx: usize) -> Task<Message> {
    match app.scene.mode {
        Mode::Collection => {
            if app.scene.collection_open_for(idx) {
                return apply_task(app, idx);
            }
            app.scene.select_collection(idx, app.library_session.filtered.len());
            app.retick();
            Task::none()
        }
        Mode::Sandy => {
            if idx != app.scene.current {
                app.scene.set_current(idx, app.library_session.filtered.len());
            }
            apply_task(app, idx)
        }
        Mode::Slices | Mode::Hand | Mode::Lighthouse | Mode::Crescents | Mode::Bias => {
            if idx == app.scene.current {
                return pick_task(app, idx);
            }
            app.scene.set_current(idx, app.library_session.filtered.len());
            app.retick();
            Task::none()
        }
        _ => apply_task(app, idx),
    }
}

fn flip_click(app: &mut App, idx: usize, rect: Option<[f32; 4]>) -> Task<Message> {
    match app.scene.mode {
        Mode::Slices | Mode::Depth | Mode::Hand => {
            if idx == app.scene.current {
                app.scene.toggle_flip(idx);
            } else {
                app.scene.set_current(idx, app.library_session.filtered.len());
            }
        }
        Mode::Sandy => {
            if idx != app.scene.current {
                app.scene.set_current(idx, app.library_session.filtered.len());
            }
            app.scene.sandy_settle_now();
            app.scene.toggle_flip(app.scene.current);
        }
        Mode::Lighthouse | Mode::Crescents | Mode::Bias => {
            let count = app.library_session.filtered.len();
            if idx == app.scene.current {
                app.scene.flip_back(count);
            } else {
                app.scene.set_current(idx, count);
            }
        }
        _ => app.scene.open_detail(idx, rect),
    }
    app.retick();
    Task::none()
}

fn back_control_at(bp: &crate::frontend::scene::BackPanel, x: f32, y: f32) -> Option<BackControl> {
    let lay = crate::frontend::ui::back_layout(bp);
    lay.controls()
        .into_iter()
        .find(|(_, rect)| crate::frontend::ui::back_contains(bp, &lay, *rect, x, y))
        .map(|(control, _)| control)
}

fn back_panel_click(app: &mut App, fi: usize, x: f32, y: f32) -> Task<Message> {
    let (Some(bp), Some(&si)) =
        (app.scene.render.back.clone(), app.library_session.filtered.get(fi))
    else {
        return Task::none();
    };
    let key = app.library_session.library.catalog().items[si as usize].key.clone();
    let Some(control) = back_control_at(&bp, x, y) else {
        if matches!(app.scene.mode, Mode::Slices | Mode::Depth) {
            return Task::none();
        }
        return close_flip_or_apply(app, fi, &bp, x, y);
    };
    match control {
        BackControl::Favourite => toggle_favourite(app, fi),
        BackControl::Hide => toggle_hidden(app, fi),
        BackControl::Tag(ti) => remove_tag_at(app, &key, ti),
        BackControl::TagOverflow => toggle_card_tag_drawer(app),
        BackControl::AddTag => {
            app.tags.editing = true;
            app.tags.focus_pending = true;
            let tags =
                app.library_session.library.catalog().tags.get(&key).cloned().unwrap_or_default();
            begin_card_tag_edit(app, &tags);
            app.scene.set_tag_editing(true);
            app.retick();
        }
        BackControl::TransitionText => return crate::app::begin_card_text(app),
        BackControl::Playlist => {
            let name = app.library_session.library.catalog().items[si as usize].name.clone();
            app.open_card_picker(key, name);
            app.retick();
        }
        BackControl::Effects => {
            open_effects(app, fi, crate::frontend::effects::EffectsMode::Studio);
            app.retick();
        }
        BackControl::Transition => return open_transition_picker(app),
        BackControl::Prepare => return prepare_card(app),
        BackControl::ResetThumbnail => {
            return super::update_inner(app, Message::ResetThumbnail(si));
        }
        BackControl::Reveal => return super::update_inner(app, Message::RevealInFiles(si)),
        BackControl::CopyImage => {
            return copy_wallpaper(app, si, crate::app::message::CopyKind::Image);
        }
        BackControl::CopyPath => {
            return copy_wallpaper(app, si, crate::app::message::CopyKind::Path);
        }
        BackControl::SceneProperties => app.open_scene_properties(),
        BackControl::Overview => {
            set_overview_backdrop(app, si);
            app.retick();
        }
        BackControl::Delete => {
            delete_wallpaper(app, si);
            app.retick();
        }
    }
    Task::none()
}

pub(super) fn open_transition_picker(app: &mut App) -> Task<Message> {
    let Some(state) = app.scene.render.back.as_ref().and_then(|panel| panel.transition.clone())
    else {
        return Task::none();
    };
    let Some(key) = app.flipped_pin_key().map(str::to_owned).filter(|_| state.enabled()) else {
        return Task::none();
    };
    if app.daemon.pending.values().any(
        |pending| matches!(pending, Pending::TransitionPin { key: active, .. } if *active == key),
    ) {
        return Task::none();
    }
    let catalog = app.library_session.library.catalog();
    let name =
        catalog.items.iter().find(|item| item.key == key).map(|item| item.title().to_string());
    let mut chooser = crate::frontend::playlists::TransitionChooser {
        key,
        name: name.unwrap_or_default(),
        current: state.pin().map(str::to_string),
        unscrolled: false,
    };
    chooser.unscrolled = chooser.pinned_fraction().is_some();
    app.panels.transition_chooser = Some(chooser);
    app.retick();
    Task::none()
}

pub(super) fn scroll_chooser(app: &mut App) -> Task<Message> {
    let Some(chooser) = app.panels.transition_chooser.as_mut().filter(|chooser| chooser.unscrolled)
    else {
        return Task::none();
    };
    chooser.unscrolled = false;
    let Some(fraction) = chooser.pinned_fraction() else {
        return Task::none();
    };
    app.retick();
    iced::widget::operation::snap_to(
        crate::frontend::playlists::chooser_scroll_id(),
        iced::widget::scrollable::RelativeOffset { x: None, y: Some(fraction) },
    )
}

pub(super) fn transition_chooser_update(
    app: &mut App,
    message: crate::frontend::playlists::TransitionChooserMsg,
) -> Task<Message> {
    use crate::frontend::playlists::TransitionChooserMsg;
    match message {
        TransitionChooserMsg::Close => {
            app.panels.transition_chooser = None;
            app.retick();
            Task::none()
        }
        TransitionChooserMsg::Pin(transition) => pin_transition(app, transition),
    }
}

fn pin_transition(app: &mut App, transition: Option<&'static str>) -> Task<Message> {
    let Some(key) = app.panels.transition_chooser.take().map(|chooser| chooser.key) else {
        return Task::none();
    };
    let drawing = transition == Some(wall_proto::transitions::DRAWING);
    let status = app.daemon.drawing.as_ref().filter(|status| status.key == key);
    let unprepared = status.is_some_and(|status| !status.prepared);
    let missing = status
        .filter(|status| drawing && unprepared && status.pack != PackState::Available)
        .map(wall_proto::drawing::Status::pack_missing);
    if let Some(missing) = missing {
        return open_pack_setup(app, missing);
    }
    let transition = transition.map(str::to_string);
    app.call_tracked(
        wall_proto::rpc::TRANSITION_PIN,
        json!(wall_proto::transitions::PinRequest {
            key: key.clone(),
            transition: transition.clone(),
        }),
        Pending::TransitionPin { key: key.clone(), transition },
    );
    if drawing && unprepared {
        app.scene.set_card_transition(&key, crate::frontend::scene::CardTransition::Preparing);
    }
    app.retick();
    Task::none()
}

fn open_pack_setup(app: &mut App, missing: bool) -> Task<Message> {
    app.show_toast(crate::i18n::tr(if missing {
        crate::frontend::settings::DRAWING_PACK_INSTALL
    } else {
        "card-back-drawing-setup-needed"
    }));
    super::settings::open_drawing_setup(app)
}

fn prepare_card(app: &mut App) -> Task<Message> {
    let ready = app.scene.render.back.as_ref().and_then(|panel| panel.prepare);
    let Some(key) = app
        .flipped_pin_key()
        .map(str::to_owned)
        .filter(|_| ready.is_some_and(crate::frontend::scene::CardPrepare::enabled))
    else {
        return Task::none();
    };
    let missing = app
        .daemon
        .drawing
        .as_ref()
        .filter(|status| status.key == key && status.pack != PackState::Available)
        .map(wall_proto::drawing::Status::pack_missing);
    if let Some(missing) = missing {
        return open_pack_setup(app, missing);
    }
    app.call_tracked(
        wall_proto::rpc::DRAWING_PREPARE,
        json!(wall_proto::drawing::PrepareRequest { key: key.clone(), ..Default::default() }),
        Pending::DrawingAction,
    );
    app.scene.set_card_prepare(&key, crate::frontend::scene::CardPrepare::Preparing);
    app.retick();
    Task::none()
}

pub(super) fn reveal_in_files(app: &mut App, index: u32) -> Task<Message> {
    let Some(item) = app.library_session.library.catalog().items.get(index as usize) else {
        return Task::none();
    };
    if item.path.is_empty() {
        return Task::none();
    }
    reveal_path(std::path::PathBuf::from(&item.path))
}

pub(super) fn copy_wallpaper(
    app: &App,
    index: u32,
    kind: crate::app::message::CopyKind,
) -> Task<Message> {
    use crate::app::message::CopyKind;

    let Some(item) = app.library_session.library.catalog().items.get(index as usize) else {
        return Task::none();
    };
    if item.path.is_empty()
        || (matches!(kind, CopyKind::Image) && item.kind != WallpaperKind::Static)
    {
        return Task::none();
    }
    let path = std::path::PathBuf::from(&item.path);
    super::blocking(move |mut sender| {
        let result = match kind {
            CopyKind::Image => crate::infrastructure::clipboard::copy_image(&path),
            CopyKind::Path => crate::infrastructure::clipboard::copy_path(&path),
        };
        let _ = sender.try_send(Message::WallpaperCopied { kind, result });
    })
}

pub(super) fn reveal_path(path: std::path::PathBuf) -> Task<Message> {
    super::blocking(move |mut sender| match crate::infrastructure::file_manager::show(&path) {
        Ok(opener) => {
            let _ = sender.try_send(Message::Revealed(Ok(())));
            if let Some(mut opener) = opener {
                let _ = opener.wait();
            }
        }
        Err(error) => {
            let _ = sender.try_send(Message::Revealed(Err(error)));
        }
    })
}

pub(super) fn reset_thumbnail(app: &mut App, index: u32) -> Task<Message> {
    let Some(item) = app.library_session.library.catalog().items.get(index as usize) else {
        return Task::none();
    };
    if item.kind != WallpaperKind::We
        || item.we_id.is_empty()
        || app
            .daemon
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::ResetThumbnail { key } if key == &item.key))
    {
        return Task::none();
    }
    let key = item.key.clone();
    let we_id = item.we_id.clone();
    app.call_tracked(
        wall_proto::rpc::WALL_RESET_THUMBNAIL,
        json!({"we_id": we_id}),
        Pending::ResetThumbnail { key },
    );
    Task::none()
}

fn set_overview_backdrop(app: &mut App, si: u32) {
    let item = &app.library_session.library.catalog().items[si as usize];
    let img = item.backdrop_source();
    if !img.is_empty() {
        app.config.save_key(skwd_config::keys::niri::BACKDROP, json!(img));
        app.config.save_key(skwd_config::keys::niri::BACKDROP_FOLLOW_WALLPAPER, json!(false));
        app.config.save_key(skwd_config::keys::niri::OVERVIEW_BACKDROP, json!(true));
        app.send("wall.refresh_overview_backdrop", json!({}));
    }
    app.chrome.cache.clear();
}

pub(crate) fn delete_wallpaper(app: &mut App, si: u32) {
    let Some(item) = app.library_session.library.catalog().items.get(si as usize) else {
        return;
    };
    if app
        .daemon
        .pending
        .values()
        .any(|pending| matches!(pending, Pending::RemoveWallpaper { key, .. } if key == &item.key))
    {
        return;
    }
    if item.steam_confirmation_required && !item.steam_subscribed {
        return;
    }
    let key = item.key.clone();
    let we_id = item.engine_id();
    let unsubscribe = item.steam_subscribed;
    if unsubscribe && let Some(block) = app.unsubscribe_block() {
        app.show_toast(crate::i18n::tr(block.toast_key()));
        return;
    }
    let params = wall_proto::WallRemoveParams {
        path: we_id.is_empty().then(|| item.path.clone()),
        we_id: (!we_id.is_empty()).then(|| we_id.to_owned()),
        unsubscribe: Some(unsubscribe),
    };
    app.call_tracked(
        wall_proto::rpc::WALL_REMOVE,
        serde_json::to_value(params).expect("wall removal params"),
        Pending::RemoveWallpaper { key, unsubscribe },
    );
    app.tags.editing = false;
    app.tags.card_drawer_open = false;
    app.scene.touch();
    app.retick();
}

fn close_flip_or_apply(
    app: &mut App,
    fi: usize,
    bp: &crate::frontend::scene::BackPanel,
    x: f32,
    y: f32,
) -> Task<Message> {
    if app.tags.editing {
        commit_pending_tag(app);
        app.tags.editing = false;
    }
    app.tags.card_drawer_open = false;
    let inside = crate::frontend::scene::layout::sheared_contains(
        bp.cx,
        bp.cy,
        bp.hw,
        bp.hh,
        bp.skew,
        bp.edge_tilt,
        x,
        y,
    );
    if inside && app.scene.mode.fullscreen() {
        return pick_task(app, fi);
    }
    app.scene.close_flip();
    app.retick();
    if inside { apply_task(app, fi) } else { Task::none() }
}
