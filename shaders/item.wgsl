struct Globals {
    resolution: vec2<f32>,
    time: f32,
    vis: f32,
    clip: vec4<f32>,
    encoding: vec4<f32>,
    still: vec4<f32>,
    blur_copies: vec4<u32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var near_tex: texture_2d_array<f32>;
@group(0) @binding(2) var far_tex: texture_2d_array<f32>;
@group(0) @binding(3) var samp: sampler;
@group(0) @binding(4) var preview_tex: texture_2d<f32>;
struct Slot {
    size: vec2<u32>,
    kind: u32,
    layer: u32,
    uv_scale: vec2<f32>,
    uv_off: vec2<f32>,
    origin: vec2<u32>,
    fill: i32,
    flags: u32,
    background: vec4<f32>,
}

const SLOT_RGBA: u32 = 4u;
const SLOT_NATIVE: u32 = 5u;
const SLOT_UHD: u32 = 6u;
const SLOT_QHD: u32 = 7u;
const SLOT_ALPHA: u32 = 1u;
const SLOT_BLUR: u32 = 2u;

@group(0) @binding(5) var sharp_luma: texture_2d_array<f32>;
@group(0) @binding(7) var footage_luma: texture_2d<f32>;
@group(0) @binding(8) var footage_chroma: texture_2d<f32>;
@group(0) @binding(11) var sharp_chroma: texture_2d_array<f32>;
@group(0) @binding(12) var<uniform> sharp_slots: array<Slot, SHARP_SLOTS>;
@group(0) @binding(13) var sharp_rgba: texture_2d_array<f32>;
@group(0) @binding(14) var blur_tex: texture_2d_array<f32>;
@group(0) @binding(15) var stills_native: texture_2d_array<f32>;
@group(0) @binding(16) var stills_uhd: texture_2d_array<f32>;
@group(0) @binding(17) var stills_qhd: texture_2d_array<f32>;
@group(0) @binding(18) var stills_fhd: texture_2d_array<f32>;

var<private> card_span: vec2<f32>;
var<private> screen_span: vec2<f32>;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) radii: vec4<f32>,
    @location(2) fill: vec4<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) border: vec4<f32>,
    @location(5) params: vec4<f32>,
    @location(6) uv: vec4<f32>,
    @location(7) crop: vec4<f32>,
    @location(8) misc: vec4<u32>,
    @location(9) flip: vec4<f32>,
    @location(10) shape: vec4<f32>,
    @location(11) quad_a: vec4<f32>,
    @location(12) quad_b: vec4<f32>,
    @location(13) quad_w: vec4<f32>,
    @location(14) quad_l: vec4<f32>,
}

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) half_ext: vec2<f32>,
    @location(2) radii: vec4<f32>,
    @location(3) fill: vec4<f32>,
    @location(4) tint: vec4<f32>,
    @location(5) border: vec4<f32>,
    @location(6) params: vec4<f32>,
    @location(7) uv: vec4<f32>,
    @location(8) crop: vec4<f32>,
    @location(9) @interpolate(flat) misc: vec4<u32>,
    @location(10) world: vec2<f32>,
    @location(11) flip: vec4<f32>,
    @location(12) shape: vec4<f32>,
    @location(13) @interpolate(flat) quad_l: vec4<f32>,
    @location(14) @interpolate(flat) quad_w: vec4<f32>,
}

const PROJECTED: u32 = 128u;
const RIBBON_COLUMNS: u32 = 4096u;
const GHOST: u32 = 8192u;
const BACKDROP: u32 = 16384u;
const BACKFACE: u32 = 32768u;
const MUTED: u32 = 65536u;
const UNFRAMED_RECT: u32 = 131072u;
const CHAMFER: u32 = 262144u;
const SHARP: u32 = 524288u;
const SHARP_SLOTS: u32 = 24u;
const STAND_IN: u32 = 8388608u;
const HOLE: u32 = 16777216u;
const BLUR_COPY_BASE_MIP: f32 = 1.0;
const COPY_MASK_BITS: u32 = 32u;
const FAR_TEXELS: vec2<f32> = vec2(160.0, 88.0);
const BINOMIAL_PEAK: i32 = 2;
const BINOMIAL_SUM: f32 = 16.0;
const FOOTAGE: u32 = 4u;
const SECTOR: u32 = 4u;
const SECTOR_BARE_START: u32 = 8u;
const SECTOR_BARE_END: u32 = 16u;
const QUAD_RIGHT: u32 = 26u;
const QUAD_TOP: u32 = 52u;
const PROJECTED_CORNERS: u32 = 3700u;
const CORNER_BITS: u32 = 2u;
const CORNER_MASK: u32 = 3u;
const DOF_TAP: vec2<f32> = vec2(0.85, 0.3);
const DOF_TAPS: i32 = 5;
const DOF_SPLIT_TAPS: i32 = DOF_TAPS + 2;
const CHANNELS: i32 = 3;
const SECTOR_RIB: u32 = 1048576u;
const SECTOR_SQUEEZE: u32 = 2097152u;
const SECTOR_LINE: u32 = 4194304u;
const SECTOR_LAP_START: u32 = 33554432u;
const SECTOR_LAP_END: u32 = 67108864u;
const RIB_NONE: f32 = 1e6;
const FLIP_FLOOR: f32 = 0.001;
const SQUEEZE_FLOOR: f32 = 1e-4;
const SECTOR_PROFILE: f32 = 1.6;

