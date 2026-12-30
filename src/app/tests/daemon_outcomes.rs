use super::*;

const ABSENT: &str = "Noctalia is not running; it takes these colours when it starts";
const BROKEN: &str = "matugen: unsupported image";
const DB: &str = "database is locked";

fn toast(app: &App) -> Option<String> {
    app.runtime_state.toast.as_ref().map(|(text, _)| text.clone())
}

fn themed(ok: bool, requested: &str, backend: &str, reason: Option<&str>) -> Option<String> {
    let mut app = test_app();
    app.on_event(
        wall_proto::ev::THEME_DONE,
        &json!({"ok": ok, "requested": requested, "backend": backend, "reason": reason}),
    );
    toast(&app)
}

#[test]
fn theme_outcome_toasts() {
    let cases = [
        (
            themed(false, "dms", "dms", Some(BROKEN)),
            Some(crate::i18n::tr_args!("status-theme-failed-detail", detail => BROKEN)),
        ),
        (
            themed(true, "noctalia", "noctalia", Some(ABSENT)),
            Some(crate::i18n::tr_args!("status-theme-note", detail => ABSENT)),
        ),
        (
            themed(true, "matugen", "native", Some(BROKEN)),
            Some(crate::i18n::tr_args!(
                "status-theme-backend-failed",
                requested => "matugen",
                effective => "native",
                detail => BROKEN
            )),
        ),
        (
            themed(true, "iris", "native", None),
            Some(crate::i18n::tr_args!(
                "status-theme-backend-missing",
                requested => "iris",
                effective => "native"
            )),
        ),
        (themed(false, "dms", "dms", None), Some(crate::i18n::tr("status-theme-failed").into())),
        (themed(true, "dms", "dms", None), None),
    ];
    for (shown, expected) in cases {
        assert_eq!(shown, expected);
    }
}

#[test]
fn scan_failures_toast() {
    let mut app = test_app();
    app.on_event(wall_proto::ev::SCAN_DONE, &json!({"count": 5, "failed": 2}));
    let expected = crate::i18n::tr_args!("status-scan-failed", count => "2");
    assert_eq!(toast(&app), Some(expected));
}

#[test]
fn playlist_errors_toast() {
    use crate::frontend::playlists::{CardPickerMsg, PlMsg};
    let actions = [
        ("playlist.create", Message::CardPicker(CardPickerMsg::NewSubmit)),
        ("playlist.toggle", Message::CardPicker(CardPickerMsg::Toggle(31))),
        ("playlist.move", Message::Pl(PlMsg::MoveMember(31, String::from("k"), 1))),
        ("playlist.remove", Message::Pl(PlMsg::RemoveMember(31, String::from("k")))),
        ("playlist.delete", Message::Pl(PlMsg::Delete(31))),
    ];
    for (method, message) in actions {
        let mut app = test_app();
        app.open_card_picker(String::from("k"), String::from("Wallpaper"));
        app.daemon.pending.clear();
        drain_calls(&app);

        let _ = update(&mut app, message);

        let sent = drain_calls(&app);
        assert_eq!(sent.first().map(|call| call.0.as_str()), Some(method));
        let id = app.daemon.pending.keys().copied().min().expect(method);
        assert!(matches!(app.daemon.pending[&id], Pending::PlWrite | Pending::CardPickerCreate));
        reject(&mut app, id, DB);
        let expected = crate::i18n::tr_args!("status-playlist-failed", error => DB);
        assert_eq!(toast(&app), Some(expected), "{method}");
    }
}

#[test]
fn typed_reason_toasts() {
    const NAME: &str = "Sunset";
    let detail =
        |key: &'static str| crate::i18n::tr_args!(key, detail => NAME, requested => "noctalia");
    let cases = [
        ("noctalia_not_running", true, "status-theme-noctalia-stopped"),
        ("dms_not_running", true, "status-theme-dms-stopped"),
        ("studio_method_fell_back", true, "status-theme-studio-fell-back"),
        ("custom_theme_empty", false, "status-theme-custom-empty"),
        ("theme_not_found", false, "status-theme-not-found"),
        ("noctalia_refused", false, "status-theme-noctalia-refused"),
        ("noctalia_settings_unwritable", false, "status-theme-noctalia-settings"),
        ("shell_did_not_start", false, "status-theme-shell-not-started"),
        ("generator_output_invalid", false, "status-theme-output-invalid"),
        ("program_failed", false, "status-theme-program-failed"),
        ("fallback_failed", false, "status-theme-fallback-failed"),
        ("dms_generation_disabled", false, "status-theme-dms-disabled"),
        ("dms_templates_missing", false, "status-theme-dms-templates"),
        ("dms_settings_invalid", false, "status-theme-dms-settings"),
        ("palette_incomplete", false, "status-theme-palette-incomplete"),
        ("image_unreadable", false, "status-theme-image-unreadable"),
        ("write_failed", false, "status-theme-write-failed"),
        ("other", false, "status-theme-failed-detail"),
        ("other", true, "status-theme-note"),
    ];
    for (kind, ok, key) in cases {
        let shown = typed(kind, ok, "noctalia", "noctalia", Some(NAME));
        assert_eq!(shown, Some(detail(key)), "{kind}");
    }
    let fell = |key: &'static str| crate::i18n::tr_args!(key, requested => "iris", effective => "native", detail => NAME);
    assert_eq!(
        typed("backend_unavailable", true, "iris", "native", None),
        Some(fell("status-theme-backend-missing"))
    );
    assert_eq!(
        typed("generator_failed", true, "iris", "native", Some(NAME)),
        Some(fell("status-theme-backend-failed"))
    );
}

