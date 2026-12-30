use super::{CardPrepare, CardTransition, Planned, RemovalAction, UnsubscribeBlock};
use crate::contracts::settings::drawing::{self, Phase, Status};
use crate::contracts::settings::transitions::{DRAWING, NONE, Plan, Played, Reason};

fn status(phase: Phase, active: &str) -> Status {
    Status {
        key: String::from("static:a.png"),
        active_key: active.to_string(),
        phase,
        ..Status::default()
    }
}

fn plan(pin: Option<&str>) -> Plan {
    let played = Played {
        wanted: String::from("crossfade"),
        played: String::from("crossfade"),
        reason: Reason::Chosen,
        side: None,
    };
    Plan { pin: pin.map(str::to_string), played }
}

fn read(pin: Option<&str>, status: Option<&Status>) -> CardTransition {
    CardTransition::read(Planned::Ready(&plan(pin)), status)
}

fn pinned(key: &str) -> CardTransition {
    CardTransition::Pinned(key.to_string())
}

#[test]
fn pin_states_read() {
    assert_eq!(CardTransition::read(Planned::Waiting, None), CardTransition::Checking);
    assert_eq!(CardTransition::read(Planned::Failed, None), CardTransition::Default);
    assert_eq!(read(None, None), CardTransition::Default);
    assert_eq!(read(Some("crossfade"), None), pinned("crossfade"));
    assert_eq!(read(Some(DRAWING), None), pinned(DRAWING));
    assert_eq!(read(Some(NONE), None), pinned(NONE));
}

#[test]
fn unknown_pin_named() {
    let state = read(Some("future-wipe"), None);
    assert_eq!(state, pinned("future-wipe"));
    assert!(state.enabled());
    assert_eq!(state.pin(), Some("future-wipe"));
    crate::i18n::with_language("en-US", || assert_eq!(state.label(), "Future Wipe"));
}

#[test]
fn drawing_states_kept() {
    let preparing = status(Phase::Preparing, "static:a.png");
    assert_eq!(read(None, Some(&preparing)), CardTransition::Preparing);
    let paused = status(Phase::Paused, "static:a.png");
    assert_eq!(read(Some(DRAWING), Some(&paused)), CardTransition::Paused);
    let checking = status(Phase::Checking, "");
    assert_eq!(read(Some(DRAWING), Some(&checking)), CardTransition::Checking);
    let other = status(Phase::Preparing, "static:b.png");
    assert_eq!(read(Some(DRAWING), Some(&other)), pinned(DRAWING));
    let failed = status(Phase::Failed, "static:a.png");
    assert_eq!(read(None, Some(&failed)), CardTransition::Default);
}

#[test]
fn action_labels_name_pin() {
    crate::i18n::with_language("en-US", || {
        assert_eq!(CardTransition::Default.label(), "Transition");
        assert_eq!(pinned("crossfade").label(), "Crossfade");
        assert_eq!(pinned(DRAWING).label(), "Drawing");
        assert_eq!(pinned(NONE).label(), "None");
        assert_eq!(CardTransition::Preparing.label(), "Drawing…");
    });
    assert!(CardTransition::Default.enabled());
    assert!(pinned(DRAWING).enabled());
    assert!(!CardTransition::Preparing.enabled());
    assert_eq!(pinned(DRAWING).pin(), Some(DRAWING));
    assert_eq!(CardTransition::Default.pin(), None);
}

#[test]
fn blocked_unsubscribe_labels() {
    crate::i18n::with_language("en-US", || {
        let client = RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Client);
        let unknown = RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Unknown);
        assert_eq!(unknown.label(), RemovalAction::SteamStatusUnknown.label());
        assert_eq!(unknown.label(), "Steam status unknown");
        assert_eq!(client.label(), "Steam unreachable");
        assert_ne!(client.label(), RemovalAction::Unsubscribe.label());
    });
    assert!(!RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Client).enabled());
    assert!(!RemovalAction::UnsubscribeBlocked(UnsubscribeBlock::Unknown).enabled());
    assert!(RemovalAction::Unsubscribe.enabled());
}

#[test]
fn prepare_states_read() {
    let analysed = Status { analysed: true, ..status(Phase::Ready, "") };
    let drawn = Status { prepared: true, ..status(Phase::Ready, "") };
    let both = Status { prepared: true, ..analysed.clone() };
    let left_out = Status { exclude: Some(drawing::CacheSide::Drawing), ..analysed.clone() };
    let kept = Status { exclude: Some(drawing::CacheSide::SubjectFirst), ..drawn.clone() };
    for (status, state) in [
        (None, CardPrepare::Checking),
        (Some(status(Phase::Checking, "")), CardPrepare::Checking),
        (Some(status(Phase::Idle, "")), CardPrepare::Unprepared),
        (Some(status(Phase::Preparing, "static:a.png")), CardPrepare::Preparing),
        (Some(status(Phase::Paused, "static:a.png")), CardPrepare::Paused),
        (Some(status(Phase::Preparing, "static:b.png")), CardPrepare::Unprepared),
        (Some(analysed), CardPrepare::SubjectFirst),
        (Some(drawn), CardPrepare::Drawing),
        (Some(both), CardPrepare::Prepared),
        (Some(left_out), CardPrepare::SubjectFirstOnly),
        (Some(kept), CardPrepare::DrawingOnly),
    ] {
        assert_eq!(CardPrepare::read(status.as_ref()), state, "{status:?}");
    }
}

#[test]
fn missing_side_presses() {
    let pressable: Vec<_> =
        CardPrepare::STATES.into_iter().filter(|state| state.enabled()).collect();
    assert_eq!(
        pressable,
        [CardPrepare::Unprepared, CardPrepare::Drawing, CardPrepare::SubjectFirst]
    );
}
