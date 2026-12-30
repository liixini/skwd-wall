#![cfg(test)]

use std::sync::atomic::AtomicU64;

use iced::Color;
use iced::mouse::ScrollDelta;

use super::primitives::*;

#[test]
fn with_alpha_only() {
    let base = Color::from_rgb(0.2, 0.4, 0.6);
    let faded = with_alpha(base, 0.3);
    assert_eq!((faded.r, faded.g, faded.b), (base.r, base.g, base.b));
    assert_eq!(faded.a, 0.3);
}

fn lines_y(delta: Option<ScrollDelta>) -> f32 {
    match delta.expect("wheel delta") {
        ScrollDelta::Lines { y, .. } => y,
        ScrollDelta::Pixels { .. } => panic!("expected Lines"),
    }
}

fn pixels_y(delta: Option<ScrollDelta>) -> f32 {
    match delta.expect("wheel delta") {
        ScrollDelta::Pixels { y, .. } => y,
        ScrollDelta::Lines { .. } => panic!("expected Pixels"),
    }
}

fn fresh(delta: &ScrollDelta) -> Option<ScrollDelta> {
    norm_wheel_tracked(delta, 10_000, &AtomicU64::new(0))
}

#[test]
fn norm_wheel_scale() {
    let _wheel = wheel_test_guard();
    assert_eq!(surface_scale(), 1.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 1.0 })), 1.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: -2.0 })), -2.0);

    set_surface_scale(1.5);
    assert_eq!(surface_scale(), 1.5);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 1.5 })), 1.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: -1.5 })), -1.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 3.0 })), 2.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 0.0 })), 0.0);
    assert_eq!(pixels_y(fresh(&ScrollDelta::Pixels { x: 0.0, y: 90.0 })), 60.0);

    set_surface_scale(2.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 2.0 })), 1.0);
    let (x, y) = match fresh(&ScrollDelta::Lines { x: 4.0, y: 0.0 }).unwrap() {
        ScrollDelta::Lines { x, y } => (x, y),
        ScrollDelta::Pixels { .. } => panic!("expected Lines"),
    };
    assert_eq!((x, y), (2.0, 0.0));

    set_surface_scale(1.25);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 1.25 })), 1.0);
    assert_eq!(lines_y(fresh(&ScrollDelta::Lines { x: 0.0, y: 0.5 })), 1.0);

    set_surface_scale(0.0);
    assert_eq!(surface_scale(), 1.0);
    set_surface_scale(f32::NAN);
    assert_eq!(surface_scale(), 1.0);
    set_surface_scale(1.0);
}

#[test]
fn wheel_echo_suppressed() {
    let _wheel = wheel_test_guard();
    let last = AtomicU64::new(0);
    assert_eq!(
        pixels_y(norm_wheel_tracked(&ScrollDelta::Pixels { x: 0.0, y: -0.0 }, 1000, &last)),
        0.0
    );
    assert_eq!(
        lines_y(norm_wheel_tracked(&ScrollDelta::Lines { x: 0.0, y: -1.0 }, 1000, &last)),
        -1.0
    );
    assert_eq!(norm_wheel_tracked(&ScrollDelta::Pixels { x: 0.0, y: -15.0 }, 1000, &last), None);
    assert_eq!(norm_wheel_tracked(&ScrollDelta::Pixels { x: 0.0, y: -15.0 }, 1099, &last), None);
    assert_eq!(
        pixels_y(norm_wheel_tracked(&ScrollDelta::Pixels { x: 0.0, y: -8.0 }, 1100, &last)),
        -8.0
    );

    let touchpad_only = AtomicU64::new(0);
    assert_eq!(
        pixels_y(norm_wheel_tracked(&ScrollDelta::Pixels { x: 0.0, y: 4.0 }, 50, &touchpad_only)),
        4.0
    );
}

fn px(x: f32, y: f32) -> ScrollDelta {
    ScrollDelta::Pixels { x, y }
}

fn feed(lock: &AxisLock, at: u64, x: f32, y: f32) -> Option<ScrollDelta> {
    lock_axis_tracked(&px(x, y), at, lock)
}

#[test]
fn major_axis_wins() {
    let lock = AxisLock::new();
    let mut passed = 0.0;
    for frame in 0..10 {
        let at = 1000 + frame * 8;
        if let Some(ScrollDelta::Pixels { x, .. }) = feed(&lock, at, -1.5, 0.0) {
            passed += x.abs();
        }
        assert!(
            matches!(feed(&lock, at, 0.0, -4.0), Some(ScrollDelta::Pixels { y, .. }) if y == -4.0)
        );
    }
    assert!(passed <= 1.5);
}

#[test]
fn horizontal_swipe_locks_x() {
    let lock = AxisLock::new();
    assert_eq!(feed(&lock, 1000, 0.0, 1.0), Some(px(0.0, 1.0)));
    assert_eq!(feed(&lock, 1008, 12.0, 0.0), Some(px(12.0, 0.0)));
    assert_eq!(feed(&lock, 1016, 0.0, 30.0), None);
}

#[test]
fn locked_axis_never_flips() {
    let lock = AxisLock::new();
    assert_eq!(feed(&lock, 1000, 0.0, 12.0), Some(px(0.0, 12.0)));
    assert_eq!(feed(&lock, 1008, 50.0, 0.0), None);
    assert_eq!(feed(&lock, 1016, 50.0, 0.0), None);
    assert_eq!(feed(&lock, 1024, 0.0, 4.0), Some(px(0.0, 4.0)));
}

#[test]
fn lift_frees_axis() {
    let lock = AxisLock::new();
    assert_eq!(feed(&lock, 1000, 0.0, 40.0), Some(px(0.0, 40.0)));
    assert_eq!(lock_axis_tracked(&FINGER_LIFT, 1010, &lock), Some(FINGER_LIFT));
    assert_eq!(feed(&lock, 1020, 30.0, 0.0), Some(px(30.0, 0.0)));
    assert_eq!(feed(&lock, 1030, 0.0, 40.0), None);
}

#[test]
fn gap_frees_axis() {
    let lock = AxisLock::new();
    assert_eq!(feed(&lock, 1000, 0.0, 40.0), Some(px(0.0, 40.0)));
    assert_eq!(feed(&lock, 1000 + AXIS_GAP_MS, 30.0, 0.0), None);
    let later = 1000 + 2 * AXIS_GAP_MS + 1;
    assert_eq!(feed(&lock, later, 30.0, 0.0), Some(px(30.0, 0.0)));
}

#[test]
fn lines_reset_axis() {
    let lock = AxisLock::new();
    assert_eq!(feed(&lock, 1000, 0.0, 40.0), Some(px(0.0, 40.0)));
    let notch = ScrollDelta::Lines { x: 1.0, y: 0.0 };
    assert_eq!(lock_axis_tracked(&notch, 1010, &lock), Some(notch));
    assert_eq!(feed(&lock, 1020, 30.0, 0.0), Some(px(30.0, 0.0)));
}
