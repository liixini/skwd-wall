mod core;
mod timing;
mod widget;

#[cfg(test)]
pub(crate) use core::{APPLY_GIVE_UP, PEEK};
pub(crate) use core::{Backdrop, Exit, Landed, RebuildCtx, SceneCore, Shot, WALL_BAR_GAP};
pub(crate) use timing::{
    animation_tick_due, record_animation_tick, rephase_animation_deadline, retick_due, tick_origin,
    tick_step,
};
pub(crate) use widget::{BrowserSceneProgram, SceneProgram};

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum FrameDemand {
    #[default]
    Idle,
    Passive,
    Preview,
    Motion,
    Direct,
}
