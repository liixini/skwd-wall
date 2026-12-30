use iced::Task;

use super::super::{
    App, Message, SearchMode, commit_pending_tag, mass_tag_input_id, remove_tag_at,
    sync_card_tag_input, sync_library_search, tag_input_id, tag_query_id, tag_search_partial,
    toggle_card_tag_drawer,
};

use crate::app::runtime::{described_id, workshop_query};
use crate::app::state::PendingValue;
use crate::domain::library::search::{
    EXCLUDE, FieldQuery, TagEntry, lowercase_starts_with, parse_library_search,
};
use crate::frontend::tagcloud::{TagMsg, ghost_tag, ghost_text};
use crate::infrastructure::semantic::QUERY_DEBOUNCE;

pub(super) fn update(app: &mut App, msg: TagMsg) -> Task<Message> {
    match msg {
        TagMsg::InputChanged(text) => tag_input_changed(app, text),
        TagMsg::Submit => {
            commit_pending_tag(app);
            iced::widget::operation::focus(tag_input_id())
        }
        TagMsg::Remove(index) => remove_card_tag(app, index),
        TagMsg::ToggleCardDrawer => {
            toggle_card_tag_drawer(app);
            Task::none()
        }
        TagMsg::CloseCardDrawer => {
            if app.tags.card_drawer_open {
                toggle_card_tag_drawer(app);
            }
            Task::none()
        }
        TagMsg::QueryInput(text) => tag_query_input(app, text),
        TagMsg::SearchMode(mode) => set_search_mode(app, mode),
        TagMsg::CycleSearchMode => {
            let next = match app.tags.search_mode {
                SearchMode::Tags => SearchMode::Describe,
                SearchMode::Describe => SearchMode::Tags,
            };
            set_search_mode(app, next)
        }
        TagMsg::CloudClick(tag, right) => tag_cloud_click(app, tag, right),
        TagMsg::CloudScroll(pos) => {
            app.tags.cloud_scroll.retarget(pos.max(0.0));
            app.retick();
            Task::none()
        }
        TagMsg::Autocomplete => tag_autocomplete(app),
        TagMsg::MatchMode(match_any) => set_match_mode(app, match_any),
        TagMsg::SortAz(sort_az) => set_tag_sort(app, sort_az),
        TagMsg::ToggleMatchingTags => toggle_matching_tags(app),
    }
}

fn remove_card_tag(app: &mut App, index: usize) -> Task<Message> {
    let Some(key) = app.tags.card_key.clone().or_else(|| crate::app::helpers::flipped_key(app))
    else {
        return Task::none();
    };
    remove_tag_at(app, &key, index);
    Task::none()
}

pub(super) fn tag_select_click(app: &mut App, hit: Option<usize>) -> Task<Message> {
    if let Some(fi) = hit
        && let Some(&si) = app.library_session.filtered.get(fi)
    {
        if !app.tags.select.remove(&si) {
            app.tags.select.insert(si);
        }
        app.retick();
    }
    Task::none()
}

pub(super) fn tag_input_changed(app: &mut App, s: String) -> Task<Message> {
    app.tags.input = s;
    sync_card_tag_input(app, false);
    Task::none()
}

pub(super) fn toggle_tag_mode(app: &mut App) -> Task<Message> {
    if app.menu_capturing() {
        return Task::none();
    }
    app.tags.mode = !app.tags.mode;
    if !app.tags.mode {
        app.tags.select.clear();
        app.tags.mass_tags.clear();
        app.tags.mass_input.clear();
    }
    app.chrome.bar.cache.clear();
    app.retick();
    Task::none()
}

pub(super) fn mass_tag_input(app: &mut App, s: String) -> Task<Message> {
    app.tags.mass_input = s;
    if app.tags.mass_input.chars().last().is_some_and(char::is_whitespace) {
        let tag = app.tags.mass_input.trim().to_lowercase();
        app.tags.mass_input.clear();
        if !tag.is_empty() && !app.tags.mass_tags.contains(&tag) {
            app.tags.mass_tags.push(tag);
        }
    }
    Task::none()
}

