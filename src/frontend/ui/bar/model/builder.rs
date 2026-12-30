use crate::i18n::tr;

use super::super::super::misc::{EYE_CLOSED, text_width};
use super::super::super::rtl;
use super::super::action::BarAction;
use super::super::catalog::{
    ICON_COLOUR_STUDIO, ICON_FAV, ICON_FOLDER, ICON_HIDDEN, ICON_RANDOM, ICON_WIDGETS,
    MENU_MAX_ROWS, SORTS, SWATCH_CELL_SIZE, SWATCH_HUES, TYPES, next_orient, next_resolution,
    orient_label, resolution_label, type_label_key,
};
use super::super::menu::{ALL_FOLDERS, MenuKind};
use super::facets::{FacetPlace, lay_facets, shape_cells, size_cells};
use super::layout::{menu_rows, menu_space, theme_rows, wrap_items};
use super::sentence::{Sentence, lay_sentence, popup_space};
use super::types::{
    BarAudio, BarInput, BarItem, BarModel, BarNotice, BarVisualStyle, dropdown_item,
};

pub fn build_bar(input: BarInput<'_>) -> BarModel {
    let BarInput {
        filters,
        folders: folder_options,
        show,
        theme,
        tasks,
        menu,
        audio,
        downloads,
        random_on,
        menu_up,
        scale,
        max_width,
        facets,
    } = input;
    let folder_menu_open = menu == Some(MenuKind::Folders);
    let bar_h = ROW_HEIGHT * scale;
    let mut items = Vec::new();
    let mut x = 0.0f32;

    type_items(&mut items, &mut x, scale, &filters.kind, &show.types);

    if show.orient && facets.is_some() {
        for (label, active, action) in shape_cells(&filters.orient) {
            push_item(&mut items, &mut x, scale, label, false, active, Some(action));
        }
    } else if show.orient {
        let action = Some(BarAction::Orient(next_orient(&filters.orient).to_string()));
        push_item(
            &mut items,
            &mut x,
            scale,
            orient_label(&filters.orient),
            false,
            !filters.orient.is_empty(),
            action,
        );
    }

    let has_resolution =
        show.resolution_presets.iter().any(|preset| preset.matches_shape(&filters.orient));
    let sized = show.resolution && (has_resolution || !filters.resolution.is_empty());
    if sized && facets.is_some() {
        for (label, active, action) in size_cells(&filters.resolution, show, &filters.orient) {
            push_item(&mut items, &mut x, scale, &label, false, active, Some(action));
        }
    } else if sized {
        let next = next_resolution(&filters.resolution, &show.resolution_presets, &filters.orient);
        push_item(
            &mut items,
            &mut x,
            scale,
            &resolution_label(&filters.resolution, &show.resolution_presets),
            false,
            !filters.resolution.is_empty(),
            Some(BarAction::Resolution(next)),
        );
    }

    let has_folders =
        show.folder && folder_options.iter().any(|folder| !matches!(folder.as_str(), "" | "*"));
    if has_folders {
        folder_item(
            &mut items,
            &mut x,
            scale,
            &filters.folder,
            folder_options,
            menu_up,
            folder_menu_open,
        );
    }

    hidden_item(&mut items, &mut x, scale, show.hidden);
    sort_items(&mut items, &mut x, scale, &filters.sort, &show.sorts);

    if show.favourites {
        let action = Some(BarAction::Favs);
        push_item(&mut items, &mut x, scale, ICON_FAV, true, filters.favourites_only, action);
    }

    if show.random {
        let action = Some(BarAction::Random);
        push_item(&mut items, &mut x, scale, ICON_RANDOM, true, random_on, action);
    }

    if show.colors {
        color_items(&mut items, &mut x, scale, filters.color);
    }

    if show.theme {
        push_item(
            &mut items,
            &mut x,
            scale,
            "\u{f03d8}",
            true,
            theme.is_some(),
            Some(BarAction::ThemePanel),
        );
    }

    if show.tagcloud {
        let active = !filters.tags.is_empty() || !filters.fields.is_empty();
        let action = Some(BarAction::TagCloud);
        push_item(&mut items, &mut x, scale, "\u{f0349}", true, active, action);
    }

    if downloads && show.download {
        push_item(&mut items, &mut x, scale, "\u{f01da}", true, false, Some(BarAction::Download));
    }

    if audio != BarAudio::Hidden {
        audio_items(&mut items, &mut x, scale, audio == BarAudio::Muted);
    }

    if show.playlists {
        push_item(&mut items, &mut x, scale, "\u{f0cb8}", true, false, Some(BarAction::Playlists));
    }

    if show.colour_studio {
        push_item(
            &mut items,
            &mut x,
            scale,
            ICON_COLOUR_STUDIO,
            true,
            false,
            Some(BarAction::ColourStudio),
        );
        if let Some(item) = items.last_mut() {
            item.enabled = show.colour_studio_enabled;
        }
    }

    if show.widgets {
        push_item(&mut items, &mut x, scale, ICON_WIDGETS, true, false, Some(BarAction::Widgets));
    }

    push_item(&mut items, &mut x, scale, "\u{f0493}", true, false, Some(BarAction::Settings));
    push_item(&mut items, &mut x, scale, EYE_CLOSED, true, false, Some(BarAction::Stash));

    order_items(&mut items, &show.order, &show.hidden_buttons, &mut x);
    task_items(&mut items, &mut x, scale, tasks);

    let gap = ROW_GAP * scale;
    let mut layout = facets.map(|facets| {
        let presets = &show.resolution_presets;
        let folders = folder_options;
        let place = FacetPlace { facets, filters, folders, presets, menu, scale, max_width };
        let sequence = items.iter().filter_map(BarItem::edit_id).collect();
        let mut layout = if facets.style == BarVisualStyle::Sentence {
            lay_sentence(&mut items, &place)
        } else {
            lay_facets(&mut items, &place)
        };
        layout.sequence = sequence;
        layout
    });
    let content_w = items.iter().map(|item| item.x + item.w).fold(0.0, f32::max);
    let mut width;
    let mut rows_h = bar_h;
    if let Some(layout) = layout.as_ref() {
        let plate = layout.plate;
        width = content_w.max(plate.width).max(1.0);
        rows_h = items.iter().map(|item| item.y + item.h).fold(plate.height, f32::max);
    } else if max_width > 0.0 && content_w > max_width && items.len() > 1 {
        let (row, widest, _) = wrap_items(&mut items, max_width, bar_h, gap, 0.0);
        rows_h = (row as f32 + 1.0) * bar_h + row as f32 * gap;
        width = widest.min(max_width).max(1.0);
    } else {
        width = content_w.max(1.0);
    }

    let primary_len = items.len();
    let primary_width = width;
    let mut swatch_at = theme_rows(
        &mut items,
        theme,
        scale,
        menu_up,
        max_width,
        bar_h,
        gap,
        &mut rows_h,
        &mut width,
    );
    let primary_offset = (width - primary_width) * 0.5;
    for item in &mut items[..primary_len] {
        item.x += primary_offset;
    }

    let open = layout.as_ref().and_then(|layout| layout.sentence.as_ref()).and_then(Sentence::rows);
    let menu_len = open
        .unwrap_or_else(|| menu_rows(folder_menu_open, has_folders, folder_options.len(), theme));
    let menu_h = match (open, layout.as_ref()) {
        (Some(rows), Some(layout)) => {
            let popup = popup_space(&mut items, &mut swatch_at, rows, scale, menu_up);
            let below = (layout.plate.y + layout.plate.height + popup - rows_h).max(0.0);
            if menu_up { popup } else { below }
        }
        _ => menu_space(&mut items, &mut swatch_at, menu_len, scale, menu_up),
    };
    if let Some(layout) = layout.as_mut() {
        layout.translate(primary_offset, if menu_up { menu_h } else { 0.0 });
        layout.cells.resize(items.len(), None);
    }
    let height = rows_h + menu_h;
    let mut model = BarModel {
        items,
        width,
        height: height.max(1.0),
        menu_up,
        menu_visible_rows: menu_len.min(MENU_MAX_ROWS),
        menu_slot: None,
        swatch_at,
        rtl: false,
        ring: None,
        facets: layout,
    };
    mirror_model(&mut model, rtl(), width, scale);
    model
}

