use crate::domain::library::catalog::{Catalog, Wallpaper};

use super::filters::{Filters, SizeBand, color_ok, folder_ok, kind_ok, narrow_ok, orient_ok};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FacetAxes {
    pub kinds: Vec<String>,
    pub shapes: Vec<String>,
    pub sizes: Vec<String>,
    pub folders: Vec<String>,
    pub colours: Vec<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Released {
    pub shape: usize,
    pub size: usize,
    pub colour: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FacetCounts {
    pub total: usize,
    pub library: usize,
    pub released: Released,
    pub kinds: Vec<usize>,
    pub shapes: Vec<usize>,
    pub sizes: Vec<usize>,
    pub folders: Vec<usize>,
    pub colours: Vec<usize>,
}

pub fn facet_counts(
    catalog: &Catalog,
    filters: &Filters,
    axes: &FacetAxes,
    admit: impl Fn(&Wallpaper) -> bool,
) -> FacetCounts {
    let size = SizeBand::parse(&filters.resolution);
    let bands: Vec<SizeBand> = axes.sizes.iter().map(|key| SizeBand::parse(key)).collect();
    let mut counts = FacetCounts {
        kinds: vec![0; axes.kinds.len()],
        shapes: vec![0; axes.shapes.len()],
        sizes: vec![0; bands.len()],
        folders: vec![0; axes.folders.len()],
        colours: vec![0; axes.colours.len()],
        ..FacetCounts::default()
    };
    for item in &catalog.items {
        if !catalog.is_shown(item, filters.reveal) || !admit(item) {
            continue;
        }
        counts.library += 1;
        if !narrow_ok(catalog, filters, item) {
            continue;
        }
        let kind = kind_ok(&filters.kind, item);
        let shape = orient_ok(&filters.orient, item);
        let sized = size.admits(item);
        let folder = folder_ok(&filters.folder, item);
        let colour = color_ok(filters.color, item);
        let missed = [kind, shape, sized, folder, colour].into_iter().filter(|held| !held).count();
        let others_hold = |own: bool| missed == usize::from(!own);
        counts.total += usize::from(missed == 0);
        let released = &mut counts.released;
        if others_hold(kind) {
            tally(&mut counts.kinds, axes.kinds.iter().map(|option| kind_ok(option, item)));
        }
        if others_hold(shape) {
            released.shape += 1;
            tally(&mut counts.shapes, axes.shapes.iter().map(|option| orient_ok(option, item)));
        }
        if others_hold(sized) {
            released.size += 1;
            tally(&mut counts.sizes, bands.iter().map(|band| band.admits(item)));
        }
        if others_hold(folder) {
            tally(&mut counts.folders, axes.folders.iter().map(|option| folder_ok(option, item)));
        }
        if others_hold(colour) {
            released.colour += 1;
            tally(&mut counts.colours, axes.colours.iter().map(|&option| color_ok(option, item)));
        }
    }
    counts
}

fn tally(slots: &mut [usize], hits: impl Iterator<Item = bool>) {
    for (slot, hit) in slots.iter_mut().zip(hits) {
        *slot += usize::from(hit);
    }
}

#[cfg(test)]
#[path = "facets_tests.rs"]
mod tests;
