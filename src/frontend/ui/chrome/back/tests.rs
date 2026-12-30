#![cfg(test)]

use std::sync::Arc;

use iced::{Point, Rectangle, Size};

use crate::frontend::scene::layout::CardCorners;
use crate::frontend::scene::{BackPanel, CardPrepare, CardText, CardTransition, RemovalAction};

use super::background::{embedded_section_radii, masthead_divider};
use super::layout::back_layout;

#[test]
fn copy_action_availability() {
    for (static_img, revealable) in [(true, true), (true, false), (false, true), (false, false)] {
        let panel = BackPanel { static_img, revealable, ..BackPanel::default() };
        let actions = back_layout(&panel).actions;
        assert_eq!(actions.copy_image.is_some(), static_img && revealable);
        assert_eq!(actions.copy_path.is_some(), revealable);
    }
}

#[test]
fn copy_actions_mirror() {
    let panel = BackPanel {
        cx: 500.0,
        cy: 400.0,
        hw: 220.0,
        hh: 250.0,
        static_img: true,
        revealable: true,
        ..BackPanel::default()
    };
    let ltr = super::layout::back_layout_for(&panel, false).actions;
    let rtl = super::layout::back_layout_for(&panel, true).actions;
    for (original, mirrored) in [
        (ltr.copy_image.unwrap(), rtl.copy_image.unwrap()),
        (ltr.copy_path.unwrap(), rtl.copy_path.unwrap()),
    ] {
        assert_eq!(
            mirrored,
            (panel.cx * 2.0 - original.0 - original.2, original.1, original.2, original.3)
        );
    }
}

#[test]
fn copy_actions_fit() {
    for (embedded, hw, hh) in [
        (true, 160.0, 300.0),
        (true, 450.0, 220.0),
        (false, 220.0, 250.0),
        (true, 160.0, 160.0),
        (true, 220.0, 170.0),
    ] {
        let panel = BackPanel {
            embedded,
            cx: 500.0,
            cy: 400.0,
            hw,
            hh,
            static_img: true,
            transition: Some(CardTransition::Default),
            revealable: true,
            overview_available: true,
            tags: vec!["nature".into(), "landscape".into()].into(),
            ..BackPanel::default()
        };
        for rtl in [false, true] {
            let layout = super::layout::back_layout_for(&panel, rtl);
            let actions = [
                layout.actions.copy_image.unwrap(),
                layout.actions.copy_path.unwrap(),
                layout.actions.effects.unwrap(),
                layout.actions.transition.unwrap(),
                layout.actions.reveal.unwrap(),
                layout.actions.overview.unwrap(),
                layout.actions.playlist,
                layout.actions.delete,
            ];
            for (idx, rect) in actions.iter().enumerate() {
                assert!(rect.0 >= layout.card.0 && rect.1 >= layout.card.1);
                assert!(rect.0 + rect.2 <= layout.card.0 + layout.card.2 + 0.01);
                assert!(
                    rect.1 + rect.3 <= layout.card.1 + layout.card.3 + 0.01,
                    "{embedded} {hw} {hh}"
                );
                for other in &actions[idx + 1..] {
                    assert!(
                        rect.0 + rect.2 <= other.0 + 0.01
                            || other.0 + other.2 <= rect.0 + 0.01
                            || rect.1 + rect.3 <= other.1 + 0.01
                            || other.1 + other.3 <= rect.1 + 0.01
                    );
                }
            }
        }
    }
}

#[test]
fn transition_bounds_stable() {
    for (embedded, hw, hh) in
        [(true, 160.0, 300.0), (true, 450.0, 220.0), (false, 220.0, 250.0), (true, 160.0, 160.0)]
    {
        let mut panel = BackPanel {
            embedded,
            cx: 500.0,
            cy: 400.0,
            hw,
            hh,
            static_img: true,
            transition: Some(CardTransition::Default),
            revealable: true,
            overview_available: true,
            ..BackPanel::default()
        };
        for rtl in [false, true] {
            let original = super::layout::back_layout_for(&panel, rtl).actions;
            for state in CardTransition::STATES {
                panel.transition = Some(state);
                let current = super::layout::back_layout_for(&panel, rtl).actions;
                assert_eq!(current.transition, original.transition);
                assert_eq!(current.copy_path, original.copy_path);
            }
        }
    }
}

#[test]
fn masthead_divider_embedded() {
    let masthead = Rectangle::new(Point::new(190.0, 105.0), Size::new(900.0, 32.0));
    assert_eq!(masthead_divider(masthead, true), None);
    let (from, to) = masthead_divider(masthead, false).expect("divider");
    assert_eq!(from, Point::new(190.0, 137.0));
    assert_eq!(to, Point::new(1090.0, 137.0));
}

