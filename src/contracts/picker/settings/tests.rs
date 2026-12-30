#![cfg(test)]

use super::*;

#[test]
fn whole_numbers_no_decimal() {
    assert_eq!(format_config_number(30.0), "30");
    assert_eq!(format_config_number(2.5), "2.5");
}

#[test]
fn sandy_styles_mapped() {
    for (key, _) in SANDY_SWAP_STYLES {
        assert!(sandy_style_index(key) > 0.0, "{key} unmapped");
    }
}

#[test]
fn sandy_styles_unique() {
    let mut variants = Vec::new();
    let mut indices = Vec::new();
    for (key, _) in SANDY_SWAP_STYLES {
        let style = SandyStyle::from_key(key);
        assert!(!variants.contains(&style), "{key} duplicate variant");
        let index = style.shader_index();
        assert!(
            !indices.iter().any(|taken: &f32| (taken - index).abs() < f32::EPSILON),
            "{key} reuses shader index {index}"
        );
        assert_eq!(sandy_style_index(key), index, "{key} shim");
        variants.push(style);
        indices.push(index);
    }
    assert_eq!(variants.len(), SANDY_SWAP_STYLES.len());
}

#[test]
fn sandy_shader_indices_pinned() {
    assert_eq!(SandyStyle::Vortex.shader_index(), 1.0);
    assert_eq!(SandyStyle::Hourglass.shader_index(), 2.0);
    assert_eq!(SandyStyle::Castle.shader_index(), 3.0);
    assert_eq!(SandyStyle::Saltation.shader_index(), 6.0);
    assert_eq!(SandyStyle::Pour.shader_index(), 7.0);
    assert_eq!(SandyStyle::Orbit.shader_index(), 8.0);
    assert_eq!(SandyStyle::Burst.shader_index(), 10.0);
    assert_eq!(SandyStyle::Weave.shader_index(), 11.0);
    assert_eq!(SandyStyle::Bloom.shader_index(), 13.0);
    assert_eq!(SandyStyle::Flock.shader_index(), 16.0);
    assert_eq!(SandyStyle::Ring.shader_index(), 17.0);
}

#[test]
fn unknown_sandy_key_vortex() {
    for key in ["", "serpent", "geyser", "twister", "Ring", "vortex"] {
        assert_eq!(
            SandyStyle::from_key(key).shader_index(),
            SandyStyle::Vortex.shader_index(),
            "{key}"
        );
    }
}

#[test]
fn lighthouse_edges_parse() {
    assert_eq!(LighthouseEdge::from_key("top"), LighthouseEdge::Top);
    assert_eq!(LighthouseEdge::from_key("left"), LighthouseEdge::Left);
    assert_eq!(LighthouseEdge::from_key("right"), LighthouseEdge::Right);
    assert_eq!(LighthouseEdge::from_key("bottom"), LighthouseEdge::Bottom);
    assert_eq!(LighthouseEdge::from_key("diagonal"), LighthouseEdge::Bottom);
}

#[test]
fn lighthouse_slices_parse() {
    assert_eq!(LighthouseSlices::from_key("few"), LighthouseSlices::Few);
    assert_eq!(LighthouseSlices::from_key("even"), LighthouseSlices::Even);
    assert_eq!(LighthouseSlices::from_key("wide"), LighthouseSlices::Wide);
    assert_eq!(LighthouseSlices::from_key(""), LighthouseSlices::Wide);
}

#[test]
fn lighthouse_scroll_parse() {
    assert_eq!(LighthouseScroll::from_key("steps"), LighthouseScroll::Steps);
    assert_eq!(LighthouseScroll::from_key("silk"), LighthouseScroll::Silk);
    assert_eq!(LighthouseScroll::from_key("coast"), LighthouseScroll::Coast);
    assert_eq!(LighthouseScroll::from_key("cog"), LighthouseScroll::Cog);
    assert_eq!(LighthouseScroll::from_key("conveyor"), LighthouseScroll::Silk);
    for scroll in [
        LighthouseScroll::Steps,
        LighthouseScroll::Silk,
        LighthouseScroll::Coast,
        LighthouseScroll::Cog,
    ] {
        assert_eq!(LighthouseScroll::from_key(scroll.as_key()), scroll);
    }
}

