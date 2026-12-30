use crate::contracts::picker::{
    BiasExit, BiasOrigin, BiasSwap, CrescentsExit, LighthouseEdge, LighthouseExit, LighthouseLook,
    LighthousePreview, LighthouseScroll, LighthouseSlices, LighthouseSwap,
};
use crate::contracts::settings::borders::{self, BorderKeys};
use crate::contracts::settings::corners::{self, CornerKeys};
use crate::contracts::settings::{
    EFFECT_NAMES, FilterBarVisibility, GraphicsTier, SHOW_SORT_PREFIX, SHOW_TYPE_PREFIX, keys,
};
use crate::domain::input::{InputAction, InputMap};
use crate::i18n::{settings_sand_meter_detail, tr, tr_args};

use super::super::corners as corner;
use super::super::folio::default_text;
use super::super::folio::number_editor::DEGREES;
use super::super::tables::motion_speed_options;
use super::builder::{folder_dropdown_options, type_chip_label};
use super::{ActionId, Builder, Control};

const PIXELS: &str = "px";
const PERCENT: &str = "%";
const TIMES: &str = "x";
const HIDDEN_DESC: &str = "settings-filter-visibility-hidden-desc";
const UNBOUND_DESC: &str = "settings-filter-visibility-hidden-unbound-desc";
const LIGHTHOUSE: &str = crate::contracts::picker::Mode::Lighthouse.as_key();
const LIGHTHOUSE_LABEL: &str = "settings-selector-mode-lighthouse";
const CRESCENTS: &str = crate::contracts::picker::Mode::Crescents.as_key();
const CRESCENTS_LABEL: &str = "settings-selector-mode-crescents";
const BIAS: &str = crate::contracts::picker::Mode::Bias.as_key();
const BAR_STYLE_LABEL: &str = "settings-selector-bar-style-label";
const BAR_STYLE_DESC: &str = "settings-selector-bar-style-desc";
const BAR_STYLE_PANEL_DESC: &str = "settings-selector-bar-style-panel-desc";
pub(in crate::frontend::settings) const BAR_STYLE_INHERIT: &str = "inherit";
const FACETS_STYLE: &str = "settings-filter-visual-style-facets";
const SENTENCE_STYLE: &str = "settings-filter-visual-style-sentence";
const BIAS_LABEL: &str = "settings-selector-mode-bias";
const BIAS_SWAP: &str = "settings-selector-bias-swap-label";
const BIAS_SWAP_WORDS: [(&str, &str, &str); 4] = [
    (
        BiasSwap::Close.as_key(),
        "settings-selector-bias-swap-close",
        "settings-selector-bias-swap-close-desc",
    ),
    (
        BiasSwap::Sweep.as_key(),
        "settings-selector-bias-swap-sweep",
        "settings-selector-bias-swap-sweep-desc",
    ),
    (
        BiasSwap::Relay.as_key(),
        "settings-selector-bias-swap-relay",
        "settings-selector-bias-swap-relay-desc",
    ),
    (
        BiasSwap::Ripple.as_key(),
        "settings-selector-bias-swap-ripple",
        "settings-selector-bias-swap-ripple-desc",
    ),
];
const EXIT_HOME: &str = "settings-selector-exit-home";
const EXIT_PICKER: &str = "settings-selector-exit-picker";
const EXIT_PICKER_DESC: &str = "settings-selector-exit-picker-desc";
const BIAS_EXIT: &str = "settings-selector-bias-exit-label";
const BIAS_EXIT_WORDS: [(&str, &str, &str); 5] = [
    (BiasExit::Home.as_key(), EXIT_HOME, "settings-selector-bias-exit-home-desc"),
    (BiasExit::Picker.as_key(), EXIT_PICKER, EXIT_PICKER_DESC),
    (
        BiasExit::Retreat.as_key(),
        "settings-selector-bias-exit-retreat",
        "settings-selector-bias-exit-retreat-desc",
    ),
    (
        BiasExit::Cascade.as_key(),
        "settings-selector-bias-exit-cascade",
        "settings-selector-bias-exit-cascade-desc",
    ),
    (
        BiasExit::Pass.as_key(),
        "settings-selector-bias-exit-pass",
        "settings-selector-bias-exit-pass-desc",
    ),
];
const BIAS_ORIGIN: &str = "settings-selector-bias-origin-label";
const BIAS_ORIGIN_WORDS: [(&str, &str, &str); 8] = [
    (
        BiasOrigin::BottomRight.as_key(),
        "settings-selector-bias-origin-bottom-right",
        "settings-selector-bias-origin-bottom-right-desc",
    ),
    (
        BiasOrigin::BottomLeft.as_key(),
        "settings-selector-bias-origin-bottom-left",
        "settings-selector-bias-origin-bottom-left-desc",
    ),
    (
        BiasOrigin::TopLeft.as_key(),
        "settings-selector-bias-origin-top-left",
        "settings-selector-bias-origin-top-left-desc",
    ),
    (
        BiasOrigin::TopRight.as_key(),
        "settings-selector-bias-origin-top-right",
        "settings-selector-bias-origin-top-right-desc",
    ),
    (
        BiasOrigin::Right.as_key(),
        "settings-selector-bias-origin-right",
        "settings-selector-bias-origin-right-desc",
    ),
    (
        BiasOrigin::Left.as_key(),
        "settings-selector-bias-origin-left",
        "settings-selector-bias-origin-left-desc",
    ),
    (
        BiasOrigin::Top.as_key(),
        "settings-selector-bias-origin-top",
        "settings-selector-bias-origin-top-desc",
    ),
    (
        BiasOrigin::Bottom.as_key(),
        "settings-selector-bias-origin-bottom",
        "settings-selector-bias-origin-bottom-desc",
    ),
];
const CRESCENTS_PREVIEW: &str = "settings-selector-crescents-preview-label";
const CRESCENTS_PREVIEW_WORDS: [(&str, &str, &str); 2] = [
    (
        LighthousePreview::Selection.as_key(),
        "settings-selector-crescents-preview-selection",
        "settings-selector-crescents-preview-selection-desc",
    ),
    (
        LighthousePreview::Everything.as_key(),
        "settings-selector-crescents-preview-everything",
        "settings-selector-crescents-preview-everything-desc",
    ),
];
const CRESCENTS_EXIT: &str = "settings-selector-crescents-exit-label";
const CRESCENTS_EXIT_WORDS: [(&str, &str, &str); 3] = [
    (CrescentsExit::Home.as_key(), EXIT_HOME, "settings-selector-crescents-exit-home-desc"),
    (CrescentsExit::Picker.as_key(), EXIT_PICKER, EXIT_PICKER_DESC),
    (
        CrescentsExit::Inward.as_key(),
        "settings-selector-crescents-exit-inward",
        "settings-selector-crescents-exit-inward-desc",
    ),
];
const BORDER_WORDS: [[&str; 2]; 2] = [
    ["settings-selector-card-border-label", "settings-selector-card-border-desc"],
    ["settings-selector-selected-border-label", "settings-selector-selected-border-desc"],
];
const LIGHTHOUSE_BORDER_WORDS: [[&str; 2]; 2] = [
    ["settings-selector-lighthouse-seam-label", "settings-selector-lighthouse-seam-desc"],
    ["settings-selector-lighthouse-frame-label", "settings-selector-lighthouse-frame-desc"],
];
const LIGHTHOUSE_EDGE: [&str; 2] =
    ["settings-selector-lighthouse-edge-label", "settings-selector-lighthouse-edge-desc"];
const LIGHTHOUSE_EDGES: [(LighthouseEdge, &str); 4] = [
    (LighthouseEdge::Bottom, "settings-selector-lighthouse-edge-bottom"),
    (LighthouseEdge::Top, "settings-selector-lighthouse-edge-top"),
    (LighthouseEdge::Left, "settings-selector-lighthouse-edge-left"),
    (LighthouseEdge::Right, "settings-selector-lighthouse-edge-right"),
];
const LIGHTHOUSE_SLICES: &str = "settings-selector-lighthouse-slices-label";
const LIGHTHOUSE_SLICE_WORDS: [(&str, &str, &str); 3] = [
    (
        LighthouseSlices::Wide.as_key(),
        "settings-selector-lighthouse-slices-wide",
        "settings-selector-lighthouse-slices-wide-desc",
    ),
    (
        LighthouseSlices::Few.as_key(),
        "settings-selector-lighthouse-slices-few",
        "settings-selector-lighthouse-slices-few-desc",
    ),
    (
        LighthouseSlices::Even.as_key(),
        "settings-selector-lighthouse-slices-even",
        "settings-selector-lighthouse-slices-even-desc",
    ),
];

