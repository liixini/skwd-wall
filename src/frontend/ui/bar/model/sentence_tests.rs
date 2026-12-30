use super::super::super::BarVisualStyle;
use super::super::super::menu::MenuKind;
use super::super::super::tests::filter_bar;
use super::super::builder::{build_bar, mirror_model};
use super::super::types::{BarAudio, BarFacets, BarInput, BarItem, BarModel, BarShow};
use super::{Clause, Mark, Part, SENTENCE, Tone, phrase, tokens};
use crate::domain::library::filter::{FacetAxes, FacetCounts, Filters, Released, ResolutionPreset};
use crate::frontend::ui::BarAction;
use crate::i18n::{LANGUAGES, with_language};

const FOLDERS: [&str; 2] = ["*", "/walls/anime"];

fn preset(label: &str, from: (i64, i64)) -> ResolutionPreset {
    ResolutionPreset {
        label: label.into(),
        orientation: String::from("wide"),
        from_width: from.0,
        from_height: from.1,
        to_width: None,
        to_height: None,
    }
}

fn show(hidden: &[&str]) -> BarShow {
    let mut show = BarShow::all();
    show.resolution_presets =
        vec![preset("4K", (3840, 2160)), preset("QHD", (2560, 1440)), preset("FHD", (1920, 1080))];
    show.hidden_buttons = hidden.iter().map(|id| String::from(*id)).collect();
    show
}

fn counts() -> FacetCounts {
    FacetCounts {
        total: 2,
        library: 224,
        released: Released { shape: 2, size: 2, colour: 6 },
        kinds: vec![224, 191, 29, 4],
        shapes: vec![2, 0],
        sizes: vec![0, 1, 2],
        folders: vec![9, 2],
        colours: vec![0, 0, 0, 0, 0, 1, 1, 2, 1, 0, 0, 1, 0],
    }
}

struct Spec<'a> {
    filters: Filters,
    hidden: &'a [&'a str],
    menu: Option<MenuKind>,
    menu_up: bool,
    max_width: f32,
}

impl Default for Spec<'_> {
    fn default() -> Self {
        Self {
            filters: Filters::default(),
            hidden: &[],
            menu: None,
            menu_up: false,
            max_width: 0.0,
        }
    }
}

fn spoken(spec: &Spec<'_>) -> BarModel {
    let show = show(spec.hidden);
    let folders = FOLDERS.map(String::from);
    let axes: FacetAxes = super::super::facet_axes(&show, &folders);
    let counts = counts();
    build_bar(BarInput {
        filters: &spec.filters,
        folders: &folders,
        show: &show,
        theme: None,
        tasks: &[],
        menu: spec.menu,
        audio: BarAudio::Playing,
        downloads: true,
        random_on: false,
        menu_up: spec.menu_up,
        scale: 1.0,
        max_width: spec.max_width,
        facets: Some(BarFacets { axes: &axes, counts: &counts, style: BarVisualStyle::Sentence }),
    })
}

fn changed() -> Filters {
    Filters {
        kind: String::from("video"),
        folder: String::from(FOLDERS[1]),
        color: 7,
        sort: String::from("pop"),
        ..Filters::default()
    }
}

fn word(model: &BarModel, clause: Clause) -> Option<(usize, &BarItem)> {
    model
        .items
        .iter()
        .enumerate()
        .find(|(_, item)| matches!(item.action, Some(BarAction::Clause(held)) if held == clause))
}

fn read(model: &BarModel) -> String {
    let sentence = model.sentence().expect("sentence");
    let words = model.items.iter().filter(|item| matches!(item.action, Some(BarAction::Clause(_))));
    let mut spans: Vec<(f32, f32, &str)> = words
        .map(|item| (item.x, item.y, item.label.as_str()))
        .chain(
            sentence.pieces.iter().map(|piece| (piece.rect.x, piece.rect.y, piece.text.as_str())),
        )
        .collect();
    spans.sort_by(|left, right| left.1.total_cmp(&right.1).then(left.0.total_cmp(&right.0)));
    spans.iter().map(|span| span.2).collect::<Vec<_>>().join(" ")
}