fn quad_sign(mask: u32, vi: u32) -> f32 {
    return select(-1.0, 1.0, ((mask >> vi) & 1u) != 0u);
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: Instance) -> VsOut {
    let c = vec2(quad_sign(QUAD_RIGHT, vi), quad_sign(QUAD_TOP, vi));
    let half_bb = vec2(inst.rect.z, inst.rect.w) + vec2(2.0, 2.0);
    var local = c * half_bb;
    var world = inst.rect.xy + local;
    var w = 1.0;
    if ((inst.misc.w & PROJECTED) != 0u) {
        let ci = (PROJECTED_CORNERS >> (vi * CORNER_BITS)) & CORNER_MASK;
        let pair = select(inst.quad_a, inst.quad_b, ci >= 2u);
        let lane = (ci & 1u) * 2u;
        world = vec2(pair[lane], pair[lane + 1u]);
        w = inst.quad_w[ci];
        let along = inst.quad_l[ci];
        if ((inst.misc.w & RIBBON_COLUMNS) != 0u) {
            local = vec2(along, c.y * half_bb.y);
        } else {
            local = vec2(c.x * (half_bb.x + inst.shape.y), along);
        }
    }
    let ndc = vec2(
        world.x / globals.resolution.x * 2.0 - 1.0,
        1.0 - world.y / globals.resolution.y * 2.0,
    );

    return VsOut(
        vec4(ndc * w, 0.0, w),
        local,
        vec2(inst.rect.z, inst.rect.w),
        inst.radii,
        inst.fill,
        inst.tint,
        inst.border,
        inst.params,
        inst.uv,
        inst.crop,
        inst.misc,
        world,
        inst.flip,
        inst.shape,
        inst.quad_l,
        inst.quad_w,
    );
}

fn ribbon_cut(in: VsOut) -> f32 {
    let he = max(in.half_ext, vec2(1.0));
    if ((in.misc.w & RIBBON_COLUMNS) != 0u) {
        let f = clamp(in.local.y / he.y * 0.5 + 0.5, -0.5, 1.5);
        let left = mix(in.quad_l.x, in.quad_l.w, f);
        let right = mix(in.quad_l.y, in.quad_l.z, f);
        return max(left - in.local.x, in.local.x - right);
    }
    let f = clamp(in.local.x / he.x * 0.5 + 0.5, -0.5, 1.5);
    let top = mix(in.quad_l.x, in.quad_l.y, f);
    let bottom = mix(in.quad_l.w, in.quad_l.z, f);
    return max(top - in.local.y, in.local.y - bottom);
}

fn backdrop_blur(in: VsOut, norm: vec2<f32>, radius: f32) -> vec3<f32> {
    var acc = vec3(0.0);
    for (var i = 0; i < 16; i++) {
        let fi = f32(i) + 0.5;
        let ang = fi * 2.39996323;
        let r = sqrt(fi / 16.0) * radius;
        acc += blur_lod(in, norm + vec2(cos(ang), sin(ang)) * r, 4.0);
    }
    return acc / 16.0;
}

fn ghost_blur(in: VsOut, norm: vec2<f32>, radius: f32) -> vec3<f32> {
    let aspect = max(in.half_ext.x, 1.0) / max(in.half_ext.y, 1.0);
    var acc = vec3(0.0);
    for (var i = 0; i < 12; i++) {
        let fi = f32(i) + 0.5;
        let ang = fi * 2.39996323;
        let r = sqrt(fi / 12.0) * radius;
        let p = norm + vec2(cos(ang), sin(ang) * aspect) * r;
        if (in.misc.x == 1u) {
            acc += blur_lod(in, p, 1.0);
        } else {
            acc += sample_card(in, p);
        }
    }
    return acc / 12.0;
}

fn backdrop_grade(in: VsOut, rgb_in: vec3<f32>) -> vec3<f32> {
    var rgb = (rgb_in - vec3(0.5)) * 1.25 + vec3(0.5);
    rgb = max(rgb, vec3(0.0)) * 0.38;
    let norm = in.local / (2.0 * max(in.half_ext, vec2(1.0))) + vec2(0.5);
    let p = length((norm - vec2(0.5, 0.44)) / vec2(0.7, 0.6));
    var veil = 0.72 * clamp(p / 0.7, 0.0, 1.0);
    veil = veil + 0.24 * clamp((p - 0.7) / 0.3, 0.0, 1.0);
    rgb = mix(rgb, vec3(4.0, 4.0, 6.0) / 255.0, clamp(veil, 0.0, 0.96));
    let line = step(fract(in.world.y / 3.0), 0.34) - 0.34;
    return rgb + vec3(line * 0.008);
}

struct Sheared {
    q: vec2<f32>,
    b: vec2<f32>,
    lean: vec2<f32>,
}