pub(in crate::frontend::ui::bar) const ROW_HEIGHT: f32 = 24.0;
pub(in crate::frontend::ui::bar) const ROW_GAP: f32 = 6.0;

pub(in crate::frontend::ui::bar) fn mirror_model(
    model: &mut BarModel,
    rtl: bool,
    extent: f32,
    scale: f32,
) {
    model.rtl = rtl;
    if !rtl {
        return;
    }
    for item in &mut model.items {
        item.x = extent - item.x - item.w;
        item.skew = -item.skew;
    }
    if let Some(layout) = model.facets.as_mut() {
        layout.mirror(extent);
    }
    if let Some((swatch_x, _)) = model.swatch_at.as_mut() {
        *swatch_x = extent - *swatch_x - SWATCH_CELLS as f32 * SWATCH_CELL_SIZE * scale;
    }
}

pub(in crate::frontend::ui::bar) const SWATCH_CELLS: usize = 6;

pub fn verticalize_bar(model: &mut BarModel, max_height: f32, scale: f32) {
    let gap = 3.0 * scale;
    let item_h = 24.0 * scale;
    for item in &mut model.items {
        item.skew = item.skew.abs();
    }
    let rail_w =
        model.items.iter().map(|item| (item.w - item.skew).max(1.0)).fold(84.0 * scale, f32::max);
    let max_height = max_height.max(item_h);
    let mut x = 0.0;
    let mut y = 0.0;
    let mut columns = 1usize;
    for item in &mut model.items {
        if y > 0.0 && y + item_h > max_height {
            columns += 1;
            x += rail_w + gap;
            y = 0.0;
        }
        item.x = x;
        item.y = y;
        item.w = rail_w + item.skew;
        item.h = item_h;
        y += item_h + gap;
    }
    if let Some((swatch_x, swatch_y)) = model.swatch_at.as_mut() {
        if y > 0.0 && y + item_h > max_height {
            columns += 1;
            x += rail_w + gap;
            y = 0.0;
        }
        *swatch_x = x + (rail_w - 84.0 * scale) * 0.5;
        *swatch_y = y + (item_h - SWATCH_CELL_SIZE * scale) * 0.5;
        y += item_h;
    }
    let slant = model.items.iter().map(|item| item.skew).fold(0.0, f32::max);
    model.width = columns as f32 * rail_w + columns.saturating_sub(1) as f32 * gap + slant;
    model.height = if columns == 1 { y.max(item_h) } else { max_height };
    mirror_model(model, model.rtl, model.width, scale);
}