fn spoken_text(shown: &[Clause]) -> String {
    tokens(&phrase(shown), shown)
        .into_iter()
        .map(|token| {
            let text = match token.part {
                Part::Word(clause) => format!("<{}>", clause.key()),
                Part::Text(text) => text,
            };
            if token.spaced { format!(" {text}") } else { text }
        })
        .collect()
}

#[test]
fn every_locale_parses() {
    for language in LANGUAGES {
        with_language(language.tag, || {
            let parsed = tokens(&phrase(&Clause::ALL), &Clause::ALL);
            for clause in Clause::ALL {
                let found = parsed.iter().filter(|token| token.part == Part::Word(clause)).count();
                assert_eq!(found, 1, "{} {clause:?}", language.tag);
            }
            for token in &parsed {
                if let Part::Text(text) = &token.part {
                    assert!(!text.contains(super::HIDDEN), "{}", language.tag);
                }
            }
        });
    }
}

#[test]
fn hidden_clauses_drop() {
    for language in LANGUAGES {
        with_language(language.tag, || {
            for gone in Clause::ALL {
                let shown: Vec<Clause> =
                    Clause::ALL.into_iter().filter(|clause| *clause != gone).collect();
                let parsed = tokens(&phrase(&shown), &shown);
                let words: Vec<Clause> = parsed
                    .iter()
                    .filter_map(|token| match token.part {
                        Part::Word(clause) => Some(clause),
                        Part::Text(_) => None,
                    })
                    .collect();
                let mut expected = shown.clone();
                expected.sort_by_key(|clause| words.iter().position(|word| word == clause));
                assert_eq!(words, expected, "{} {gone:?}", language.tag);
                let text = phrase(&shown);
                assert!(!text.contains(super::HIDDEN), "{} {gone:?}", language.tag);
            }
        });
    }
}

#[test]
fn english_clauses_read() {
    with_language("en-US", || {
        let all = "Showing <type>, <shape>, <size> from <folder> in <colour>, <sort>";
        assert_eq!(spoken_text(&Clause::ALL), all);
        let cases = [
            (Clause::Kind, "Showing wallpapers, <shape>, <size> from <folder> in <colour>, <sort>"),
            (Clause::Shape, "Showing <type>, <size> from <folder> in <colour>, <sort>"),
            (Clause::Folder, "Showing <type>, <shape>, <size> in <colour>, <sort>"),
            (Clause::Sort, "Showing <type>, <shape>, <size> from <folder> in <colour>"),
        ];
        for (gone, expected) in cases {
            let shown: Vec<Clause> =
                Clause::ALL.into_iter().filter(|clause| *clause != gone).collect();
            assert_eq!(spoken_text(&shown), expected, "{gone:?}");
        }
    });
}

#[test]
fn default_words_plain() {
    with_language("en-US", || {
        let model = spoken(&Spec::default());
        let expected = "Showing all wallpapers , any shape , any size from all folders in any colour , sorted by colour 2 of 224";
        assert_eq!(read(&model), expected);
        for clause in Clause::ALL {
            let (_, item) = word(&model, clause).expect("word");
            assert!(!item.active, "{clause:?}");
        }
    });
}

#[test]
fn changed_words_accent() {
    with_language("en-US", || {
        let model = spoken(&Spec { filters: changed(), ..Spec::default() });
        let label =
            |clause| word(&model, clause).map(|(_, item)| (item.label.as_str(), item.active));
        assert_eq!(label(Clause::Kind), Some(("videos", true)));
        assert_eq!(label(Clause::Shape), Some(("any shape", false)));
        assert_eq!(label(Clause::Size), Some(("any size", false)));
        assert_eq!(label(Clause::Folder), Some(("anime", true)));
        assert_eq!(label(Clause::Colour), Some(("azure", true)));
        assert_eq!(label(Clause::Sort), Some(("sorted by colour pop", true)));
    });
}

