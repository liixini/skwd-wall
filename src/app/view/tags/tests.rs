use super::tag_intent_message;
use crate::app::Message;
use crate::frontend::tagcloud::{TagIntent, TagMsg};

#[test]
fn tag_cloud_intents_translate_at_the_app_boundary() {
    assert!(matches!(
        tag_intent_message(TagIntent::Update(TagMsg::Autocomplete)),
        Message::Tag(TagMsg::Autocomplete)
    ));
    assert!(matches!(tag_intent_message(TagIntent::Clear), Message::ClearTags));
    assert!(matches!(tag_intent_message(TagIntent::ToggleCloud), Message::OpenTagCloud));
}

fn card_back(hw: f32, hh: f32) -> crate::frontend::scene::BackPanel {
    crate::frontend::scene::BackPanel {
        embedded: true,
        cx: 683.0,
        cy: 384.0,
        hw,
        hh,
        title: "bing-OHR.NavajoSandstone_EN-US9496261234".into(),
        fields: vec![("Size".into(), "1 MB".into())].into(),
        tags: vec!["nature".into()].into(),
        ..Default::default()
    }
}

#[test]
fn drawer_follows_back_scale() {
    let cramped = crate::frontend::ui::back_layout(&card_back(72.3, 134.3));
    assert!(cramped.scale < 1.0, "cramped scale");
    assert_eq!(super::drawer_scale(1.5, &cramped), 1.5 * cramped.scale);
    let roomy = crate::frontend::ui::back_layout(&card_back(450.0, 220.0));
    assert_eq!(roomy.scale, 1.0);
    assert_eq!(super::drawer_scale(1.5, &roomy), 1.5);
}
