use super::{panel_parts, review, state_label};
use crate::contracts::daemon::{AppThemeMatch, AppThemeStatus};
use crate::frontend::settings::ActionId;
use crate::i18n::tr;

#[test]
fn custom_outputs_are_named_without_mislabeling_other_theme_tools() {
    assert_eq!(
        state_label("conflict", "custom-output"),
        tr("settings-app-themes-custom-output-status")
    );
    assert_eq!(state_label("conflict", "noctalia"), tr("settings-app-themes-conflict"));
    assert_eq!(state_label("changed", "custom-output"), tr("settings-app-themes-changed"));
}

#[test]
fn review_lines() {
    let detail = "";
    let app = AppThemeStatus {
        id: "niri".into(),
        name: "Niri".into(),
        installed: true,
        config_found: true,
        config_path: "/c/niri/config.kdl".into(),
        output_path: "/c/niri/skwd-colors.kdl".into(),
        enabled: false,
        state: crate::contracts::daemon::APP_THEME_CONFIRM.into(),
        detail: detail.into(),
        can_enable: false,
        can_disable: false,
        can_adopt: false,
        confirmation: Some("ab12".into()),
        conflicting_output: None,
        review_matches: vec![
            AppThemeMatch { marker: "dank".into(), line: 1 },
            AppThemeMatch { marker: "noctalia".into(), line: 3 },
        ],
        review_scheme: Some("BreezeDark".into()),
        template_path: String::new(),
        customized: false,
        can_disconnect: false,
        can_reconnect: false,
    };
    assert_eq!(state_label(&app.state, detail), tr("settings-app-themes-potential-conflict"));
    let text = review(&app).expect("review");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 5);
    assert!(lines[0].contains("BreezeDark"));
    assert!(lines[1].contains("dank") && lines[1].contains('1'));
    assert!(lines[2].contains("noctalia") && lines[2].contains('3'));
    assert!(lines[3].ends_with("/c/niri/config.kdl"));
    assert_eq!(lines[4], tr("settings-app-themes-confirm-desc"));
    let parts = panel_parts(&app, 2);
    assert_eq!(parts.lines, lines);
    let actions: Vec<_> = parts.actions.into_iter().map(|(id, _)| id).collect();
    assert_eq!(actions, [ActionId::ReviewAppTheme(2)]);
    assert_eq!(review(&AppThemeStatus { confirmation: None, ..app }), None);
}