fn sheared(p: vec2<f32>, b_in: vec2<f32>, skew: f32, edge_tilt: f32) -> Sheared {
    let sx = skew * 0.5;
    let ty = edge_tilt * 0.5;
    let b = max(b_in - abs(vec2(sx, ty)), vec2(1.0));
    let det = b.x * b.y - sx * ty;
    let safe_det = select(det, select(-1.0, 1.0, det >= 0.0), abs(det) < 1.0);
    let q = vec2(
        (b.y * p.x + sx * p.y) / safe_det * b.x,
        (ty * p.x + b.x * p.y) / safe_det * b.y,
    );
    return Sheared(q, b, vec2(sx, ty));
}

fn corner_size(q: vec2<f32>, sizes: vec4<f32>) -> f32 {
    if (q.y < 0.0) {
        return select(sizes.y, sizes.x, q.x < 0.0);
    }
    return select(sizes.z, sizes.w, q.x < 0.0);
}

fn sd_sheared_rounded_box(
    p: vec2<f32>,
    b_in: vec2<f32>,
    radii: vec4<f32>,
    skew: f32,
    edge_tilt: f32,
) -> f32 {
    let s = sheared(p, b_in, skew, edge_tilt);
    let r = corner_size(s.q, radii);
    let d = abs(s.q) - s.b + vec2(r);
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2(0.0))) - r;
}

fn sd_sheared_chamfered_box(
    p: vec2<f32>,
    b_in: vec2<f32>,
    cuts: vec4<f32>,
    skew: f32,
    edge_tilt: f32,
) -> f32 {
    let s = sheared(p, b_in, skew, edge_tilt);
    let a = abs(s.q);
    let e = a - s.b;
    let boxed = min(max(e.x, e.y), 0.0) + length(max(e, vec2(0.0)));
    let c = corner_size(s.q, cuts);
    if (c <= 0.0) {
        return boxed;
    }
    let edges = vec2(length(vec2(s.b.x, s.lean.y)), length(vec2(s.lean.x, s.b.y)));
    let cut = c * s.b / edges;
    let n = normalize(vec2(cut.y, cut.x));
    return max(boxed, dot(a - vec2(s.b.x - cut.x, s.b.y), n));
}

fn sd_card(
    p: vec2<f32>,
    b_in: vec2<f32>,
    sizes: vec4<f32>,
    skew: f32,
    edge_tilt: f32,
    flags: u32,
) -> f32 {
    if ((flags & CHAMFER) != 0u) {
        return sd_sheared_chamfered_box(p, b_in, sizes, skew, edge_tilt);
    }
    return sd_sheared_rounded_box(p, b_in, sizes, skew, edge_tilt);
}

fn sd_convex_wedge(q: vec2<f32>, n0: vec2<f32>, n1: vec2<f32>) -> f32 {
    let h0 = -dot(q, n0);
    let h1 = -dot(q, n1);
    if (h0 <= 0.0 && h1 <= 0.0) {
        return max(h0, h1);
    }
    let r0 = select(length(q), abs(h0), dot(q, vec2(n0.y, -n0.x)) > 0.0);
    let r1 = select(length(q), abs(h1), dot(q, vec2(-n1.y, n1.x)) > 0.0);
    return min(r0, r1);
}

fn sector_reflex(n0: vec2<f32>, n1: vec2<f32>) -> bool {
    return n0.x * n1.y - n0.y * n1.x > 0.0;
}

fn sector_bent(q: vec2<f32>, bend: f32, span: f32) -> vec2<f32> {
    if (bend == 0.0) {
        return q;
    }
    let turn = bend * pow(length(q) / span, SECTOR_PROFILE);
    let c = cos(turn);
    let s = sin(turn);
    return vec2(q.x * c + q.y * s, q.y * c - q.x * s);
}

fn sd_sector(q: vec2<f32>, normals: vec4<f32>, inner: f32, reach: f32) -> f32 {
    let n0 = normals.xy;
    let n1 = normals.zw;
    var d = sd_convex_wedge(q, n0, n1);
    if (sector_reflex(n0, n1)) {
        d = -sd_convex_wedge(q, -n1, -n0);
    }
    let radius = length(q);
    return max(d, max(radius - reach, inner - radius));
}

fn sd_ray(q: vec2<f32>, normal: vec2<f32>, reach: f32, width: f32) -> f32 {
    let along = dot(q, vec2(normal.y, -normal.x));
    return max(abs(dot(q, normal)) - width * 0.5, max(-along, length(q) - reach));
}

fn sector_sides(q: vec2<f32>, normals: vec4<f32>, start: f32, end: f32) -> f32 {
    let h0 = -dot(q, normals.xy) - start;
    let h1 = -dot(q, normals.zw) - end;
    return select(max(h0, h1), min(h0, h1), sector_reflex(normals.xy, normals.zw));
}

fn sector_seams(q: vec2<f32>, normals: vec4<f32>, border_w: f32, flags: u32) -> f32 {
    let start = select(0.0, border_w, (flags & SECTOR_BARE_START) != 0u);
    let end = select(0.0, border_w, (flags & SECTOR_BARE_END) != 0u);
    return sector_sides(q, normals, start, end);
}

