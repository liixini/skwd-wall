use super::{PICTURE, Screen, framed, scale_for};

fn screen(size: [i32; 2], connected: bool) -> Screen {
    Screen {
        picture: None,
        size,
        title: String::new(),
        source: String::new(),
        connected,
        name: String::new(),
        at: None,
        heading: String::new(),
        shows: String::new(),
        selected: false,
    }
}

#[test]
fn frames_keep_aspect() {
    for (size, shown) in [
        ([2560, 1440], [232.0, 136.0]),
        ([1920, 1080], [177.0, 106.0]),
        ([1440, 2560], [136.0, 232.0]),
        ([0, 0], [177.0, 106.0]),
    ] {
        assert_eq!(framed(&screen(size, true), PICTURE.scale), shown, "{size:?}");
    }
}

#[test]
fn wide_walls_shrink() {
    let wide = [screen([2560, 1440], true), screen([2560, 1440], true), screen([2560, 1440], true)];
    let screens: Vec<&Screen> = wide.iter().collect();
    assert_eq!(scale_for(&screens, 2000.0), PICTURE.scale);
    let tight = scale_for(&screens, 600.0);
    assert!(tight < PICTURE.scale);
    let across: f32 =
        wide.iter().map(|screen| framed(screen, tight)[0]).sum::<f32>() + PICTURE.gap * 2.0;
    assert!(across <= 601.0, "{across}");
}
