const FLIP_BURN: i32 = 0;
const FLIP_EDGES: i32 = 1;
const FLIP_DIAGONAL: i32 = 2;
const FLIP_DEPTH: i32 = 4;
const FLIP_BOKEH: i32 = 5;
const FLIP_STREAK: i32 = 6;
const FLIP_TILES: i32 = 7;
const FLIP_SORT: i32 = 8;
const FLIP_DEFOCUS: i32 = 9;
const FLIP_CONTOUR: i32 = 10;
const FLIP_TONES: i32 = 11;
const COMPASS_TAPS: i32 = 4;
const BACK_REACH: f32 = 0.012;
const BACK_LEVEL: f32 = 0.2;
const EDGE_REACH: f32 = 0.004;
const GOLDEN_ANGLE: f32 = 2.39996323;
const BOKEH_TAPS: i32 = 40;
const DEFOCUS_TAPS: i32 = 24;
const LINE_TAPS: i32 = 16;
const STREAK_DIR: vec2<f32> = vec2(0.55, -0.83);
const WEIGHT_FLOOR: f32 = 0.0001;

fn cnoise(p: vec2<f32>) -> f32 {
    return vnoise2(p) * 0.65 + vnoise2(p * 2.13 + vec2(11.5, 3.7)) * 0.35;
}

fn vnoise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

fn compass(tap: i32) -> vec2<f32> {
    let way = select(1.0, -1.0, tap % 2 == 1);
    return select(vec2(way, 0.0), vec2(0.0, way), tap >= 2);
}

fn card_back(in: VsOut, norm: vec2<f32>) -> vec3<f32> {
    var acc = vec3(0.0);
    for (var tap = 0; tap < COMPASS_TAPS; tap++) {
        acc += sample_card(in, norm + compass(tap) * BACK_REACH);
    }
    return acc / f32(COMPASS_TAPS) * BACK_LEVEL;
}

fn edge_gradient(in: VsOut, norm: vec2<f32>) -> vec2<f32> {
    var grad = vec2(0.0);
    for (var tap = 0; tap < COMPASS_TAPS; tap++) {
        let way = compass(tap);
        grad += way * luma(sample_card(in, norm + way * EDGE_REACH));
    }
    return grad;
}

fn dusk(p: f32, floor: f32) -> f32 {
    return mix(1.0, floor, smoothstep(0.3, 1.0, p));
}

fn spread_taps(eff: i32) -> i32 {
    switch eff {
        case FLIP_BOKEH: { return BOKEH_TAPS; }
        case FLIP_DEFOCUS: { return DEFOCUS_TAPS; }
        case FLIP_STREAK, FLIP_SORT: { return LINE_TAPS; }
        default: { return 0; }
    }
}

fn spread_at(eff: i32, norm: vec2<f32>, p: f32, tap: i32, taps: i32) -> vec2<f32> {
    let along = f32(tap) / f32(taps);
    if (eff == FLIP_STREAK) {
        return norm - normalize(STREAK_DIR) * (p * 0.55) * along;
    }
    if (eff == FLIP_SORT) {
        return vec2(norm.x, clamp(norm.y - p * 0.6 * along, 0.0, 1.0));
    }
    let reach = select(p * 0.05, 0.012 + p * 0.07, eff == FLIP_BOKEH);
    let turn = f32(tap) + 0.5;
    let ang = turn * GOLDEN_ANGLE;
    return norm + vec2(cos(ang), sin(ang)) * (sqrt(turn / f32(taps)) * reach);
}

fn spread_weight(eff: i32, light: f32, along: f32) -> f32 {
    switch eff {
        case FLIP_BOKEH: { return pow(light + 0.02, 4.0); }
        case FLIP_STREAK: { return light * light * (1.0 - along) + 0.001; }
        case FLIP_SORT: { return smoothstep(0.45, 1.0, light) + 0.03; }
        default: { return 1.0; }
    }
}

fn spread_color(in: VsOut, norm: vec2<f32>, eff: i32, taps: i32, p: f32) -> vec3<f32> {
    var acc = vec3(0.0);
    var total = 0.0;
    for (var tap = 0; tap < taps; tap++) {
        let picked = sample_card(in, spread_at(eff, norm, p, tap, taps));
        let weight = spread_weight(eff, luma(picked), f32(tap) / f32(taps));
        acc += picked * weight;
        total += weight;
    }
    let spread = acc / max(total, WEIGHT_FLOOR);
    if (eff == FLIP_DEFOCUS) {
        return spread * dusk(p, 0.5);
    }
    let sharp = sample_card(in, norm);
    if (eff == FLIP_STREAK) {
        return (sharp + spread * smoothstep(0.0, 0.55, p) * 1.3) * dusk(p, 0.5);
    }
    let mixed = mix(sharp, spread, smoothstep(0.0, 0.45, p));
    if (eff == FLIP_SORT) {
        return mixed * dusk(p, 0.5);
    }
    return mixed * (1.0 + smoothstep(0.55, 1.0, luma(spread)) * 0.9) * dusk(p, 0.55);
}

