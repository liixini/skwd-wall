pub(super) const ITEM_WGSL: &str = concat!(
    include_str!("../../../../shaders/footage.wgsl"),
    include_str!("../../../../shaders/item.wgsl"),
    include_str!("../../../../shaders/flip_none.wgsl")
);
pub(super) const FLIP_WGSL: &str = concat!(
    include_str!("../../../../shaders/footage.wgsl"),
    include_str!("../../../../shaders/item.wgsl"),
    include_str!("../../../../shaders/flip.wgsl")
);
pub(super) const SANDY_WGSL: &str = concat!(
    include_str!("../../../../shaders/footage.wgsl"),
    include_str!("../../../../shaders/sandy.wgsl")
);
pub(super) const FRAME_WGSL: &str = concat!(
    include_str!("../../../../shaders/footage.wgsl"),
    include_str!("../../../../shaders/frame.wgsl")
);
pub(super) const BLIT_WGSL: &str = include_str!("../../../../shaders/sandy_blit.wgsl");
pub(super) const TRANSITION_WGSL: &str = include_str!("../../../../shaders/transition.wgsl");
#[cfg(test)]
pub(super) const COMPOSED: [(&str, &str); 5] = [
    ("item", ITEM_WGSL),
    ("flip", FLIP_WGSL),
    ("flip_none", ITEM_WGSL),
    ("sandy", SANDY_WGSL),
    ("frame", FRAME_WGSL),
];