const LIGHTHOUSE_SCROLL: &str = "settings-selector-lighthouse-scroll-label";
const LIGHTHOUSE_SCROLL_WORDS: [(&str, &str, &str); 4] = [
    (
        LighthouseScroll::Steps.as_key(),
        "settings-selector-lighthouse-scroll-steps",
        "settings-selector-lighthouse-scroll-steps-desc",
    ),
    (
        LighthouseScroll::Silk.as_key(),
        "settings-selector-lighthouse-scroll-silk",
        "settings-selector-lighthouse-scroll-silk-desc",
    ),
    (
        LighthouseScroll::Coast.as_key(),
        "settings-selector-lighthouse-scroll-coast",
        "settings-selector-lighthouse-scroll-coast-desc",
    ),
    (
        LighthouseScroll::Cog.as_key(),
        "settings-selector-lighthouse-scroll-cog",
        "settings-selector-lighthouse-scroll-cog-desc",
    ),
];

const LIGHTHOUSE_LOOK: &str = "settings-selector-lighthouse-look-label";
const LIGHTHOUSE_LOOK_WORDS: [(&str, &str, &str); 4] = [
    (
        LighthouseLook::Plain.as_key(),
        "settings-selector-lighthouse-look-plain",
        "settings-selector-lighthouse-look-plain-desc",
    ),
    (
        LighthouseLook::Whip.as_key(),
        "settings-selector-lighthouse-look-whip",
        "settings-selector-lighthouse-look-whip-desc",
    ),
    (
        LighthouseLook::Cascade.as_key(),
        "settings-selector-lighthouse-look-cascade",
        "settings-selector-lighthouse-look-cascade-desc",
    ),
    (
        LighthouseLook::WhipCascade.as_key(),
        "settings-selector-lighthouse-look-whip-cascade",
        "settings-selector-lighthouse-look-whip-cascade-desc",
    ),
];

const LIGHTHOUSE_SWAP: &str = "settings-selector-lighthouse-swap-label";
const LIGHTHOUSE_SWAP_WORDS: [(&str, &str, &str); 3] = [
    (
        LighthouseSwap::Classic.as_key(),
        "settings-selector-lighthouse-swap-classic",
        "settings-selector-lighthouse-swap-classic-desc",
    ),
    (
        LighthouseSwap::Page.as_key(),
        "settings-selector-lighthouse-swap-page",
        "settings-selector-lighthouse-swap-page-desc",
    ),
    (
        LighthouseSwap::Grow.as_key(),
        "settings-selector-lighthouse-swap-grow",
        "settings-selector-lighthouse-swap-grow-desc",
    ),
];

const LIGHTHOUSE_EXIT: &str = "settings-selector-lighthouse-exit-label";
const LIGHTHOUSE_EXIT_WORDS: [(&str, &str, &str); 5] = [
    (LighthouseExit::Home.as_key(), EXIT_HOME, "settings-selector-lighthouse-exit-home-desc"),
    (LighthouseExit::Picker.as_key(), EXIT_PICKER, EXIT_PICKER_DESC),
    (
        LighthouseExit::Lamp.as_key(),
        "settings-selector-lighthouse-exit-lamp",
        "settings-selector-lighthouse-exit-lamp-desc",
    ),
    (
        LighthouseExit::Louvre.as_key(),
        "settings-selector-lighthouse-exit-louvre",
        "settings-selector-lighthouse-exit-louvre-desc",
    ),
    (
        LighthouseExit::Tumblers.as_key(),
        "settings-selector-lighthouse-exit-tumblers",
        "settings-selector-lighthouse-exit-tumblers-desc",
    ),
];

const LIGHTHOUSE_PREVIEW: &str = "settings-selector-lighthouse-preview-label";
const LIGHTHOUSE_PREVIEW_WORDS: [(&str, &str, &str); 2] = [
    (
        LighthousePreview::Selection.as_key(),
        "settings-selector-lighthouse-preview-selection",
        "settings-selector-lighthouse-preview-selection-desc",
    ),
    (
        LighthousePreview::Everything.as_key(),
        "settings-selector-lighthouse-preview-everything",
        "settings-selector-lighthouse-preview-everything-desc",
    ),
];

fn corner_rows(builder: &mut Builder<'_>, keys: &CornerKeys) {
    let words = corner::words(corner::style(builder.cfg, keys));
    builder.dropdown(tr(corner::STYLE_TITLE), "", keys.style, &corner::options());
    builder.toggle(tr(corner::SAME_TITLE), tr(words.hint), keys.same);
    builder.num(tr(words.all), "", keys.all, PIXELS);
    for (path, label) in keys.values.iter().zip(words.corners) {
        builder.num(tr(label), "", path, PIXELS);
    }
}

fn border_rows(builder: &mut Builder<'_>, keys: &BorderKeys, words: [[&'static str; 2]; 2]) {
    for ([label, desc], width) in words.into_iter().zip([keys.card, keys.selected]) {
        builder.num_setting(tr(label), tr(desc), width, PIXELS);
    }
}

fn lighthouse_rows(builder: &mut Builder<'_>) {
    let cfg = builder.cfg;
    let edge = LighthouseEdge::from_key(&cfg.text(keys::selector::LIGHTHOUSE_EDGE));
    builder.chips_current(
        tr(LIGHTHOUSE_EDGE[0]),
        tr(LIGHTHOUSE_EDGE[1]),
        keys::selector::LIGHTHOUSE_EDGE,
        LIGHTHOUSE_EDGES
            .iter()
            .map(|(edge, label)| (edge.as_key().to_string(), tr(label).to_string()))
            .collect(),
        edge.as_key().to_string(),
    );
    let slices = LighthouseSlices::from_key(&cfg.text(keys::selector::LIGHTHOUSE_SLICES));
    worded_chips(
        builder,
        [LIGHTHOUSE_SLICES, keys::selector::LIGHTHOUSE_SLICES],
        &LIGHTHOUSE_SLICE_WORDS,
        slices as usize,
    );
    let scroll = LighthouseScroll::from_key(&cfg.text(keys::selector::LIGHTHOUSE_SCROLL));
    worded_chips(
        builder,
        [LIGHTHOUSE_SCROLL, keys::selector::LIGHTHOUSE_SCROLL],
        &LIGHTHOUSE_SCROLL_WORDS,
        scroll as usize,
    );
    let look = LighthouseLook::from_key(&cfg.text(keys::selector::LIGHTHOUSE_LOOK));
    worded_chips(
        builder,
        [LIGHTHOUSE_LOOK, keys::selector::LIGHTHOUSE_LOOK],
        &LIGHTHOUSE_LOOK_WORDS,
        look as usize,
    );
    let swap = LighthouseSwap::from_key(&cfg.text(keys::selector::LIGHTHOUSE_SWAP));
    worded_chips(
        builder,
        [LIGHTHOUSE_SWAP, keys::selector::LIGHTHOUSE_SWAP],
        &LIGHTHOUSE_SWAP_WORDS,
        swap as usize,
    );
    let exit = LighthouseExit::from_key(&cfg.text(keys::selector::LIGHTHOUSE_EXIT));
    worded_chips(
        builder,
        [LIGHTHOUSE_EXIT, keys::selector::LIGHTHOUSE_EXIT],
        &LIGHTHOUSE_EXIT_WORDS,
        exit as usize,
    );
    let preview = LighthousePreview::from_key(&cfg.text(keys::selector::LIGHTHOUSE_PREVIEW));
    worded_chips(
        builder,
        [LIGHTHOUSE_PREVIEW, keys::selector::LIGHTHOUSE_PREVIEW],
        &LIGHTHOUSE_PREVIEW_WORDS,
        preview as usize,
    );
    border_rows(builder, &borders::LIGHTHOUSE, LIGHTHOUSE_BORDER_WORDS);
}

