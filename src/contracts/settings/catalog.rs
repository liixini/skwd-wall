pub const SHADER_BLANK: f32 = 0.001;

pub struct FlipEffect {
    pub name: &'static str,
    pub turned_above: f32,
}

const fn effect(name: &'static str, turned_above: f32) -> FlipEffect {
    FlipEffect { name, turned_above }
}

pub const FLIP_EFFECTS: [FlipEffect; 12] = [
    effect("Ignite", 0.036),
    effect("Edge Fracture", 0.23),
    effect("Tonal Wipe", 0.15),
    effect("Ash", 0.19),
    effect("Depth Parallax", SHADER_BLANK),
    effect("Bokeh Bloom", SHADER_BLANK),
    effect("Light Streaks", 0.025),
    effect("Voxel Extrude", SHADER_BLANK),
    effect("Pixel Sort", 0.06),
    effect("Rack Focus", 0.003),
    effect("Topographic", 0.12),
    effect("Tonal Layers", 0.075),
];

pub const EFFECT_NAMES: [&str; FLIP_EFFECTS.len()] = {
    let mut names = [""; FLIP_EFFECTS.len()];
    let mut id = 0;
    while id < names.len() {
        names[id] = FLIP_EFFECTS[id].name;
        id += 1;
    }
    names
};