pub(super) fn mass_tag_add(app: &mut App, tag: &str) -> Task<Message> {
    let tag = tag.trim().to_lowercase();
    if !tag.is_empty() && !app.tags.mass_tags.contains(&tag) {
        app.tags.mass_tags.push(tag);
    }
    app.tags.mass_input.clear();
    iced::widget::operation::focus(mass_tag_input_id())
}

pub(super) fn mass_tag_remove(app: &mut App, i: usize) -> Task<Message> {
    if i < app.tags.mass_tags.len() {
        app.tags.mass_tags.remove(i);
    }
    Task::none()
}

pub(super) fn open_tag_cloud(app: &mut App) -> Task<Message> {
    if app.menu_capturing() {
        return Task::none();
    }
    if app.tags.cloud_open {
        app.close_overlay(crate::app::overlay::Overlay::TagCloud);
        return Task::none();
    }
    app.reveal_tag_cloud();
    iced::widget::operation::focus(tag_query_id())
}

pub(super) fn tag_cloud_click(app: &mut App, tag: String, right: bool) -> Task<Message> {
    let typed = (app.tags.search_mode == SearchMode::Tags).then(|| typed_fields(app));
    if let Some(typed) = &typed {
        app.library_session.filters.fields = typed.settled(&app.library_session.filters.fields);
    }
    let was_inc = app.library_session.filters.tags.iter().any(|cur| cur == &tag);
    let neg = format!("-{tag}");
    let was_exc = app.library_session.filters.tags.iter().any(|cur| cur == &neg);
    app.library_session.filters.tags.retain(|cur| cur != &tag && cur != &neg);
    if right {
        if !was_exc {
            app.library_session.filters.tags.push(neg);
        }
    } else if !was_inc {
        app.library_session.filters.tags.push(tag);
    }
    app.tags.tag_search =
        sync_library_search(&app.library_session.filters.tags, &app.library_session.filters.fields);
    if let Some(typed) = typed {
        app.tags.tag_search.push_str(&typed.unapplied(&app.library_session.filters.fields));
    }
    app.tags.matching_tags_open = !app.library_session.filters.tags.is_empty()
        || !app.library_session.filters.fields.is_empty();
    app.refilter_from_start();
    app.chrome.bar.cache.clear();
    app.retick();
    iced::widget::operation::focus(tag_query_id())
}

pub(super) fn tag_autocomplete(app: &mut App) -> Task<Message> {
    if !app.tags.cloud_open {
        return tag_autocomplete_input(app);
    }
    if app.tags.search_mode != SearchMode::Tags {
        app.tags.pending_value = None;
        app.request_semantic_search();
        app.retick();
    } else if finish_typed(app) {
        app.retick();
    } else if let Some((tag, excluding)) = entered_tag(app) {
        return tag_cloud_click(app, tag, excluding);
    }
    iced::widget::operation::focus(tag_query_id())
}

fn entered_tag(app: &App) -> Option<(String, bool)> {
    let text = &app.tags.tag_search;
    let (partial, excluding) = app.typed_entry()?;
    if partial.is_empty() {
        return None;
    }
    let narrowed = app.tag_cloud_entries();
    let suggested = ghost_tag(text, &narrowed, partial, excluding).map(|(_, tag)| tag);
    let hidden = suggested.is_some()
        && app
            .tags
            .ghost_room
            .get()
            .is_some_and(|room| !room.fits(&ghost_text(text, &narrowed, partial, excluding)));
    if !hidden && let Some(tag) = suggested {
        return Some((tag, excluding));
    }
    let typed = partial.to_lowercase();
    let held = app
        .library_session
        .filters
        .tags
        .iter()
        .any(|tag| lowercase_starts_with(tag.trim_start_matches(EXCLUDE), &typed));
    narrowed
        .iter()
        .find(|entry| {
            let taken = if excluding { entry.excluded } else { entry.selected };
            !taken && entry.tag.to_lowercase() == typed
        })
        .or_else(|| {
            let open = |entry: &&TagEntry| !held && !hidden && !entry.selected && !entry.excluded;
            narrowed.iter().find(open)
        })
        .map(|entry| (entry.tag.clone(), excluding))
}