#[test]
fn embedded_sections_preserve_matching_square_and_rounded_corners() {
    let panel = BackPanel {
        embedded: true,
        cx: 500.0,
        cy: 400.0,
        hw: 260.0,
        hh: 340.0,
        edge_tilt: 72.0,
        corners: CardCorners { sizes: [48.0, 0.0, 76.0, 0.0], cut: false },
        ..BackPanel::default()
    };
    let layout = back_layout(&panel);
    let rect = |tuple: (f32, f32, f32, f32)| {
        Rectangle::new(Point::new(tuple.0, tuple.1), Size::new(tuple.2, tuple.3))
    };
    let masthead = embedded_section_radii(&panel, &layout, rect(layout.masthead), true, false);
    let sheet = embedded_section_radii(&panel, &layout, rect(layout.sheet), false, true);

    assert!(masthead[0] > 0.0);
    assert_eq!(masthead[1], 0.0);
    assert_eq!(masthead[2..], [0.0, 0.0]);
    assert_eq!(sheet[..2], [0.0, 0.0]);
    assert!(sheet[2] > 0.0);
    assert_eq!(sheet[3], 0.0);
}

#[test]
fn generated_thumbnail_action_fits_all_card_presentations() {
    for (embedded, hw, hh) in [(true, 160.0, 300.0), (true, 450.0, 220.0), (false, 220.0, 250.0)] {
        let mut panel = BackPanel {
            embedded,
            cx: 500.0,
            cy: 400.0,
            hw,
            hh,
            scene_properties: true,
            overview_available: true,
            ..BackPanel::default()
        };
        assert!(back_layout(&panel).actions.reset_thumbnail.is_none());
        panel.reset_thumbnail = true;
        let layout = back_layout(&panel);
        let reset = layout.actions.reset_thumbnail.expect("generated thumbnail action");
        assert!(reset.2 > 0.0 && reset.3 > 0.0);
        for other in [
            layout.actions.playlist,
            layout.actions.delete,
            layout.actions.scene_properties.unwrap(),
            layout.actions.overview.unwrap(),
        ] {
            assert!(
                reset.0 + reset.2 <= other.0 + 0.01
                    || other.0 + other.2 <= reset.0 + 0.01
                    || reset.1 + reset.3 <= other.1 + 0.01
                    || other.1 + other.3 <= reset.1 + 0.01
            );
        }
    }
}

#[test]
fn reveal_action_fits_cards() {
    for (embedded, hw, hh) in [(true, 160.0, 300.0), (true, 450.0, 220.0), (false, 220.0, 250.0)] {
        let mut panel = BackPanel {
            embedded,
            cx: 500.0,
            cy: 400.0,
            hw,
            hh,
            reset_thumbnail: true,
            overview_available: true,
            ..BackPanel::default()
        };
        assert!(back_layout(&panel).actions.reveal.is_none());
        panel.revealable = true;
        let layout = back_layout(&panel);
        let reveal = layout.actions.reveal.expect("reveal action");
        assert!(reveal.2 > 0.0 && reveal.3 > 0.0);
        for other in [
            layout.actions.playlist,
            layout.actions.delete,
            layout.actions.reset_thumbnail.unwrap(),
            layout.actions.overview.unwrap(),
        ] {
            assert!(
                reveal.0 + reveal.2 <= other.0 + 0.01
                    || other.0 + other.2 <= reveal.0 + 0.01
                    || reveal.1 + reveal.3 <= other.1 + 0.01
                    || other.1 + other.3 <= reveal.1 + 0.01
            );
        }
    }
}

#[test]
fn actions_rule_and_rail_divider_follow_the_leading_edge() {
    assert_eq!(super::actions::actions_rule(false, 100.0, 300.0, 1.0), (174.0, 300.0));
    assert_eq!(super::actions::actions_rule(true, 100.0, 300.0, 1.0), (100.0, 226.0));
    let sheet = Rectangle::new(Point::new(40.0, 60.0), Size::new(300.0, 500.0));
    let (from, to) = super::background::rail_divider(sheet, false);
    assert_eq!((from, to), (Point::new(340.0, 60.0), Point::new(340.0, 560.0)));
    let (from, to) = super::background::rail_divider(sheet, true);
    assert_eq!((from, to), (Point::new(40.0, 60.0), Point::new(40.0, 560.0)));
}

