use std::cmp::Ordering;

use crate::domain::library::catalog::{Catalog, Wallpaper, WallpaperKind};
use crate::domain::library::search::FieldQuery;

const RESOLUTION_SEPARATORS: [char; 3] = ['x', 'X', '×'];

pub const ALL_WALLPAPERS: &str = "*";
pub const DEFAULT_SORT: &str = "color";
pub const ANY_COLOUR: i64 = -1;

#[derive(Debug, Clone, PartialEq)]
pub struct Filters {
    pub color: i64,
    pub kind: String,
    pub folder: String,
    pub reveal: bool,
    pub tags: Vec<String>,
    pub fields: FieldQuery,
    pub tags_match_any: bool,
    pub favourites_only: bool,
    pub sort: String,
    pub orient: String,
    pub resolution: String,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            color: ANY_COLOUR,
            kind: String::new(),
            folder: String::from(ALL_WALLPAPERS),
            reveal: false,
            tags: Vec::new(),
            fields: FieldQuery::default(),
            tags_match_any: false,
            favourites_only: false,
            sort: String::from(DEFAULT_SORT),
            orient: String::new(),
            resolution: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolutionPreset {
    pub label: String,
    pub orientation: String,
    pub from_width: i64,
    pub from_height: i64,
    pub to_width: Option<i64>,
    pub to_height: Option<i64>,
}

impl ResolutionPreset {
    pub fn key(&self) -> String {
        let orientation =
            resolution_orientation(&self.orientation, self.from_width, self.from_height);
        let (from_width, from_height) =
            oriented_resolution(orientation, self.from_width, self.from_height);
        let from = format!("{from_width}x{from_height}");
        match (self.to_width, self.to_height) {
            (Some(width), Some(height)) => {
                let (width, height) = oriented_resolution(orientation, width, height);
                format!("{}:{from}..{width}x{height}", orientation.key())
            }
            _ => format!("{}:{from}..", orientation.key()),
        }
    }

    pub fn matches_shape(&self, shape: &str) -> bool {
        match shape {
            "landscape" => self.orientation == "wide",
            "portrait" => self.orientation == "tall",
            _ => true,
        }
    }
}

pub fn filter_sort(catalog: &Catalog, filters: &Filters) -> Vec<u32> {
    let size = SizeBand::parse(&filters.resolution);
    let mut out: Vec<u32> = Vec::with_capacity(catalog.items.len());
    for (idx, item) in catalog.items.iter().enumerate() {
        if base_ok(catalog, filters, item)
            && folder_ok(&filters.folder, item)
            && kind_ok(&filters.kind, item)
            && color_ok(filters.color, item)
            && orient_ok(&filters.orient, item)
            && size.admits(item)
        {
            out.push(idx as u32);
        }
    }
    sort_indices(catalog, filters, &mut out);
    out
}

pub(super) fn base_ok(catalog: &Catalog, filters: &Filters, item: &Wallpaper) -> bool {
    catalog.is_shown(item, filters.reveal) && narrow_ok(catalog, filters, item)
}

pub(super) fn narrow_ok(catalog: &Catalog, filters: &Filters, item: &Wallpaper) -> bool {
    (!filters.favourites_only || catalog.is_favourite(item))
        && tags_ok(catalog, filters, item)
        && filters.fields.matches(item)
}

pub(super) fn kind_ok(kind: &str, item: &Wallpaper) -> bool {
    kind.is_empty() || item.effective_kind().as_str() == kind
}

type SizeRange = (ResolutionOrientation, (i64, i64), Option<(i64, i64)>);

#[derive(Clone, Copy)]
pub(super) enum SizeBand {
    Any,
    Never,
    Range(SizeRange),
}

impl SizeBand {
    pub(super) fn parse(value: &str) -> Self {
        match parse_resolution_range(value) {
            Some(range) => Self::Range(range),
            None if value.is_empty() => Self::Any,
            None => Self::Never,
        }
    }

