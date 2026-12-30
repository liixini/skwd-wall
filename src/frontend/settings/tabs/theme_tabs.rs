use super::{ActionId, Builder, Control, NIRI_SNIPPET, keys};
use crate::contracts::picker::STUDIO_ENGINE;
use crate::contracts::settings::SettingsSource;
use crate::i18n::{tr, tr_args};

const LOCKSCREEN_IMAGE_EXAMPLE: &str = "~/Pictures/lock-screen.jpg";
const PLASMA_OFF: &str = "off";

pub(super) fn authority_options(
    available: &[String],
    current: &str,
) -> Vec<(&'static str, String)> {
    let detected = |id: &str| available.iter().any(|candidate| candidate == id);
    let mut out = vec![("skwd", "skwd-wall".to_string())];
    if detected("caelestia") || current == "caelestia" {
        out.push(("caelestia", tr("settings-theme-authority-caelestia").to_string()));
    }
    if detected("noctalia") || current == "noctalia" {
        out.push(("noctalia", tr("settings-theme-authority-noctalia").to_string()));
    }
    if detected("dms") || current == "dms" {
        out.push(("dms", tr("settings-theme-authority-dms").to_string()));
    }
    if detected("end4") || current == "end4" {
        out.push(("end4", tr("settings-theme-authority-end4").to_string()));
    }
    out
}

pub(super) fn engine_options(available: &[String], current: &str) -> Vec<(&'static str, String)> {
    let engines: [(&'static str, &'static str); 5] = [
        ("skwd-iris", tr("settings-theme-engine-iris-builtin")),
        ("matugen", tr("settings-theme-engine-matugen")),
        ("wallust", tr("settings-theme-engine-wallust")),
        ("pywal", tr("settings-theme-engine-pywal")),
        ("iris", tr("settings-theme-engine-iris-external")),
    ];
    let selected = [
        (STUDIO_ENGINE, tr("theme-bar-skwd-studio")),
        ("native", tr("settings-theme-engine-native-legacy")),
        ("skwd-pywal", tr("settings-theme-engine-pywal-legacy")),
        ("skwd-wallust", tr("settings-theme-engine-wallust-legacy")),
    ];
    let detected = |id: &str| available.iter().any(|candidate| candidate == id);
    let mut out = Vec::new();
    for (id, label) in engines {
        if id == "skwd-iris" || detected(id) || current == id {
            out.push((id, label.to_string()));
        }
    }
    for (id, label) in selected {
        if current == id {
            out.push((id, label.to_string()));
        }
    }
    out
}

const IMPORTED_SHELLS: [(&str, &str, &str); 2] = [
    (
        "noctalia",
        "settings-theme-external-card-desc-noctalia",
        "settings-theme-imported-variant-desc-noctalia",
    ),
    ("dms", "settings-theme-external-card-desc-dms", "settings-theme-imported-variant-desc-dms"),
];

struct Resolved {
    policy: String,
    authority: String,
    engine: String,
}

fn resolved(cfg: &dyn SettingsSource) -> Resolved {
    let effective = cfg.theme_backend();
    let policy = match cfg.text(keys::theme::POLICY).as_str() {
        "wallpaper" | "fixed" | "off" => cfg.text(keys::theme::POLICY),
        _ => match effective.as_str() {
            "static" => "fixed",
            "off" => "off",
            _ => "wallpaper",
        }
        .to_string(),
    };
    let authority = match cfg.text(keys::theme::AUTHORITY).as_str() {
        "skwd" | "caelestia" | "noctalia" | "dms" | "end4" => cfg.text(keys::theme::AUTHORITY),
        _ => match effective.as_str() {
            "noctalia" => "noctalia",
            "dms" => "dms",
            "caelestia" => "caelestia",
            "end4" => "end4",
            _ => "skwd",
        }
        .to_string(),
    };
    let configured_engine = cfg.text(keys::theme::ENGINE);
    let engine = if configured_engine.is_empty() {
        if matches!(
            effective.as_str(),
            "native"
                | "skwd-iris"
                | "skwd-pywal"
                | "skwd-wallust"
                | "matugen"
                | "wallust"
                | "pywal"
                | "iris"
        ) {
            effective
        } else {
            "skwd-iris".to_string()
        }
    } else {
        configured_engine
    };
    Resolved { policy, authority, engine }
}