#[test]
fn lighthouse_look_parse() {
    let looks = [
        ("plain", LighthouseLook::Plain, false, false),
        ("whip", LighthouseLook::Whip, true, false),
        ("cascade", LighthouseLook::Cascade, false, true),
        ("whip-cascade", LighthouseLook::WhipCascade, true, true),
    ];
    for (key, look, whips, cascades) in looks {
        assert_eq!(LighthouseLook::from_key(key), look);
        assert_eq!(look.as_key(), key);
        assert_eq!((look.whips(), look.cascades()), (whips, cascades), "{key}");
    }
    assert_eq!(LighthouseLook::from_key("spin"), LighthouseLook::Plain);
}

#[test]
fn lighthouse_swap_parse() {
    let swaps = [
        ("classic", LighthouseSwap::Classic),
        ("page", LighthouseSwap::Page),
        ("grow", LighthouseSwap::Grow),
    ];
    for (key, swap) in swaps {
        assert_eq!(LighthouseSwap::from_key(key), swap);
        assert_eq!(swap.as_key(), key);
    }
    assert_eq!(LighthouseSwap::from_key("fold"), LighthouseSwap::Classic);
}

#[test]
fn lighthouse_preview_parse() {
    for (key, preview) in
        [("selection", LighthousePreview::Selection), ("everything", LighthousePreview::Everything)]
    {
        assert_eq!(LighthousePreview::from_key(key), preview);
        assert_eq!(preview.as_key(), key);
    }
    assert_eq!(LighthousePreview::from_key("all"), LighthousePreview::Selection);
}

#[test]
fn lighthouse_keys_round_trip() {
    for edge in
        [LighthouseEdge::Bottom, LighthouseEdge::Top, LighthouseEdge::Left, LighthouseEdge::Right]
    {
        assert_eq!(LighthouseEdge::from_key(edge.as_key()), edge);
    }
    for slices in [LighthouseSlices::Wide, LighthouseSlices::Few, LighthouseSlices::Even] {
        assert_eq!(LighthouseSlices::from_key(slices.as_key()), slices);
    }
    for exit in [
        LighthouseExit::Home,
        LighthouseExit::Picker,
        LighthouseExit::Lamp,
        LighthouseExit::Louvre,
        LighthouseExit::Tumblers,
    ] {
        assert_eq!(LighthouseExit::from_key(exit.as_key()), exit);
    }
}

#[test]
fn lighthouse_exits_parse() {
    assert_eq!(LighthouseExit::from_key("louvre"), LighthouseExit::Louvre);
    assert_eq!(LighthouseExit::from_key("tumblers"), LighthouseExit::Tumblers);
    assert_eq!(LighthouseExit::from_key("lamp"), LighthouseExit::Lamp);
    assert_eq!(LighthouseExit::from_key("swing"), LighthouseExit::Home);
}

#[test]
fn handover_exits_parse() {
    for exit in [CrescentsExit::Home, CrescentsExit::Picker, CrescentsExit::Inward] {
        assert_eq!(CrescentsExit::from_key(exit.as_key()), exit);
    }
    for exit in
        [BiasExit::Home, BiasExit::Picker, BiasExit::Retreat, BiasExit::Cascade, BiasExit::Pass]
    {
        assert_eq!(BiasExit::from_key(exit.as_key()), exit);
    }
    assert_eq!(CrescentsExit::from_key(""), CrescentsExit::Home);
    assert_eq!(BiasExit::from_key(""), BiasExit::Home);
}

#[test]
fn handover_needs_transitions() {
    for exit in [LighthouseExit::Home, LighthouseExit::Picker] {
        assert_eq!(exit.playing(Handover::Picker), exit);
        assert_eq!(exit.playing(Handover::Cover), LighthouseExit::Lamp);
    }
    for exit in [CrescentsExit::Home, CrescentsExit::Picker] {
        assert_eq!(exit.playing(Handover::Picker), exit);
        assert_eq!(exit.playing(Handover::Cover), CrescentsExit::Inward);
    }
    for exit in [BiasExit::Home, BiasExit::Picker] {
        assert_eq!(exit.playing(Handover::Picker), exit);
        assert_eq!(exit.playing(Handover::Cover), BiasExit::Pass);
    }
    assert_eq!(LighthouseExit::Picker.playing(Handover::Home), LighthouseExit::Home);
    assert_eq!(CrescentsExit::Picker.playing(Handover::Home), CrescentsExit::Home);
    assert_eq!(BiasExit::Picker.playing(Handover::Home), BiasExit::Home);
    assert_eq!(BiasExit::Cascade.playing(Handover::Home), BiasExit::Cascade);
    assert_eq!(BiasExit::Cascade.playing(Handover::Cover), BiasExit::Cascade);
    assert_eq!(LighthouseExit::Louvre.handover(), Handover::Cover);
}