#[test]
fn pinned_name_fits() {
    let mut panel = BackPanel {
        embedded: true,
        cx: 500.0,
        cy: 400.0,
        hw: 160.0,
        hh: 300.0,
        static_img: true,
        transition: Some(CardTransition::Default),
        revealable: true,
        ..BackPanel::default()
    };
    let plain = back_layout(&panel).actions.transition.unwrap();
    panel.transition = Some(CardTransition::Pinned(String::from("polka-dots-curtain")));
    let layout = back_layout(&panel);
    let pinned = layout.actions.transition.unwrap();
    assert!(pinned.2 > plain.2, "{} <= {}", pinned.2, plain.2);
    assert!(pinned.0 + pinned.2 <= layout.card.0 + layout.card.2 + 0.01);
}

#[test]
fn transition_action_styles() {
    use super::actions::{ActionStyle, transition_style};
    assert!(transition_style(&CardTransition::Default) == ActionStyle::Secondary);
    assert!(
        transition_style(&CardTransition::Pinned(String::from("crossfade")))
            == ActionStyle::Selected
    );
    assert!(
        transition_style(&CardTransition::Pinned(String::from("drawing"))) == ActionStyle::Selected
    );
    for state in [CardTransition::Checking, CardTransition::Preparing, CardTransition::Paused] {
        assert!(transition_style(&state) == ActionStyle::Disabled);
    }
}

#[test]
fn prepare_action_styles() {
    use super::actions::{ActionStyle, prepare_style};
    for (state, style) in [
        (CardPrepare::Unprepared, ActionStyle::Secondary),
        (CardPrepare::Prepared, ActionStyle::Selected),
        (CardPrepare::Drawing, ActionStyle::Secondary),
        (CardPrepare::SubjectFirstOnly, ActionStyle::Selected),
        (CardPrepare::Checking, ActionStyle::Disabled),
        (CardPrepare::Preparing, ActionStyle::Disabled),
        (CardPrepare::Paused, ActionStyle::Disabled),
    ] {
        assert!(prepare_style(state) == style, "{state:?}");
    }
}

#[test]
fn prepare_width_steady() {
    let mut panel = BackPanel {
        embedded: true,
        cx: 500.0,
        cy: 400.0,
        hw: 160.0,
        hh: 300.0,
        static_img: true,
        prepare: Some(CardPrepare::Unprepared),
        ..BackPanel::default()
    };
    let idle = back_layout(&panel).actions.prepare.unwrap();
    panel.prepare = Some(CardPrepare::Preparing);
    let layout = back_layout(&panel);
    let busy = layout.actions.prepare.unwrap();
    assert_eq!(idle, busy);
    assert!(busy.0 + busy.2 <= layout.card.0 + layout.card.2 + 0.01);
    panel.prepare = None;
    assert!(back_layout(&panel).actions.prepare.is_none());
}

#[test]
fn prepare_labels_fit() {
    for language in crate::i18n::LANGUAGES {
        crate::shell::use_bundled_fonts(language.script);
        crate::i18n::with_language(language.tag, || {
            let labels: Vec<_> = CardPrepare::STATES.iter().map(|state| state.label()).collect();
            for key in ["card-back-drawing-ready", "card-back-subject-first-ready"] {
                assert!(labels.contains(&crate::i18n::tr(key)), "{} {key}", language.tag);
            }
            for (embedded, hw, hh) in
                [(true, 160.0, 300.0), (true, 450.0, 220.0), (false, 220.0, 250.0)]
            {
                let panel = BackPanel {
                    embedded,
                    cx: 500.0,
                    cy: 400.0,
                    hw,
                    hh,
                    prepare: Some(CardPrepare::Unprepared),
                    transition: Some(CardTransition::Default),
                    revealable: true,
                    overview_available: true,
                    ..BackPanel::default()
                };
                let rect = back_layout(&panel).actions.prepare.expect("prepare");
                for label in &labels {
                    let width = crate::frontend::ui::measured_line_width(
                        label,
                        super::layout::ACTION_TEXT,
                        crate::frontend::ui::UI_FONT,
                    );
                    assert!(
                        width + 14.0 <= rect.2,
                        "{} {label} {width} of {}",
                        language.tag,
                        rect.2
                    );
                }
            }
        });
    }
}