fn authority_row(builder: &mut Builder<'_>, backends: &[String], authority: &str) {
    let owned = authority_options(backends, authority);
    let opts: Vec<(&str, &str)> = owned.iter().map(|(id, label)| (*id, label.as_str())).collect();
    builder.dropdown_cur(
        tr("settings-theme-authority-label"),
        tr("settings-theme-authority-desc"),
        keys::theme::AUTHORITY,
        &opts,
        authority.to_string(),
    );
}

fn engine_row(builder: &mut Builder<'_>, backends: &[String], engine: &str) {
    let owned = engine_options(backends, engine);
    let opts: Vec<(&str, &str)> = owned.iter().map(|(id, label)| (*id, label.as_str())).collect();
    builder.dropdown_cur(
        tr("settings-theme-engine-label"),
        tr("settings-theme-engine-desc"),
        keys::theme::ENGINE,
        &opts,
        engine.to_string(),
    );
}

fn appearance_rows(builder: &mut Builder<'_>) {
    builder.dropdown(
        tr("settings-theme-scheme-label"),
        tr("settings-theme-scheme-desc"),
        keys::theme::SCHEME,
        &[
            ("tonal-spot", tr("settings-theme-scheme-tonal-spot")),
            ("vibrant", tr("settings-theme-scheme-vibrant")),
            ("expressive", tr("settings-theme-scheme-expressive")),
            ("neutral", tr("settings-theme-scheme-neutral")),
            ("monochrome", tr("settings-theme-scheme-monochrome")),
            ("fidelity", tr("settings-theme-scheme-fidelity")),
            ("content", tr("settings-theme-scheme-content")),
            ("rainbow", tr("settings-theme-scheme-rainbow")),
            ("fruit-salad", tr("settings-theme-scheme-fruit-salad")),
        ],
    );
    builder.dropdown(
        tr("settings-theme-finish-label"),
        tr("settings-theme-finish-desc"),
        keys::theme::STYLE,
        &[
            ("natural", tr("settings-theme-finish-natural")),
            ("pastel", tr("settings-theme-finish-pastel")),
            ("muted", tr("settings-theme-finish-muted")),
            ("vibrant", tr("settings-theme-finish-vibrant")),
        ],
    );
    builder.dropdown(
        tr("settings-theme-variant-label"),
        tr("settings-theme-variant-desc"),
        keys::theme::MODE,
        &[
            ("dark", tr("settings-theme-variant-dark")),
            ("light", tr("settings-theme-variant-light")),
            ("auto", tr("settings-theme-variant-auto")),
        ],
    );
}

fn static_theme_row(builder: &mut Builder<'_>) {
    let cfg = builder.cfg;
    let mut options = cfg.palette_presets();
    for name in cfg.saved_theme_names() {
        options.push((name.clone(), tr_args!("settings-theme-static-theme-yours", name => &name)));
    }
    options.push(("custom".to_string(), tr("settings-theme-static-theme-custom").to_string()));
    let current = cfg.text(keys::theme::STATIC_THEME);
    builder.row(
        tr("settings-theme-static-theme-label"),
        tr("settings-theme-static-theme-desc"),
        Control::Dropdown {
            palettes: cfg.palette_colors(),
            path: keys::theme::STATIC_THEME.to_string(),
            options,
            current,
        },
    );
}

fn custom_colors_row(builder: &mut Builder<'_>) {
    builder.text_field(
        tr("settings-theme-custom-colors-label"),
        tr("settings-theme-custom-colors-desc"),
        keys::theme::CUSTOM_COLORS,
        "#1e1e2e, #89b4fa, #f5c2e7",
    );
}