fn sector_lapped(q: vec2<f32>, normals: vec4<f32>, inner: f32, reach: f32, flags: u32) -> f32 {
    let ramp = abs(normals.xz) + abs(normals.yw);
    let start = select(0.0, ramp.x, (flags & SECTOR_LAP_START) != 0u);
    let end = select(0.0, ramp.y, (flags & SECTOR_LAP_END) != 0u);
    let radius = length(q);
    return max(sector_sides(q, normals, start, end), max(radius - reach, inner - radius));
}

fn edge_strip(q: vec2<f32>, normal: vec2<f32>, ray: vec2<f32>, half_w: f32) -> f32 {
    return max(abs(dot(q, normal)) - half_w, -dot(q, ray));
}

fn sector_ribs(q: vec2<f32>, normals: vec4<f32>, half_w: f32, flags: u32) -> f32 {
    let start = edge_strip(q, normals.xy, vec2(normals.y, -normals.x), half_w);
    let end = edge_strip(q, normals.zw, vec2(-normals.w, normals.z), half_w);
    let shown_start = select(start, RIB_NONE, (flags & SECTOR_BARE_START) != 0u);
    let shown_end = select(end, RIB_NONE, (flags & SECTOR_BARE_END) != 0u);
    return min(shown_start, shown_end);
}

fn squeezed_unfolded(in: VsOut) -> vec2<f32> {
    let hub = in.shape.yz;
    let q = in.world - hub;
    let axis = normalize(in.radii.zw);
    let side = vec2(-axis.y, axis.x);
    let across = dot(q, side) / max(in.quad_w.w, SQUEEZE_FLOOR);
    return hub + axis * dot(q, axis) + side * across;
}

fn mirror_fold(unfolded: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    return (1.0 - abs(fract(unfolded / size * 0.5) * 2.0 - 1.0)) * size;
}

fn mirror_sign(unfolded: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    return -sign(fract(unfolded / size * 0.5) * 2.0 - 1.0);
}

fn sd_hexagon_flat(p: vec2<f32>, circumradius: f32) -> f32 {
    let a = circumradius * 0.866025;
    let q = abs(p);
    return max(dot(q, vec2(0.866025, 0.5)), q.y) - a;
}

fn sd_triangle(p: vec2<f32>, half_ext: vec2<f32>, direction: u32) -> f32 {
    var q = p / max(half_ext, vec2(1.0));
    if (direction == 1u) {
        q.y = -q.y;
    } else if (direction == 2u) {
        q = vec2(q.y, q.x);
    } else if (direction == 3u) {
        q = vec2(q.y, -q.x);
    }
    let side = (2.0 * abs(q.x) - q.y - 1.0) / 2.2360679775;
    return max(side, q.y - 1.0) * min(half_ext.x, half_ext.y);
}

fn sd_diamond(p: vec2<f32>, half_ext: vec2<f32>) -> f32 {
    let he = max(half_ext, vec2(1.0));
    let normal_len = length(vec2(he.y, he.x));
    let edge = he.x * he.y;
    let top_right = dot(p, vec2(he.y, he.x)) - edge;
    let bottom_right = dot(p, vec2(he.y, -he.x)) - edge;
    let top_left = dot(p, vec2(-he.y, he.x)) - edge;
    let bottom_left = dot(p, vec2(-he.y, -he.x)) - edge;
    return max(max(top_right, bottom_right), max(top_left, bottom_left)) / normal_len;
}

fn sample_card(in: VsOut, norm: vec2<f32>) -> vec3<f32> {
    let n = clamp(norm, vec2(0.0), vec2(1.0));
    let cropped = in.crop.xy + n * in.crop.zw;
    let uv = in.uv.xy + cropped * in.uv.zw;
    if (in.misc.x == 1u) {
        return textureSampleLevel(near_tex, samp, uv, in.misc.y, 0.0).rgb;
    }
    if (in.misc.x == 3u) {
        return textureSampleLevel(preview_tex, samp, uv, 0.0).rgb;
    }
    if (in.misc.x == FOOTAGE) {
        return playing(uv, card_span);
    }
    return textureSampleLevel(far_tex, samp, uv, in.misc.y, 0.0).rgb;
}

fn still_texel(stills: texture_2d_array<f32>, at: vec2<f32>, layer: u32) -> vec4<f32> {
    return textureSampleLevel(stills, samp, at / vec2<f32>(textureDimensions(stills)), layer, 0.0);
}

fn block_texel(slot: Slot, uv: vec2<f32>) -> vec4<f32> {
    let content = vec2<f32>(slot.size);
    let at = vec2<f32>(slot.origin) + clamp(uv * content, vec2(0.5), content - 0.5);
    switch slot.kind {
        case SLOT_NATIVE: { return still_texel(stills_native, at, slot.layer); }
        case SLOT_UHD: { return still_texel(stills_uhd, at, slot.layer); }
        case SLOT_QHD: { return still_texel(stills_qhd, at, slot.layer); }
        default: { return still_texel(stills_fhd, at, slot.layer); }
    }
}

