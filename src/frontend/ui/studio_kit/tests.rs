use super::{LEGIBLE, Tones, contrast, tint};
use crate::domain::theme::Candidate;
use crate::frontend::theme::Palette;

const APART: i32 = 60;
const NEAR_ACCENT: f32 = 0.2;

fn palettes() -> Vec<Palette> {
    let seeded = |seed: &str, dark: bool| {
        Palette::from_candidate(&Candidate::from_seed(seed, dark).expect("seed"))
    };
    let mut pale = seeded("#6fd3c0", true);
    pale.error = tint(pale.primary, pale.surface_text, NEAR_ACCENT);
    vec![
        Palette::default(),
        seeded("#89b4fa", true),
        seeded("#b48ead", true),
        seeded("#2e7d32", false),
        pale,
    ]
}

fn apart(one: iced::Color, other: iced::Color) -> i32 {
    let [one, other] = [one, other].map(iced::Color::into_rgba8);
    one.iter().zip(other).map(|(one, other)| (i32::from(*one) - i32::from(other)).abs()).sum()
}

#[test]
fn changed_reads_everywhere() {
    for palette in palettes() {
        let tones = Tones::of(&palette);
        for ground in [tones.panel, tones.field] {
            assert!(contrast(tones.changed, ground) >= LEGIBLE.floor, "{palette:?}");
        }
    }
}

#[test]
fn marker_reads_selected() {
    for palette in palettes() {
        let tones = Tones::of(&palette);
        assert!(contrast(tones.mark(true), tones.accent) >= LEGIBLE.floor, "selected {palette:?}");
        assert!(contrast(tones.mark(false), tones.panel) >= LEGIBLE.floor, "plain {palette:?}");
    }
}

#[test]
fn changed_unlike_values() {
    for palette in palettes() {
        let tones = Tones::of(&palette);
        for value in [tones.accent, tones.text] {
            assert!(apart(tones.changed, value) > APART, "{palette:?}");
        }
    }
}
