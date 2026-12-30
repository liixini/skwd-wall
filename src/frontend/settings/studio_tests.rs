use super::*;
use crate::frontend::settings::test_source::{FakeSettingsSource, place_source as source};

const ORDER: [&str; 10] = [
    "Style",
    "Size and layout",
    "Placement",
    "Cards",
    "Previews",
    "Corners",
    "Background",
    "Opening",
    "Movement",
    "Card flip",
];

fn cfg(mode: Mode) -> FakeSettingsSource {
    FakeSettingsSource::default().with_text(sel::DISPLAY_MODE, mode.as_key())
}

fn built(cfg: &FakeSettingsSource) -> Vec<Card> {
    crate::i18n::with_language("en-US", || cards(&source(cfg)))
}

fn titles(cards: &[Card]) -> Vec<&str> {
    cards.iter().map(|card| card.title.as_str()).collect()
}

fn setting<'c>(cards: &'c [Card], path: &str) -> &'c Setting {
    cards
        .iter()
        .flat_map(|card| &card.settings)
        .find(|setting| setting.row.control.path() == Some(path))
        .expect("setting")
}

fn planned(mode: Mode) -> usize {
    let plan = style(mode);
    STYLE_CARD.lines.len() + lines(plan).count() + plan.corners.map_or(0, |_| 7)
}

#[test]
fn every_row_resolves() {
    for mode in Mode::ALL {
        let count: usize = built(&cfg(mode)).iter().map(|card| card.settings.len()).sum();
        assert_eq!(count, planned(mode), "{mode:?}");
    }
}

#[test]
fn cards_keep_keys() {
    for mode in Mode::ALL {
        for card in built(&cfg(mode)) {
            assert_eq!(
                card.title,
                crate::i18n::with_language("en-US", || tr(card.key)),
                "{mode:?}"
            );
        }
    }
}

#[test]
fn shared_card_order() {
    for mode in Mode::ALL {
        let cards = built(&cfg(mode));
        let shown: Vec<&str> =
            titles(&cards).into_iter().filter(|title| ORDER.contains(title)).collect();
        let mut sorted = shown.clone();
        sorted.sort_by_key(|title| ORDER.iter().position(|each| each == title));
        assert_eq!(shown, sorted, "{mode:?}");
    }
}

fn after_flip(mode: Mode) -> Vec<String> {
    let cards = built(&cfg(mode));
    let shown = titles(&cards);
    let at = shown.iter().position(|title| *title == "Card flip").expect("card flip");
    shown[at + 1..].iter().map(ToString::to_string).collect()
}

#[test]
fn style_cards_follow() {
    assert_eq!(
        after_flip(Mode::Sandy),
        ["Swapping wallpapers", "Sand", "Ring", "Speed and quality"]
    );
    assert_eq!(after_flip(Mode::Hand), ["How the cards are cut"]);
    for mode in Mode::ALL.into_iter().filter(|mode| !matches!(mode, Mode::Sandy | Mode::Hand)) {
        assert!(after_flip(mode).is_empty(), "{mode:?}");
    }
}

#[test]
fn depth_outlines_need_frame() {
    let bare = built(&cfg(Mode::Depth).with_flag(sel::DEPTH_SELECTION_FRAME, false));
    let reason = setting(&bare, sel::DEPTH_CARD_BORDER_WIDTH).reason.as_deref();
    assert_eq!(reason, Some("turn on Frame round the chosen one"));
    let framed = built(&cfg(Mode::Depth).with_flag(sel::DEPTH_SELECTION_FRAME, true));
    assert!(setting(&framed, sel::DEPTH_SELECTION_FRAME_WIDTH).reason.is_none());
}

#[test]
fn straight_corners_rest() {
    let cards = built(&cfg(Mode::Slices).with_text(corner_keys::SLICES.style, "straight"));
    assert_eq!(
        setting(&cards, corner_keys::SLICES.same).reason.as_deref(),
        Some("pick Round corners")
    );
    let size = setting(&cards, corner_keys::SLICES.all);
    assert_eq!(size.reason.as_deref(), Some("pick Round or Chamfered corners"));
    for path in corner_keys::SLICES.values {
        assert_eq!(setting(&cards, path).reason.as_deref(), Some("pick Round corners"));
    }
}

#[test]
fn round_corners_share() {
    let keys = corner_keys::GRID;
    let round = cfg(Mode::Grid).with_text(keys.style, "round").with_flag(keys.same, true);
    let cards = built(&round);
    let size = setting(&cards, keys.all);
    assert!(size.reason.is_none());
    for path in keys.values {
        let reason = setting(&cards, path).reason.as_deref();
        assert_eq!(reason, Some("turn off Same on every corner"));
    }
}

#[test]
fn separate_corners_open() {
    let keys = corner_keys::DEPTH;
    let each = cfg(Mode::Depth).with_text(keys.style, "round").with_flag(keys.same, false);
    let cards = built(&each);
    for path in keys.values {
        assert!(setting(&cards, path).reason.is_none());
    }
    let size = setting(&cards, keys.all);
    assert_eq!(size.reason.as_deref(), Some("turn on Same on every corner"));
}