fn matugen_rows(builder: &mut Builder<'_>) {
    builder.dropdown(
        tr("settings-theme-scheme-label"),
        tr("settings-theme-matugen-scheme-desc"),
        keys::matugen::SCHEME_TYPE,
        &[
            ("scheme-content", tr("settings-theme-scheme-content")),
            ("scheme-expressive", tr("settings-theme-scheme-expressive")),
            ("scheme-fidelity", tr("settings-theme-scheme-fidelity")),
            ("scheme-fruit-salad", tr("settings-theme-scheme-fruit-salad")),
            ("scheme-monochrome", tr("settings-theme-scheme-monochrome")),
            ("scheme-neutral", tr("settings-theme-scheme-neutral")),
            ("scheme-rainbow", tr("settings-theme-scheme-rainbow")),
            ("scheme-tonal-spot", tr("settings-theme-scheme-tonal-spot")),
            ("scheme-vibrant", tr("settings-theme-scheme-vibrant")),
            ("scheme-smart", tr("settings-theme-matugen-smart")),
        ],
    );
    builder.dropdown(
        tr("settings-theme-variant-label"),
        tr("settings-theme-matugen-smart-mode-desc"),
        keys::theme::MODE,
        &[
            ("dark", tr("settings-theme-variant-dark")),
            ("light", tr("settings-theme-variant-light")),
            ("auto", tr("settings-theme-variant-auto")),
            ("smart", tr("settings-theme-matugen-smart")),
        ],
    );
    builder.dropdown(
        tr("settings-theme-interface-finish-label"),
        tr("settings-theme-interface-finish-desc"),
        keys::theme::STYLE,
        &[
            ("natural", tr("settings-theme-finish-natural-plain")),
            ("pastel", tr("settings-theme-finish-pastel")),
            ("muted", tr("settings-theme-finish-muted")),
            ("vibrant", tr("settings-theme-finish-vibrant")),
        ],
    );
    builder.dropdown(
        tr("settings-theme-color-index-label"),
        tr("settings-theme-color-index-desc"),
        keys::matugen::COLOR_INDEX,
        &[("0", tr("settings-theme-color-index-primary")), ("1", "1"), ("2", "2"), ("3", "3")],
    );
    builder.text_field(
        tr("settings-theme-contrast-label"),
        tr("settings-theme-contrast-desc"),
        keys::matugen::CONTRAST,
        "0.00",
    );
}

fn wallust_row(builder: &mut Builder<'_>) {
    builder.text_field(
        tr("settings-theme-wallust-palette-label"),
        tr("settings-theme-wallust-palette-desc"),
        keys::theme::WALLUST_PALETTE,
        "dark16",
    );
}

pub(super) fn tab_theme(builder: &mut Builder<'_>, backends: &[String]) {
    let Resolved { policy, authority, engine } = resolved(builder.cfg);

    builder.card(
        crate::i18n::text("settings-theme-behaviour-card"),
        tr("settings-theme-behaviour-card-desc"),
    );
    builder.dropdown_cur(
        tr("settings-theme-policy-label"),
        tr("settings-theme-policy-desc"),
        keys::theme::POLICY,
        &[
            ("wallpaper", tr("settings-theme-policy-wallpaper")),
            ("fixed", tr("settings-theme-policy-fixed")),
            ("off", tr("settings-theme-policy-off")),
        ],
        policy.clone(),
    );

    if policy == "wallpaper" {
        builder.card(
            crate::i18n::text("settings-theme-driver-card"),
            tr("settings-theme-driver-card-desc"),
        );
        authority_row(builder, backends, &authority);
    }

    if policy == "wallpaper" && authority == "skwd" {
        builder.card(
            crate::i18n::text("settings-theme-engine-card"),
            tr("settings-theme-engine-card-desc"),
        );
        engine_row(builder, backends, &engine);
    }

    if policy == "wallpaper"
        && authority == "skwd"
        && matches!(
            engine.as_str(),
            "native" | "skwd-iris" | "skwd-pywal" | "skwd-wallust" | "wallust" | "pywal" | "iris"
        )
    {
        builder.card(
            crate::i18n::text("settings-theme-appearance-card"),
            tr("settings-theme-appearance-card-desc"),
        );
        appearance_rows(builder);
    }
    if policy == "wallpaper" {
        builder.card(
            crate::i18n::text("settings-theme-designer-label"),
            tr("settings-theme-profile-desc"),
        );
        builder.action(
            tr("settings-theme-designer-label"),
            tr("settings-theme-designer-desc"),
            ActionId::OpenThemeDesigner,
            tr("settings-theme-designer-action"),
        );
    }
    match (policy.as_str(), authority.as_str(), engine.as_str()) {
        ("fixed", _, _) => {
            builder.card(
                crate::i18n::text("settings-theme-fixed-card"),
                tr("settings-theme-fixed-card-desc"),
            );
            static_theme_row(builder);
            builder.action(
                tr("settings-theme-designer-label"),
                tr("settings-theme-designer-desc"),
                ActionId::OpenThemeDesigner,
                tr("settings-theme-designer-action"),
            );
            custom_colors_row(builder);
        }
        ("wallpaper", "skwd", "matugen") => {
            builder.card(
                crate::i18n::text("settings-theme-matugen-card"),
                tr("settings-theme-matugen-card-desc"),
            );
            matugen_rows(builder);
        }
        ("wallpaper", "skwd", "wallust") => {
            builder.card(crate::i18n::text("settings-theme-wallust-card"), "");
            wallust_row(builder);
        }
        ("wallpaper", "skwd", "native") => {
            builder.card(
                crate::i18n::text("settings-theme-native-card"),
                tr("settings-theme-native-card-desc"),
            );
        }
        ("wallpaper", provider, _)
            if IMPORTED_SHELLS.iter().any(|(shell, _, _)| *shell == provider) =>
        {
            let (_, card, variant) = IMPORTED_SHELLS
                .into_iter()
                .find(|(shell, _, _)| *shell == provider)
                .expect("imported shell");
            builder.card(crate::i18n::text("settings-theme-external-card"), tr(card));
            builder.dropdown(
                tr("settings-theme-imported-variant-label"),
                tr(variant),
                keys::theme::MODE,
                &[
                    ("dark", tr("settings-theme-variant-dark")),
                    ("light", tr("settings-theme-variant-light")),
                    ("auto", tr("settings-theme-variant-auto")),
                ],
            );
        }
        _ => {}
    }
}

