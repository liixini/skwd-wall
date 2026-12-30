@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    let x = f32(i32(vi) / 2) * 4.0 - 1.0;
    let y = f32(i32(vi) % 2) * 4.0 - 1.0;
    return VsOut(vec4(x, y, 0.0, 1.0), vec2(x * 0.5 + 0.5, 0.5 - y * 0.5));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(tex, samp, in.uv);
}

@fragment
fn fs_texel(in: VsOut) -> @location(0) vec4<f32> {
    return textureLoad(tex, vec2<i32>(in.pos.xy), 0);
}
