use super::*;

#[test]
fn fade_then_orientation_switch() {
    let motion = MotionProfile::new(100.0, 200.0, 300.0);
    let mut chrome =
        ChromeState::new(skwd_config::FilterBarVisibility::Always, false, false, motion);
    chrome.filter_bar_visible = false;
    chrome.sync_filter_bar(false);
    assert_eq!(chrome.filter_bar_reveal.target, 0.0);
    chrome.tick_filter_bar(0.05);
    assert!(chrome.filter_bar_fade() < 1.0);

    chrome.filter_bar_visible = true;
    chrome.sync_filter_bar(true);
    assert_eq!(chrome.filter_bar_orientation_reveal.target, 0.0);
    assert!(!chrome.filter_bar_vertical);
    for _ in 0..4 {
        chrome.tick_filter_bar(0.05);
    }
    assert!(chrome.filter_bar_vertical);
    assert_eq!(chrome.filter_bar_orientation_reveal.target, 1.0);
    for _ in 0..4 {
        chrome.tick_filter_bar(0.05);
    }
    assert!(!chrome.filter_bar_animating());
    assert_eq!(chrome.filter_bar_fade(), 1.0);
}

#[test]
fn rings_follow_reveal() {
    let mut chrome = ChromeState::new(
        skwd_config::FilterBarVisibility::Always,
        false,
        false,
        MotionProfile::default(),
    );
    assert_eq!(chrome.filter_bar_rings.x, 1.0);
    chrome.filter_bar_visible = false;
    chrome.sync_filter_bar(false);
    let steps = (crate::frontend::ui::DIAL_MOTION.reveal_seconds() / 0.05).ceil() as usize;
    for _ in 0..steps {
        assert!(chrome.filter_bar_animating());
        chrome.tick_filter_bar(0.05);
    }
    assert_eq!(chrome.filter_bar_rings.x, 0.0);
    assert!(!chrome.filter_bar_animating());
    chrome.filter_bar_visible = true;
    chrome.sync_filter_bar(false);
    for _ in 0..steps {
        chrome.tick_filter_bar(0.05);
    }
    assert_eq!(chrome.filter_bar_rings.x, 1.0);
    assert!(!chrome.filter_bar_animating());
}

#[test]
fn flash_settles() {
    let mut chrome = ChromeState::new(
        skwd_config::FilterBarVisibility::Always,
        false,
        false,
        MotionProfile::default(),
    );
    chrome.bar.flash = Some(crate::frontend::ui::CellFlash { cell: 2, age: 0.0 });
    assert!(chrome.filter_bar_animating());
    assert!(!chrome.tick_filter_bar(0.2));
    assert!(chrome.filter_bar_animating());
    assert!(chrome.tick_filter_bar(0.2));
    assert!(chrome.bar.flash.is_none());
    assert!(!chrome.filter_bar_animating());
}

#[test]
fn settling_tick_repaints() {
    let mut chrome = ChromeState::new(
        skwd_config::FilterBarVisibility::Always,
        false,
        false,
        MotionProfile::default(),
    );
    chrome.filter_bar_visible = false;
    chrome.sync_filter_bar(false);
    while chrome.filter_bar_animating() {
        let rings = chrome.filter_bar_rings.x;
        let changed = chrome.tick_filter_bar(1.0 / 60.0);
        assert_eq!(changed, chrome.filter_bar_rings.x != rings);
    }
    assert!(!chrome.tick_filter_bar(1.0 / 60.0));
}