fn block_backdrop(slot: Slot, canvas: vec2<f32>) -> vec3<f32> {
    if ((slot.flags & SLOT_BLUR) == 0u) {
        return slot.background.rgb;
    }
    let uv = footage_cover(slot.uv_scale, canvas);
    let step = footage_blur_step(vec2<f32>(slot.size));
    var total = vec3(0.0);
    for (var tap = 0; tap < TAPS; tap++) {
        total += block_texel(slot, uv + footage_offset(tap) * step).rgb;
    }
    return total / f32(TAPS);
}

fn block_sample(slot: Slot, screen: vec2<f32>) -> vec4<f32> {
    var uv = screen * slot.uv_scale + slot.uv_off;
    if (slot.fill == FILL_LETTERBOX && (any(uv < vec2(0.0)) || any(uv > vec2(1.0)))) {
        return vec4(srgb_decode(block_backdrop(slot, screen)), 1.0);
    }
    if (slot.fill == FILL_TILE) {
        uv = fract(uv);
    }
    let span = screen_span * slot.uv_scale;
    let taps = footage_taps(uv, span, span * vec2<f32>(slot.size));
    var total = vec4(0.0);
    for (var row = 0; row < taps.rows; row++) {
        for (var column = 0; column < taps.columns; column++) {
            total += block_texel(slot, taps.start + taps.step * vec2(f32(column), f32(row)));
        }
    }
    let texel = total / f32(taps.rows * taps.columns);
    if ((slot.flags & SLOT_ALPHA) == 0u) {
        return vec4(srgb_decode(texel.rgb), 1.0);
    }
    if (slot.fill == FILL_PLAIN) {
        return vec4(srgb_decode(texel.rgb), texel.a);
    }
    var under = vec3(0.0);
    if (slot.fill == FILL_LETTERBOX) {
        under = block_backdrop(slot, screen);
    }
    return vec4(srgb_decode(mix(under, texel.rgb, texel.a)), 1.0);
}

fn sharp_sample(screen: vec2<f32>, layer: i32) -> vec4<f32> {
    let slot = sharp_slots[layer];
    if (slot.kind >= SLOT_NATIVE) {
        return block_sample(slot, screen);
    }
    let content = max(vec2<f32>(slot.size), vec2(1.0));
    let at = screen * content;
    if (slot.kind == SLOT_RGBA) {
        let uv = clamp(at, vec2(0.5), content - 0.5) / vec2<f32>(textureDimensions(sharp_rgba));
        return textureSampleLevel(sharp_rgba, samp, uv, slot.layer, 0.0);
    }
    let chroma = ceil(content * 0.5);
    let luma_uv = clamp(at, vec2(0.5), content - 0.5) / vec2<f32>(textureDimensions(sharp_luma));
    let chroma_at = clamp(at * 0.5, vec2(0.5), chroma - 0.5);
    let chroma_uv = chroma_at / vec2<f32>(textureDimensions(sharp_chroma));
    let y = textureSampleLevel(sharp_luma, samp, luma_uv, slot.layer, 0.0).r;
    let c = textureSampleLevel(sharp_chroma, samp, chroma_uv, slot.layer, 0.0).rg;
    return vec4(srgb_decode(ycc_rgb(vec3(y, c), slot.kind)), 1.0);
}

fn playing(canvas: vec2<f32>, span: vec2<f32>) -> vec3<f32> {
    let rgb = footage_rgb(footage_luma, footage_chroma, samp, FOOTAGE_PLAYING, canvas, span);
    return srgb_decode(rgb);
}

fn near_uv(in: VsOut, norm: vec2<f32>) -> vec2<f32> {
    let n = clamp(norm, vec2(0.0), vec2(1.0));
    let cropped = in.crop.xy + n * in.crop.zw;
    return in.uv.xy + cropped * in.uv.zw;
}

fn near_lod(in: VsOut, norm: vec2<f32>, lod: f32) -> vec3<f32> {
    return textureSampleLevel(near_tex, samp, near_uv(in, norm), in.misc.y, lod).rgb;
}

fn blur_lod(in: VsOut, norm: vec2<f32>, lod: f32) -> vec3<f32> {
    let layer = in.misc.y;
    let word = select(globals.blur_copies.x, globals.blur_copies.y, layer >= COPY_MASK_BITS);
    if (((word >> (layer % COPY_MASK_BITS)) & 1u) == 0u) {
        return near_lod(in, norm, lod);
    }
    let uv = near_uv(in, norm);
    return textureSampleLevel(blur_tex, samp, uv, layer, lod - BLUR_COPY_BASE_MIP).rgb;
}