const NAMED_KINDS: [&str; 19] = [
    "noctalia_not_running",
    "dms_not_running",
    "backend_unavailable",
    "generator_failed",
    "studio_method_fell_back",
    "custom_theme_empty",
    "theme_not_found",
    "noctalia_refused",
    "noctalia_settings_unwritable",
    "shell_did_not_start",
    "generator_output_invalid",
    "program_failed",
    "fallback_failed",
    "dms_generation_disabled",
    "dms_templates_missing",
    "dms_settings_invalid",
    "palette_incomplete",
    "image_unreadable",
    "write_failed",
];

#[test]
fn reasons_speak_every_locale() {
    let said = |tag: &str, kind: &str| {
        crate::i18n::with_language(tag, || {
            typed(kind, false, "matugen", "native", Some("/pictures/a.png")).expect(kind)
        })
    };
    for language in crate::i18n::LANGUAGES {
        let generic = said(language.tag, "other");
        for kind in NAMED_KINDS {
            let shown = said(language.tag, kind);
            assert!(!shown.contains("status-theme"), "{} {kind}: {shown}", language.tag);
            assert_ne!(shown, generic, "{} {kind}", language.tag);
            if language.tag != "en-US" {
                assert_ne!(shown, said("en-US", kind), "{} {kind}", language.tag);
            }
        }
    }
}

fn typed(
    kind: &str,
    ok: bool,
    requested: &str,
    backend: &str,
    reason: Option<&str>,
) -> Option<String> {
    let mut app = test_app();
    app.on_event(
        wall_proto::ev::THEME_DONE,
        &json!({
            "ok": ok, "requested": requested, "backend": backend,
            "reason_kind": kind, "reason": reason
        }),
    );
    toast(&app)
}

#[test]
fn unsent_writes_toast() {
    use crate::app::Pending;
    use crate::frontend::playlists::PlMsg;

    let lost = crate::i18n::tr("status-daemon-lost");
    let mut app = test_app();
    app.daemon.client = crate::infrastructure::ipc::DaemonClient::disconnected();
    let _ = update(&mut app, Message::Pl(PlMsg::Delete(31)));
    let expected = crate::i18n::tr_args!("status-playlist-failed", error => lost);
    assert_eq!(toast(&app), Some(expected));

    let cases = [
        (Pending::CardPickerCreate, "status-playlist-failed"),
        (Pending::ForgetMonitor, "settings-displays-forget-failed"),
        (Pending::AudioPause, "audio-playback-error"),
        (Pending::ResetThumbnail { key: "k".into() }, "card-back-reset-thumbnail-error"),
        (
            Pending::RemoveWallpaper { key: "k".into(), unsubscribe: false },
            "card-back-remove-error",
        ),
        (Pending::WeatherAction, "settings-outdoors-action-error"),
    ];
    for (kind, key) in cases {
        app.runtime_state.toast = None;
        app.call_tracked("write", json!({}), kind);
        app.fail_unsent();
        assert_eq!(toast(&app), Some(crate::i18n::tr_args!(key, error => lost)), "{key}");
    }

    app.runtime_state.toast = None;
    app.call_tracked("playlist.list", json!({}), Pending::PlList);
    app.fail_unsent();
    assert_eq!(toast(&app), None);
}

#[test]
fn playback_errors_toast() {
    use crate::frontend::playlists::PlMsg;

    for (message, writes) in [(PlMsg::Stop(31), 1), (PlMsg::PlayNow(31), 2)] {
        let mut app = test_app();
        let _ = update(&mut app, Message::Pl(message));
        let tracked: Vec<u64> = app
            .daemon
            .pending
            .iter()
            .filter(|(_, kind)| matches!(kind, Pending::PlWrite))
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(tracked.len(), writes);
        for id in tracked {
            app.runtime_state.toast = None;
            reject(&mut app, id, DB);
            let expected = crate::i18n::tr_args!("status-playlist-failed", error => DB);
            assert_eq!(toast(&app), Some(expected));
        }
    }
}

#[test]
fn scene_clip_counts() {
    use crate::frontend::settings::{ActionId, Control};

    let wire = json!({
        "id": wall_proto::scene_clip::TASK, "kind": "scene-clips", "label": "Live previews",
        "state": "failed", "progress": 3, "total": 3, "detail": "raw counts",
        "ready": 2, "failed": 1, "unavailable": 4
    });
    let mut app = test_app();
    app.on_event(wall_proto::ev::TASK_STATUS, &wire);
    let failed = crate::i18n::tr_args!("status-task-failed", count => 1);

    let ctx = app.settings_source_ctx();
    let row = ctx
        .place("library")
        .sections
        .into_iter()
        .flat_map(crate::frontend::settings::Section::into_rows)
        .find(|row| {
            matches!(&row.control, Control::ActionBtn { id: ActionId::GenerateLivePreviews, .. })
        })
        .unwrap();
    let counts = [
        crate::i18n::tr_args!("status-task-ready", count => 2),
        failed,
        crate::i18n::tr_args!("status-task-no-encoder", count => 4),
    ];
    for count in counts {
        assert!(row.desc.contains(&count), "{}", row.desc);
    }
    assert!(!row.desc.contains("raw counts"), "{}", row.desc);
}

#[test]
fn bug_report_error_toasts() {
    let mut app = test_app();
    app.rpc_error(crate::app::Pending::BugReport, DB.into());
    assert_eq!(toast(&app).as_deref(), Some(crate::i18n::tr("status-bug-report-failed")));
}