pub(super) fn tab_theme_asleep(builder: &mut Builder<'_>, backends: &[String]) {
    let Resolved { authority, engine, .. } = resolved(builder.cfg);
    builder.card(crate::i18n::text("settings-theme-engine-card"), "");
    authority_row(builder, backends, &authority);
    engine_row(builder, backends, &engine);
    appearance_rows(builder);
    matugen_rows(builder);
    wallust_row(builder);
    static_theme_row(builder);
    custom_colors_row(builder);
    lock_image_row(builder);
}

fn theme_target(builder: &mut Builder<'_>, provider: &'static str) {
    let value = (0..builder.cfg.array_len(keys::theme::TARGETS))
        .any(|index| builder.cfg.text(&format!("{}.{index}", keys::theme::TARGETS)) == provider);
    builder.row(
        tr("settings-integrations-follow-label"),
        tr("settings-integrations-follow-desc"),
        Control::ToggleAction { id: ActionId::SetThemeTarget(provider, !value), value },
    );
}

pub(super) fn tab_integrations(builder: &mut Builder<'_>) {
    builder.card(
        crate::i18n::text("settings-integrations-caelestia-card"),
        tr("settings-integrations-caelestia-card-desc"),
    );
    builder.toggle(
        tr("settings-integrations-caelestia-sync-label"),
        tr("settings-integrations-caelestia-sync-desc"),
        keys::caelestia::WALLPAPER_SYNC,
    );
    builder.card(
        crate::i18n::text("settings-integrations-noctalia-card"),
        tr("settings-integrations-noctalia-card-desc"),
    );
    theme_target(builder, "noctalia");
    builder.dropdown(
        tr("settings-integrations-noctalia-mode-label"),
        tr("settings-integrations-noctalia-mode-desc"),
        keys::noctalia::THEME_MODE,
        &[
            ("follow", tr("settings-integrations-noctalia-mode-follow")),
            ("keep", tr("settings-integrations-noctalia-mode-keep")),
            ("dark", tr("settings-integrations-noctalia-mode-dark")),
            ("light", tr("settings-integrations-noctalia-mode-light")),
            ("auto", tr("settings-integrations-noctalia-mode-auto")),
        ],
    );
    builder.toggle(
        tr("settings-integrations-noctalia-hover-label"),
        tr("settings-integrations-noctalia-hover-desc"),
        keys::noctalia::HOVER_PREVIEW,
    );
    builder.text_field(
        tr("settings-integrations-noctalia-bin-label"),
        tr("settings-integrations-noctalia-bin-desc"),
        keys::paths::NOCTALIA_BIN,
        "noctalia",
    );
    builder.card(
        crate::i18n::text("settings-integrations-dms-card"),
        tr("settings-integrations-dms-card-desc"),
    );
    theme_target(builder, "dms");
    builder.toggle(
        tr("settings-integrations-dms-hover-label"),
        tr("settings-integrations-dms-hover-desc"),
        keys::dms::HOVER_PREVIEW,
    );
}

