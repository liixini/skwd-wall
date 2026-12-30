use paper_geom::{Background, FILL_PLAIN, FillMode, fill_flag, fit_scaled_size};

pub use wall_proto::StillSize;
pub use wall_proto::blocks::{BC7_BLOCK_BYTES, BLOCK_EDGE, aligned, bc7_bytes};

use super::footage::FrameLayout;

pub const TAP_REACH: u32 = 2;
pub const TAP_LIMIT: u32 = 8;
pub const MAX_REDUCTION: u32 = TAP_REACH * TAP_LIMIT;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub drawn: [u32; 2],
    pub uv_scale: [f32; 2],
    pub uv_off: [f32; 2],
    pub fill: i32,
    pub background: Background,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blocks {
    pub shape: [u32; 2],
    pub origin: [u32; 2],
    pub alpha: bool,
    pub placement: Placement,
}

fn centred(screen: u32, drawn: u32) -> i32 {
    let gap = (screen.abs_diff(drawn) / 2) as i32;
    if drawn > screen { -gap } else { gap }
}

impl Placement {
    pub fn new(size: [u32; 2], layout: &FrameLayout) -> Self {
        let screen = layout.size;
        let across = |at: fn(u32, u32) -> i32, drawn: [u32; 2]| {
            [at(screen[0], drawn[0]), at(screen[1], drawn[1])]
        };
        let (drawn, corner) = match layout.fill {
            FillMode::Fill | FillMode::Stretch | FillMode::Span => (screen, [0, 0]),
            FillMode::Fit => {
                let (wide, high) = fit_scaled_size(size[0], size[1], screen[0], screen[1]);
                let drawn = [wide.max(1), high.max(1)];
                (drawn, across(centred, drawn))
            }
            FillMode::Center => (size, across(centred, size)),
            FillMode::Tile => (size, [0, 0]),
        };
        let covered =
            layout.fill == FillMode::Center && size[0] >= screen[0] && size[1] >= screen[1];
        let bare = covered || size == screen;
        let part = |at: usize| drawn[at].max(1) as f32;
        Self {
            drawn,
            uv_scale: std::array::from_fn(|at| screen[at] as f32 / part(at)),
            uv_off: std::array::from_fn(|at| -(corner[at] as f32) / part(at)),
            fill: if bare { FILL_PLAIN } else { fill_flag(layout.fill) },
            background: layout.background,
        }
    }
}
