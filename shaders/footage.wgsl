struct Shown {
    uv_scale: vec2<f32>,
    uv_off: vec2<f32>,
    fill: i32,
    background_blur: f32,
    extent: vec2<f32>,
    background: vec4<f32>,
    colour: u32,
}

struct Footage {
    shown: array<Shown, 2>,
    live: vec4<i32>,
    taps: array<vec4<f32>, 24>,
}

@group(0) @binding(6) var<uniform> footage: Footage;

const FOOTAGE_PLAYING: u32 = 0u;
const FOOTAGE_OUTGOING: u32 = 1u;
const FILL_PLAIN: i32 = 0;
const FILL_LETTERBOX: i32 = 1;
const FILL_TILE: i32 = 2;
const BACKGROUND_RADIUS: f32 = 0.035;
const TAP_PAIRS: i32 = 24;
const TAPS: i32 = TAP_PAIRS * 2;
const TAP_REACH: f32 = 2.0;
const TAP_LIMIT: f32 = 8.0;
const TAP_SLACK: f32 = 0.01;
const LUMA_FLOOR: f32 = 16.0 / 255.0;
const LUMA_SPAN: f32 = 255.0 / 219.0;
const CHROMA_MID: f32 = 128.0 / 255.0;
const CHROMA_SPAN: f32 = 255.0 / 224.0;
const COLOUR_FULL: u32 = 1u;
const COLOUR_BT709: u32 = 2u;
const BT601: vec2<f32> = vec2(0.299, 0.114);
const BT709: vec2<f32> = vec2(0.2126, 0.0722);

fn srgb_decode(encoded: vec3<f32>) -> vec3<f32> {
    let low = encoded / 12.92;
    let high = pow((encoded + vec3(0.055)) / 1.055, vec3(2.4));
    return select(high, low, encoded <= vec3(0.04045));
}

fn colour_weights(colour: u32) -> vec2<f32> {
    return select(BT601, BT709, (colour & COLOUR_BT709) != 0u);
}

fn ycc_rgb(ycc: vec3<f32>, colour: u32) -> vec3<f32> {
    let weights = colour_weights(colour);
    let full = (colour & COLOUR_FULL) != 0u;
    let y = select((ycc.x - LUMA_FLOOR) * LUMA_SPAN, ycc.x, full);
    let c = (ycc.yz - CHROMA_MID) * select(CHROMA_SPAN, 1.0, full);
    let r = y + 2.0 * (1.0 - weights.x) * c.y;
    let b = y + 2.0 * (1.0 - weights.y) * c.x;
    let g = (y - weights.x * r - weights.y * b) / (1.0 - weights.x - weights.y);
    return clamp(vec3(r, g, b), vec3(0.0), vec3(1.0));
}

fn rgb_ycc(rgb: vec3<f32>, colour: u32) -> vec3<f32> {
    let weights = colour_weights(colour);
    let full = (colour & COLOUR_FULL) != 0u;
    let y = dot(rgb, vec3(weights.x, 1.0 - weights.x - weights.y, weights.y));
    let c = vec2((rgb.b - y) / (2.0 * (1.0 - weights.y)), (rgb.r - y) / (2.0 * (1.0 - weights.x)));
    let luma = select(y / LUMA_SPAN + LUMA_FLOOR, y, full);
    return vec3(luma, c / select(CHROMA_SPAN, 1.0, full) + CHROMA_MID);
}

fn footage_span(canvas: vec2<f32>) -> vec2<f32> {
    let across = dpdx(canvas);
    let down = dpdy(canvas);
    return sqrt(across * across + down * down);
}

fn footage_offset(tap: i32) -> vec2<f32> {
    let pair = footage.taps[tap / 2];
    return select(pair.xy, pair.zw, tap % 2 == 1);
}

fn footage_texel(uv: vec2<f32>, size: vec2<u32>, extent: vec2<f32>) -> vec2<f32> {
    let half = vec2(0.5) / vec2<f32>(size);
    return clamp(uv * extent, half, extent - half);
}