#[test]
fn cut_corners_share() {
    let keys = corner_keys::COLLECTION;
    let cut = cfg(Mode::Collection).with_text(keys.style, "chamfered");
    let cards = built(&cut);
    assert!(setting(&cards, keys.all).reason.is_none());
    assert_eq!(setting(&cards, keys.same).reason.as_deref(), Some("pick Round corners"));
}

#[test]
fn wobble_gates_strength() {
    let still = built(&cfg(Mode::Slices).with_flag(sel::SLICE_WOBBLE, false));
    let reason = setting(&still, sel::SLICE_WOBBLE_STRENGTH).reason.as_deref();
    assert_eq!(reason, Some("turn on Wobble on hover"));
    let wobbly = built(&cfg(Mode::Slices).with_flag(sel::SLICE_WOBBLE, true));
    assert!(setting(&wobbly, sel::SLICE_WOBBLE_STRENGTH).reason.is_none());
}

#[test]
fn backdrop_gates_blur() {
    let plain = built(&cfg(Mode::Hand).with_flag(sel::HAND_BACKDROP, false));
    let reason = setting(&plain, sel::HAND_BACKDROP_BLUR).reason.as_deref();
    assert_eq!(reason, Some("turn on Blur behind the cards"));
}

#[test]
fn interface_size_global() {
    let cards = built(&cfg(Mode::Bias));
    let scale = setting(&cards, general::UI_SCALE);
    assert_eq!(scale.row.title, "Interface size");
    assert_eq!(scale.row.desc, "Scales everything, including text.");
    assert_eq!(scale.hint.as_deref(), Some("Scales everything, including text."));
}

fn opening(cfg: &FakeSettingsSource) -> Card {
    built(cfg).into_iter().find(|card| card.title == "Opening").expect("opening")
}

#[test]
fn speed_follows_pace() {
    for (pace, tier) in [
        ("fast", motion::FAST_MS),
        ("standard", motion::STANDARD_MS),
        ("slow", motion::SLOW_MS),
        ("", motion::STANDARD_MS),
    ] {
        let card = opening(&cfg(Mode::Slices).with_text(motion::LAUNCH_SPEED, pace));
        let titles: Vec<&str> =
            card.settings.iter().map(|setting| setting.row.title.as_str()).collect();
        assert_eq!(
            titles[..4],
            ["Opening animation", "Opening pace", "Opening speed", "Fade in from"]
        );
        let speed = &card.settings[2];
        assert_eq!(speed.row.control.path(), Some(tier), "{pace}");
        let paced = card.settings.iter().find(|setting| setting.row.title == "Opening pace");
        let paced = paced.expect("pace row");
        assert_eq!(paced.row.control.path(), Some(motion::LAUNCH_SPEED));
    }
}

fn paths(cards: &[Card], title: &str) -> Vec<String> {
    let card = cards.iter().find(|card| card.title == title).expect("topic");
    let rows = card.settings.iter().filter_map(|setting| setting.row.control.path());
    rows.map(str::to_owned).collect()
}

#[test]
fn opening_leads_shared() {
    let lead =
        [launch::ANIMATION, motion::LAUNCH_SPEED, motion::STANDARD_MS, general::OPEN_FADE_FROM];
    for mode in Mode::ALL {
        assert_eq!(paths(&built(&cfg(mode)), "Opening")[..4], lead, "{mode:?}");
    }
}

#[test]
fn flip_rows_per_mode() {
    let time = [sel::FLIP_DURATION_MS].as_slice();
    let turned = [sel::FLIP_DURATION_MS, sel::FLIP_SHADER, sel::FLIP_BACK_REVEAL].as_slice();
    let detail = [sel::FLIP_EFFECT, sel::FLIP_SHADER].as_slice();
    let whole = [sel::FLIP_EFFECT, sel::FLIP_DURATION_MS, sel::FLIP_SHADER, sel::FLIP_BACK_REVEAL];
    for mode in Mode::ALL {
        let wanted = match mode {
            Mode::Slices | Mode::Depth | Mode::Sandy => whole.as_slice(),
            Mode::Grid | Mode::Hex | Mode::Collection => detail,
            Mode::Hand => turned,
            Mode::Lighthouse | Mode::Crescents | Mode::Bias => time,
        };
        assert_eq!(paths(&built(&cfg(mode)), "Card flip"), wanted, "{mode:?}");
    }
}

#[test]
fn same_order_everywhere() {
    let shared = [
        motion::FILTER_SWAP_SPEED,
        sel::LIGHTHOUSE_SWAP,
        sel::BIAS_SWAP,
        motion::FAST_MS,
        motion::SLOW_MS,
    ];
    for mode in Mode::ALL {
        let rows = paths(&built(&cfg(mode)), "Movement");
        let found: Vec<usize> =
            shared.iter().filter_map(|key| rows.iter().position(|path| path == key)).collect();
        assert!(found.iter().copied().eq(0..found.len()), "{mode:?} {rows:?}");
        let titles = built(&cfg(mode));
        let previews = paths(&titles, "Previews");
        assert_eq!(previews[..2], [video::ENABLED, video::DELAY_MS], "{mode:?}");
        assert_eq!(previews.last().map(String::as_str), Some(sel::LIVE_PREVIEW), "{mode:?}");
    }
}