const RECOLOUR_TASK: &str = "recolour";
const TASK_FAILED: &str = "status-task-failed";

fn task_items(
    items: &mut Vec<BarItem>,
    x: &mut f32,
    scale: f32,
    tasks: &[&crate::contracts::daemon::TaskStatus],
) {
    for task in tasks {
        let name = match task.id.as_str() {
            "semantic-tags" | "analysis" => tr("filter-bar-task-tags"),
            "semantic-index" => tr("filter-bar-task-index"),
            "scan" => tr("filter-bar-task-scan"),
            RECOLOUR_TASK => tr("settings-library-recolour"),
            crate::contracts::settings::scene_clip::TASK => tr("settings-library-live-previews"),
            crate::contracts::settings::drawing::TASK => tr("filter-bar-task-drawing"),
            id if id.starts_with("download:") => tr("filter-bar-task-download"),
            _ => task.label.as_str(),
        };
        let progress_label =
            if task.total > 0 && task.state == crate::contracts::daemon::TaskState::Completed {
                format!(" · {}", task.total)
            } else if task.total > 0 {
                format!(" · {}/{}", task.progress.min(task.total), task.total)
            } else {
                String::new()
            };
        let state = match &task.state {
            crate::contracts::daemon::TaskState::Running => tr("filter-bar-state-running"),
            crate::contracts::daemon::TaskState::Paused => tr("filter-bar-state-paused"),
            crate::contracts::daemon::TaskState::Completed => tr("filter-bar-state-done"),
            crate::contracts::daemon::TaskState::Failed => tr("filter-bar-state-failed"),
            crate::contracts::daemon::TaskState::Cancelled => tr("filter-bar-state-stopped"),
            crate::contracts::daemon::TaskState::Other(state) => state.as_str(),
        };
        let failed = task
            .counts
            .filter(|_| task.state == crate::contracts::daemon::TaskState::Failed)
            .map(|counts| crate::i18n::tr_args!(TASK_FAILED, count => counts.failed));
        let state = failed.as_deref().unwrap_or(state);
        let label = format!("{name} · {state}{progress_label}");
        let text_size = 9.5 * scale;
        let skew = 10.0 * scale;
        let width = text_width(&label, text_size, false) + 34.0 * scale + skew;
        *x += 4.0 * scale;
        items.push(BarItem {
            enabled: true,
            x: *x,
            y: 0.0,
            w: width,
            h: 24.0 * scale,
            skew,
            label,
            nerd: false,
            text_size,
            swatch: None,
            notice: Some(BarNotice {
                state: task.state.clone(),
                progress: (task.total > 0 && task.state.is_active())
                    .then(|| task.progress.min(task.total) as f32 / task.total as f32),
            }),
            active: false,
            action: None,
            z: 20,
        });
        *x += width - skew;

        let mut control = |label, action| {
            push_item(
                items,
                x,
                scale,
                label,
                false,
                false,
                Some(BarAction::TaskControl { id: task.id.clone(), action }),
            );
        };
        if task.capabilities.pause && task.state == crate::contracts::daemon::TaskState::Running {
            control(tr("filter-bar-pause"), crate::contracts::daemon::TaskControl::Pause);
        }
        if task.capabilities.resume && task.state == crate::contracts::daemon::TaskState::Paused {
            control(tr("filter-bar-resume"), crate::contracts::daemon::TaskControl::Resume);
        }
        if task.capabilities.stop {
            control(tr("filter-bar-stop"), crate::contracts::daemon::TaskControl::Stop);
        }
    }
}