pub(super) fn tab_lockscreens(builder: &mut Builder<'_>) {
    use crate::contracts::settings::LockScreenTarget;

    let lock_mode = builder.cfg.text(keys::plasma::LOCK_SCREEN_MODE);
    let source_mode = builder.cfg.text(keys::lock_screens::MODE);
    builder.card(crate::i18n::text("settings-section-lockscreens"), "");
    for (target, title, path) in [
        (
            LockScreenTarget::Plasma,
            tr("settings-integrations-plasma-card"),
            keys::plasma::LOCK_SCREEN_MODE,
        ),
        (
            LockScreenTarget::Hyprlock,
            tr("settings-lockscreens-hyprlock-card"),
            keys::lock_screens::HYPRLOCK,
        ),
        (
            LockScreenTarget::Swaylock,
            tr("settings-lockscreens-swaylock-card"),
            keys::lock_screens::SWAYLOCK,
        ),
        (LockScreenTarget::Dms, tr("settings-integrations-dms-card"), keys::lock_screens::DMS),
        (
            LockScreenTarget::Noctalia,
            tr("settings-integrations-noctalia-card"),
            keys::lock_screens::NOCTALIA,
        ),
        (
            LockScreenTarget::Sddm,
            tr("settings-lockscreens-sddm-card"),
            keys::lock_screens::SDDM_IMAGE,
        ),
    ] {
        let enabled = match target {
            LockScreenTarget::Plasma => lock_mode != PLASMA_OFF,
            LockScreenTarget::Sddm => {
                source_mode != keys::lock_screens::OFF && !builder.cfg.text(path).is_empty()
            }
            _ => source_mode != keys::lock_screens::OFF && builder.cfg.flag(path),
        };
        let mode = if target == LockScreenTarget::Plasma { &lock_mode } else { &source_mode };
        let detail = tr(match (target, mode == keys::lock_screens::STATIC) {
            (LockScreenTarget::Sddm, true) => "settings-lockscreens-sddm-static-action-desc",
            (LockScreenTarget::Sddm, false) => "settings-lockscreens-sddm-action-desc",
            (_, true) => "settings-lockscreens-static-action-desc",
            (_, false) => "settings-lockscreens-action-desc",
        });
        let state =
            tr(if enabled { "settings-control-enabled" } else { "settings-control-disabled" });
        let label = tr(if enabled {
            "settings-lockscreens-disable"
        } else {
            "settings-lockscreens-enable"
        });
        builder.row(
            title,
            &format!("{state}. {detail}"),
            Control::ActionBtn {
                id: ActionId::SetLockScreen(target, !enabled),
                label: label.to_string(),
            },
        );
    }
    builder.card(crate::i18n::text("settings-lockscreens-advanced-label"), "");
    builder.dropdown_cur(
        tr("settings-lockscreens-source-label"),
        tr("settings-lockscreens-source-help"),
        keys::lock_screens::MODE,
        &[
            (keys::lock_screens::FOLLOW, tr("settings-integrations-lock-follow")),
            (keys::lock_screens::STATIC, tr("settings-integrations-lock-static")),
        ],
        if source_mode == keys::lock_screens::OFF {
            keys::lock_screens::FOLLOW.to_string()
        } else {
            source_mode
        },
    );
    if builder.cfg.text(keys::lock_screens::MODE) == keys::lock_screens::STATIC {
        lock_image_row(builder);
    }
    builder.dropdown_cur(
        tr("settings-integrations-lock-mode-label"),
        tr("settings-integrations-lock-mode-desc"),
        keys::plasma::LOCK_SCREEN_MODE,
        &[
            ("off", tr("settings-integrations-lock-off")),
            ("static", tr("settings-integrations-lock-static")),
            ("follow", tr("settings-integrations-lock-follow")),
        ],
        lock_mode.clone(),
    );
    if lock_mode == "static" {
        plasma_image(builder);
    } else if lock_mode == "follow" {
        plasma_dynamic(builder);
    }
}