fn card_dof(in: VsOut, norm: vec2<f32>, blur: f32, ca: f32) -> vec3<f32> {
    let dirn = in.local / max(in.half_ext, vec2(1.0));
    let ca_off = dirn * ca * 0.016;
    if (in.misc.x == 1u) {
        let lod = blur * 3.4;
        if (ca > 0.01) {
            let r = near_lod(in, norm + ca_off, lod).r;
            let g = near_lod(in, norm, lod).g;
            let b = near_lod(in, norm - ca_off, lod).b;
            return vec3(r, g, b);
        }
        return near_lod(in, norm, lod);
    }
    let rad = blur * 0.05;
    let split = ca > 0.01;
    var acc = vec3(0.0);
    var fringe = vec2(0.0);
    var tap = DOF_TAP;
    for (var t: i32 = 0; t < select(DOF_TAPS, DOF_SPLIT_TAPS, split); t++) {
        var off = vec2(0.0);
        if (t >= DOF_TAPS) {
            off = select(ca_off, -ca_off, t > DOF_TAPS);
        } else if (t > 0) {
            off = tap * rad;
            tap = vec2(-tap.y, tap.x);
        }
        let rgb = sample_card(in, norm + off);
        if (t < DOF_TAPS) {
            acc += rgb;
        } else if (t == DOF_TAPS) {
            fringe.x = rgb.r;
        } else {
            fringe.y = rgb.b;
        }
    }
    let rgb = acc / f32(DOF_TAPS);
    if (split) {
        return vec3(mix(rgb.r, fringe.x, 0.7), rgb.g, mix(rgb.b, fringe.y, 0.7));
    }
    return rgb;
}

fn stand_in(in: VsOut, norm: vec2<f32>, radius: f32) -> vec3<f32> {
    let centre = in.crop.xy + clamp(norm, vec2(0.0), vec2(1.0)) * in.crop.zw;
    let step = radius / FAR_TEXELS;
    let lod = log2(max(f32(textureDimensions(near_tex).x) / FAR_TEXELS.x, 1.0));
    var acc = vec3(0.0);
    for (var y: i32 = -1; y <= 1; y++) {
        for (var x: i32 = -1; x <= 1; x++) {
            let tap = clamp(centre + vec2(f32(x), f32(y)) * step, vec2(0.0), vec2(1.0));
            let uv = in.uv.xy + tap * in.uv.zw;
            var rgb: vec3<f32>;
            if (in.misc.x == 1u) {
                rgb = textureSampleLevel(near_tex, samp, uv, in.misc.y, lod).rgb;
            } else {
                rgb = textureSampleLevel(far_tex, samp, uv, in.misc.y, 0.0).rgb;
            }
            acc += rgb * f32((BINOMIAL_PEAK - abs(x)) * (BINOMIAL_PEAK - abs(y)));
        }
    }
    return acc / BINOMIAL_SUM;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.299, 0.587, 0.114));
}

const EDGE_EPSILON: f32 = 0.0001;

fn edge_coverage(distance: f32, gradient: vec2<f32>) -> f32 {
    let span = abs(gradient);
    let major = max(max(span.x, span.y), EDGE_EPSILON);
    let minor = min(span.x, span.y);
    let offset = abs(distance);
    let tail = max((major + minor) * 0.5 - offset, 0.0);
    let corner = tail * tail / (2.0 * major * max(minor, EDGE_EPSILON));
    let center = clamp(0.5 - offset / major, 0.0, 1.0);
    let outside = select(corner, center, offset <= (major - minor) * 0.5);
    return select(1.0 - outside, outside, distance >= 0.0);
}

fn framed_color(base: vec4<f32>, border: vec4<f32>, shape_a: f32, stroke_a: f32) -> vec4<f32> {
    let fill_a = (shape_a - stroke_a) * base.a;
    return vec4(base.rgb * fill_a + border.rgb * stroke_a, fill_a + stroke_a);
}

fn srgb_encode(linear: vec3<f32>) -> vec3<f32> {
    let low = linear * 12.92;
    let high = 1.055 * pow(linear, vec3(1.0 / 2.4)) - vec3(0.055);
    return select(high, low, linear <= vec3(0.0031308));
}