pub(super) fn tag_autocomplete_input(app: &mut App) -> Task<Message> {
    if app.tags.editing {
        return iced::widget::operation::focus(tag_input_id());
    }
    if app.menu_capturing() {
        return iced::widget::operation::focus_next();
    }
    Task::none()
}

fn tag_query_input(app: &mut App, text: String) -> Task<Message> {
    if app.tags.search_mode == SearchMode::Tags {
        let commits_token = text.chars().last().is_some_and(char::is_whitespace);
        let appends = text.starts_with(&app.tags.tag_search);
        let finishes = commits_token && appends && text.len() > app.tags.tag_search.len();
        let spaced = typed_space(&app.tags.tag_search, &text);
        app.tags.tag_search = text;
        app.tags.pending_value = None;
        let query = workshop_query(&app.tags.tag_search);
        let vocab = app.tag_vocabulary();
        let parsed = parse_library_search(&query, &vocab);
        let filtering = !parsed.fields.is_empty();
        let mut tags = app.library_session.filters.tags.clone();
        if (appends && commits_token) || (!appends && spaced) {
            tags = parsed.tags;
        } else if !appends {
            tags.retain(|tag| parsed.tags.contains(tag));
        }
        let fields = if finishes { parsed.fields } else { held_fields(app, &parsed.fields) };
        narrow(app, tags, fields);
        app.tags.matching_tags_open = filtering
            || !tag_search_partial(&app.tags.tag_search).is_empty()
            || !app.library_session.filters.tags.is_empty();
        *app.tags.cloud_cache.borrow_mut() = None;
    } else {
        app.tags.semantic.search = text;
        app.tags.pending_value = None;
        search_described(app);
    }
    app.tags.cloud_scroll.snap(0.0);
    app.chrome.bar.cache.clear();
    app.retick();
    Task::none()
}

fn typed_space(old: &str, new: &str) -> bool {
    let shared = |pair: &(char, char)| pair.0 == pair.1;
    let lead: usize =
        old.chars().zip(new.chars()).take_while(shared).map(|(kept, _)| kept.len_utf8()).sum();
    let (old, new) = (&old[lead..], &new[lead..]);
    let trail: usize = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take_while(shared)
        .map(|(kept, _)| kept.len_utf8())
        .sum();
    new[..new.len() - trail].contains(char::is_whitespace)
}

fn held_fields(app: &mut App, typed: &FieldQuery) -> FieldQuery {
    let applied = &app.library_session.filters.fields;
    let shown = typed.hold_values(applied);
    if !typed.settled(applied).same_values(&shown) {
        hold_value(app);
    }
    shown
}

fn search_described(app: &mut App) {
    let search = &app.tags.semantic.search;
    let pasted = workshop_query(search) != *search;
    match described_id(search) {
        Some(id) if !pasted => {
            app.cancel_semantic_request();
            if id.is_valid() {
                hold_value(app);
            }
        }
        _ => app.request_semantic_search(),
    }
}

fn box_text(app: &App) -> &str {
    match app.tags.search_mode {
        SearchMode::Tags => &app.tags.tag_search,
        SearchMode::Describe => &app.tags.semantic.search,
    }
}

fn hold_value(app: &mut App) {
    app.tags.pending_value = Some(PendingValue {
        mode: app.tags.search_mode,
        text: box_text(app).to_string(),
        due: app.runtime_state.clock.now() + QUERY_DEBOUNCE,
    });
}

fn typed_fields(app: &App) -> FieldQuery {
    parse_library_search(&workshop_query(&app.tags.tag_search), &app.tag_vocabulary()).fields
}