fn burn_color(norm: vec2<f32>, seed: vec2<f32>, sharp: vec3<f32>, back: vec3<f32>, p: f32) -> vec3<f32> {
    let field = (1.0 - luma(sharp)) * 0.8 + cnoise(norm * 7.0 + seed) * 0.12;
    let e = field - (p * 1.25 - 0.12);
    let intact = smoothstep(0.0, 0.05, e);
    let g1 = e / 0.045;
    let glow = exp(-g1 * g1);
    let g2 = e / 0.015;
    let core = exp(-g2 * g2);
    var c = mix(back, sharp, intact);
    c = mix(c, c * vec3(0.25, 0.18, 0.15), smoothstep(0.05, -0.02, e) * intact);
    c = c + vec3(1.0, 0.5, 0.12) * glow * 1.3 + vec3(1.0, 0.9, 0.5) * core * 0.8;
    let spark = hash21(floor((norm - vec2(0.0, p * 0.1)) * 200.0) + seed);
    return c + vec3(1.0, 0.7, 0.3) * step(0.992, spark) * glow * 1.5;
}

fn sweep_color(field: f32, sharp: vec3<f32>, back: vec3<f32>, p: f32) -> vec3<f32> {
    let front = p * 1.2 - 0.1;
    let m = smoothstep(front - 0.04, front + 0.04, field);
    let g = (field - front) / 0.04;
    let glow = exp(-g * g);
    return mix(back, sharp, m) + vec3(0.7, 0.85, 1.0) * glow * 0.5;
}

fn contour_color(sharp: vec3<f32>, p: f32) -> vec3<f32> {
    let d = abs(fract(luma(sharp) * 15.0) - 0.5) * 2.0;
    let contour = 1.0 - smoothstep(0.0, 0.14, d);
    let glow = mix(sharp * 0.22, vec3(0.45, 0.85, 1.0), contour);
    return mix(sharp, glow, smoothstep(0.1, 0.55, p)) * dusk(p, 0.5);
}

fn flip_color(in: VsOut, p: f32) -> vec3<f32> {
    let eff = i32(in.flip.z + 0.5);
    let norm = clamp(in.local / (2.0 * in.half_ext) + vec2(0.5), vec2(0.0), vec2(1.0));
    let seed = vec2(in.flip.y * 1.7, in.flip.y * 0.9 + 4.0);
    let taps = spread_taps(eff);
    if (taps > 0) {
        return spread_color(in, norm, eff, taps, p);
    }
    let sharp = sample_card(in, norm);
    if (eff == FLIP_CONTOUR) {
        return contour_color(sharp, p);
    }
    var back = vec3(0.0);
    if (eff != FLIP_DEPTH && eff != FLIP_TILES) {
        back = card_back(in, norm);
    }
    if (eff == FLIP_BURN) {
        return burn_color(norm, seed, sharp, back, p);
    }
    if (eff == FLIP_DIAGONAL) {
        return sweep_color(mix((norm.x + norm.y) * 0.5, 1.0 - luma(sharp), 0.75), sharp, back, p);
    }
    if (eff == FLIP_TONES) {
        return sweep_color(1.0 - luma(sharp), sharp, back, p);
    }

    var at = norm;
    var edge = 0.0;
    var m = 0.0;
    var age = 0.0;
    let cells = mix(70.0, 22.0, p);
    if (eff == FLIP_EDGES) {
        let grad = edge_gradient(in, norm);
        edge = clamp(length(grad) * 7.0, 0.0, 1.0);
        let field = (1.0 - edge) * 0.7 + cnoise(norm * 9.0 + seed) * 0.3;
        let front = p * 1.2 - 0.1;
        m = smoothstep(front, front + 0.08, field);
        at = norm + normalize(grad + vec2(1e-4, 0.0)) * (1.0 - m) * 0.06;
    } else if (eff == FLIP_DEPTH) {
        let push = p * 0.18;
        at = norm + (norm - vec2(0.5)) * (luma(sharp) * push * 1.5 + push * 0.2);
    } else if (eff == FLIP_TILES) {
        at = (floor(norm * cells) + vec2(0.5)) / cells;
    } else {
        let order = (1.0 - luma(sharp)) * 0.85 + cnoise(norm * 8.0 + seed) * 0.15;
        age = clamp((p * 1.2 - 0.1 - order) * 2.2, 0.0, 1.0);
        if (age <= 0.0) {
            return sharp;
        }
        at = norm - vec2((cnoise(norm * 5.0 + seed) - 0.5) * 0.6, -0.5) * age * 0.13;
    }
    let moved = sample_card(in, at);

    if (eff == FLIP_EDGES) {
        return mix(back, moved, m) + vec3(0.5, 0.75, 1.0) * edge * (1.0 - m) * m * 3.5;
    }
    if (eff == FLIP_DEPTH) {
        return moved * mix(0.6, 1.1, luma(sharp)) * dusk(p, 0.42);
    }
    if (eff == FLIP_TILES) {
        let cell = fract(norm * cells) - vec2(0.5);
        let bevel = clamp(1.0 - (abs(cell.x) + abs(cell.y)) * 0.8, 0.45, 1.25);
        return moved * bevel * (0.7 + luma(moved) * 0.7) * dusk(p, 0.5);
    }
    let grain = hash21(floor(at * 150.0) + seed);
    let e = (age - 0.1) / 0.12;
    let glow = exp(-e * e);
    let ash = mix(back, moved + vec3(0.8, 0.4, 0.15) * glow, step(age, grain) * (1.0 - age));
    return ash + vec3(1.0, 0.85, 0.6) * step(0.99, grain) * glow * 0.7;
}

fn flipped(in: VsOut, base: vec4<f32>) -> vec4<f32> {
    if (in.flip.x <= FLIP_FLOOR || in.misc.x == 0u) {
        return base;
    }
    return vec4(flip_color(in, clamp(in.flip.x, 0.0, 1.0)), base.a);
}
