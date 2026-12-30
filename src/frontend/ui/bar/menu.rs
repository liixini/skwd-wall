use iced::{Point, Rectangle, Size};

use super::super::misc::text_width;
use super::super::tip::TipFace;
use super::action::{BACKEND_MENU, BarAction, FOLDER_MENU};
use super::canvas::{FilterBar, HIDDEN_FADE};
use super::catalog::{MENU_CHROME_H, MENU_ROW_H};
use super::facets::facet_tip;
use super::model::{
    BarItem, BarModel, BarVisualStyle, Clause, MOTION, Popup, SENTENCE, cell_width, popup,
};
use super::view::item_visual_bounds;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    Folders,
    Backends,
    Clause(Clause),
}

pub struct BarControl {
    pub name: String,
    pub function: &'static str,
    pub bounds: Rectangle,
    pub enabled: bool,
}

const MENU_TOP_INSET: f32 = 4.0;

pub(super) const FOLDER_DEPTH_STEP: f32 = 16.0;
const FOLDER_LABEL_SIZE: f32 = 10.0;
const FOLDER_LABEL_PADDING: f32 = 65.0;
const FOLDER_DEPTH_CAP: usize = 6;
pub(super) const ALL_FOLDERS: &str = "filter-sentence-list-folder-all";

pub(super) fn folder_depth(folder: &str, roots: &[String]) -> usize {
    let Some(root) = roots
        .iter()
        .filter(|root| std::path::Path::new(folder).starts_with(root))
        .max_by_key(|root| root.len())
    else {
        return folder.matches('/').count();
    };
    folder.strip_prefix(root).unwrap_or("").trim_start_matches('/').matches('/').count()
        + usize::from(folder != root)
}

pub(crate) fn folder_leaf(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or(folder)
}

pub(super) fn folder_label(folder: &str, roots: &[String]) -> String {
    if roots.iter().any(|root| root == folder) {
        return folder_short_label(folder, roots);
    }
    folder_leaf(folder).to_string()
}

pub(crate) fn folder_short_label(folder: &str, options: &[String]) -> String {
    let mut parts = folder.split('/').filter(|part| !part.is_empty()).rev();
    let mut label = parts.next().unwrap_or(folder).to_string();
    for part in parts {
        if options.iter().filter(|option| std::path::Path::new(option).ends_with(&label)).count()
            <= 1
        {
            break;
        }
        label = format!("{part}/{label}");
    }
    label
}

pub(in crate::frontend::ui) fn item_contains(item: &BarItem, x: f32, y: f32) -> bool {
    if y < item.y || y > item.y + item.h {
        return false;
    }
    let fraction = (y - item.y) / item.h;
    let lean = if item.skew >= 0.0 { 1.0 - fraction } else { fraction };
    let left = item.x + item.skew.abs() * lean;
    let right = item.x + item.w - item.skew.abs() * (1.0 - lean);
    x >= left && x <= right
}