pub(super) fn apply_pause(app: &mut App) {
    let Some(pending) = app.tags.pending_value.take() else {
        return;
    };
    if pending.mode != app.tags.search_mode || pending.text != box_text(app) || app.scene.exiting()
    {
        return;
    }
    match pending.mode {
        SearchMode::Tags => {
            let fields = typed_fields(app).settled(&app.library_session.filters.fields);
            apply_values(app, fields);
        }
        SearchMode::Describe => {
            if let Some(id) = described_id(&pending.text) {
                app.rank_workshop(&id);
                app.chrome.bar.cache.clear();
            }
        }
    }
}

fn finish_typed(app: &mut App) -> bool {
    app.tags.pending_value = None;
    let words = app
        .typed_entry()
        .and_then(|(partial, _)| app.tags.tag_search.strip_suffix(partial))
        .filter(|words| words.ends_with(char::is_whitespace));
    let written = words.map(|words| parse_library_search(words, &app.tag_vocabulary()).tags);
    let mut tags = app.library_session.filters.tags.clone();
    for tag in written.into_iter().flatten() {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    let fields = typed_fields(app);
    if tags == app.library_session.filters.tags && fields == app.library_session.filters.fields {
        return false;
    }
    narrow(app, tags, fields);
    refresh_cloud(app);
    true
}

fn apply_values(app: &mut App, fields: FieldQuery) {
    let tags = app.library_session.filters.tags.clone();
    narrow(app, tags, fields);
    refresh_cloud(app);
}

fn refresh_cloud(app: &mut App) {
    *app.tags.cloud_cache.borrow_mut() = None;
    app.tags.cloud_scroll.snap(0.0);
    app.chrome.bar.cache.clear();
}

fn narrow(app: &mut App, tags: Vec<String>, fields: FieldQuery) {
    if tags == app.library_session.filters.tags && fields == app.library_session.filters.fields {
        return;
    }
    app.library_session.filters.tags = tags;
    app.library_session.filters.fields = fields;
    app.scene.mark_typed();
    app.refilter_from_start();
}

pub(super) fn clear_tags(app: &mut App) -> Task<Message> {
    app.library_session.filters.tags.clear();
    app.library_session.filters.fields = crate::domain::library::search::FieldQuery::default();
    app.tags.tag_search.clear();
    app.refilter_from_start();
    app.retick();
    iced::widget::operation::focus(tag_query_id())
}

fn set_search_mode(app: &mut App, mode: SearchMode) -> Task<Message> {
    let mode = if app.config.flag_default_true(skwd_config::keys::semantic::ENABLED) {
        mode
    } else {
        SearchMode::Tags
    };
    if app.tags.search_mode == mode {
        return Task::none();
    }
    app.tags.search_mode = mode;
    app.tags.cloud_scroll.snap(0.0);
    app.tags.matching_tags_open =
        mode == SearchMode::Tags && !app.tags.tag_search.trim().is_empty();
    *app.tags.cloud_cache.borrow_mut() = None;
    if mode == SearchMode::Describe {
        app.request_semantic_search();
    } else {
        app.clear_semantic_search();
        app.tags.tag_search = sync_library_search(
            &app.library_session.filters.tags,
            &app.library_session.filters.fields,
        );
        app.refilter_from_start();
    }
    app.chrome.bar.cache.clear();
    app.retick();
    iced::widget::operation::focus(tag_query_id())
}

fn set_match_mode(app: &mut App, match_any: bool) -> Task<Message> {
    if app.library_session.filters.tags_match_any != match_any {
        app.library_session.filters.tags_match_any = match_any;
        app.refilter_from_start();
        app.retick();
    }
    Task::none()
}

fn set_tag_sort(app: &mut App, sort_az: bool) -> Task<Message> {
    if app.tags.sort_az != sort_az {
        app.tags.sort_az = sort_az;
        app.retick();
    }
    Task::none()
}

fn toggle_matching_tags(app: &mut App) -> Task<Message> {
    app.tags.matching_tags_open = !app.tags.matching_tags_open;
    app.tags.cloud_scroll.snap(0.0);
    app.retick();
    Task::none()
}