fn lock_image_row(builder: &mut Builder<'_>) {
    builder.text_field(
        tr("settings-lockscreens-image-label"),
        tr("settings-lockscreens-image-desc"),
        keys::lock_screens::IMAGE,
        LOCKSCREEN_IMAGE_EXAMPLE,
    );
}

fn plasma_image(builder: &mut Builder<'_>) {
    builder.text_field(
        tr("settings-integrations-lock-image-label"),
        tr("settings-integrations-lock-image-desc"),
        keys::plasma::LOCK_SCREEN_IMAGE,
        LOCKSCREEN_IMAGE_EXAMPLE,
    );
}

fn plasma_dynamic(builder: &mut Builder<'_>) {
    builder.dropdown(
        tr("settings-integrations-lock-dynamic-label"),
        tr("settings-integrations-lock-dynamic-desc"),
        keys::plasma::LOCK_SCREEN_DYNAMIC,
        &[
            ("poster", tr("settings-integrations-lock-poster")),
            ("live", tr("settings-integrations-lock-live")),
        ],
    );
}

pub(super) fn tab_lock_asleep(builder: &mut Builder<'_>, themes: &[String]) {
    builder.card(crate::i18n::text("settings-section-lockscreens"), "");
    plasma_image(builder);
    plasma_dynamic(builder);
    tab_niri(builder, themes);
    niri_source(builder);
    niri_recolour(builder, themes);
}

pub(super) fn tab_matugen(builder: &mut Builder<'_>) {
    let cfg = builder.cfg;
    builder.card(
        crate::i18n::text("settings-matugen-external-card"),
        tr("settings-matugen-external-card-desc"),
    );
    builder.row(
        tr("settings-general-feature-matugen-label"),
        tr("settings-general-feature-matugen-desc"),
        Control::Toggle {
            path: keys::features::MATUGEN.to_string(),
            value: cfg.theme_backend() == "matugen"
                && cfg.flag_default_true(keys::features::MATUGEN),
        },
    );
    builder.text_field(
        tr("settings-matugen-config-label"),
        tr("settings-matugen-config-desc"),
        keys::matugen::DEFAULT_CONFIG,
        "/path/to/matugen.config.toml",
    );
    builder.text_field(
        tr("settings-matugen-command-label"),
        tr("settings-matugen-command-desc"),
        keys::system::EXTERNAL_MATUGEN_COMMAND,
        "matugen -c %config% image %path%",
    );
    builder.card(
        crate::i18n::text("settings-matugen-integrations-card"),
        tr("settings-matugen-integrations-card-desc"),
    );
    let count = cfg.array_len(keys::integrations::LIST);
    for idx in 0..count {
        builder.cards.last_mut().expect("integration card").1.push(super::Row::of(
            tr("settings-app-themes-custom-enabled").into(),
            tr("settings-app-themes-custom-enabled-desc").into(),
            super::Control::Toggle {
                path: format!("integrations.{idx}.enabled"),
                value: cfg.flag_default_true(&format!("integrations.{idx}.enabled")),
            },
        ));
        builder.text_field(
            tr("settings-matugen-name-label"),
            tr("settings-matugen-name-desc"),
            &format!("integrations.{idx}.name"),
            "kitty",
        );
        let profile = super::app_themes::profile(
            cfg,
            format!("{}.{idx}.{}", keys::integrations::LIST, keys::integrations::PROFILE),
        );
        builder.row(&profile.title, &profile.desc, profile.control);
        builder.text_field(
            tr("settings-matugen-template-label"),
            tr("settings-matugen-template-desc"),
            &format!("integrations.{idx}.template"),
            "kitty.toml",
        );
        builder.text_field(
            tr("settings-matugen-output-label"),
            tr("settings-matugen-output-desc"),
            &format!("integrations.{idx}.output"),
            "~/.config/kitty/colors.toml",
        );
        builder.text_field(
            tr("settings-matugen-reload-label"),
            tr("settings-matugen-reload-desc"),
            &format!("integrations.{idx}.reload"),
            "kill -SIGUSR1 $(pgrep kitty)",
        );
        builder.toggle(
            tr("settings-matugen-live-preview-label"),
            tr("settings-matugen-live-preview-desc"),
            &format!("integrations.{idx}.livePreview"),
        );
        builder.action(
            "",
            tr("settings-matugen-remove-desc"),
            ActionId::RemoveIntegration(idx as u16),
            tr("settings-matugen-remove-action"),
        );
    }
    builder.action(
        tr("settings-matugen-add-label"),
        tr("settings-matugen-add-desc"),
        ActionId::AddIntegration,
        tr("settings-matugen-add-action"),
    );
}