impl FilterBar<'_> {
    fn folder_anchor(&self) -> Option<&BarItem> {
        self.model.items.iter().find(|item| {
            matches!(item.action, Some(BarAction::FolderToggle | BarAction::Clause(Clause::Folder)))
        })
    }

    pub(super) fn active_menu(&self) -> Option<MenuKind> {
        if self.menu_open {
            Some(MenuKind::Folders)
        } else if self.backend_menu_open {
            Some(MenuKind::Backends)
        } else {
            let open = self.model.sentence()?.open?;
            (open != Clause::Folder).then_some(MenuKind::Clause(open))
        }
    }

    pub(super) fn menu_len(&self) -> usize {
        match self.active_menu() {
            Some(MenuKind::Folders) => self.folder_options.len(),
            Some(MenuKind::Backends) => self.backend_options.len(),
            Some(MenuKind::Clause(clause)) => {
                self.model.sentence().map_or(0, |sentence| sentence.entries(clause))
            }
            None => 0,
        }
    }

    pub fn menu_anchor(&self) -> Option<&BarItem> {
        match self.active_menu()? {
            MenuKind::Folders => self.folder_anchor(),
            MenuKind::Backends => self
                .model
                .items
                .iter()
                .find(|item| matches!(item.action, Some(BarAction::ThemeBackendToggle))),
            MenuKind::Clause(clause) => self.model.items.iter().find(
                |item| matches!(item.action, Some(BarAction::Clause(word)) if word == clause),
            ),
        }
    }

    pub(super) fn menu_row_h(&self) -> f32 {
        match self.popup() {
            Some(_) => SENTENCE.list.row * self.scale,
            None => MENU_ROW_H * self.scale,
        }
    }

    pub(super) fn menu_rows(&self) -> usize {
        let columns = self.popup().map_or(1, |popup| popup.columns);
        self.menu_len().div_ceil(columns)
    }

    pub fn menu_max_scroll(&self) -> f32 {
        let rows = self.menu_rows();
        let visible = rows.min(self.model.menu_visible_rows);
        (rows.saturating_sub(visible)) as f32 * self.menu_row_h()
    }

    pub(super) fn open_clause(&self) -> Option<Clause> {
        match self.active_menu()? {
            MenuKind::Folders => Some(Clause::Folder),
            MenuKind::Clause(clause) => Some(clause),
            MenuKind::Backends => None,
        }
    }

    pub fn popup(&self) -> Option<Popup> {
        let clause = self.open_clause()?;
        let sentence = self.model.sentence()?;
        let cell = match sentence.list(clause) {
            Some(list) => list.cell,
            None => self.folder_cell(&sentence.folders),
        };
        popup(&self.model, clause, cell, self.scale)
    }

    fn folder_cell(&self, counts: &[usize]) -> f32 {
        let list = &SENTENCE.list;
        let scale = self.scale;
        self.folder_options
            .iter()
            .zip(counts)
            .map(|(folder, &count)| {
                let lead = list.bare_at + self.folder_indent(folder);
                cell_width(lead * scale, &self.folder_row_label(folder), Some(count), scale)
            })
            .fold(list.cell * scale, f32::max)
    }

    pub(super) fn folder_indent(&self, folder: &str) -> f32 {
        if folder == crate::domain::library::filter::ALL_WALLPAPERS {
            return 0.0;
        }
        folder_depth(folder, self.folder_roots).min(FOLDER_DEPTH_CAP) as f32 * FOLDER_DEPTH_STEP
    }

    pub(super) fn folder_row_label(&self, folder: &str) -> String {
        if folder == crate::domain::library::filter::ALL_WALLPAPERS {
            crate::i18n::tr(ALL_FOLDERS).to_owned()
        } else {
            folder_label(folder, self.folder_roots)
        }
    }

    pub(super) fn menu_cell(&self, popup: &Popup, index: usize) -> Option<Rectangle> {
        let cell = popup.cell_box(index, self.menu_scroll, self.model.rtl);
        popup.shows(cell).then_some(cell)
    }

    pub(super) fn menu_enabled(&self, index: usize) -> bool {
        let Some(sentence) = self.model.sentence() else {
            return true;
        };
        match self.active_menu() {
            Some(MenuKind::Clause(clause)) => sentence
                .list(clause)
                .and_then(|list| list.choices.get(index))
                .is_some_and(super::model::Choice::enabled),
            Some(MenuKind::Folders) => {
                let selected = self.folder_options.get(index).map(String::as_str);
                selected == Some(self.selected_folder) || sentence.folders.get(index) != Some(&0)
            }
            _ => true,
        }
    }

    pub fn menu_size(&self) -> Option<Size> {
        let kind = self.active_menu()?;
        let row_height = self.menu_row_h();
        let visible = self.menu_len().min(self.model.menu_visible_rows) as f32;
        let height = MENU_CHROME_H + visible * row_height;
        let width = match kind {
            MenuKind::Folders => self
                .folder_options
                .iter()
                .map(|folder| {
                    let indent = folder_depth(folder, self.folder_roots).min(6) as f32;
                    let label = self.folder_row_label(folder);
                    text_width(&label, FOLDER_LABEL_SIZE * self.scale, false)
                        + (FOLDER_LABEL_PADDING + indent * FOLDER_DEPTH_STEP) * self.scale
                })
                .fold(170.0 * self.scale, f32::max),
            MenuKind::Backends => 150.0 * self.scale,
            MenuKind::Clause(_) => return None,
        };
        Some(Size::new(width, height))
    }

    pub(super) fn menu_rect(&self) -> Option<Rectangle> {
        if let Some(popup) = self.popup() {
            return Some(popup.rect);
        }
        let Size { width, height } = self.menu_size()?;
        if let Some(slot) = self.model.menu_slot {
            return Some(slot);
        }
        let anchor = self.menu_anchor()?;
        let width = width.min(self.model.width.max(120.0));
        if let Some(ring) = self.model.ring.as_ref() {
            let size = Size::new(width, height);
            let screen = Size::new(self.model.width, self.model.height);
            let bounds =
                Rectangle::new(Point::new(anchor.x, anchor.y), Size::new(anchor.w, anchor.h));
            return Some(Rectangle::new(ring.menu_origin(bounds, size, screen), size));
        }
        let x = if self.model.rtl { anchor.x + anchor.w - width } else { anchor.x };
        Some(Rectangle {
            x: x.min(self.model.width - width).max(0.0),
            y: if self.model.menu_up { 0.0 } else { self.model.height - height },
            width,
            height,
        })
    }

    pub(super) fn menu_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if let Some(popup) = self.popup() {
            let point = Point::new(x, y);
            return (0..self.menu_len()).find(|&index| {
                self.menu_cell(&popup, index).is_some_and(|cell| cell.contains(point))
            });
        }
        let rectangle = self.menu_rect()?;
        if x < rectangle.x
            || x > rectangle.x + rectangle.width
            || y < rectangle.y + MENU_TOP_INSET
            || y > rectangle.y + rectangle.height
        {
            return None;
        }
        let index =
            ((y - rectangle.y - MENU_TOP_INSET + self.menu_scroll) / self.menu_row_h()) as usize;
        (index < self.menu_len()).then_some(index)
    }

    pub fn controls(&self) -> Vec<BarControl> {
        if self.fade <= HIDDEN_FADE {
            return Vec::new();
        }
        let Some(kind) = self.active_menu() else {
            return self.item_controls();
        };
        if let Some(popup) = self.popup() {
            return self.popup_controls(kind, &popup);
        }
        let Some(menu) = self.menu_rect() else {
            return Vec::new();
        };
        let function = match kind {
            MenuKind::Folders => FOLDER_MENU,
            MenuKind::Backends => BACKEND_MENU,
            MenuKind::Clause(_) => return Vec::new(),
        };
        let row_h = self.menu_row_h();
        (0..self.menu_len())
            .filter_map(|idx| {
                let y = menu.y + MENU_TOP_INSET + idx as f32 * row_h - self.menu_scroll;
                (y >= menu.y + MENU_TOP_INSET && y + row_h <= menu.y + menu.height).then(|| {
                    BarControl {
                        name: format!("{function}.{idx}"),
                        function,
                        bounds: Rectangle { x: menu.x, y, width: menu.width, height: row_h },
                        enabled: true,
                    }
                })
            })
            .collect()
    }

    fn popup_controls(&self, kind: MenuKind, popup: &Popup) -> Vec<BarControl> {
        let choices = match kind {
            MenuKind::Clause(clause) => {
                self.model.sentence().and_then(|sentence| sentence.list(clause))
            }
            _ => None,
        };
        (0..self.menu_len())
            .filter_map(|index| {
                let bounds = self.menu_cell(popup, index)?;
                let (name, function) = match (kind, choices) {
                    (MenuKind::Clause(clause), Some(list)) => {
                        let function = list.choices.get(index)?.action.function();
                        (format!("{}.{index}", clause.key()), function)
                    }
                    _ => (format!("{FOLDER_MENU}.{index}"), FOLDER_MENU),
                };
                Some(BarControl { name, function, bounds, enabled: self.menu_enabled(index) })
            })
            .collect()
    }

    fn item_controls(&self) -> Vec<BarControl> {
        let cells = self.model.facets.as_ref().map(|layout| layout.cells.as_slice());
        self.model
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let function = item.action.as_ref()?.function();
                let name = item.control_name()?;
                let option = cells.and_then(|cells| cells[index].as_ref()?.option.as_deref());
                Some(BarControl {
                    name: match option {
                        Some(option) => format!("{name}:{option}"),
                        None => name,
                    },
                    function,
                    bounds: visual_rect(item, self.visual_style),
                    enabled: item.enabled,
                })
            })
            .collect()
    }

    pub fn tip(&self) -> Option<(Rectangle, String, Option<TipFace>)> {
        if self.fade <= HIDDEN_FADE || self.dial.is_some() || self.active_menu().is_some() {
            return None;
        }
        let index = self.hover?;
        let item = self.model.items.get(index)?;
        let anchor = visual_rect(item, self.visual_style);
        let Some(layout) = self.model.facets.as_ref() else {
            return Some((anchor, item.tip()?, None));
        };
        let (label, face) = facet_tip(item, layout.cells[index].as_ref(), layout, self.pal)?;
        Some((anchor, label, Some(face)))
    }

    pub(super) fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.hit_any(x, y).filter(|&index| self.model.items[index].enabled)
    }

    pub(super) fn hit_any(&self, x: f32, y: f32) -> Option<usize> {
        let style = self.visual_style;
        let Some(ring) = self.model.ring.as_ref() else {
            return hit_item(&self.model, |_, item| visual_item_contains(item, style, x, y));
        };
        let rings = self.dial.as_ref().map(|face| face.pose(ring).rings);
        let inked = |band: usize| rings.as_ref().is_none_or(|rings| MOTION.ink(rings[band]) > 0.0);
        let block = (0..ring.bands.len()).any(inked);
        let point = Point::new(x, y);
        hit_item(&self.model, |index, item| match ring.cells[index] {
            Some(sector) => inked(sector.band) && ring.contains(sector, point),
            None => block && visual_item_contains(item, style, x, y),
        })
    }

    pub(super) fn over_menu(&self, position: Point) -> bool {
        let Some(rectangle) = self.menu_rect() else {
            return false;
        };
        position.x >= rectangle.x
            && position.x <= rectangle.x + rectangle.width
            && position.y >= rectangle.y
            && position.y <= rectangle.y + rectangle.height
    }
}

fn hit_item(model: &BarModel, inside: impl Fn(usize, &BarItem) -> bool) -> Option<usize> {
    let mut best: Option<(i32, usize)> = None;
    for (index, item) in model.items.iter().enumerate() {
        if item.action.is_some()
            && inside(index, item)
            && best.is_none_or(|(max_depth, _)| item.z >= max_depth)
        {
            best = Some((item.z, index));
        }
    }
    best.map(|(_, index)| index)
}

fn visual_rect(item: &BarItem, style: BarVisualStyle) -> Rectangle {
    let (x, width) = item_visual_bounds(item, style);
    Rectangle { x, y: item.y, width, height: item.h }
}

fn visual_item_contains(item: &BarItem, style: BarVisualStyle, x: f32, y: f32) -> bool {
    if style == BarVisualStyle::Slices {
        item_contains(item, x, y)
    } else {
        let (visual_x, visual_w) = item_visual_bounds(item, style);
        y >= item.y && y <= item.y + item.h && x >= visual_x && x <= visual_x + visual_w
    }
}
