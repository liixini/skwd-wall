use super::{FacetAxes, facet_counts};
use crate::domain::library::catalog::{Catalog, Wallpaper, WallpaperKind};
use crate::domain::library::filter::{Filters, filter_sort};

const GREY: i64 = 99;

fn wall(key: &str, kind: WallpaperKind, size: (i64, i64), hue: i64) -> Wallpaper {
    Wallpaper {
        key: key.into(),
        kind,
        name: format!("{key}.png"),
        width: size.0,
        height: size.1,
        hue,
        ..Default::default()
    }
}

fn library() -> Catalog {
    let mut catalog = Catalog {
        items: vec![
            wall("a", WallpaperKind::Static, (3840, 2160), 7),
            wall("b", WallpaperKind::Static, (1920, 1080), 7),
            wall("c", WallpaperKind::Video, (2560, 1440), 7),
            wall("d", WallpaperKind::Video, (1080, 1920), 0),
            wall("e", WallpaperKind::We, (1920, 1080), GREY),
            wall("f", WallpaperKind::Static, (1280, 720), GREY),
            wall("g", WallpaperKind::Video, (3840, 2160), 4),
            wall("h", WallpaperKind::Static, (1440, 2560), 7),
        ],
        ..Catalog::default()
    };
    for key in [0, 2, 3] {
        catalog.items[key].name = format!("anime/{}", catalog.items[key].name);
    }
    catalog.tags.insert("a".into(), vec!["forest".into()]);
    catalog.tags.insert("c".into(), vec!["forest".into()]);
    catalog.tags.insert("g".into(), vec!["forest".into()]);
    catalog.favourites.insert("b".into());
    catalog.favourites.insert("c".into());
    catalog.hidden.insert("f".into());
    catalog
}

fn axes() -> FacetAxes {
    FacetAxes {
        kinds: ["", "static", "video", "we"].map(String::from).to_vec(),
        shapes: ["landscape", "portrait"].map(String::from).to_vec(),
        sizes: ["wide:3840x2160..", "wide:2560x1440..", "wide:1920x1080..", "tall:1080x1920.."]
            .map(String::from)
            .to_vec(),
        folders: ["*", "anime", "other"].map(String::from).to_vec(),
        colours: (0..12).chain([GREY]).collect(),
    }
}

fn listed(catalog: &Catalog, filters: &Filters) -> usize {
    filter_sort(catalog, filters).len()
}

#[test]
fn counts_match_filtering() {
    let catalog = library();
    let axes = axes();
    let cases = [
        Filters::default(),
        Filters { kind: "video".into(), ..Filters::default() },
        Filters { kind: "video".into(), color: 7, ..Filters::default() },
        Filters { orient: "portrait".into(), ..Filters::default() },
        Filters { resolution: "wide:2560x1440..".into(), color: 7, ..Filters::default() },
        Filters { tags: vec!["forest".into()], ..Filters::default() },
        Filters { favourites_only: true, kind: "static".into(), ..Filters::default() },
        Filters { reveal: true, color: GREY, ..Filters::default() },
        Filters { folder: "anime".into(), kind: "video".into(), ..Filters::default() },
        Filters { folder: "other".into(), ..Filters::default() },
    ];
    for filters in cases {
        let counts = facet_counts(&catalog, &filters, &axes, |_| true);
        let with = |change: &dyn Fn(&mut Filters)| {
            let mut changed = filters.clone();
            change(&mut changed);
            listed(&catalog, &changed)
        };
        assert_eq!(counts.total, listed(&catalog, &filters), "{filters:?}");
        for (kind, count) in axes.kinds.iter().zip(&counts.kinds) {
            assert_eq!(*count, with(&|next| next.kind.clone_from(kind)), "{filters:?} {kind}");
        }
        for (shape, count) in axes.shapes.iter().zip(&counts.shapes) {
            assert_eq!(*count, with(&|next| next.orient.clone_from(shape)), "{filters:?} {shape}");
        }
        for (size, count) in axes.sizes.iter().zip(&counts.sizes) {
            let sized = with(&|next| next.resolution.clone_from(size));
            assert_eq!(*count, sized, "{filters:?} {size}");
        }
        for (&colour, count) in axes.colours.iter().zip(&counts.colours) {
            assert_eq!(*count, with(&|next| next.color = colour), "{filters:?} {colour}");
        }
        for (folder, count) in axes.folders.iter().zip(&counts.folders) {
            assert_eq!(
                *count,
                with(&|next| next.folder.clone_from(folder)),
                "{filters:?} {folder}"
            );
        }
        let released = &counts.released;
        assert_eq!(released.shape, with(&|next| next.orient.clear()), "{filters:?}");
        assert_eq!(released.size, with(&|next| next.resolution.clear()), "{filters:?}");
        assert_eq!(released.colour, with(&|next| next.color = -1), "{filters:?}");
    }
}

#[test]
fn design_histogram() {
    let counts = facet_counts(&library(), &Filters::default(), &axes(), |_| true);
    assert_eq!((counts.total, counts.library), (7, 7));
    assert_eq!(counts.folders, [7, 3, 0]);
    assert_eq!(counts.kinds, [7, 3, 3, 1]);
    assert_eq!(counts.shapes, [5, 2]);
    assert_eq!(counts.sizes, [2, 3, 5, 2]);
    assert_eq!(counts.colours, [1, 0, 0, 0, 1, 0, 0, 4, 0, 0, 0, 0, 1]);
}

#[test]
fn admit_narrows() {
    let catalog = library();
    let videos = Filters { kind: "video".into(), ..Filters::default() };
    let counts = facet_counts(&catalog, &videos, &axes(), |item| item.key != "c");
    assert_eq!((counts.total, counts.library), (2, 6));
    assert_eq!(counts.kinds, [6, 3, 2, 1]);
    assert_eq!(counts.colours[7], 0);
}
