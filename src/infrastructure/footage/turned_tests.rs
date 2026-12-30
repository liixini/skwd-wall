use ff::format::Pixel;

use super::{CHROMA, LUMA, ff, nv12};
use paper_geom::Turn;

const LUMA_ROWS: [[u8; 3]; 2] = [[0, 1, 2], [3, 4, 5]];
const CHROMA_ROW: [[u8; 2]; 2] = [[10, 11], [20, 21]];

fn source() -> ff::frame::Video {
    let mut video = ff::frame::Video::new(Pixel::NV12, 3, 2);
    let stride = video.stride(LUMA);
    for (row, cells) in LUMA_ROWS.iter().enumerate() {
        video.data_mut(LUMA)[row * stride..][..3].copy_from_slice(cells);
    }
    video.data_mut(CHROMA)[..4].copy_from_slice(CHROMA_ROW.as_flattened());
    video
}

fn rows(video: &ff::frame::Video, plane: usize, cell: usize, shape: [usize; 2]) -> Vec<Vec<u8>> {
    let stride = video.stride(plane);
    (0..shape[1]).map(|row| video.data(plane)[row * stride..][..shape[0] * cell].to_vec()).collect()
}

#[test]
fn planes_turn() {
    let cases = [
        (
            Turn::Right,
            [2, 3],
            vec![vec![3, 0], vec![4, 1], vec![5, 2]],
            vec![vec![10, 11], vec![20, 21]],
        ),
        (Turn::Half, [3, 2], vec![vec![5, 4, 3], vec![2, 1, 0]], vec![vec![20, 21, 10, 11]]),
        (
            Turn::Left,
            [2, 3],
            vec![vec![2, 5], vec![1, 4], vec![0, 3]],
            vec![vec![20, 21], vec![10, 11]],
        ),
    ];
    for (turn, size, luma, chroma) in cases {
        let mut shown = ff::frame::Video::empty();
        nv12(turn, &source(), &mut shown);
        assert_eq!([shown.width() as usize, shown.height() as usize], size, "{turn:?}");
        assert_eq!(rows(&shown, LUMA, 1, size), luma, "{turn:?} luma");
        let cells = size.map(|side| side.div_ceil(2));
        assert_eq!(rows(&shown, CHROMA, 2, cells), chroma, "{turn:?} chroma");
    }
}