fn bar_style_row(builder: &mut Builder<'_>, mode: crate::contracts::picker::Mode) {
    use crate::contracts::picker::Mode;
    let desc = if mode == Mode::Lighthouse { BAR_STYLE_PANEL_DESC } else { BAR_STYLE_DESC };
    builder.dropdown(
        tr(BAR_STYLE_LABEL),
        tr(desc),
        mode.bar_style_key(),
        &[
            (BAR_STYLE_INHERIT, tr("settings-selector-bar-style-inherit")),
            (Mode::Slices.as_key(), tr("settings-filter-visual-style-slices")),
            (Mode::Hex.as_key(), tr("settings-filter-visual-style-hex")),
            (Mode::Grid.as_key(), tr("settings-filter-visual-style-wall")),
            (crate::contracts::picker::BAR_FACETS, tr(FACETS_STYLE)),
            (crate::contracts::picker::BAR_SENTENCE, tr(SENTENCE_STYLE)),
        ],
    );
}

fn bias_rows(builder: &mut Builder<'_>) {
    let cfg = builder.cfg;
    let swap = BiasSwap::from_key(&cfg.text(keys::selector::BIAS_SWAP));
    worded_chips(builder, [BIAS_SWAP, keys::selector::BIAS_SWAP], &BIAS_SWAP_WORDS, swap as usize);
    let exit = BiasExit::from_key(&cfg.text(keys::selector::BIAS_EXIT));
    worded_chips(builder, [BIAS_EXIT, keys::selector::BIAS_EXIT], &BIAS_EXIT_WORDS, exit as usize);
    let origin = BiasOrigin::from_key(&cfg.text(keys::selector::BIAS_ORIGIN));
    let path = [BIAS_ORIGIN, keys::selector::BIAS_ORIGIN];
    worded_chips(builder, path, &BIAS_ORIGIN_WORDS, origin as usize);
}

