mod atlas_resources;
mod bindings;
mod blur_resources;
mod cards;
#[cfg(test)]
mod cards_tests;
mod create;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod flip_tests;
mod flips;
mod footage_resources;
#[cfg(test)]
mod footage_tests;
mod frame_resources;
mod geometry;
#[cfg(test)]
mod guard_tests;
mod model;
mod portrait;
mod primitive;
#[cfg(test)]
mod primitive_tests;
mod sandy_resources;
mod shaders;
#[cfg(test)]
mod shared_tests;
mod staging;
mod still_arrays;
#[cfg(test)]
mod tests;
mod textures;
mod transition_resources;

pub(in crate::rendering) use blur_resources::BLUR_COPY;
pub(in crate::rendering) use flips::{CARDS, FLIPS};
pub(in crate::rendering) use frame_resources::{FRAME_CHROMA, FRAME_LUMA, SLOT_CHROMA, SLOT_LUMA};
pub(crate) use geometry::{
    BACKDROP, BACKFACE, GHOST, MUTED, PROJECTED, RIBBON_COLUMNS, UNFRAMED_RECT, sandy_video_in,
    sandy_video_out,
};
pub(crate) use model::{BrowserScenePrimitive, ScenePrimitive};
pub(in crate::rendering) use sandy_resources::{SANDY, SANDY_BLIT};
pub(in crate::rendering) use transition_resources::TRANSITION;
