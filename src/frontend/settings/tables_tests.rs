use super::*;
use crate::contracts::settings::transitions::{CROSSFADE, EFFECT_SLOT, NONE, Played, Reason, Side};

fn fell_back(played: &str, reason: Reason, side: Option<Side>) -> Played {
    Played { wanted: PAPERCUT.into(), played: played.into(), reason, side }
}

#[test]
fn notice_names_side() {
    crate::i18n::with_language("en-US", || {
        for (played, reason, side, text) in [
            (
                CROSSFADE,
                Reason::NotPrepared,
                Some(Side::Incoming),
                "Incoming wallpaper is not prepared, falling back to Crossfade",
            ),
            (
                CROSSFADE,
                Reason::NotPrepared,
                Some(Side::Outgoing),
                "Current wallpaper is not prepared, falling back to Crossfade",
            ),
            (
                CROSSFADE,
                Reason::NotPrepared,
                None,
                "Incoming wallpaper is not prepared, falling back to Crossfade",
            ),
            (
                NONE,
                Reason::NotPrepared,
                Some(Side::Outgoing),
                "Current wallpaper is not prepared, so no transition plays",
            ),
            (
                CROSSFADE,
                Reason::Stale,
                Some(Side::Incoming),
                "Incoming wallpaper needs preparing again, falling back to Crossfade",
            ),
            (
                NONE,
                Reason::Stale,
                Some(Side::Outgoing),
                "Current wallpaper needs preparing again, so no transition plays",
            ),
        ] {
            let found = unprepared_notice(&fell_back(played, reason, side));
            assert_eq!(found.as_deref(), Some(text));
        }
    });
}

#[test]
fn notice_skips_choices() {
    for reason in [Reason::Chosen, Reason::Locked, Reason::Disabled, Reason::Failed] {
        let played = fell_back(CROSSFADE, reason, Some(Side::Outgoing));
        assert_eq!(unprepared_notice(&played), None);
    }
}

#[test]
fn notice_in_every_locale() {
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            let effect = transition_name(CROSSFADE);
            let mut seen = Vec::new();
            for reason in [Reason::NotPrepared, Reason::Stale] {
                for side in [Side::Incoming, Side::Outgoing] {
                    for played in [CROSSFADE, NONE] {
                        let text = unprepared_notice(&fell_back(played, reason, Some(side)))
                            .expect("notice");
                        assert!(!text.contains("status-transition"), "{}: {text}", language.tag);
                        assert_eq!(text.contains(&effect), played == CROSSFADE, "{}", language.tag);
                        seen.push(text);
                    }
                }
            }
            let mut unique = seen.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), seen.len(), "{}", language.tag);
        });
    }
}

#[test]
fn handed_notice_slots() {
    let notice = crate::i18n::with_language("fr-FR", fallback_notice);
    assert!(notice.incoming.unprepared.contains(EFFECT_SLOT));
    assert!(notice.outgoing.stale.contains(EFFECT_SLOT));
    assert!(!notice.outgoing.stale_cut.contains(EFFECT_SLOT));
    assert_eq!(notice.effects.get(PAPERCUT).map(String::as_str), Some("Découpage papier"));
    let played = fell_back(CROSSFADE, Reason::NotPrepared, Some(Side::Outgoing));
    let text = notice.announce(&played).expect("announced");
    assert!(text.starts_with("Le fond d'écran actuel"), "{text}");
    assert!(text.contains(&crate::i18n::with_language("fr-FR", || transition_name(CROSSFADE))));
}

#[test]
fn prepared_preview_selected() {
    use crate::frontend::settings::test_source::FakeSettingsSource;
    for take in paper_control::transitions::TAKES {
        let cfg = FakeSettingsSource::default()
            .with_text(keys::transition::SHADER, take.id)
            .with_text(keys::transition::OTHERWISE, NONE);
        assert_eq!(preview_transition(&cfg), take.id);
        assert_eq!(played_transition(&cfg), NONE);
    }
    let cfg = FakeSettingsSource::default()
        .with_text(keys::transition::SHADER, transitions::DRAWING)
        .with_text(keys::transition::OTHERWISE, CROSSFADE);
    assert_eq!(preview_transition(&cfg), CROSSFADE);
}

#[test]
fn new_take_names() {
    crate::i18n::with_language("en-US", || {
        for (take, name) in [
            (PAPERCUT, "Papercut"),
            (ORBIT, "Orbit"),
            (DRAW_ON_DEPTH, "Draw-on Depth"),
            (PRODUCTION, "Production"),
            (VECTOR_PATH, "Vector Path"),
            (COVER, "Cover"),
            (OUTLINE_TYPE, "Outline Type"),
            (SCULPT, "Sand Sculpt"),
            (SPELLED_OUT, "Spelled Out"),
            (WAVE, "Sand Wave"),
            (SCULPT_ULTRA, "Sand Sculpt Ultra"),
            (SPELLED_OUT_ULTRA, "Spelled Out Ultra"),
            (PUNCH_IN, "Punch In"),
            (POP_OUT, "Pop Out"),
            (COLOURING_BOOK, "Colouring Book"),
            (TAPE, "Tape"),
            (CEL_LAYERS, "Cel Layers"),
        ] {
            assert_eq!(transition_name(take), name);
            assert!(
                transitions::keys_in_family(transitions::Family::SubjectFirst)
                    .any(|key| key == take)
            );
        }
    });
}

#[test]
fn notice_carries_failure() {
    crate::i18n::with_language("en-US", || {
        let failed = fallback_notice().failed;
        assert!(!failed.is_empty());
        assert!(failed.contains(transitions::REASON_SLOT));
    });
}