fn worded_chips(
    builder: &mut Builder<'_>,
    [label, path]: [&'static str; 2],
    words: &[(&'static str, &'static str, &'static str)],
    picked: usize,
) {
    let (current, _, desc) = words[picked];
    let options =
        words.iter().map(|(key, name, _)| (key.to_string(), tr(name).to_string())).collect();
    builder.chips_current(tr(label), tr(desc), path, options, current.to_string());
}

fn hidden_desc(map: &InputMap) -> String {
    let triggers = map.triggers(InputAction::FilterBar);
    if triggers.is_empty() {
        return tr(UNBOUND_DESC).to_string();
    }
    tr_args!(HIDDEN_DESC, binding => default_text(triggers))
}

pub(super) fn tab_selector(builder: &mut Builder<'_>) {
    let mode = builder.cfg.display_mode();
    selector_cards(builder, &mode);
}

struct Gated {
    label: &'static str,
    desc: &'static str,
    path: &'static str,
    unit: &'static str,
}

const HEX_INTENSITY: Gated = Gated {
    label: "settings-selector-hex-intensity-label",
    desc: "settings-selector-hex-intensity-desc",
    path: keys::selector::HEX_ARC_INTENSITY_X10,
    unit: "",
};
const HEX_WAVES: Gated = Gated {
    label: "settings-selector-hex-waves-label",
    desc: "settings-selector-hex-waves-desc",
    path: keys::selector::HEX_CURVE_FREQUENCY,
    unit: TIMES,
};
const HEX_ORBIT: Gated = Gated {
    label: "settings-selector-hex-orbit-radius-label",
    desc: "settings-selector-hex-orbit-radius-desc",
    path: keys::selector::HEX_ORBIT_RADIUS,
    unit: PIXELS,
};
const WALL_STAGGER: Gated = Gated {
    label: "settings-selector-grid-stagger-label",
    desc: "settings-selector-grid-stagger-desc",
    path: keys::selector::GRID_STAGGER,
    unit: PERCENT,
};
const WALL_BEND: Gated = Gated {
    label: "settings-selector-grid-bend-label",
    desc: "settings-selector-grid-bend-desc",
    path: keys::selector::GRID_CYLINDER_BEND,
    unit: PERCENT,
};
const WALL_RADIUS: Gated = Gated {
    label: "settings-selector-grid-cylinder-radius-label",
    desc: "settings-selector-grid-cylinder-radius-desc",
    path: keys::selector::GRID_CYLINDER_RADIUS,
    unit: PIXELS,
};

fn gated(builder: &mut Builder<'_>, row: &Gated) {
    builder.num(tr(row.label), tr(row.desc), row.path, row.unit);
}

pub(super) fn selector_gated(builder: &mut Builder<'_>) {
    builder.card(crate::i18n::text("settings-selector-composition-card"), "");
    for row in [&HEX_INTENSITY, &HEX_WAVES, &HEX_ORBIT, &WALL_STAGGER, &WALL_BEND, &WALL_RADIUS] {
        gated(builder, row);
    }
    border_rows(builder, &borders::DEPTH, BORDER_WORDS);
}

pub(super) fn selector_cards(builder: &mut Builder<'_>, mode: &str) {
    let cfg = builder.cfg;
    builder.card(crate::i18n::text("settings-selector-layout-card"), "");
    builder.dropdown(
        tr("settings-selector-start-position-label"),
        tr("settings-selector-start-position-desc"),
        keys::selector::START_POSITION,
        &[
            ("beginning", tr("settings-selector-start-position-beginning")),
            ("applied", tr("settings-selector-start-position-applied")),
            ("browsing", tr("settings-selector-start-position-browsing")),
        ],
    );
    builder.toggle(
        tr("settings-selector-open-on-current-label"),
        tr("settings-selector-open-on-current-desc"),
        keys::selector::OPEN_ON_CURRENT,
    );
    builder.toggle(
        tr("settings-selector-loop-around-label"),
        tr("settings-selector-loop-around-desc"),
        keys::selector::LOOP_AROUND,
    );
    let display_mode = crate::contracts::picker::Mode::from_key(mode).as_key();
    builder.row(
        tr("settings-selector-display-mode-label"),
        tr("settings-selector-display-mode-desc"),
        Control::Chips {
            path: keys::selector::DISPLAY_MODE.to_string(),
            options: crate::contracts::picker::Mode::ALL
                .iter()
                .map(|mode| (mode.as_key().to_string(), tr(mode_label_key(*mode)).to_string()))
                .collect(),
            current: display_mode.to_string(),
            disabled: Vec::new(),
            background: None,
        },
    );
    let filter_speed = match cfg.text(keys::motion::FILTER_SWAP_SPEED).as_str() {
        "fast" | "standard" | "slow" => cfg.text(keys::motion::FILTER_SWAP_SPEED),
        _ => String::from("slow"),
    };
    builder.dropdown_cur(
        tr("settings-selector-filter-motion-label"),
        tr("settings-selector-filter-motion-desc"),
        keys::motion::FILTER_SWAP_SPEED,
        &motion_speed_options(),
        filter_speed,
    );
    builder.card(crate::i18n::text("settings-selector-live-preview-card"), "");
    builder.toggle(
        tr("settings-selector-live-preview-label"),
        tr("settings-selector-live-preview-desc"),
        keys::selector::LIVE_PREVIEW,
    );
    builder.toggle_default_true(
        tr("settings-selector-type-badges-label"),
        tr("settings-selector-type-badges-desc"),
        keys::selector::SHOW_TYPE_BADGES,
    );
    match mode {
        LIGHTHOUSE => {
            builder
                .card(crate::i18n::text(LIGHTHOUSE_LABEL), tr("settings-selector-lighthouse-desc"));
            lighthouse_rows(builder);
        }
        CRESCENTS => {
            builder
                .card(crate::i18n::text(CRESCENTS_LABEL), tr("settings-selector-crescents-desc"));
            let preview = LighthousePreview::from_key(&cfg.text(keys::selector::CRESCENTS_PREVIEW));
            worded_chips(
                builder,
                [CRESCENTS_PREVIEW, keys::selector::CRESCENTS_PREVIEW],
                &CRESCENTS_PREVIEW_WORDS,
                preview as usize,
            );
            let exit = CrescentsExit::from_key(&cfg.text(keys::selector::CRESCENTS_EXIT));
            worded_chips(
                builder,
                [CRESCENTS_EXIT, keys::selector::CRESCENTS_EXIT],
                &CRESCENTS_EXIT_WORDS,
                exit as usize,
            );
        }
        BIAS => {
            builder.card(crate::i18n::text(BIAS_LABEL), tr("settings-selector-bias-desc"));
            bias_rows(builder);
        }
        "depth" => {
            builder.card(
                crate::i18n::text("settings-selector-depth-card"),
                tr("settings-selector-depth-desc"),
            );
            builder.num(
                tr("settings-selector-depth-height-label"),
                tr("settings-selector-depth-height-desc"),
                keys::selector::DEPTH_HEIGHT,
                "px",
            );
            builder.num(
                tr("settings-selector-depth-width-label"),
                tr("settings-selector-depth-width-desc"),
                keys::selector::DEPTH_WIDTH_PX,
                "px",
            );
            builder.num(
                tr("settings-selector-depth-spacing-label"),
                tr("settings-selector-depth-spacing-desc"),
                keys::selector::DEPTH_SPACING_PX,
                "px",
            );
            builder.num(
                tr("settings-selector-depth-count-label"),
                tr("settings-selector-depth-count-desc"),
                keys::selector::DEPTH_COUNT,
                "",
            );
            builder.num(
                tr("settings-selector-depth-falloff-label"),
                tr("settings-selector-depth-falloff-desc"),
                keys::selector::DEPTH_FALLOFF_FACTOR,
                "",
            );
            builder.num(
                tr("settings-selector-depth-skew-label"),
                tr("settings-selector-depth-skew-desc"),
                keys::selector::DEPTH_SKEW,
                "px",
            );
            builder.num(
                tr("settings-selector-depth-speed-label"),
                tr("settings-selector-depth-speed-desc"),
                keys::selector::DEPTH_NAVIGATION_MS,
                "ms",
            );
            builder.toggle(
                tr("settings-selector-depth-frame-label"),
                tr("settings-selector-depth-frame-desc"),
                keys::selector::DEPTH_SELECTION_FRAME,
            );
            if builder.cfg.flag(keys::selector::DEPTH_SELECTION_FRAME) {
                border_rows(builder, &borders::DEPTH, BORDER_WORDS);
            }
            builder.toggle(
                tr("settings-selector-shadows-label"),
                tr("settings-selector-shadows-desc"),
                keys::selector::DEPTH_SHADOWS,
            );
            corner_rows(builder, &corners::DEPTH);
        }
        "collection" => {
            builder.card(
                crate::i18n::text("settings-selector-mode-collection"),
                tr("settings-selector-collection-desc"),
            );
            builder.num(
                tr("settings-selector-collection-size-label"),
                tr("settings-selector-collection-size-desc"),
                keys::selector::COLLECTION_SIZE,
                "%",
            );
            builder.num(
                tr("settings-selector-collection-spacing-label"),
                tr("settings-selector-collection-spacing-desc"),
                keys::selector::COLLECTION_SPACING,
                "%",
            );
            builder.num(
                tr("settings-selector-collection-count-label"),
                tr("settings-selector-collection-count-desc"),
                keys::selector::COLLECTION_COUNT,
                "",
            );
            builder.num(
                tr("settings-selector-collection-tilt-label"),
                tr("settings-selector-collection-tilt-desc"),
                keys::selector::COLLECTION_TILT,
                DEGREES,
            );
            builder.num(
                tr("settings-selector-collection-speed-label"),
                tr("settings-selector-collection-speed-desc"),
                keys::selector::COLLECTION_SPEED,
                "%",
            );
            border_rows(builder, &borders::COLLECTION, BORDER_WORDS);
            corner_rows(builder, &corners::COLLECTION);
        }
        "hex" => {
            builder.card(
                crate::i18n::text("settings-selector-composition-card"),
                tr("settings-selector-composition-card-desc-hex"),
            );
            builder.toggle(
                tr("settings-selector-parallax-label"),
                tr("settings-selector-parallax-desc"),
                keys::selector::HEX_PARALLAX,
            );
            builder.chips(
                tr("settings-selector-hex-curve-label"),
                tr("settings-selector-hex-curve-desc"),
                keys::selector::HEX_CURVE,
                &[
                    ("flat", tr("settings-selector-hex-curve-flat")),
                    ("arc", tr("settings-selector-hex-curve-arc")),
                    ("wave", tr("settings-selector-hex-curve-wave")),
                    ("s", tr("settings-selector-hex-curve-s")),
                    ("cylinder", tr("settings-selector-hex-curve-cylinder")),
                ],
            );
            builder.chips(
                tr("settings-selector-hex-shape-label"),
                tr("settings-selector-hex-shape-desc"),
                keys::selector::HEX_SHAPE,
                &[
                    ("triangle", tr("settings-selector-hex-shape-triangle")),
                    ("hexagon", tr("settings-selector-hex-shape-hexagon")),
                    ("diamond", tr("settings-selector-hex-shape-diamond")),
                    ("rhombus", tr("settings-selector-hex-shape-rhombus")),
                ],
            );
            let curve = cfg.text(keys::selector::HEX_CURVE);
            if curve != "flat" {
                gated(builder, &HEX_INTENSITY);
            }
            if curve == "wave" {
                gated(builder, &HEX_WAVES);
            }
            if curve == "cylinder" {
                gated(builder, &HEX_ORBIT);
            }
            builder.num(tr("settings-selector-hex-rows-label"), "", keys::selector::HEX_ROWS, "");
            builder.num(tr("settings-selector-hex-cols-label"), "", keys::selector::HEX_COLS, "");
            builder.card(
                crate::i18n::text("settings-selector-cells-card"),
                tr("settings-selector-cells-card-desc"),
            );
            builder.num(
                tr("settings-selector-hex-cell-size-label"),
                "",
                keys::selector::HEX_RADIUS,
                "px",
            );
            builder.num(
                tr("settings-selector-hex-gap-x-label"),
                "",
                keys::selector::HEX_GAP_X,
                "px",
            );
            builder.num(
                tr("settings-selector-hex-gap-y-label"),
                "",
                keys::selector::HEX_GAP_Y,
                "px",
            );
            border_rows(builder, &borders::HEX, BORDER_WORDS);
        }
        "wall" | "grid" => {
            builder.card(
                crate::i18n::text("settings-selector-composition-card"),
                tr("settings-selector-composition-card-desc-wall"),
            );
            builder.chips(
                tr("settings-selector-wall-mode-label"),
                tr("settings-selector-wall-mode-desc"),
                keys::selector::GRID_LAYOUT,
                &[
                    ("uniform", tr("settings-selector-wall-mode-uniform")),
                    ("brick", tr("settings-selector-wall-mode-brick")),
                    ("masonry", tr("settings-selector-wall-mode-masonry")),
                    ("justified", tr("settings-selector-wall-mode-justified")),
                    ("editorial", tr("settings-selector-wall-mode-editorial")),
                    ("cylinder", tr("settings-selector-wall-mode-cylinder")),
                ],
            );
            builder.num(
                tr("settings-selector-grid-columns-label"),
                "",
                keys::selector::GRID_COLUMNS,
                "",
            );
            builder.num(tr("settings-selector-grid-rows-label"), "", keys::selector::GRID_ROWS, "");
            let wall_mode = cfg.text(keys::selector::GRID_LAYOUT);
            if matches!(wall_mode.as_str(), "brick" | "editorial") {
                gated(builder, &WALL_STAGGER);
            }
            if wall_mode == "cylinder" {
                gated(builder, &WALL_BEND);
                gated(builder, &WALL_RADIUS);
            }
            builder.card(
                crate::i18n::text("settings-selector-cards-card"),
                tr("settings-selector-cards-card-desc"),
            );
            builder.num(
                tr("settings-selector-card-width-label"),
                "",
                keys::selector::GRID_THUMB_WIDTH,
                "px",
            );
            builder.num(
                tr("settings-selector-card-height-label"),
                "",
                keys::selector::GRID_THUMB_HEIGHT,
                "px",
            );
            builder.num(
                tr("settings-selector-grid-gap-x-label"),
                tr("settings-selector-grid-gap-x-desc"),
                keys::selector::GRID_GAP_X,
                "px",
            );
            builder.num(
                tr("settings-selector-grid-gap-y-label"),
                tr("settings-selector-grid-gap-y-desc"),
                keys::selector::GRID_GAP_Y,
                "px",
            );
            border_rows(builder, &borders::GRID, BORDER_WORDS);
            corner_rows(builder, &corners::GRID);
        }
        "hand" => {
            builder.card(
                crate::i18n::text("settings-selector-hand-card"),
                tr("settings-selector-hand-card-desc"),
            );
            builder.chips(
                tr("settings-selector-hand-move-label"),
                tr("settings-selector-hand-move-desc"),
                keys::selector::HAND_MOVE,
                &[
                    ("cycle", tr("settings-selector-hand-move-cycle")),
                    ("random", tr("settings-selector-hand-move-random")),
                ],
            );
            for (key, label) in [
                (keys::selector::HAND_MOVE_CORKSCREW, "settings-selector-hand-move-corkscrew"),
                (keys::selector::HAND_MOVE_CASCADE, "settings-selector-hand-move-cascade"),
                (keys::selector::HAND_MOVE_SHUFFLE, "settings-selector-hand-move-shuffle"),
                (keys::selector::HAND_MOVE_RIBBON, "settings-selector-hand-move-ribbon"),
                (keys::selector::HAND_MOVE_SPIRAL, "settings-selector-hand-move-spiral"),
            ] {
                builder.toggle_default_true(tr(label), "", key);
            }
            builder.num(
                tr("settings-selector-hand-count-label"),
                tr("settings-selector-hand-count-desc"),
                keys::selector::HAND_COUNT,
                "",
            );
            builder.num(
                tr("settings-selector-hand-card-width-label"),
                "",
                keys::selector::HAND_CARD_WIDTH,
                "px",
            );
            builder.num(
                tr("settings-selector-hand-card-height-label"),
                "",
                keys::selector::HAND_CARD_HEIGHT,
                "px",
            );
            builder.num(
                tr("settings-selector-hand-spread-label"),
                tr("settings-selector-hand-spread-desc"),
                keys::selector::HAND_SPREAD,
                "px",
            );
            builder.num(
                tr("settings-selector-hand-fan-angle-label"),
                tr("settings-selector-hand-fan-angle-desc"),
                keys::selector::HAND_FAN_ANGLE,
                DEGREES,
            );
            builder.num(
                tr("settings-selector-hand-fan-roll-label"),
                tr("settings-selector-hand-fan-roll-desc"),
                keys::selector::HAND_FAN_ROLL,
                DEGREES,
            );
            builder.num(
                tr("settings-selector-hand-arch-label"),
                tr("settings-selector-hand-arch-desc"),
                keys::selector::HAND_ARCH,
                "px",
            );
            builder.num(
                tr("settings-selector-hand-skew-label"),
                tr("settings-selector-hand-skew-desc"),
                keys::selector::HAND_SKEW,
                "px",
            );
            border_rows(builder, &borders::HAND, BORDER_WORDS);
            corner_rows(builder, &corners::HAND);
            builder.num(
                tr("settings-selector-hand-perspective-label"),
                tr("settings-selector-hand-perspective-desc"),
                keys::selector::HAND_PERSPECTIVE,
                "px",
            );
            builder.num(
                tr("settings-selector-hand-tilt-label"),
                tr("settings-selector-hand-tilt-desc"),
                keys::selector::HAND_TILT,
                "%",
            );
            builder.num(
                tr("settings-selector-hand-speed-label"),
                tr("settings-selector-hand-speed-desc"),
                keys::selector::HAND_SPEED,
                "%",
            );
            builder.card(
                crate::i18n::text("settings-selector-ribbons-card"),
                tr("settings-selector-ribbons-card-desc"),
            );
            builder.chips(
                tr("settings-selector-hand-ribbon-axis-label"),
                "",
                keys::selector::HAND_RIBBON_AXIS,
                &[
                    ("rows", tr("settings-selector-hand-ribbon-axis-rows")),
                    ("columns", tr("settings-selector-hand-ribbon-axis-columns")),
                ],
            );
            builder.num(
                tr("settings-selector-hand-ribbons-label"),
                tr("settings-selector-hand-ribbons-desc"),
                keys::selector::HAND_RIBBONS,
                "",
            );
            builder.chips(
                tr("settings-selector-hand-cut-label"),
                "",
                keys::selector::HAND_CUT,
                &[
                    ("straight", tr("settings-selector-hand-cut-straight")),
                    ("slant", tr("settings-selector-hand-cut-slant")),
                    ("steep", tr("settings-selector-hand-cut-steep")),
                ],
            );
            builder.chips(
                tr("settings-selector-hand-cut-variance-label"),
                tr("settings-selector-hand-cut-variance-desc"),
                keys::selector::HAND_CUT_VARIANCE,
                &[
                    ("none", tr("settings-selector-hand-cut-variance-none")),
                    ("soft", tr("settings-selector-hand-cut-variance-soft")),
                    ("wild", tr("settings-selector-hand-cut-variance-wild")),
                ],
            );
            builder.card(
                crate::i18n::text("settings-selector-hand-effects-card"),
                tr("settings-selector-hand-effects-card-desc"),
            );
            builder.toggle_default_true(
                tr("settings-selector-hand-ghosts-label"),
                tr("settings-selector-hand-ghosts-desc"),
                keys::selector::HAND_GHOSTS,
            );
            builder.toggle_default_true(
                tr("settings-selector-hand-backdrop-label"),
                tr("settings-selector-hand-backdrop-desc"),
                keys::selector::HAND_BACKDROP,
            );
            builder.num(
                tr("settings-selector-hand-backdrop-blur-label"),
                tr("settings-selector-hand-backdrop-blur-desc"),
                keys::selector::HAND_BACKDROP_BLUR,
                "%",
            );
            builder.toggle(
                tr("settings-selector-hand-bob-label"),
                tr("settings-selector-hand-bob-desc"),
                keys::selector::HAND_BOB,
            );
            builder.toggle_default_true(
                tr("settings-selector-hand-reveal-fill-label"),
                tr("settings-selector-hand-reveal-fill-desc"),
                keys::selector::HAND_REVEAL_FILL,
            );
        }
        "sandy" => {
            let grain = cfg.sandy_grain();
            let verts = crate::frontend::scene::sandy::grain_verts(
                grain,
                crate::frontend::scene::sandy::HERO_HALF_W,
                crate::frontend::scene::sandy::HERO_HALF_H,
            );
            let card = cfg.graphics_card();
            let note = match card.tier {
                GraphicsTier::Discrete => tr("settings-selector-sand-note-discrete"),
                _ => tr("settings-selector-sand-note-integrated"),
            };
            builder.card(
                crate::i18n::text("settings-selector-performance-card"),
                tr("settings-selector-performance-card-desc"),
            );
            let tier = match card.tier {
                GraphicsTier::Discrete => tr("settings-selector-gpu-tier-discrete"),
                GraphicsTier::Integrated => tr("settings-selector-gpu-tier-integrated"),
                GraphicsTier::Other => tr("settings-selector-gpu-tier-other"),
            };
            builder.info(
                &tr_args!(
                    "settings-selector-sand-meter-label",
                    count => compact_count(verts),
                    load => heaviness(verts),
                ),
                &settings_sand_meter_detail(grain as u32, &card.name, tier, note),
            );
            builder.num(
                tr("settings-selector-grain-size-label"),
                tr("settings-selector-grain-size-desc"),
                keys::selector::SANDY_GRAIN,
                "px",
            );
            builder.num(
                tr("settings-selector-render-scale-label"),
                tr("settings-selector-render-scale-desc"),
                keys::selector::SANDY_RES_SCALE,
                "%",
            );
            builder.toggle(
                tr("settings-selector-lod-auto-label"),
                tr("settings-selector-lod-auto-desc"),
                keys::selector::SANDY_LOD_AUTO,
            );
            builder.num(
                tr("settings-selector-lod-strength-label"),
                tr("settings-selector-lod-strength-desc"),
                keys::selector::SANDY_LOD,
                "x",
            );
            builder.card(
                crate::i18n::text("settings-selector-sandy-card"),
                tr("settings-selector-sandy-card-desc"),
            );
            builder.num(
                tr("settings-selector-sandy-center-label"),
                "",
                keys::selector::SANDY_CENTER,
                "px",
            );
            builder.num(
                tr("settings-selector-sandy-slice-height-label"),
                "",
                keys::selector::SANDY_SLICE_HEIGHT,
                "px",
            );
            builder.num(
                tr("settings-selector-sandy-slice-width-label"),
                "",
                keys::selector::SANDY_SLICE_WIDTH,
                "px",
            );
            builder.num(
                tr("settings-selector-sandy-gap-label"),
                tr("settings-selector-sandy-gap-desc"),
                keys::selector::SANDY_SPACING,
                "px",
            );
            builder.num(
                tr("settings-selector-sandy-skew-label"),
                "",
                keys::selector::SANDY_SKEW,
                "",
            );
            builder.num(
                tr("settings-selector-sandy-edge-speed-label"),
                tr("settings-selector-sandy-edge-speed-desc"),
                keys::selector::SANDY_EDGE_SPEED,
                "%",
            );
            builder.card(
                crate::i18n::text("settings-selector-sand-card"),
                tr("settings-selector-sand-card-desc"),
            );
            builder.num(
                tr("settings-selector-sandy-duration-label"),
                tr("settings-selector-sandy-duration-desc"),
                keys::selector::SANDY_DURATION,
                "ms",
            );
            builder.num(
                tr("settings-selector-sandy-blend-label"),
                tr("settings-selector-sandy-blend-desc"),
                keys::selector::SANDY_BLEND,
                "ms",
            );
            builder.num(
                tr("settings-selector-sandy-strands-label"),
                tr("settings-selector-sandy-strands-desc"),
                keys::selector::SANDY_STRANDS,
                "",
            );
            builder.num(
                tr("settings-selector-sandy-twist-label"),
                tr("settings-selector-sandy-twist-desc"),
                keys::selector::SANDY_TWIST,
                "%",
            );
            builder.num(
                tr("settings-selector-sandy-orbit-label"),
                tr("settings-selector-sandy-orbit-desc"),
                keys::selector::SANDY_ORBIT,
                "%",
            );
            builder.num(
                tr("settings-selector-sandy-turbulence-label"),
                tr("settings-selector-sandy-turbulence-desc"),
                keys::selector::SANDY_TURBULENCE,
                "%",
            );
            builder.num(
                tr("settings-selector-sandy-waist-label"),
                tr("settings-selector-sandy-waist-desc"),
                keys::selector::SANDY_WAIST,
                "%",
            );
            builder.num(
                tr("settings-selector-sandy-front-label"),
                tr("settings-selector-sandy-front-desc"),
                keys::selector::SANDY_FRONT,
                "%",
            );
            builder.num(
                tr("settings-selector-sandy-fan-label"),
                tr("settings-selector-sandy-fan-desc"),
                keys::selector::SANDY_FAN,
                "%",
            );
            let swap_styles = crate::contracts::picker::SANDY_SWAP_STYLES
                .map(|(key, _)| (key, tr(swap_style_label_key(key))));
            builder.dropdown_cur(
                tr("settings-selector-swap-style-label"),
                tr("settings-selector-swap-style-desc"),
                keys::selector::SANDY_SWAP_STYLE,
                &swap_styles,
                builder.cfg.sandy_swap_style(),
            );
            builder.num(
                tr("settings-selector-sandy-arc-label"),
                tr("settings-selector-sandy-arc-desc"),
                keys::selector::SANDY_ARC,
                "%",
            );
            builder.toggle(
                tr("settings-selector-swap-loop-label"),
                tr("settings-selector-swap-loop-desc"),
                keys::selector::SANDY_SWAP_LOOP,
            );
            builder.toggle(
                tr("settings-selector-outgoing-live-label"),
                tr("settings-selector-outgoing-live-desc"),
                keys::selector::SANDY_OUTGOING_LIVE,
            );
            builder.card(
                crate::i18n::text("settings-selector-ring-card"),
                tr("settings-selector-ring-card-desc"),
            );
            builder.num(
                tr("settings-selector-ring-size-label"),
                tr("settings-selector-ring-size-desc"),
                keys::selector::SANDY_RING_SIZE,
                "%",
            );
            builder.num(
                tr("settings-selector-ring-spin-label"),
                tr("settings-selector-ring-spin-desc"),
                keys::selector::SANDY_RING_SPIN,
                "%",
            );
            builder.num(
                tr("settings-selector-ring-wave-label"),
                tr("settings-selector-ring-wave-desc"),
                keys::selector::SANDY_RING_WAVE,
                "%",
            );
            builder.num(
                tr("settings-selector-ring-soft-label"),
                tr("settings-selector-ring-soft-desc"),
                keys::selector::SANDY_RING_SOFT,
                "%",
            );
            builder.num(
                tr("settings-selector-ring-blend-label"),
                tr("settings-selector-ring-blend-desc"),
                keys::selector::SANDY_RING_BLEND,
                "%",
            );
            builder.num(
                tr("settings-selector-ring-hold-label"),
                tr("settings-selector-ring-hold-desc"),
                keys::selector::SANDY_RING_HOLD,
                "ms",
            );
            border_rows(builder, &borders::SANDY, BORDER_WORDS);
        }
        _ => {
            builder.card(crate::i18n::text("settings-selector-slice-size-card"), "");
            builder.num(
                tr("settings-selector-slice-height-label"),
                "",
                keys::selector::SLICE_HEIGHT,
                PIXELS,
            );
            builder.num(
                tr("settings-selector-visible-count-label"),
                "",
                keys::selector::VISIBLE_COUNT,
                "",
            );
            builder.num(
                tr("settings-selector-expanded-width-label"),
                "",
                keys::selector::EXPANDED_WIDTH,
                PIXELS,
            );
            builder.num(
                tr("settings-selector-slice-width-label"),
                "",
                keys::selector::SLICE_WIDTH,
                PIXELS,
            );
            builder.num(
                tr("settings-selector-slice-gap-label"),
                tr("settings-selector-slice-gap-desc"),
                keys::selector::SLICE_SPACING,
                "px",
            );
            builder.num(tr("settings-selector-skew-label"), "", keys::selector::SKEW_OFFSET, "");
            builder.num(
                tr("settings-selector-edge-tilt-label"),
                tr("settings-selector-edge-tilt-desc"),
                keys::selector::SLICE_EDGE_TILT,
                "px",
            );
            builder.toggle(
                tr("settings-selector-parallax-label"),
                tr("settings-selector-parallax-desc"),
                keys::selector::SLICE_PARALLAX,
            );
            builder.toggle(
                tr("settings-selector-shadows-label"),
                tr("settings-selector-shadows-desc"),
                keys::selector::SLICE_SHADOWS,
            );
            builder.toggle(
                tr("settings-selector-wobble-label"),
                tr("settings-selector-wobble-desc"),
                keys::selector::SLICE_WOBBLE,
            );
            builder.num(
                tr("settings-selector-wobble-strength-label"),
                tr("settings-selector-wobble-strength-desc"),
                keys::selector::SLICE_WOBBLE_STRENGTH,
                "%",
            );
            border_rows(builder, &borders::SLICES, BORDER_WORDS);
            builder.card(crate::i18n::text("settings-selector-corners-card"), "");
            corner_rows(builder, &corners::SLICES);
        }
    }
    builder.card(
        crate::i18n::text("settings-selector-card-flip-card"),
        tr("settings-selector-card-flip-card-desc"),
    );
    let flip_opts: Vec<(String, String)> = EFFECT_NAMES
        .iter()
        .map(|name| ((*name).to_string(), tr(effect_label_key(name)).to_string()))
        .collect();
    let flip_cur = {
        let cur = cfg.text(keys::selector::FLIP_EFFECT);
        if EFFECT_NAMES.contains(&cur.as_str()) { cur } else { EFFECT_NAMES[0].to_string() }
    };
    builder.row(
        tr("settings-selector-flip-effect-label"),
        tr("settings-selector-flip-effect-desc"),
        Control::Dropdown {
            palettes: Vec::new(),
            path: keys::selector::FLIP_EFFECT.to_string(),
            options: flip_opts,
            current: flip_cur,
        },
    );
    builder.toggle_default_true(
        tr("settings-selector-flip-shader-label"),
        tr("settings-selector-flip-shader-desc"),
        keys::selector::FLIP_SHADER,
    );
    builder.toggle_default_true(
        tr("settings-selector-flip-back-label"),
        tr("settings-selector-flip-back-desc"),
        keys::selector::FLIP_BACK_REVEAL,
    );
    builder.num(
        tr("settings-selector-flip-duration-label"),
        tr("settings-selector-flip-duration-desc"),
        keys::selector::FLIP_DURATION_MS,
        "ms",
    );
    builder.card(
        crate::i18n::text("settings-selector-tag-cloud-card"),
        tr("settings-selector-tag-cloud-card-desc"),
    );
    builder.num(
        tr("settings-selector-tag-cloud-width-label"),
        tr("settings-selector-tag-cloud-width-desc"),
        keys::selector::TAG_CLOUD_WIDTH,
        "px",
    );
    let tag_cloud_rows = match cfg.text(keys::selector::TAG_CLOUD_ROWS).as_str() {
        "1" => String::from("1"),
        "3" => String::from("3"),
        _ => String::from("2"),
    };
    builder.dropdown_cur(
        tr("settings-selector-tag-cloud-rows-label"),
        tr("settings-selector-tag-cloud-rows-desc"),
        keys::selector::TAG_CLOUD_ROWS,
        &[
            ("1", tr("settings-selector-tag-cloud-rows-one")),
            ("2", tr("settings-selector-tag-cloud-rows-two")),
            ("3", tr("settings-selector-tag-cloud-rows-three")),
        ],
        tag_cloud_rows,
    );
    builder.card(
        crate::i18n::text("settings-selector-video-preview-card"),
        tr("settings-selector-video-preview-card-desc"),
    );
    builder.toggle(
        tr("settings-selector-video-preview-label"),
        tr("settings-selector-video-preview-desc"),
        keys::video_preview::ENABLED,
    );
    builder.num(
        tr("settings-selector-preview-delay-label"),
        tr("settings-selector-preview-delay-desc"),
        keys::video_preview::DELAY_MS,
        "ms",
    );
    bar_style_row(builder, crate::contracts::picker::Mode::from_key(mode));
}

pub(crate) const fn mode_label_key(mode: crate::contracts::picker::Mode) -> &'static str {
    use crate::contracts::picker::Mode;
    match mode {
        Mode::Slices => "settings-selector-mode-slices",
        Mode::Hex => "settings-selector-mode-hex",
        Mode::Grid => "settings-selector-mode-wall",
        Mode::Sandy => "settings-selector-mode-sandy",
        Mode::Hand => "settings-selector-mode-hand",
        Mode::Depth => "settings-selector-mode-depth",
        Mode::Collection => "settings-selector-mode-collection",
        Mode::Lighthouse => LIGHTHOUSE_LABEL,
        Mode::Crescents => CRESCENTS_LABEL,
        Mode::Bias => BIAS_LABEL,
    }
}

fn swap_style_label_key(style: &str) -> &'static str {
    match style {
        "hourglass" => "settings-selector-swap-style-hourglass",
        "castle" => "settings-selector-swap-style-castle",
        "saltation" => "settings-selector-swap-style-saltation",
        "pour" => "settings-selector-swap-style-pour",
        "orbit" => "settings-selector-swap-style-orbit",
        "burst" => "settings-selector-swap-style-burst",
        "weave" => "settings-selector-swap-style-weave",
        "bloom" => "settings-selector-swap-style-bloom",
        "flock" => "settings-selector-swap-style-flock",
        "ring" => "settings-selector-swap-style-ring",
        _ => "settings-selector-swap-style-vortex",
    }
}

fn effect_label_key(name: &str) -> &'static str {
    match name {
        "Edge Fracture" => "effects-name-edge-fracture",
        "Tonal Wipe" => "effects-name-tonal-wipe",
        "Ash" => "effects-name-ash",
        "Depth Parallax" => "effects-name-depth-parallax",
        "Bokeh Bloom" => "effects-name-bokeh-bloom",
        "Light Streaks" => "effects-name-light-streaks",
        "Voxel Extrude" => "effects-name-voxel-extrude",
        "Pixel Sort" => "effects-name-pixel-sort",
        "Rack Focus" => "effects-name-rack-focus",
        "Topographic" => "effects-name-topographic",
        "Tonal Layers" => "effects-name-tonal-layers",
        _ => "effects-name-ignite",
    }
}

