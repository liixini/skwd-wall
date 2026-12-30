use super::{Colour, Yuv};

const COLOURS: [Colour; 4] =
    [Colour::Bt601Limited, Colour::Bt601Full, Colour::Bt709Limited, Colour::Bt709Full];
const CHART: [[u8; 3]; 8] = [
    [0, 0, 0],
    [255, 255, 255],
    [200, 100, 50],
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [128, 128, 128],
    [30, 160, 220],
];
const ROUND_TRIP: u8 = 2;

#[test]
fn chart_round_trips() {
    for colour in COLOURS {
        for rgb in CHART {
            let back = colour.rgb(colour.yuv(rgb));
            let worst = back.iter().zip(rgb).map(|(got, want)| got.abs_diff(want)).max();
            assert!(worst <= Some(ROUND_TRIP), "{colour:?} {rgb:?} {back:?}");
        }
    }
}

#[test]
fn ids_split_bits() {
    for colour in COLOURS {
        assert_eq!(Colour::new(colour.bt709(), colour.full()), colour);
    }
    assert_eq!(COLOURS.map(Colour::id), [0, 1, 2, 3]);
}

#[test]
fn odd_sizes_round_up() {
    assert_eq!(Yuv::chroma([5, 3]), [3, 2]);
    assert_eq!(Yuv::bytes([5, 3]), 15 + 12);
}

#[test]
fn rgba_shares_chroma() {
    let size = [3, 1];
    let colour = Colour::Bt601Full;
    let [y0, u, v] = colour.yuv([200, 100, 50]);
    let planes = [y0, y0, y0, u, v, u, v];
    let rgba = Yuv::rgba(size, colour, &planes);
    assert_eq!(rgba.len(), 12);
    assert!(rgba.chunks_exact(4).all(|pixel| pixel == &rgba[..4]));
}