#[test]
fn colour_list_counts() {
    let model = spoken(&Spec { filters: changed(), ..Spec::default() });
    let sentence = model.sentence().expect("sentence");
    let colours = sentence.list(Clause::Colour).expect("colours");
    assert_eq!(colours.choices.len(), 14);
    let any = &colours.choices[0];
    assert_eq!((any.mark, any.count, any.active), (Mark::Mosaic, Some(6), false));
    let azure = &colours.choices[8];
    assert_eq!((azure.mark, azure.count, azure.active), (Mark::Swatch(7), Some(2), true));
    let red = &colours.choices[1];
    assert_eq!((red.count, red.enabled()), (Some(0), false));
    assert!(matches!(any.action, BarAction::Color(-1)));
    assert_eq!(colours.cell, SENTENCE.list.cell);
}

#[test]
fn kind_shape_sort_lists() {
    let model = spoken(&Spec::default());
    let sentence = model.sentence().expect("sentence");
    let counts = |clause| {
        let list = sentence.list(clause).expect("list");
        list.choices.iter().map(|choice| choice.count).collect::<Vec<_>>()
    };
    assert_eq!(counts(Clause::Kind), [Some(224), Some(191), Some(29), Some(4)]);
    assert_eq!(counts(Clause::Shape), [Some(2), Some(2), Some(0)]);
    assert_eq!(counts(Clause::Size), [Some(2), Some(0), Some(1), Some(2)]);
    assert!(counts(Clause::Sort).iter().all(Option::is_none));
    assert_eq!(sentence.folders, [9, 2]);
}

#[test]
fn hidden_buttons_drop() {
    let sorts = ["sort:date", "sort:recent", "sort:color", "sort:pop"];
    let more = ["sort:richness", "sort:minimalist", "sort:res", "orient"];
    let hidden: Vec<&str> = sorts.into_iter().chain(more).collect();
    let model = spoken(&Spec { hidden: &hidden, ..Spec::default() });
    assert!(word(&model, Clause::Sort).is_none());
    assert!(word(&model, Clause::Shape).is_none());
    assert!(word(&model, Clause::Kind).is_some());
    let sentence = model.sentence().expect("sentence");
    assert!(sentence.list(Clause::Sort).is_none());
    let audio = model.items.iter().any(|item| matches!(item.action, Some(BarAction::Audio)));
    assert!(audio);
}

#[test]
fn icons_close_sentence() {
    let model = spoken(&Spec::default());
    let layout = model.facets.as_ref().expect("layout");
    let pitch = SENTENCE.icons.pitch;
    let favs = model.items.iter().position(|item| matches!(item.action, Some(BarAction::Favs)));
    let stash = model.items.iter().position(|item| matches!(item.action, Some(BarAction::Stash)));
    let (favs, stash) = (&model.items[favs.unwrap()], &model.items[stash.unwrap()]);
    assert_eq!((favs.w, favs.h), (pitch, SENTENCE.plate.height));
    let right = layout.plate.x + layout.plate.width;
    assert!((right - (stash.x + stash.w) - SENTENCE.plate.tail).abs() < 0.01);
    let count = model.sentence().unwrap().pieces.iter().find(|piece| piece.tone == Tone::Count);
    let count = count.expect("count");
    let gap = favs.x - (count.rect.x + count.rect.width);
    assert!((gap - SENTENCE.icons.pick.gap).abs() < 0.01);
    assert_eq!(layout.rules.len(), 2);
}

#[test]
fn narrow_wraps_lines() {
    let wide = spoken(&Spec::default());
    let narrow = spoken(&Spec { max_width: wide.width * 0.5, ..Spec::default() });
    let plate = narrow.facets.as_ref().expect("layout").plate;
    assert!(plate.height >= SENTENCE.plate.height * 2.0);
    assert!(narrow.width <= wide.width * 0.5 + 0.01);
    assert_eq!(read(&narrow), read(&wide));
    for item in narrow.items.iter().filter(|item| item.action.is_some()) {
        assert!(item.x + item.w <= plate.x + plate.width + 0.01, "{}", item.label);
    }
}