    pub(super) fn admits(self, item: &Wallpaper) -> bool {
        let Self::Range((orientation, (from_width, from_height), to)) = self else {
            return matches!(self, Self::Any);
        };
        if !orientation.matches(item.width, item.height) {
            return false;
        }
        let (width, height) = oriented_resolution(orientation, item.width, item.height);
        let (from_width, from_height) = oriented_resolution(orientation, from_width, from_height);
        let above_minimum = width >= from_width && height >= from_height;
        match to.map(|(width, height)| oriented_resolution(orientation, width, height)) {
            Some((to_width, to_height)) => {
                above_minimum && width <= to_width && height <= to_height
            }
            None => above_minimum,
        }
    }
}

pub fn resolution_parts(value: &str) -> (&str, &str) {
    value.split_once(RESOLUTION_SEPARATORS).unwrap_or_default()
}

pub fn parse_resolution(value: &str) -> Option<(i64, i64)> {
    let (width, height) = resolution_parts(value);
    let width = width.trim().parse::<i64>().ok()?;
    let height = height.trim().parse::<i64>().ok()?;
    (width > 0 && height > 0).then_some((width, height))
}

pub fn resolution_bounds_valid(from: &str, to: &str) -> bool {
    parse_resolution_range(&format!("{from}..{to}")).is_some()
}

fn parse_resolution_range(value: &str) -> Option<SizeRange> {
    let (configured_orientation, value) = match value.split_once(':') {
        Some(("wide", range)) => (Some(ResolutionOrientation::Wide), range),
        Some(("tall", range)) => (Some(ResolutionOrientation::Tall), range),
        Some(_) => return None,
        None => (None, value),
    };
    let Some((from, to)) = value.split_once("..") else {
        let exact = parse_resolution(value)?;
        let orientation =
            configured_orientation.unwrap_or_else(|| resolution_orientation("", exact.0, exact.1));
        return Some((orientation, exact, Some(exact)));
    };
    let from = parse_resolution(from)?;
    let orientation =
        configured_orientation.unwrap_or_else(|| resolution_orientation("", from.0, from.1));
    let to = if to.trim().is_empty() { None } else { Some(parse_resolution(to)?) };
    let valid = to.is_none_or(|to| {
        let from = oriented_resolution(orientation, from.0, from.1);
        let to = oriented_resolution(orientation, to.0, to.1);
        from.0 <= to.0 && from.1 <= to.1
    });
    valid.then_some((orientation, from, to))
}

#[derive(Clone, Copy)]
pub(super) enum ResolutionOrientation {
    Wide,
    Tall,
}

impl ResolutionOrientation {
    const fn key(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::Tall => "tall",
        }
    }

    const fn matches(self, width: i64, height: i64) -> bool {
        match self {
            Self::Wide => width >= height,
            Self::Tall => height > width,
        }
    }
}

fn resolution_orientation(configured: &str, width: i64, height: i64) -> ResolutionOrientation {
    match configured {
        "tall" => ResolutionOrientation::Tall,
        "wide" => ResolutionOrientation::Wide,
        _ if height > width => ResolutionOrientation::Tall,
        _ => ResolutionOrientation::Wide,
    }
}

fn oriented_resolution(orientation: ResolutionOrientation, width: i64, height: i64) -> (i64, i64) {
    match orientation {
        ResolutionOrientation::Wide => (width.max(height), width.min(height)),
        ResolutionOrientation::Tall => (width.min(height), width.max(height)),
    }
}

pub(super) fn orient_ok(orient: &str, item: &Wallpaper) -> bool {
    match orient {
        "landscape" => item.width > 0 && item.width >= item.height,
        "portrait" => item.height > 0 && item.height > item.width,
        _ => true,
    }
}

