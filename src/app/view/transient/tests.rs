use super::help_intent_message;
use crate::app::Message;
use crate::frontend::ui::HelpIntent;

#[test]
fn help_intents_translate_at_the_app_boundary() {
    assert!(matches!(help_intent_message(HelpIntent::Close), Message::ToggleHelp));
    assert!(matches!(help_intent_message(HelpIntent::Capture), Message::Noop));
}

#[test]
fn generic_toast_outside_lighthouse() {
    let mut app = crate::app::tests::test_app();
    assert!(super::lighthouse_plate(&app, "Apply failed").is_none());
    let _ = crate::app::update(&mut app, Message::SetViewMode(String::from("lighthouse")));
    assert!(super::lighthouse_plate(&app, "Apply failed").is_some());
}
