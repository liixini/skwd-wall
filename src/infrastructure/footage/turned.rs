use ffmpeg_the_third as ff;
use paper_geom::Turn;

const LUMA_CELL: usize = 1;
const CHROMA_CELL: usize = 2;
const LUMA: usize = 0;
const CHROMA: usize = 1;
const BLOCK: usize = 32;

pub(super) fn of(input: &ff::format::context::Input) -> Turn {
    let Some(stream) = input.streams().best(ff::media::Type::Video) else { return Turn::Upright };
    unsafe { paper_ffvk::display_matrix(stream.as_ptr().cast()) }
        .map_or(Turn::Upright, |matrix| Turn::from_matrix(&matrix))
}

pub(super) fn nv12(turn: Turn, source: &ff::frame::Video, shown: &mut ff::frame::Video) {
    let (width, height) = (source.width(), source.height());
    let (across, down) = turn.size((width, height));
    if shown.format() != ff::format::Pixel::NV12
        || shown.width() != across
        || shown.height() != down
    {
        *shown = ff::frame::Video::new(ff::format::Pixel::NV12, across, down);
    }
    let size = [width as usize, height as usize];
    let chroma = size.map(|side| side.div_ceil(2));
    let strides = [LUMA, CHROMA].map(|plane| [source.stride(plane), shown.stride(plane)]);
    cells::<LUMA_CELL>(turn, source.data(LUMA), shown.data_mut(LUMA), strides[LUMA], size);
    cells::<CHROMA_CELL>(
        turn,
        source.data(CHROMA),
        shown.data_mut(CHROMA),
        strides[CHROMA],
        chroma,
    );
}

fn cells<const WIDTH: usize>(
    turn: Turn,
    from: &[u8],
    to: &mut [u8],
    [from_stride, to_stride]: [usize; 2],
    [width, height]: [usize; 2],
) {
    let (across, down) = turn.size((width as u32, height as u32));
    let (across, down) = (across as usize, down as usize);
    let [cell, row] = [WIDTH as isize, from_stride as isize];
    let (last_x, last_y) = (width as isize - 1, height as isize - 1);
    let (origin, step_x, step_y) = match turn {
        Turn::Upright => (0, cell, row),
        Turn::Right => (last_y * row, -row, cell),
        Turn::Half => (last_y * row + last_x * cell, -cell, -row),
        Turn::Left => (last_x * cell, row, -cell),
    };
    for top in (0..down).step_by(BLOCK) {
        for left in (0..across).step_by(BLOCK) {
            let right = (left + BLOCK).min(across);
            for y in top..(top + BLOCK).min(down) {
                let start = origin + y as isize * step_y;
                let line = &mut to[y * to_stride + left * WIDTH..y * to_stride + right * WIDTH];
                for (x, out) in (left..right).zip(line.chunks_exact_mut(WIDTH)) {
                    let source = (start + x as isize * step_x) as usize;
                    out.copy_from_slice(&from[source..source + WIDTH]);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "turned_tests.rs"]
mod tests;