struct Taps {
    start: vec2<f32>,
    step: vec2<f32>,
    columns: i32,
    rows: i32,
}

fn footage_taps(uv: vec2<f32>, span: vec2<f32>, texels: vec2<f32>) -> Taps {
    let count = clamp(ceil(texels / TAP_REACH - TAP_SLACK), vec2(1.0), vec2(TAP_LIMIT));
    let step = span / count;
    return Taps(uv - step * (count - 1.0) * 0.5, step, i32(count.x), i32(count.y));
}

fn footage_cover(uv_scale: vec2<f32>, canvas: vec2<f32>) -> vec2<f32> {
    return (canvas - 0.5) * uv_scale / max(uv_scale.x, uv_scale.y) + 0.5;
}

fn footage_blur_step(size: vec2<f32>) -> vec2<f32> {
    return vec2(min(size.x, size.y) * BACKGROUND_RADIUS) / size;
}

fn footage_filtered(
    plane: texture_2d<f32>,
    samp: sampler,
    uv: vec2<f32>,
    extent: vec2<f32>,
    span: vec2<f32>,
) -> vec4<f32> {
    let size = textureDimensions(plane);
    let taps = footage_taps(uv, span, span * vec2<f32>(size) * extent);
    var total = vec4(0.0);
    for (var row = 0; row < taps.rows; row++) {
        for (var column = 0; column < taps.columns; column++) {
            let at = taps.start + taps.step * vec2(f32(column), f32(row));
            total += textureSampleLevel(plane, samp, footage_texel(at, size, extent), 0.0);
        }
    }
    return total / f32(taps.rows * taps.columns);
}

fn footage_blurred(
    luma: texture_2d<f32>,
    chroma: texture_2d<f32>,
    samp: sampler,
    uv: vec2<f32>,
    extent: vec2<f32>,
) -> vec3<f32> {
    let luma_size = textureDimensions(luma);
    let chroma_size = textureDimensions(chroma);
    let shown = vec2<f32>(luma_size) * extent;
    let step = footage_blur_step(shown);
    var total = vec3(0.0);
    for (var tap = 0; tap < TAPS; tap++) {
        let at = uv + footage_offset(tap) * step;
        let y = textureSampleLevel(luma, samp, footage_texel(at, luma_size, extent), 0.0).r;
        let c = textureSampleLevel(chroma, samp, footage_texel(at, chroma_size, extent), 0.0).rg;
        total += vec3(y, c);
    }
    return total / f32(TAPS);
}

fn footage_ycc(
    luma: texture_2d<f32>,
    chroma: texture_2d<f32>,
    samp: sampler,
    which: u32,
    canvas: vec2<f32>,
    span: vec2<f32>,
) -> vec3<f32> {
    let uv_scale = footage.shown[which].uv_scale;
    let extent = footage.shown[which].extent;
    let fill = footage.shown[which].fill;
    var uv = canvas * uv_scale + footage.shown[which].uv_off;
    if (fill == FILL_LETTERBOX && (any(uv < vec2(0.0)) || any(uv > vec2(1.0)))) {
        if (footage.shown[which].background_blur == 0.0) {
            return rgb_ycc(footage.shown[which].background.rgb, footage.shown[which].colour);
        }
        return footage_blurred(luma, chroma, samp, footage_cover(uv_scale, canvas), extent);
    }
    if (fill == FILL_TILE) {
        uv = fract(uv);
    }
    let source = span * uv_scale;
    let y = footage_filtered(luma, samp, uv, extent, source).r;
    return vec3(y, footage_filtered(chroma, samp, uv, extent, source).rg);
}

fn footage_rgb(
    luma: texture_2d<f32>,
    chroma: texture_2d<f32>,
    samp: sampler,
    which: u32,
    canvas: vec2<f32>,
    span: vec2<f32>,
) -> vec3<f32> {
    let ycc = footage_ycc(luma, chroma, samp, which, canvas, span);
    return ycc_rgb(ycc, footage.shown[which].colour);
}