pub(super) fn tab_niri(builder: &mut Builder<'_>, themes: &[String]) {
    builder.card(
        crate::i18n::text("settings-niri-backdrop-card"),
        tr("settings-niri-backdrop-card-desc"),
    );
    builder.toggle(
        tr("settings-niri-show-label"),
        tr("settings-niri-show-desc"),
        keys::niri::OVERVIEW_BACKDROP,
    );
    builder.dropdown(
        tr("settings-niri-mode-label"),
        tr("settings-niri-mode-desc"),
        keys::niri::OVERVIEW_MODE,
        &[
            ("separate", tr("settings-niri-mode-separate")),
            ("stationary", tr("settings-niri-mode-stationary")),
        ],
    );
    let stationary = builder.cfg.text(keys::niri::OVERVIEW_MODE) == "stationary";
    if stationary {
        builder.info(tr("settings-niri-mode-stationary"), tr("settings-niri-stationary-desc"));
    } else {
        niri_source(builder);
    }
    builder.action(
        tr("settings-niri-refresh-label"),
        tr("settings-niri-refresh-desc"),
        ActionId::RefreshBackdrop,
        tr("settings-niri-refresh-action"),
    );
    builder.row(
        tr("settings-niri-rule-label"),
        tr("settings-niri-rule-desc"),
        Control::Code { snippet: NIRI_SNIPPET },
    );
    builder.action(
        tr("settings-niri-copy-label"),
        tr("settings-niri-copy-desc"),
        ActionId::CopyLayerRule,
        tr("settings-niri-copy-action"),
    );
    for (label, desc, toggle, radius_label, radius_desc, radius) in [
        (
            "settings-niri-blur-static-label",
            "settings-niri-blur-static-desc",
            keys::niri::BACKDROP_BLUR_STATIC,
            "settings-niri-blur-static-radius-label",
            "settings-niri-blur-static-radius-desc",
            keys::niri::BACKDROP_BLUR_STATIC_RADIUS,
        ),
        (
            "settings-niri-blur-video-label",
            "settings-niri-blur-video-desc",
            keys::niri::BACKDROP_BLUR_VIDEO,
            "settings-niri-blur-video-radius-label",
            "settings-niri-blur-video-radius-desc",
            keys::niri::BACKDROP_BLUR_VIDEO_RADIUS,
        ),
        (
            "settings-niri-blur-we-label",
            "settings-niri-blur-we-desc",
            keys::niri::BACKDROP_BLUR_WE,
            "settings-niri-blur-we-radius-label",
            "settings-niri-blur-we-radius-desc",
            keys::niri::BACKDROP_BLUR_WE_RADIUS,
        ),
    ] {
        builder.toggle(tr(label), tr(desc), toggle);
        builder.num(tr(radius_label), tr(radius_desc), radius, "");
    }
    builder.num(
        tr("settings-niri-dim-label"),
        tr("settings-niri-dim-desc"),
        keys::niri::BACKDROP_DIM,
        "%",
    );
    if !stationary {
        niri_recolour(builder, themes);
    }
}

fn niri_source(builder: &mut Builder<'_>) {
    builder.toggle(
        tr("settings-niri-follow-label"),
        tr("settings-niri-follow-desc"),
        keys::niri::BACKDROP_FOLLOW_WALLPAPER,
    );
    builder.text_field(
        tr("settings-niri-image-label"),
        tr("settings-niri-image-desc"),
        keys::niri::BACKDROP,
        "~/Pictures/overview.jpg",
    );
}

fn niri_recolour(builder: &mut Builder<'_>, themes: &[String]) {
    builder.toggle(
        tr("settings-niri-auto-theme-label"),
        tr("settings-niri-auto-theme-desc"),
        keys::niri::BACKDROP_AUTO_THEME,
    );
    builder.theme_dropdown(
        tr("settings-niri-theme-label"),
        tr("settings-niri-theme-desc"),
        keys::niri::BACKDROP_THEME,
        themes,
    );
}