pub(super) fn folder_ok(folder: &str, item: &Wallpaper) -> bool {
    if folder.is_empty() || folder == ALL_WALLPAPERS {
        return true;
    }
    let fp = item.folder_path();
    if std::path::Path::new(folder).is_absolute()
        && item.kind != WallpaperKind::We
        && std::path::Path::new(&item.path).starts_with(folder)
    {
        return true;
    }
    fp == folder || fp.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

pub(super) fn color_ok(color: i64, item: &Wallpaper) -> bool {
    color == ANY_COLOUR || item.hue == color
}

fn tags_ok(catalog: &Catalog, filters: &Filters, item: &Wallpaper) -> bool {
    if filters.tags.is_empty() {
        return true;
    }
    let item_tags = catalog.tags.get(&item.key).map_or(&[][..], Vec::as_slice);
    let mut has_positive = false;
    let mut any_matched = false;
    let mut all_matched = true;
    for raw in &filters.tags {
        let Some(excluded) = raw.strip_prefix('-') else {
            has_positive = true;
            if item_tags.iter().any(|tag| tag == raw) {
                any_matched = true;
            } else {
                all_matched = false;
            }
            continue;
        };
        if !excluded.is_empty() && item_tags.iter().any(|tag| tag == excluded) {
            return false;
        }
    }
    if !has_positive {
        return true;
    }
    if item_tags.is_empty() {
        return false;
    }
    if filters.tags_match_any { any_matched } else { all_matched }
}

fn sort_indices(catalog: &Catalog, filters: &Filters, indices: &mut [u32]) {
    let items = &catalog.items;
    match filters.sort.as_str() {
        "date" => sort_with(items, indices, cmp_date),
        "recent" => sort_with(items, indices, cmp_recent),
        "pop" => sort_with(items, indices, cmp_pop),
        "richness" => sort_with(items, indices, cmp_richness),
        "minimalist" => sort_with(items, indices, cmp_minimalist),
        "res" => sort_with(items, indices, cmp_res),
        _ => sort_with(items, indices, cmp_color),
    }
}

fn sort_with(
    items: &[Wallpaper],
    indices: &mut [u32],
    compare: impl Fn(&Wallpaper, &Wallpaper) -> Ordering,
) {
    indices.sort_by(|&lhs, &rhs| compare(&items[lhs as usize], &items[rhs as usize]));
}

fn cmp_for(sort: &str) -> fn(&Wallpaper, &Wallpaper) -> Ordering {
    match sort {
        "date" => cmp_date,
        "recent" => cmp_recent,
        "pop" => cmp_pop,
        "richness" => cmp_richness,
        "minimalist" => cmp_minimalist,
        "res" => cmp_res,
        _ => cmp_color,
    }
}

fn cmp_date(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    ib.mtime.cmp(&ia.mtime)
}

fn cmp_recent(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    ib.last_applied.cmp(&ia.last_applied).then(ib.mtime.cmp(&ia.mtime))
}

fn cmp_pop(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    let pa = ia.sat as f64 - ia.richness as f64 / 15.0;
    let pb = ib.sat as f64 - ib.richness as f64 / 15.0;
    pb.partial_cmp(&pa).unwrap_or(Ordering::Equal)
}

fn cmp_richness(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    ib.richness.cmp(&ia.richness).then(ib.sat.cmp(&ia.sat))
}

fn cmp_minimalist(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    ia.richness.cmp(&ib.richness).then(ib.sat.cmp(&ia.sat))
}

fn cmp_res(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    let area_a = ia.width * ia.height;
    let area_b = ib.width * ib.height;
    area_b.cmp(&area_a).then(ib.width.cmp(&ia.width)).then(ib.mtime.cmp(&ia.mtime))
}

fn cmp_color(ia: &Wallpaper, ib: &Wallpaper) -> Ordering {
    let ha = if ia.hue == 99 { 100 } else { ia.hue };
    let hb = if ib.hue == 99 { 100 } else { ib.hue };
    ha.cmp(&hb).then(ib.sat.cmp(&ia.sat))
}

pub fn insert_index(catalog: &Catalog, filters: &Filters, filtered: &[u32], new_idx: u32) -> usize {
    let items = &catalog.items;
    let item = &items[new_idx as usize];
    let cmp = cmp_for(filters.sort.as_str());
    for (pos, &ex_idx) in filtered.iter().enumerate() {
        if cmp(item, &items[ex_idx as usize]) == Ordering::Less {
            return pos;
        }
    }
    filtered.len()
}

pub fn next_in_order(catalog: &Catalog, sort: &str, from: u32, list: &[u32]) -> Option<usize> {
    let items = &catalog.items;
    items.get(from as usize)?;
    let cmp = cmp_for(sort);
    let order =
        |lhs: u32, rhs: u32| cmp(&items[lhs as usize], &items[rhs as usize]).then(lhs.cmp(&rhs));
    let wraps = |store: u32| order(store, from).is_lt();
    (0..list.len()).min_by(|&lhs, &rhs| {
        let (lhs, rhs) = (list[lhs], list[rhs]);
        wraps(lhs).cmp(&wraps(rhs)).then(order(lhs, rhs))
    })
}
