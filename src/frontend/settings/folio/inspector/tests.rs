use super::{bounded, folded};
use crate::contracts::settings::keys::selector;
use crate::frontend::settings::studio::{Card, Setting};
use crate::frontend::settings::{Control, Row};
use crate::frontend::ui::studio_kit::even_fits;

fn gated(title: &str, reason: &str) -> Setting {
    let row = Row::of(title.to_owned(), String::new(), Control::Static);
    Setting { reason: Some(reason.to_owned()), ..Setting::plain(row) }
}

fn card(settings: Vec<Setting>) -> Card {
    Card::new("studio-card-placement", "studio-card-placement-hint", settings)
}

#[test]
fn reasons_fold_once() {
    crate::i18n::with_language("en-US", || {
        let frame = "turn on Use its own frame";
        let settings = ["Frame left", "Frame top", "Frame width", "Frame height"]
            .map(|title| gated(title, frame));
        assert_eq!(
            folded(&card(settings.to_vec())),
            [
                "Turn on Use its own frame to set Frame left, Frame top, Frame width and Frame height."
            ]
        );
    });
}

#[test]
fn reasons_split_lines() {
    crate::i18n::with_language("en-US", || {
        let lines = folded(&card(vec![gated("A", "pick one"), gated("B", "pick two")]));
        assert_eq!(lines, ["Pick one to set A.", "Pick two to set B."]);
    });
}

#[test]
fn own_fold_kept() {
    let mut slot = gated("Paper", "pick Custom");
    slot.fold = Some(String::from("Pick Custom for a transition."));
    assert_eq!(folded(&card(vec![slot.clone(), slot])), ["Pick Custom for a transition."]);
}

#[test]
fn bounds_pick_slider() {
    assert!(bounded(selector::SLICE_CARD_BORDER_WIDTH).is_some());
    assert!(bounded(selector::EXPANDED_WIDTH).is_none());
}

#[test]
fn segments_need_room() {
    assert!(even_fits(&["Fast", "Standard", "Slow"], 218.0, 1.0));
    assert!(!even_fits(&["A much longer caption", "Another long caption"], 120.0, 1.0));
    assert!(!even_fits(&[], 218.0, 1.0));
}