fn faded(color: vec4<f32>, fade: f32) -> vec4<f32> {
    if (globals.encoding.x < 0.5) {
        return color * fade;
    }
    if (fade >= 1.0) {
        return color;
    }
    return vec4(srgb_decode(srgb_encode(color.rgb) * fade), color.a * fade);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let skew = in.params.x;
    let border_w = in.params.y;
    let opacity = in.params.z;
    let fade = in.params.w;
    if ((in.misc.w & 64u) == 64u) {
        let blur = max(border_w, 1.0);
        let he = max(in.half_ext - vec2(blur * 0.8), vec2(1.0));
        let ds = sd_card(in.local, he, in.radii, 0.0, 0.0, in.misc.w);
        let sa = in.fill.a * pow(clamp(1.0 - (ds + blur * 0.2) / blur, 0.0, 1.0), 1.7) * opacity;
        let vfs = clamp(globals.vis, 0.0, 1.0);
        return faded(vec4(in.fill.rgb * sa, sa), vfs);
    }
    var card_p = in.local;
    if ((in.misc.w & BACKFACE) != 0u) {
        if ((in.misc.w & RIBBON_COLUMNS) != 0u) {
            card_p.x = 2.0 * in.shape.z - card_p.x;
        } else {
            card_p.y = 2.0 * in.shape.z - card_p.y;
        }
    }
    var d: f32;
    let sector = (in.misc.w & SECTOR) != 0u;
    let rib = sector && (in.misc.w & SECTOR_RIB) != 0u;
    let squeeze = sector && (in.misc.w & SECTOR_SQUEEZE) != 0u;
    var hub_q = in.world - in.shape.yz;
    if (sector) {
        hub_q = sector_bent(hub_q, in.quad_w.z, in.radii.y);
    }
    var source = in.world;
    var norm_dx = vec2(0.0);
    var norm_dy = vec2(0.0);
    if (squeeze) {
        let unfolded = squeezed_unfolded(in);
        let fold = mirror_sign(unfolded, globals.resolution);
        source = mirror_fold(unfolded, globals.resolution);
        norm_dx = (dpdx(card_p) + fold * dpdx(unfolded) - dpdx(in.world)) / (2.0 * in.half_ext);
        norm_dy = (dpdy(card_p) + fold * dpdy(unfolded) - dpdy(in.world)) / (2.0 * in.half_ext);
    }
    if ((in.misc.w & 1u) == 1u) {
        let shape = (in.misc.w >> 8u) & 15u;
        if (shape >= 1u && shape <= 4u) {
            d = sd_triangle(in.local, in.half_ext, shape - 1u);
        } else if (shape == 5u) {
            d = sd_diamond(in.local, in.half_ext);
        } else if (shape == 6u) {
            d = sd_diamond(in.local, in.half_ext);
        } else {
            d = sd_hexagon_flat(in.local, in.half_ext.x);
        }
    } else if ((in.misc.w & SECTOR_LINE) != 0u) {
        d = sd_ray(hub_q, in.quad_l.xy, in.shape.w, border_w);
    } else if (sector) {
        d = sd_sector(hub_q, in.quad_l, in.shape.x, in.shape.w);
    } else {
        d = sd_card(card_p, in.half_ext, in.radii, skew, in.shape.x, in.misc.w);
    }
    if ((in.misc.w & PROJECTED) != 0u) {
        d = max(d, ribbon_cut(in));
    }
    var rib_d = 0.0;
    var rib_grad = vec2(0.0);
    if (rib) {
        let radius = length(hub_q);
        let ribs = sector_ribs(hub_q, in.quad_l, border_w * 0.5, in.misc.w);
        rib_d = max(ribs, max(radius - in.shape.w, in.shape.x - radius));
        rib_grad = vec2(dpdx(rib_d), dpdy(rib_d));
        d = min(d, rib_d);
    }
    let grad = vec2(dpdx(d), dpdy(d));
    card_span = footage_span(card_p / (2.0 * max(in.half_ext, vec2(1.0)))) * abs(in.crop.zw * in.uv.zw);
    screen_span = footage_span(source / globals.resolution);
    let stroke_d = select(d, sector_seams(hub_q, in.quad_l, border_w, in.misc.w), sector);
    let stroke_grad = vec2(dpdx(stroke_d), dpdy(stroke_d));
    var shape_a = select(
        edge_coverage(d, grad),
        step(d, 0.0),
        (in.misc.w & UNFRAMED_RECT) != 0u,
    );
    let lap_d = sector_lapped(hub_q, in.quad_l, in.shape.x, in.shape.w, in.misc.w);
    let lap_grad = vec2(dpdx(lap_d), dpdy(lap_d));
    if (sector && (in.misc.w & (SECTOR_LAP_START | SECTOR_LAP_END)) != 0u) {
        shape_a = max(shape_a, edge_coverage(lap_d, lap_grad));
    }

    if ((in.misc.w & 32u) == 32u && in.misc.x > 0u) {
        let bend = clamp(in.flip.w, -2.7, 2.7);
        let par = in.flip.y;
        let pad = max(in.flip.z, 1.0);
        let hw = in.half_ext.x / pad;
        let hh = in.half_ext.y / pad;
        var loc = in.local;
        let yn = clamp(loc.y / max(hh, 1.0), -1.35, 1.35);
        loc.x -= bend * hw * 0.5 * yn * yn;
        loc.y *= 1.0 + abs(bend) * 0.12 * (1.0 - clamp(abs(loc.x / max(hw, 1.0)), 0.0, 1.0));
        let d2 = sd_card(loc, vec2(hw, hh), in.radii, skew, in.shape.x, in.misc.w);
        let grad2 = vec2(dpdx(d2), dpdy(d2));
        let sa = edge_coverage(d2, grad2);
        var norm = clamp(loc / (2.0 * vec2(hw, hh)) + vec2(0.5), vec2(0.0), vec2(1.0));
        norm.x = clamp(norm.x + par * 0.05, 0.0, 1.0);
        let ca = abs(bend) * 0.02;
        var col = vec3(0.0);
        for (var channel = 0; channel < CHANNELS; channel++) {
            let shifted = clamp(norm.x + ca * f32(1 - channel), 0.0, 1.0);
            col[channel] = sample_card(in, vec2(shifted, norm.y))[channel];
        }
        col = mix(col, in.tint.rgb, in.tint.a);
        let op = in.params.z;
        let vf2 = clamp(globals.vis, 0.0, 1.0);
        let fade2 = in.params.w;
        let base2 = mix(in.fill.rgb, col, fade2);
        let bw = in.params.y;
        let sa2 = (sa - edge_coverage(d2 + bw, grad2)) * in.border.a;
        return faded(framed_color(vec4(base2, 1.0), in.border, sa, sa2) * op, vf2);
    }
    var base = in.fill;
    if (in.misc.x > 0u) {
        let registered = (card_p + source - in.world) / (2.0 * in.half_ext) + vec2(0.5);
        let norm = select(clamp(registered, vec2(0.0), vec2(1.0)), registered, squeeze);
        let blur = in.flip.w;
        let ca = select(0.0, in.flip.y, in.flip.x < FLIP_FLOOR);
        var rgb: vec3<f32>;
        if ((in.misc.w & GHOST) != 0u) {
            rgb = ghost_blur(in, norm, 0.06 * in.flip.w);
        } else if ((in.misc.w & BACKDROP) != 0u && in.misc.x == 1u) {
            rgb = backdrop_grade(in, backdrop_blur(in, norm, 0.05 * in.flip.w));
        } else if ((in.misc.w & STAND_IN) != 0u) {
            rgb = stand_in(in, norm, blur);
        } else if (blur > 0.01 || ca > 0.01) {
            rgb = card_dof(in, norm, blur, ca);
        } else {
            let cropped = in.crop.xy + norm * in.crop.zw;
            let uv = in.uv.xy + cropped * in.uv.zw;
            let uv_dx = norm_dx * in.crop.zw * in.uv.zw;
            let uv_dy = norm_dy * in.crop.zw * in.uv.zw;
            var tex: vec4<f32>;
            if (squeeze) {
                if (in.misc.x == 1u) {
                    tex = textureSampleGrad(near_tex, samp, uv, in.misc.y, uv_dx, uv_dy);
                } else if (in.misc.x == 3u) {
                    tex = textureSampleGrad(preview_tex, samp, uv, uv_dx, uv_dy);
                } else if (in.misc.x == FOOTAGE) {
                    tex = vec4(playing(uv, sqrt(uv_dx * uv_dx + uv_dy * uv_dy)), 1.0);
                } else {
                    tex = textureSampleGrad(far_tex, samp, uv, in.misc.y, uv_dx, uv_dy);
                }
            } else if (in.misc.x == 1u) {
                tex = textureSample(near_tex, samp, uv, in.misc.y);
            } else if (in.misc.x == 3u) {
                tex = textureSample(preview_tex, samp, uv);
            } else if (in.misc.x == FOOTAGE) {
                tex = vec4(playing(uv, card_span), 1.0);
            } else {
                tex = textureSample(far_tex, samp, uv, in.misc.y);
            }
            rgb = tex.rgb;
        }
        if ((in.misc.w & GHOST) != 0u) {
            rgb = vec3(luma(rgb) * 1.7);
        }
        if ((in.misc.w & (BACKFACE | MUTED)) != 0u) {
            rgb = vec3(clamp((luma(rgb) - 0.5) * 1.15 + 0.5, 0.0, 1.0) * 0.5);
        }
        base = mix(in.fill, vec4(rgb, 1.0), fade);
    }
    if ((in.misc.w & SHARP) != 0u) {
        let screen = clamp(source / globals.resolution, vec2(0.0), vec2(1.0));
        let layer = i32(in.quad_w.y + 0.5);
        var picture = sharp_sample(screen, layer);
        if (layer == footage.live.x) {
            picture = mix(vec4(playing(screen, screen_span), 1.0), picture, globals.still.x);
        }
        base = picture;
    }
    if ((in.misc.w & 2u) != 0u) {
        let sweep = fract(globals.time / 1.2);
        let nx = clamp(in.local.x / (2.0 * max(in.half_ext.x, 1.0)) + 0.5, 0.0, 1.0);
        let band = 1.0 - abs(nx - sweep * 1.5 + 0.25) / 0.25;
        base = vec4(base.rgb + vec3(0.35) * clamp(band, 0.0, 1.0) * 0.35, base.a);
    }
    base = flipped(in, base);
    base = vec4(mix(base.rgb, in.tint.rgb, in.tint.a), base.a);

    var stroke_a = (shape_a - edge_coverage(stroke_d + border_w, stroke_grad)) * in.border.a;
    if (sector) {
        stroke_a = select(max(stroke_a, 0.0), 0.0, border_w <= 0.0);
    }
    if (rib) {
        stroke_a = edge_coverage(rib_d, rib_grad) * in.border.a;
    }
    var color = framed_color(base, in.border, shape_a, stroke_a) * opacity;
    if ((in.misc.w & HOLE) != 0u) {
        let gap = in.quad_l.z - distance(in.world, in.quad_l.xy);
        color *= edge_coverage(gap, vec2(dpdx(gap), dpdy(gap)));
    }
    if (in.misc.z == 1u) {
        let inside = step(globals.clip.x, in.world.x)
            * step(globals.clip.y, in.world.y)
            * step(in.world.x, globals.clip.z)
            * step(in.world.y, globals.clip.w);
        color *= inside;
    }
    return faded(color, clamp(globals.vis, 0.0, 1.0));
}
