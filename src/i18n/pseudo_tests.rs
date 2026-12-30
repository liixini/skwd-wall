use super::{stretch, with_pseudo};

const TITLE: &str = "settings-index-title";

#[test]
fn pads_by_share() {
    assert_eq!(stretch(String::from("Sound")), "Sound");
    let long = with_pseudo(|| stretch(String::from("Wallpaper volume")));
    assert_eq!(long, "Wallpaper volume ẋǻŀ ẋ");
}

#[test]
fn tr_stretches_inside() {
    crate::i18n::with_language("en-US", || {
        let long = with_pseudo(|| crate::i18n::tr(TITLE));
        assert_eq!(long, "Settings index ẋǻŀ ");
        assert_eq!(crate::i18n::tr(TITLE), "Settings index");
    });
}

#[test]
fn shipped_list_unchanged() {
    assert_eq!(crate::i18n::LANGUAGES.len(), 14);
}