fn push_item(
    items: &mut Vec<BarItem>,
    x: &mut f32,
    scale: f32,
    label: &str,
    nerd: bool,
    active: bool,
    action: Option<BarAction>,
) {
    let size = if nerd { 14.0 * scale } else { 10.0 * scale };
    let skew = 10.0 * scale;
    let w = text_width(label, size, nerd) + 24.0 * scale + skew;
    items.push(BarItem {
        enabled: true,
        x: *x,
        y: 0.0,
        w,
        h: 24.0 * scale,
        skew,
        label: label.to_string(),
        nerd,
        text_size: size,
        swatch: None,
        notice: None,
        active,
        action,
        z: if active { 10 } else { 1 },
    });
    *x += w - skew;
}

fn type_items(
    items: &mut Vec<BarItem>,
    x: &mut f32,
    scale: f32,
    kind: &str,
    show: &[&'static str],
) {
    for key in TYPES {
        if !show.contains(&key) {
            continue;
        }
        let active = kind == key;
        let next = if active { String::new() } else { key.to_string() };
        let action = Some(BarAction::SetType { key, next });
        push_item(items, x, scale, tr(type_label_key(key)), false, active, action);
    }
}

fn hidden_item(items: &mut Vec<BarItem>, x: &mut f32, scale: f32, revealed: Option<bool>) {
    if let Some(revealed) = revealed {
        let action = Some(BarAction::ShowHidden);
        push_item(items, x, scale, ICON_HIDDEN, true, revealed, action);
    }
}

fn sort_items(
    items: &mut Vec<BarItem>,
    x: &mut f32,
    scale: f32,
    sort: &str,
    show: &[&'static str],
) {
    for (mode, icon) in SORTS {
        if !show.contains(&mode) {
            continue;
        }
        let action = Some(BarAction::Sort(mode.to_string()));
        push_item(items, x, scale, icon, true, sort == mode, action);
    }
}

fn folder_item(
    items: &mut Vec<BarItem>,
    x: &mut f32,
    scale: f32,
    folder: &str,
    folder_options: &[String],
    menu_up: bool,
    open: bool,
) {
    dropdown_item(
        items,
        x,
        scale,
        ICON_FOLDER,
        &folder_caption(folder, folder_options),
        menu_up,
        folder != "*" || open,
        BarAction::FolderToggle,
    );
}

pub fn folder_caption(folder: &str, folder_options: &[String]) -> String {
    let caption = if folder == crate::domain::library::filter::ALL_WALLPAPERS {
        tr(ALL_FOLDERS).to_string()
    } else {
        super::super::menu::folder_short_label(folder, folder_options)
    };
    crate::i18n::capitals(&caption)
}

fn color_items(items: &mut Vec<BarItem>, x: &mut f32, scale: f32, color: i64) {
    *x += 6.0 * scale;
    let w = 28.0 * scale;
    let skew = 10.0 * scale;
    for (idx, value) in SWATCH_HUES.into_iter().enumerate() {
        let selected = color == value;
        items.push(BarItem {
            enabled: true,
            x: *x,
            y: 0.0,
            w,
            h: 24.0 * scale,
            skew,
            label: String::new(),
            nerd: false,
            text_size: 0.0,
            swatch: Some(idx),
            notice: None,
            active: selected,
            action: Some(BarAction::Color(if selected { -1 } else { value })),
            z: if selected { 10 } else { 1 },
        });
        *x += w - skew;
    }
    *x += 6.0 * scale;
}

fn audio_items(items: &mut Vec<BarItem>, x: &mut f32, scale: f32, muted: bool) {
    let icon = if muted { "\u{f075f}" } else { "\u{f057e}" };
    push_item(items, x, scale, icon, true, !muted, Some(BarAction::Audio));
    push_item(items, x, scale, "\u{f062e}", true, false, Some(BarAction::AudioPanel));
}

fn order_items(items: &mut Vec<BarItem>, order: &[String], hidden: &[String], x: &mut f32) {
    let before = items.len();
    items.retain(|item| !item.hideable() || !item.edit_id().is_some_and(|id| hidden.contains(&id)));
    if order.is_empty() && items.len() == before {
        return;
    }
    items.sort_by_key(|item| {
        item.edit_id()
            .and_then(|id| order.iter().position(|entry| entry == &id))
            .unwrap_or(usize::MAX)
    });
    *x = 0.0;
    for item in items {
        item.x = *x;
        *x += item.w - item.skew;
    }
}