#[test]
fn arrangement_gates_curves() {
    let grid = |layout| built(&cfg(Mode::Grid).with_text(sel::GRID_LAYOUT, layout));
    let hex = |curve| built(&cfg(Mode::Hex).with_text(sel::HEX_CURVE, curve));
    for (cards, path, reason) in [
        (grid("uniform"), sel::GRID_STAGGER, Some("pick the Brick or Editorial arrangement")),
        (grid("brick"), sel::GRID_STAGGER, None),
        (grid("editorial"), sel::GRID_STAGGER, None),
        (grid("masonry"), sel::GRID_CYLINDER_BEND, Some("pick the Cylinder arrangement")),
        (grid("cylinder"), sel::GRID_CYLINDER_RADIUS, None),
        (hex("flat"), sel::HEX_ARC_INTENSITY_X10, Some("pick an Arrangement other than Plane")),
        (hex("s"), sel::HEX_ARC_INTENSITY_X10, None),
        (hex("arc"), sel::HEX_CURVE_FREQUENCY, Some("pick the Ribbon arrangement")),
        (hex("wave"), sel::HEX_CURVE_FREQUENCY, None),
        (hex("wave"), sel::HEX_ORBIT_RADIUS, Some("pick the Cylinder arrangement")),
    ] {
        assert_eq!(setting(&cards, path).reason.as_deref(), reason, "{path}");
    }
}

#[test]
fn frame_holds_slices() {
    let framed = built(&cfg(Mode::Slices).with_flag(sel::FRAME_ENABLED, true));
    let reason = setting(&framed, sel::SLICE_STAGE_X).reason.as_deref();
    assert_eq!(reason, Some("turn off Use its own frame"));
}

#[test]
fn hand_deals_moves() {
    let card = opening(&cfg(Mode::Hand));
    let names: Vec<&str> = card.settings.iter().map(|setting| setting.row.title.as_str()).collect();
    assert_eq!(names[names.len() - 5..], ["Corkscrew", "Cascade", "Shuffle", "Ribbon", "Spiral"]);
    let head = &card.settings[card.settings.len() - 5];
    assert_eq!(head.head.as_deref(), Some("Moves in the deal"));
    assert!(!opening(&cfg(Mode::Slices)).settings.iter().any(|setting| setting.head.is_some()));
}

#[test]
fn sandy_sizes_chosen() {
    let cards = built(&cfg(Mode::Sandy));
    let centre = setting(&cards, sel::SANDY_CENTER);
    assert_eq!(centre.row.title, "Height of the chosen one");
}

#[test]
fn frame_rows_gated() {
    let whole = |mode: Mode| mode.fullscreen() || matches!(mode, Mode::Sandy | Mode::Hand);
    for mode in Mode::ALL.into_iter().filter(|mode| whole(*mode)) {
        let rows = paths(&built(&cfg(mode)), "Placement");
        assert!(!rows.iter().any(|path| path == sel::FRAME_ENABLED), "{mode:?}");
    }
    for mode in Mode::ALL.into_iter().filter(|mode| !whole(*mode)) {
        let loose = built(&cfg(mode));
        let free = setting(&loose, sel::FRAME_ENABLED);
        assert_eq!((free.row.title.as_str(), free.reason.as_deref()), ("Use its own frame", None));
        for path in [sel::FRAME_X, sel::FRAME_Y, sel::FRAME_WIDTH, sel::FRAME_HEIGHT] {
            let reason = setting(&loose, path).reason.as_deref();
            assert_eq!(reason, Some("turn on Use its own frame"), "{mode:?} {path}");
        }
        let framed = built(&cfg(mode).with_flag(sel::FRAME_ENABLED, true));
        assert!(setting(&framed, sel::FRAME_X).reason.is_none(), "{mode:?}");
    }
}

#[test]
fn reset_keeps_globals() {
    let paths = resettable(&cfg(Mode::Slices));
    assert!(paths.contains(&sel::EXPANDED_WIDTH));
    assert!(paths.contains(&skwd_config::corners::SLICES.style));
    let globals = [
        sel::DISPLAY_MODE,
        general::UI_SCALE,
        system::MONITOR,
        super::super::PREMADE_KEY,
        sel::SHOW_TYPE_BADGES,
        sel::LIVE_PREVIEW,
        sel::FLIP_EFFECT,
        sel::FLIP_DURATION_MS,
        keys::video_preview::ENABLED,
        keys::motion::FAST_MS,
        keys::launch::ANIMATION,
    ];
    for global in globals {
        assert!(!paths.contains(&global), "{global}");
    }
}

#[test]
fn quality_rows_step() {
    let cards = built(&cfg(Mode::Sandy));
    for path in [sel::SANDY_GRAIN, sel::SANDY_RES_SCALE, sel::SANDY_LOD] {
        assert_eq!(setting(&cards, path).shape, Shape::Stepper, "{path}");
    }
    assert_eq!(setting(&cards, sel::SANDY_DURATION).shape, Shape::Ruled);
}