#[test]
fn rtl_mirrors_pieces() {
    let mut model = spoken(&Spec::default());
    let before = model.sentence().expect("sentence").pieces.clone();
    let extent = model.width;
    mirror_model(&mut model, true, extent, 1.0);
    let after = &model.sentence().expect("sentence").pieces;
    for (old, new) in before.iter().zip(after) {
        assert!((new.rect.x - (extent - old.rect.x - old.rect.width)).abs() < 0.01);
    }
}

#[test]
fn words_hit_themselves() {
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let model = spoken(&Spec::default());
    let extent = model.width;
    let mut mirrored = model.clone();
    mirror_model(&mut mirrored, true, extent, 1.0);
    let ltr = filter_bar(model.clone(), BarVisualStyle::Sentence, &pal, &cache);
    let rtl = filter_bar(mirrored, BarVisualStyle::Sentence, &pal, &cache);
    for (index, item) in model.items.iter().enumerate().filter(|(_, item)| item.action.is_some()) {
        let (x, y) = (item.x + item.w * 0.5, item.y + item.h * 0.5);
        assert_eq!(ltr.hit(x, y), Some(index), "{}", item.label);
        assert_eq!(rtl.hit(extent - x, y), Some(index), "{}", item.label);
    }
}

#[test]
fn popup_under_word() {
    let menu = Some(MenuKind::Clause(Clause::Colour));
    let model = spoken(&Spec { filters: changed(), menu, ..Spec::default() });
    let plate = model.facets.as_ref().expect("layout").plate;
    let (_, azure) = word(&model, Clause::Colour).expect("colour");
    let centre = azure.x + azure.w * 0.5;
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = filter_bar(model.clone(), BarVisualStyle::Sentence, &pal, &cache);
    let popup = bar.popup().expect("popup");
    let list = &SENTENCE.list;
    assert!((popup.rect.y - (plate.y + plate.height + list.gap)).abs() < 0.01);
    assert!((popup.caret - centre).abs() < 0.01);
    assert_eq!(popup.rect.width, list.cell * 4.0 + list.pad * 2.0);
    assert_eq!(popup.rect.height, list.row * 4.0 + list.pad * 2.0);
    assert!(model.height >= popup.rect.y + popup.rect.height);
    let controls = bar.controls();
    assert_eq!(controls.len(), 14);
    let azure = controls.iter().find(|control| control.name == "colour.8").expect("azure");
    assert_eq!(azure.function, "color");
    let middle = azure.bounds.center();
    assert_eq!(bar.menu_index_at(middle.x, middle.y), Some(8));
    assert!(!controls.iter().find(|control| control.name == "colour.1").unwrap().enabled);
}

#[test]
fn popup_flips_up() {
    let menu = Some(MenuKind::Clause(Clause::Sort));
    let model = spoken(&Spec { menu, menu_up: true, ..Spec::default() });
    let plate = model.facets.as_ref().expect("layout").plate;
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = filter_bar(model, BarVisualStyle::Sentence, &pal, &cache);
    let popup = bar.popup().expect("popup");
    assert!(popup.up);
    assert!(popup.rect.y >= 0.0);
    assert!((popup.rect.y + popup.rect.height + SENTENCE.list.gap - plate.y).abs() < 0.01);
}

#[test]
fn rtl_popup_columns() {
    let menu = Some(MenuKind::Clause(Clause::Colour));
    let mut model = spoken(&Spec { menu, ..Spec::default() });
    let extent = model.width;
    mirror_model(&mut model, true, extent, 1.0);
    let pal = crate::frontend::theme::Palette::default();
    let cache = iced::widget::canvas::Cache::new();
    let bar = filter_bar(model, BarVisualStyle::Sentence, &pal, &cache);
    let popup = bar.popup().expect("popup");
    let first = bar.menu_cell(&popup, 0).expect("first");
    let second = bar.menu_cell(&popup, 1).expect("second");
    assert!(first.x > second.x);
    assert!(
        (first.x + first.width - (popup.rect.x + popup.rect.width - SENTENCE.list.pad)).abs()
            < 0.01
    );
}