#[test]
fn text_plate_fits() {
    let long = "Harbour ".repeat(14);
    for (embedded, hw, hh) in
        [(true, 160.0, 300.0), (true, 450.0, 220.0), (false, 220.0, 250.0), (false, 520.0, 330.0)]
    {
        let panel = BackPanel {
            embedded,
            cx: 500.0,
            cy: 400.0,
            hw,
            hh,
            transition: Some(CardTransition::Default),
            text: Some(
                crate::frontend::scene::CardText {
                    saved: Some(long.clone()),
                    ..Default::default()
                }
                .into(),
            ),
            revealable: true,
            overview_available: true,
            ..BackPanel::default()
        };
        let layout = back_layout(&panel);
        let text = layout.actions.text.expect("text plate");
        let transition = layout.actions.transition.unwrap();
        let card_bottom = layout.card.1 + layout.card.3;
        assert!(text.1 >= transition.1 + transition.3, "{hw}x{hh} below transition");
        assert!(text.1 + text.3 <= card_bottom, "{hw}x{hh} text");
        let delete = layout.actions.delete;
        assert!(delete.1 + delete.3 <= card_bottom, "{hw}x{hh} delete");
        assert!(text.0 + text.2 <= layout.card.0 + layout.card.2, "{hw}x{hh} width");
    }
}

#[test]
fn text_needs_transition() {
    let panel = BackPanel {
        embedded: true,
        cx: 500.0,
        cy: 400.0,
        hw: 160.0,
        hh: 300.0,
        ..BackPanel::default()
    };
    assert!(back_layout(&panel).actions.text.is_none());
}

#[cfg(feature = "obs-heap")]
#[test]
fn text_plate_alloc_free() {
    use crate::infrastructure::observability::allocation as countalloc;
    let calls = |panel: &BackPanel| {
        let mut panel = panel.clone();
        super::layout::fit_back(&mut panel, None);
        let panel = &panel;
        back_layout(panel);
        let allocs = countalloc::alloc_count();
        for _ in 0..64 {
            back_layout(panel);
        }
        countalloc::alloc_count() - allocs
    };
    let bare = BackPanel {
        embedded: true,
        cx: 500.0,
        cy: 400.0,
        hw: 160.0,
        hh: 300.0,
        transition: Some(CardTransition::Default),
        ..BackPanel::default()
    };
    let texted = BackPanel {
        text: Some(
            crate::frontend::scene::CardText {
                saved: Some("Harbour ".repeat(14)),
                ..Default::default()
            }
            .into(),
        ),
        ..bare.clone()
    };
    assert_eq!(calls(&texted), calls(&bare));
}

const LONG_TITLE: &str = "bing-OHR.NavajoSandstone_EN-US9496261234";
const VARIANTS: [(bool, f32, f32); 3] =
    [(true, 450.0, 220.0), (true, 160.0, 300.0), (false, 220.0, 250.0)];

fn titled(embedded: bool, hw: f32, hh: f32, title: &str) -> BackPanel {
    BackPanel {
        embedded,
        cx: 500.0,
        cy: 400.0,
        hw,
        hh,
        title: title.into(),
        fields: vec![("size".into(), "1 MB".into())].into(),
        tags: vec!["nature".into()].into(),
        ..BackPanel::default()
    }
}

