pub struct SharpenSpec {
    pub rest: f32,
    pub live: f32,
    pub stand_in: f32,
    pub ease: fn(f32) -> f32,
    pub flanks: bool,
    pub cap: u32,
    pub threads: usize,
    pub budget: u64,
    pub ahead: usize,
    pub lead: f32,
    pub reach: usize,
    pub shelf: u64,
    pub land: u64,
    pub streams: usize,
}

pub struct ExitTiming {
    pub windup: f32,
    pub reveal: f32,
}
