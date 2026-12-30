#![cfg(test)]

use super::*;

const SAMPLE_EVERY: usize = 12;
const FLING_TICKS: usize = 48;
const SLOW: f32 = 10.0;
const FAST: f32 = 25.0;
const AWAYS: [f32; 3] = [2.0, 5.0, 10.0];
const TOTAL: f32 = 24.0;
const BEND_EPS: f32 = 2e-4;
const LAG_EPS: f32 = 2e-3;

const TEN: [[f32; 4]; 16] = [
    [0.10808, 0.45000, 0.45833, 0.45833],
    [0.22150, 0.45000, 0.95833, 0.95833],
    [0.25393, 0.45000, 1.35000, 1.45833],
    [0.24281, 0.45000, 1.35000, 1.70000],
    [0.12093, 0.0, 0.85000, 1.20000],
    [0.00305, 0.0, 0.35000, 0.70000],
    [-0.02827, 0.0, 0.0, 0.20000],
    [-0.01549, 0.0, 0.0, 0.0],
    [-0.00109, 0.0, 0.0, 0.0],
    [0.00325, 0.0, 0.0, 0.0],
    [0.00196, 0.0, 0.0, 0.0],
    [0.00022, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
];

const TWENTY_FIVE: [[f32; 4]; 16] = [
    [0.17067, 1.12500, 1.14583, 1.14583],
    [0.34979, 1.12500, 2.39583, 2.39583],
    [0.40099, 1.12500, 3.37500, 3.64583],
    [0.38344, 1.12500, 3.37500, 4.25000],
    [0.19097, 0.0, 2.12500, 3.00000],
    [0.00482, 0.0, 0.87500, 1.75000],
    [-0.04465, 0.0, 0.0, 0.50000],
    [-0.02446, 0.0, 0.0, 0.0],
    [-0.00172, 0.0, 0.0, 0.0],
    [0.00514, 0.0, 0.0, 0.0],
    [0.00310, 0.0, 0.0, 0.0],
    [0.00034, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
];

fn profile(speed: f32, rows: usize) -> Vec<[f32; 4]> {
    let mut look = Look::default();
    let mut scroll = 0.0;
    let mut out = Vec::new();
    for tick in 1..=rows * SAMPLE_EVERY {
        let now = if tick <= FLING_TICKS { speed } else { 0.0 };
        scroll += now * DT;
        look.advance(
            LighthouseLook::WhipCascade,
            &Motion { dt: DT, scroll, speed: now, total: TOTAL },
        );
        if tick % SAMPLE_EVERY == 0 {
            let lag = |away: f32| scroll - look.past(LOOK.delay(away));
            out.push([look.bend.x, lag(AWAYS[0]), lag(AWAYS[1]), lag(AWAYS[2])]);
        }
    }
    out
}

fn matches(speed: f32, table: &[[f32; 4]]) {
    for (at, (got, want)) in profile(speed, table.len()).iter().zip(table).enumerate() {
        assert!((got[0] - want[0]).abs() < BEND_EPS, "bend {speed} {at}: {} {}", got[0], want[0]);
        for (lag, (have, need)) in got.iter().zip(want).enumerate().skip(1) {
            assert!((have - need).abs() < LAG_EPS, "lag {lag} {speed} {at}: {have} {need}");
        }
    }
}

#[test]
fn prototype_ten() {
    matches(SLOW, &TEN);
}

#[test]
fn prototype_twenty_five() {
    matches(FAST, &TWENTY_FIVE);
}