pub(super) fn compact_count(count: u32) -> String {
    if count >= 1_000_000 {
        format!("{:.1}M", count as f64 / 1e6)
    } else {
        format!("{}K", (count as f64 / 1e3).round() as u32)
    }
}

pub(super) fn heaviness(vertices: u32) -> &'static str {
    match vertices {
        count if count > 800_000 => tr("settings-selector-sand-load-very-heavy"),
        count if count > 250_000 => tr("settings-selector-sand-load-heavy"),
        count if count > 80_000 => tr("settings-selector-sand-load-moderate"),
        _ => tr("settings-selector-sand-load-light"),
    }
}

pub(super) fn tab_filter(builder: &mut Builder<'_>, folders: &[String]) {
    builder.card(crate::i18n::text("arrange-title"), tr("arrange-settings-desc"));
    builder.text_field(
        tr("arrange-order-values"),
        tr("arrange-order-desc"),
        keys::filter_bar::BUTTON_ORDER,
        "",
    );
    builder.text_field(
        tr("arrange-hidden-values"),
        tr("arrange-hidden-desc"),
        keys::filter_bar::HIDDEN_BUTTONS,
        "",
    );
    builder.card(
        crate::i18n::text("settings-filter-appearance-card"),
        tr("settings-filter-appearance-card-desc"),
    );
    let visual_style =
        match builder.cfg.text(crate::contracts::settings::keys::filter_bar::VISUAL_STYLE).as_str()
        {
            "slices" | "sandy" => "slices",
            "hex" => "hex",
            "wall" => "wall",
            crate::contracts::picker::BAR_FACETS => crate::contracts::picker::BAR_FACETS,
            crate::contracts::picker::BAR_SENTENCE => crate::contracts::picker::BAR_SENTENCE,
            _ => "match",
        };
    builder.dropdown_cur(
        tr("settings-filter-visual-style-label"),
        tr("settings-filter-visual-style-desc"),
        crate::contracts::settings::keys::filter_bar::VISUAL_STYLE,
        &[
            ("match", tr("settings-filter-visual-style-match")),
            ("slices", tr("settings-filter-visual-style-slices")),
            ("hex", tr("settings-filter-visual-style-hex")),
            ("wall", tr("settings-filter-visual-style-wall")),
            (crate::contracts::picker::BAR_FACETS, tr(FACETS_STYLE)),
            (crate::contracts::picker::BAR_SENTENCE, tr(SENTENCE_STYLE)),
        ],
        visual_style.to_string(),
    );
    builder.dropdown_setting(
        tr("settings-filter-orientation-label"),
        tr("settings-filter-orientation-desc"),
        crate::contracts::settings::schema::setting::filter_bar::ORIENTATION,
        &[
            ("horizontal", tr("settings-filter-orientation-horizontal")),
            ("vertical", tr("settings-filter-orientation-vertical")),
        ],
    );
    builder.card(
        crate::i18n::text("settings-filter-type-chips-card"),
        tr("settings-filter-type-chips-card-desc"),
    );
    for key in crate::frontend::ui::TYPES {
        let tkey = crate::frontend::ui::BarShow::type_key(key);
        builder.toggle(type_chip_label(key), "", &format!("{SHOW_TYPE_PREFIX}{tkey}"));
    }
    builder.card(
        crate::i18n::text("settings-filter-sort-options-card"),
        tr("settings-filter-sort-options-card-desc"),
    );
    for (mode, _) in crate::frontend::ui::SORTS {
        builder.toggle(
            tr(crate::frontend::ui::sort_label_key(mode)),
            "",
            &format!("{SHOW_SORT_PREFIX}{mode}"),
        );
    }
    builder.card(
        crate::i18n::text("settings-filter-other-controls-card"),
        tr("settings-filter-other-controls-card-desc"),
    );
    builder.toggle(
        tr("settings-filter-show-folder-label"),
        tr("settings-filter-show-folder-desc"),
        keys::filter_bar::SHOW_FOLDER,
    );
    builder.toggle(
        tr("settings-filter-show-favourites-label"),
        tr("settings-filter-show-favourites-desc"),
        keys::filter_bar::SHOW_FAVOURITES,
    );
    builder.toggle(
        tr("settings-filter-show-random-label"),
        tr("settings-filter-show-random-desc"),
        keys::filter_bar::SHOW_RANDOM,
    );
    builder.toggle(
        tr("settings-filter-show-colors-label"),
        tr("settings-filter-show-colors-desc"),
        keys::filter_bar::SHOW_COLORS,
    );
    builder.toggle(
        tr("settings-filter-show-theme-label"),
        tr("settings-filter-show-theme-desc"),
        keys::filter_bar::SHOW_THEME,
    );
    builder.toggle(
        tr("settings-filter-show-tag-cloud-label"),
        tr("settings-filter-show-tag-cloud-desc"),
        keys::filter_bar::SHOW_TAG_CLOUD,
    );
    builder.toggle(
        tr("settings-filter-show-shape-label"),
        tr("settings-filter-show-shape-desc"),
        keys::filter_bar::SHOW_ORIENT,
    );
    builder.toggle(
        tr("settings-filter-show-playlists-label"),
        tr("settings-filter-show-playlists-desc"),
        keys::filter_bar::SHOW_PLAYLISTS,
    );
    builder.toggle(tr("keybind-colour-studio"), "", keys::filter_bar::SHOW_COLOUR_STUDIO);
    builder.toggle(tr("keybind-widgets"), "", keys::filter_bar::SHOW_WIDGETS);
    builder.toggle(
        tr("settings-filter-show-download-label"),
        tr("settings-filter-show-download-desc"),
        keys::filter_bar::SHOW_DOWNLOAD,
    );
    builder.toggle(
        tr("settings-filter-show-resolution-label"),
        tr("settings-filter-show-resolution-desc"),
        keys::filter_bar::SHOW_RESOLUTION,
    );
    builder.toggle(
        tr("settings-filter-show-arrange-label"),
        tr("settings-filter-show-arrange-desc"),
        keys::filter_bar::SHOW_ARRANGE,
    );
    builder.toggle(
        tr("settings-filter-show-swatch-label"),
        tr("settings-filter-show-swatch-desc"),
        keys::filter_bar::SHOW_SWATCH,
    );
    builder.card(
        crate::i18n::text("settings-filter-resolution-presets-card"),
        tr("settings-filter-resolution-presets-card-desc"),
    );
    builder.action_chips(
        tr("settings-filter-resolution-add-label"),
        tr("settings-filter-resolution-add-desc"),
        &[
            (
                ActionId::CreateResolutionPresetBand("fhd"),
                tr("settings-filter-resolution-band-fhd"),
            ),
            (
                ActionId::CreateResolutionPresetBand("qhd"),
                tr("settings-filter-resolution-band-qhd"),
            ),
            (ActionId::CreateResolutionPresetBand("4k"), tr("settings-filter-resolution-band-4k")),
            (ActionId::CreateResolutionPresetBand("5k"), tr("settings-filter-resolution-band-5k")),
            (ActionId::CreateResolutionPresetBand("8k"), tr("settings-filter-resolution-band-8k")),
            (
                ActionId::CreateResolutionPresetBand("custom"),
                tr("settings-filter-resolution-band-custom"),
            ),
        ],
    );
    let resolution_presets = builder.cfg.array_len(keys::filter_bar::RESOLUTION_PRESETS);
    for idx in 0..resolution_presets {
        let base = format!("{}.{idx}", keys::filter_bar::RESOLUTION_PRESETS);
        let label_path = format!("{base}.label");
        let orientation_path = format!("{base}.orientation");
        let from_path = format!("{base}.from");
        let to_path = format!("{base}.to");
        let configured_label = builder.cfg.text(&label_path);
        let title = if configured_label.trim().is_empty() {
            tr_args!("settings-filter-preset-item-label", index => idx + 1)
        } else {
            configured_label
        };
        let from = builder.cfg.text(&from_path);
        let to = builder.cfg.text(&to_path);
        let orientation = builder.cfg.text(&orientation_path);
        let orientation_label = if orientation == "tall" {
            tr("settings-filter-preset-orientation-tall")
        } else {
            tr("settings-filter-preset-orientation-wide")
        };
        let display_bound = |value: &str| {
            crate::domain::library::filter::parse_resolution(value).map_or_else(
                || value.to_string(),
                |(width, height)| {
                    let (width, height) = if orientation == "tall" {
                        (width.min(height), width.max(height))
                    } else {
                        (width.max(height), width.min(height))
                    };
                    format!("{width} × {height}")
                },
            )
        };
        let dimensions = if to.trim().is_empty() {
            format!("{}+", display_bound(&from))
        } else {
            format!("{} - {}", display_bound(&from), display_bound(&to))
        };
        let range = format!("{orientation_label} · {dimensions}");
        let custom_id = format!("{base}.custom");
        let custom_summary = dimensions;
        builder.details(&title, tr("settings-filter-preset-item-desc"), base, range, |builder| {
            builder.text_field(
                tr("settings-filter-preset-label-label"),
                tr("settings-filter-preset-name-desc"),
                &label_path,
                tr("settings-filter-preset-name-placeholder"),
            );
            builder.chips(
                tr("settings-filter-preset-orientation-label"),
                tr("settings-filter-preset-orientation-desc"),
                &orientation_path,
                &[
                    ("wide", tr("settings-filter-preset-orientation-wide")),
                    ("tall", tr("settings-filter-preset-orientation-tall")),
                ],
            );
            builder.details(
                tr("settings-filter-resolution-band-custom"),
                tr("settings-filter-resolution-custom-desc"),
                custom_id,
                custom_summary,
                |builder| {
                    builder.resolution(
                        tr("settings-filter-preset-from-label"),
                        tr("settings-filter-preset-from-desc"),
                        &from_path,
                        tr("settings-filter-preset-resolution-width-placeholder"),
                        tr("settings-filter-preset-resolution-height-placeholder"),
                    );
                    builder.resolution(
                        tr("settings-filter-preset-to-label"),
                        tr("settings-filter-preset-to-desc"),
                        &to_path,
                        tr("settings-filter-preset-resolution-width-placeholder"),
                        tr("settings-filter-preset-resolution-height-placeholder"),
                    );
                },
            );
            builder.action(
                "",
                tr("settings-filter-preset-remove-desc"),
                ActionId::RemoveResolutionPreset(idx as u16),
                tr("settings-filter-remove-action"),
            );
        });
    }
    builder.card(
        crate::i18n::text("settings-filter-default-folder-card"),
        tr("settings-filter-default-folder-card-desc"),
    );
    let folder_opts = folder_dropdown_options(folders);
    let folder_refs: Vec<(&str, &str)> =
        folder_opts.iter().map(|(key, label)| (key.as_str(), label.as_str())).collect();
    builder.dropdown_setting(
        tr("settings-filter-default-folder-label"),
        tr("settings-filter-default-folder-desc"),
        crate::contracts::settings::schema::setting::filter_bar::DEFAULT_FOLDER,
        &folder_refs,
    );
    builder.toggle_setting(
        tr("settings-filter-sticky-label"),
        tr("settings-filter-sticky-desc"),
        crate::contracts::settings::schema::setting::filter_bar::STICKY,
    );
    builder.card(
        crate::i18n::text("settings-filter-visibility-card"),
        tr("settings-filter-visibility-card-desc"),
    );
    let visibility = builder.cfg.text(keys::general::FILTER_BAR_VISIBILITY);
    let desc = match FilterBarVisibility::from_key(&visibility) {
        Some(FilterBarVisibility::Hover) => tr("settings-filter-visibility-hover-desc").to_string(),
        Some(FilterBarVisibility::Hidden) => hidden_desc(&builder.cfg.bindings()),
        _ => tr("settings-filter-visibility-always-desc").to_string(),
    };
    builder.dropdown_setting(
        tr("settings-filter-visibility-label"),
        &desc,
        crate::contracts::settings::schema::setting::general::FILTER_BAR_VISIBILITY,
        &[
            (FilterBarVisibility::Always.key(), tr("settings-filter-visibility-always")),
            (FilterBarVisibility::Hover.key(), tr("settings-filter-visibility-hover")),
            (FilterBarVisibility::Hidden.key(), tr("settings-filter-visibility-hidden")),
        ],
    );
    builder.toggle_setting(
        tr("settings-search-always-visible-label"),
        tr("settings-search-always-visible-desc"),
        crate::contracts::settings::schema::setting::general::SEARCH_ALWAYS_VISIBLE,
    );
}