fn overlaps(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

fn inside(card: (f32, f32, f32, f32), rect: (f32, f32, f32, f32)) -> bool {
    rect.0 >= card.0 - 0.01
        && rect.1 >= card.1 - 0.01
        && rect.0 + rect.2 <= card.0 + card.2 + 0.01
        && rect.1 + rect.3 <= card.1 + card.3 + 0.01
}

#[test]
fn short_title_layout_unchanged() {
    let expected = [
        (522.0, 23.4, 547.0, 554.5, 554.5, (61.0, 497.0, 878.0, 112.0)),
        (482.0, 23.0, 538.0, 553.0, 605.0, (348.0, 452.0, 304.0, 240.0)),
        (236.0, 21.0, 309.0, 328.0, 581.5, (280.0, 192.0, 184.79999, 458.0)),
    ];
    for ((embedded, hw, hh), want) in VARIANTS.into_iter().zip(expected) {
        let layout = back_layout(&titled(embedded, hw, hh, "Short"));
        let got = (
            layout.title_cy,
            layout.title_size,
            layout.facts_rule_y,
            layout.tags_label_cy,
            layout.actions_label_cy,
            layout.sheet,
        );
        assert_eq!(layout.title_lines, ["Short"]);
        assert_eq!(got, want, "{embedded} {hw}");
    }
}

#[test]
fn long_title_wraps() {
    for (embedded, hw, hh) in VARIANTS {
        for rtl in [false, true] {
            let panel = titled(embedded, hw, hh, LONG_TITLE);
            let layout = super::layout::back_layout_for(&panel, rtl);
            assert!(layout.title_lines.iter().all(|line| !line.contains('…')), "{hw} ellipsis");
            assert_eq!(layout.title_lines.concat(), LONG_TITLE, "{hw} dropped");
            let width = (layout.title_right - layout.title_left).abs();
            for line in &layout.title_lines {
                let drawn = crate::frontend::ui::measured_line_width(
                    line,
                    layout.title_size,
                    crate::frontend::ui::UI_FONT,
                );
                assert!(drawn <= width + 0.01, "{hw} {line} {drawn} of {width}");
            }
            if hw < 300.0 {
                assert!(layout.title_lines.len() > 1, "{hw} lines");
            }
        }
    }
}

#[test]
fn long_title_clears_rows() {
    for (embedded, hw, hh) in VARIANTS {
        for rtl in [false, true] {
            let panel = titled(embedded, hw, hh, LONG_TITLE);
            let layout = super::layout::back_layout_for(&panel, rtl);
            let height = layout.title_lines.len() as f32 * layout.title_line_height;
            let block = (
                layout.title_left.min(layout.title_right),
                layout.title_cy - layout.title_line_height * 0.5,
                (layout.title_right - layout.title_left).abs(),
                height,
            );
            let bottom = block.1 + block.3;
            assert!(layout.facts_rule_y >= bottom - 0.01, "{hw} rule");
            assert!(layout.tags_label_cy > bottom, "{hw} tags label");
            assert!(layout.actions_label_cy > bottom, "{hw} actions label");
            let controls = layout.facts.iter().chain(&layout.tags).copied().chain([
                layout.add,
                layout.actions.playlist,
                layout.actions.delete,
            ]);
            for rect in controls {
                assert!(!overlaps(block, rect), "{hw} {rect:?} under {block:?}");
                assert!(inside(layout.card, rect), "{hw} {rect:?} outside card");
            }
        }
    }
}

const SPACED: &str = "Bing wallpaper of the Navajo Sandstone formations at sunrise in Utah with a very long descriptive name";
const SPACELESS: &str =
    "bing-OHR.NavajoSandstone_EN-US9496261234_bing-OHR.NavajoSandstone_EN-US9496261234";
const TITLES: [&str; 3] = [SPACED, SPACELESS, "Short"];

struct Card {
    embedded: bool,
    hw: f32,
    hh: f32,
    skew: f32,
}

const GRID: [Card; 2] = [
    Card { embedded: false, hw: 621.53, hh: 330.24, skew: 0.0 },
    Card { embedded: false, hw: 348.0, hh: 587.38, skew: 0.0 },
];
const SLICES: [Card; 2] = [
    Card { embedded: true, hw: 462.0, hh: 260.0, skew: 35.0 },
    Card { embedded: true, hw: 300.0, hh: 180.0, skew: 35.0 },
];
const DEPTH: [Card; 1] = [Card { embedded: true, hw: 134.44, hh: 249.68, skew: 0.0 }];
const HAND: [Card; 2] = [
    Card { embedded: true, hw: 83.5, hh: 211.16, skew: 0.0 },
    Card { embedded: true, hw: 53.04, hh: 132.83, skew: 0.0 },
];
const SANDY: [Card; 1] = [Card { embedded: false, hw: 391.11, hh: 220.0, skew: 0.0 }];
const SANDY_CAPTURE: [Card; 1] = [Card { embedded: false, hw: 293.33, hh: 165.0, skew: 0.0 }];
const DEPTH_PORTRAIT: [Card; 1] = [Card { embedded: true, hw: 72.31, hh: 134.3, skew: 0.0 }];
const LIGHTHOUSE: [Card; 4] = [
    Card { embedded: true, hw: 587.38, hh: 253.0, skew: 0.0 },
    Card { embedded: true, hw: 552.0, hh: 356.0, skew: 0.0 },
    Card { embedded: true, hw: 330.24, hh: 552.0, skew: 0.0 },
    Card { embedded: true, hw: 253.0, hh: 655.0, skew: 0.0 },
];

fn stocked(card: &Card, title: &str) -> BackPanel {
    BackPanel {
        embedded: card.embedded,
        cx: 683.0,
        cy: 384.0,
        hw: card.hw,
        hh: card.hh,
        skew: card.skew,
        title: title.into(),
        fields: [
            ("Resolution", "1920 x 1080"),
            ("Size", "46 KB"),
            ("Modified", "2026-11-29"),
            ("Applied", "Applied 12 times"),
        ]
        .map(|(label, value)| (label.into(), value.into()))
        .into(),
        tags: ["nature", "landscape", "golden hour"].map(String::from).into(),
        static_img: true,
        transition: Some(CardTransition::Default),
        text: Some(CardText { default: title.into(), ..CardText::default() }.into()),
        prepare: Some(CardPrepare::Unprepared),
        revealable: true,
        overview_available: true,
        ..BackPanel::default()
    }
}

fn placed(layout: &super::layout::BackLayout) -> Vec<(f32, f32, f32, f32)> {
    let label = layout.px(super::layout::ACTION_TEXT);
    let lines = layout.title_lines.len() as f32 * layout.title_line_height;
    let title_left = layout.title_left.min(layout.title_right);
    let title_width = (layout.title_right - layout.title_left).abs();
    let title = (title_left, layout.title_cy - layout.title_line_height * 0.5, title_width, lines);
    let tags_label = (title_left, layout.tags_label_cy - label * 0.5, title_width, label);
    let action_left = layout.action_left.min(layout.action_right);
    let action_width = (layout.action_right - layout.action_left).abs();
    let actions_label = (action_left, layout.actions_label_cy - label * 0.5, action_width, label);
    let actions = &layout.actions;
    let optional = [
        actions.transition,
        actions.prepare,
        actions.scene_properties,
        actions.reset_thumbnail,
        actions.reveal,
        actions.copy_image,
        actions.copy_path,
        actions.effects,
        actions.overview,
        actions.text,
    ];
    let overflow = layout.tag_overflow.map(|chip| (chip.0, chip.1, chip.2, chip.3));
    [
        layout.masthead,
        title,
        tags_label,
        actions_label,
        layout.add,
        actions.playlist,
        actions.delete,
    ]
    .into_iter()
    .chain(layout.facts.iter().copied())
    .chain(layout.tags.iter().copied())
    .chain(optional.into_iter().flatten())
    .chain(overflow)
    .collect()
}

fn too_wide(text: &str, size: f32, room: f32) -> Option<String> {
    let drawn = crate::frontend::ui::measured_line_width(text, size, crate::frontend::ui::UI_FONT);
    (drawn > room + 0.01).then(|| format!("{text} {drawn} of {room}"))
}

fn text_misfit(panel: &BackPanel, layout: &super::layout::BackLayout) -> Option<String> {
    use super::content::{CHIP_INSET, CHIP_TEXT};
    use super::layout::{ACTION_TEXT, LABEL_TEXT, VALUE_TEXT};
    use crate::i18n::{capitals, tr};
    let facts = panel.fields.iter().zip(&layout.facts).find_map(|((label, value), fact)| {
        too_wide(&capitals(label), layout.px(LABEL_TEXT), fact.2)
            .or_else(|| too_wide(value, layout.px(VALUE_TEXT), fact.2))
    });
    let chip_room = |chip: &(f32, f32, f32, f32)| chip.2 - layout.px(CHIP_INSET) * 2.0;
    let tags =
        panel.tags.iter().zip(&layout.tags).find_map(|(tag, chip)| {
            too_wide(&capitals(tag), layout.px(CHIP_TEXT), chip_room(chip))
        });
    let add =
        too_wide(&format!("+  {}", tr("card-back-add-tag")), layout.px(CHIP_TEXT), layout.add.2);
    let actions = &layout.actions;
    let transition = panel.transition.as_ref().map(CardTransition::label);
    let named = [
        (actions.overview, tr("card-back-overview").to_string()),
        (actions.overview, tr("card-back-overview-set").to_string()),
        (actions.effects, tr("card-back-effects").to_string()),
        (actions.transition, transition.unwrap_or_default()),
        (actions.prepare, panel.prepare.map(|state| state.label().to_string()).unwrap_or_default()),
        (actions.reveal, tr("card-back-reveal").to_string()),
        (actions.copy_image, tr("card-back-copy-image").to_string()),
        (actions.copy_path, tr("card-back-copy-path").to_string()),
        (Some(actions.playlist), tr("card-back-playlist").to_string()),
        (Some(actions.delete), panel.removal.label().to_string()),
    ];
    let buttons = named.iter().find_map(|(rect, label)| {
        rect.and_then(|rect| too_wide(label, layout.px(ACTION_TEXT), rect.2))
    });
    facts.or(tags).or(add).or(buttons)
}

fn misfit(panel: &BackPanel, layout: &super::layout::BackLayout, title: &str) -> Option<String> {
    if let Some(problem) = text_misfit(panel, layout) {
        return Some(problem);
    }
    if layout.title_lines.concat().replace(' ', "") != title.replace(' ', "") {
        return Some(format!("lines {:?}", layout.title_lines));
    }
    if layout.overflow > 0.0 {
        return Some(format!("overflow {}", layout.overflow));
    }
    let actions = &layout.actions;
    let offered = [
        actions.transition,
        actions.prepare,
        actions.reveal,
        actions.copy_image,
        actions.copy_path,
        actions.effects,
        actions.overview,
        actions.text,
    ];
    if offered.iter().any(Option::is_none) {
        return Some(String::from("action missing"));
    }
    let title_width = (layout.title_right - layout.title_left).abs();
    for line in &layout.title_lines {
        let drawn = crate::frontend::ui::measured_line_width(
            line,
            layout.title_size,
            crate::frontend::ui::UI_FONT,
        );
        if drawn > title_width + 0.01 {
            return Some(format!("{line} {drawn} of {title_width}"));
        }
    }
    if overlaps(layout.masthead, layout.sheet) {
        return Some(String::from("sheet under masthead"));
    }
    let rects = placed(layout);
    for (idx, rect) in rects.iter().enumerate() {
        if !inside(layout.card, *rect) {
            return Some(format!("{rect:?} outside"));
        }
        if let Some(other) = rects[idx + 1..].iter().find(|other| overlaps(*rect, **other)) {
            return Some(format!("{rect:?} on {other:?}"));
        }
    }
    None
}

fn layouts(
    cards: &[Card],
) -> impl Iterator<Item = (String, &'static str, BackPanel, super::layout::BackLayout)> {
    cards.iter().flat_map(|card| {
        TITLES.into_iter().flat_map(move |title| {
            [false, true].map(|rtl| {
                let panel = stocked(card, title);
                let layout = super::layout::back_layout_for(&panel, rtl);
                (format!("{} {} rtl {rtl}", card.hw, card.hh), title, panel, layout)
            })
        })
    })
}

fn assert_fits(cards: &[Card]) {
    for (card, title, panel, layout) in layouts(cards) {
        if let Some(problem) = misfit(&panel, &layout, title) {
            panic!("{card} {title} scale {}: {problem}", layout.scale);
        }
    }
}

#[test]
fn grid_fits() {
    assert_fits(&GRID);
}

#[test]
fn slices_fits() {
    assert_fits(&SLICES);
}

#[test]
fn depth_fits() {
    assert_fits(&DEPTH);
}

#[test]
fn sandy_fits() {
    assert_fits(&SANDY);
}

#[test]
fn lighthouse_fits() {
    assert_fits(&LIGHTHOUSE);
}

#[test]
fn hand_fits() {
    assert_fits(&HAND);
}

#[test]
fn sandy_capture_fits() {
    assert_fits(&SANDY_CAPTURE);
}

#[test]
fn depth_portrait_fits() {
    assert_fits(&DEPTH_PORTRAIT);
}

#[test]
fn cramped_scales_down() {
    let cramped = HAND.iter().chain(&SANDY_CAPTURE).chain(&DEPTH_PORTRAIT);
    for card in cramped {
        for title in [SPACED, SPACELESS] {
            let layout = back_layout(&stocked(card, title));
            assert!(layout.scale < 1.0, "{} {} {title}", card.hw, card.hh);
        }
    }
}

const HARBOUR: &str = "Harbour lights over the night ferry crossing ";

#[test]
fn text_fits_shrunk() {
    for card in HAND.iter().chain(&DEPTH_PORTRAIT) {
        let panel = BackPanel {
            text: Some(CardText { saved: Some(HARBOUR.repeat(3)), ..CardText::default() }.into()),
            ..stocked(card, SPACED)
        };
        let layout = back_layout(&panel);
        let plate = layout.actions.text.expect("text plate");
        let (field, size) = layout.text_field().expect("text field");
        let name = format!("{} {} scale {}", card.hw, card.hh, layout.scale);
        assert!(layout.scale < 1.0, "{name} shrinks");
        assert!(layout.overflow <= 0.0, "{name} overflow {}", layout.overflow);
        assert!(inside(layout.card, plate), "{name} plate {plate:?}");
        assert!(inside(plate, field), "{name} field {field:?}");
        assert_eq!(size, layout.px(super::layout::VALUE_TEXT), "{name}");
    }
}

fn drawn_rows(text: &str, size: f32, width: f32) -> usize {
    use iced::advanced::graphics::text::{cosmic_text, font_system, to_attributes};
    let mut system = font_system().write().expect("font system poisoned");
    let mut buffer =
        cosmic_text::Buffer::new(system.raw(), cosmic_text::Metrics::new(size, size * 1.2));
    buffer.set_wrap(system.raw(), cosmic_text::Wrap::WordOrGlyph);
    buffer.set_size(system.raw(), Some(width), None);
    buffer.set_text(
        system.raw(),
        text,
        &to_attributes(crate::frontend::ui::UI_FONT),
        cosmic_text::Shaping::Advanced,
        None,
    );
    buffer.layout_runs().count()
}

#[test]
fn plate_lines_fit() {
    use super::layout::{TEXT_LABEL_LINE, TEXT_PAD, TEXT_VALUE_LINE, VALUE_TEXT};
    for card in GRID.iter().take(1).chain(&HAND) {
        for title in TITLES {
            let panel = BackPanel {
                text: Some(CardText { saved: Some(title.repeat(2)), ..CardText::default() }.into()),
                ..stocked(card, title)
            };
            let layout = back_layout(&panel);
            let plate = layout.actions.text.expect("text plate");
            let (field, size) = layout.text_field().expect("text field");
            let name = format!("{}x{} {title}", card.hw, card.hh);
            let rows: usize =
                layout.text_lines.iter().map(|line| drawn_rows(line, size, field.2 + 0.01)).sum();
            let used = layout.px(TEXT_PAD * 2.0 + TEXT_LABEL_LINE + rows as f32 * TEXT_VALUE_LINE);
            assert!(used <= plate.3 + 0.01, "{name} {rows} rows in {}", plate.3);
            assert_eq!(rows, layout.text_lines.len(), "{name} rows");
            for line in &layout.text_lines {
                let width = crate::frontend::ui::measured_line_width(
                    line,
                    layout.px(VALUE_TEXT),
                    crate::frontend::ui::UI_FONT,
                );
                assert!(width <= field.2 + 0.01, "{name} {line} {width} of {}", field.2);
            }
        }
    }
}

#[test]
fn open_field_keeps_tag() {
    let mut hidden = Vec::new();
    for embedded in [true, false] {
        for hw in (120..=460).step_by(20) {
            for hh in (140..=340).step_by(20) {
                let panel = BackPanel {
                    embedded,
                    cx: 640.0,
                    cy: 360.0,
                    hw: hw as f32,
                    hh: hh as f32,
                    title: "img-030.png".into(),
                    tags: vec!["a".into()].into(),
                    ..BackPanel::default()
                };
                let closed = back_layout(&panel).tags.len();
                let open = back_layout(&BackPanel { add_open: 1.0, ..panel }).tags.len();
                if closed == 1 && open == 0 {
                    hidden.push((embedded, hw, hh));
                }
            }
        }
    }
    assert!(hidden.is_empty(), "{hidden:?}");
}

fn fitted_stock() -> BackPanel {
    let mut panel = stocked(&SANDY[0], LONG_TITLE);
    super::layout::fit_back(&mut panel, None);
    panel
}

fn reused(panel: &BackPanel, last: &BackPanel) -> bool {
    let mut next = panel.clone();
    super::layout::fit_back(&mut next, Some(last));
    next.layout.zip(last.layout.as_ref()).is_some_and(|(now, then)| Arc::ptr_eq(&now, then))
}

#[test]
fn fit_reuses_layout() {
    crate::i18n::with_language("en-US", || {
        let last = fitted_stock();
        let moving = BackPanel {
            progress: 0.4,
            fav_fill: 0.5,
            chip_pop: 0.3,
            pop_idx: 1,
            favourite: true,
            hidden: true,
            edge_tilt: 4.0,
            coordinated_flip: true,
            ..last.clone()
        };
        assert!(reused(&last, &last));
        assert!(reused(&moving, &last));
    });
}

#[test]
fn fit_tracks_inputs() {
    let changes: [fn(&mut BackPanel); 20] = [
        |panel| panel.cx += 1.0,
        |panel| panel.cy += 1.0,
        |panel| panel.hw += 1.0,
        |panel| panel.hh += 1.0,
        |panel| panel.skew += 1.0,
        |panel| panel.add_open = 0.5,
        |panel| panel.embedded = !panel.embedded,
        |panel| panel.title = "Harbour".into(),
        |panel| panel.fields = Arc::default(),
        |panel| panel.tags = Arc::default(),
        |panel| panel.text = None,
        |panel| panel.transition = Some(CardTransition::Paused),
        |panel| panel.prepare = None,
        |panel| panel.overview_available = false,
        |panel| panel.static_img = false,
        |panel| panel.scene_properties = true,
        |panel| panel.reset_thumbnail = true,
        |panel| panel.revealable = false,
        |panel| panel.removal = RemovalAction::Unsubscribe,
        |panel| panel.locale = "fr-FR",
    ];
    crate::i18n::with_language("en-US", || {
        let last = fitted_stock();
        for (index, change) in changes.iter().enumerate() {
            let mut next = last.clone();
            change(&mut next);
            assert!(!reused(&next, &last), "change {index}");
        }
    });
}

#[test]
fn fit_tracks_direction() {
    let last = crate::i18n::with_language("en-US", fitted_stock);
    assert!(!crate::i18n::with_language("ar-SA", || reused(&last, &last)));
}
