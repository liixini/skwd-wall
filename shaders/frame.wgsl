@group(0) @binding(1) var luma: texture_2d<f32>;
@group(0) @binding(2) var chroma: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) canvas: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    let corner = vec2(f32((vi << 1u) & 2u), f32(vi & 2u));
    return VsOut(vec4(corner.x * 2.0 - 1.0, 1.0 - corner.y * 2.0, 0.0, 1.0), corner);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let span = footage_span(in.canvas);
    return vec4(footage_rgb(luma, chroma, samp, FOOTAGE_PLAYING, in.canvas, span), 1.0);
}

@fragment
fn fs_luma(in: VsOut) -> @location(0) vec4<f32> {
    return textureLoad(luma, vec2<u32>(in.pos.xy), 0);
}

@fragment
fn fs_chroma(in: VsOut) -> @location(0) vec4<f32> {
    return textureLoad(chroma, vec2<u32>(in.pos.xy), 0);
}

@fragment
fn fs_slot_luma(in: VsOut) -> @location(0) vec4<f32> {
    let span = footage_span(in.canvas);
    let ycc = footage_ycc(luma, chroma, samp, FOOTAGE_PLAYING, in.canvas, span);
    return vec4(ycc.x, 0.0, 0.0, 1.0);
}

@fragment
fn fs_slot_chroma(in: VsOut) -> @location(0) vec4<f32> {
    let span = footage_span(in.canvas);
    let ycc = footage_ycc(luma, chroma, samp, FOOTAGE_PLAYING, in.canvas, span);
    return vec4(ycc.yz, 0.0, 1.0);
}
