#![cfg(test)]

use std::time::{Duration, Instant};

use iced::widget::canvas::{Event, Program};
use iced::{Point, Rectangle, Size, mouse};

use super::layout::{Layout, METRICS};
use super::motion::{CLOSE, Choice, Motion, OPEN};
use super::view::{Coat, Held, Modal, Passage, Spec, coat};
use crate::frontend::animation::EASE;
use crate::frontend::theme::Palette;

const SCREEN: Size = Size::new(1280.0, 720.0);
const NEAR: f32 = 1e-3;

fn spec() -> Spec<'static, Choice> {
    Spec {
        topic: "Wallpaper GPU",
        title: "Restart the picker?",
        text: vec![Passage::plain(
            "Wallpapers now render on NVIDIA GeForce RTX 4070 Laptop GPU. The open picker still runs on AMD Radeon 780M until it restarts.",
        )],
        dismiss: Some("Later"),
        alternative: None,
        confirm: "Restart picker",
        on_choice: std::convert::identity,
    }
}

fn plate(layout: &Layout, choice: Choice) -> Rectangle {
    layout.plate(choice).expect("plate")
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn near(left: f32, right: f32) -> bool {
    (left - right).abs() < NEAR
}

#[test]
fn tips_on_border() {
    let layout = Layout::new(&spec(), SCREEN);
    let tip = layout.header.y + layout.header.height / 2.0;
    let border = layout.body.y + METRICS.body.border / 2.0;
    assert!(near(tip, border), "{tip} vs {border}");
    assert!(near(layout.header.y + layout.header.height - layout.body.y, 14.75));
    assert!(near(layout.header.center_x(), layout.body.center_x()));
}

#[test]
fn body_metrics() {
    let layout = Layout::new(&spec(), SCREEN);
    let Layout { body, title, text, .. } = &layout;
    let dismiss = plate(&layout, Choice::Dismiss);
    assert!(near(body.width, 440.0));
    assert!(near(body.x, 420.0));
    assert!(near(layout.title_top, body.y + 1.5 + 30.0));
    let title_end = layout.title_top + title.len() as f32 * METRICS.lettering.title_line;
    assert!(near(layout.text_top, title_end + 10.0));
    let text_end = layout.text_top + text.len() as f32 * 19.0;
    assert!(near(dismiss.y, text_end + 10.0 + 8.0));
    assert!(near(body.y + body.height, dismiss.y + 28.0 + 22.0 + 1.5));
    let block = body.y + body.height - layout.header.y;
    assert!(near(layout.header.y, (SCREEN.height - block) / 2.0));
}

#[test]
fn passages_gap() {
    let text = vec![
        Passage { lead: "Why:", body: "Drawing now finds the subject." },
        Passage::plain("Until a wallpaper is prepared again, it uses your normal transition."),
    ];
    let layout = Layout::new(&Spec { text, ..spec() }, SCREEN);
    let [first, second] = &layout.text[..] else { panic!("two lines") };
    assert_eq!((first.lead, second.lead), (4, 0));
    assert!(first.content.starts_with("Why: Drawing"));
    assert!(near(second.top - first.top, 19.0 + 10.0));
    let dismiss = plate(&layout, Choice::Dismiss);
    assert!(near(dismiss.y, layout.text_top + 2.0 * 19.0 + 10.0 + 10.0 + 8.0));
}

#[test]
fn plates_in_order() {
    let layout = Layout::new(&spec(), SCREEN);
    let (dismiss, confirm) = (plate(&layout, Choice::Dismiss), plate(&layout, Choice::Confirm));
    assert!(dismiss.x < confirm.x);
    assert!(near(confirm.x - (dismiss.x + dismiss.width), 10.0));
    for rect in [layout.header, dismiss, confirm] {
        assert!(near(rect.height, 28.0));
        assert!(rect.width > 2.0 * (18.0 + 1.5));
    }
    let row = confirm.x + confirm.width - dismiss.x;
    assert!(near(dismiss.x + row / 2.0, layout.body.center_x()));
    assert_eq!(layout.plate(Choice::Alternative), None);
}

#[test]
fn alternative_sits_between() {
    let layout = Layout::new(&Spec { alternative: Some("Discard"), ..spec() }, SCREEN);
    let order: Vec<Choice> = layout.plates.iter().map(|(choice, _)| *choice).collect();
    assert_eq!(order, [Choice::Dismiss, Choice::Alternative, Choice::Confirm]);
    let (first, middle, last) = (
        plate(&layout, Choice::Dismiss),
        plate(&layout, Choice::Alternative),
        plate(&layout, Choice::Confirm),
    );
    assert!(near(middle.x - (first.x + first.width), 10.0));
    assert!(near(last.x - (middle.x + middle.width), 10.0));
    let row = last.x + last.width - first.x;
    assert!(near(first.x + row / 2.0, layout.body.center_x()));
    assert_eq!(layout.hit(middle.center()), Some(Choice::Alternative));
}

#[test]
fn hits_plates() {
    let layout = Layout::new(&spec(), SCREEN);
    let confirm = plate(&layout, Choice::Confirm);
    assert_eq!(layout.hit(confirm.center()), Some(Choice::Confirm));
    assert_eq!(layout.hit(plate(&layout, Choice::Dismiss).center()), Some(Choice::Dismiss));
    assert_eq!(layout.hit(confirm.position()), None);
    assert_eq!(layout.hit(layout.body.center()), None);
}

#[test]
fn open_timings() {
    let start = Instant::now();
    let motion = Motion::open(start);
    let pose = |millis| motion.pose(start + ms(millis));
    assert_eq!((pose(0).backdrop, pose(0).header, pose(0).body), (0.0, 0.0, 0.0));
    assert!(near(pose(240).backdrop, 0.5));
    assert!(near(pose(240).header, EASE.at(0.5)));
    assert!(!pose(335).topic);
    assert!(pose(336).topic);
    assert_eq!(pose(480).body, 0.0);
    assert!(near(pose(720).body, EASE.at(0.5)));
    assert_eq!((pose(960).backdrop, pose(960).header, pose(960).body), (1.0, 1.0, 1.0));
    assert!(motion.moving(start + ms(959)));
    assert!(!motion.moving(start + OPEN.end()));
}

#[test]
fn close_timings() {
    let start = Instant::now();
    let mut motion = Motion::open(start);
    let shut = start + ms(1_000);
    motion.close(shut, Choice::Confirm);
    let pose = |millis| motion.pose(shut + ms(millis));
    assert!(near(pose(200).body, 1.0 - EASE.at(0.5)));
    assert_eq!(pose(400).body, 0.0);
    assert_eq!(pose(160).header, 1.0);
    assert!(near(pose(360).header, 1.0 - EASE.at(0.5)));
    assert!(pose(319).topic);
    assert!(!pose(320).topic);
    assert_eq!(pose(160).backdrop, 1.0);
    assert!(near(pose(480).backdrop, 0.5));
    assert_eq!(motion.finished(shut + ms(799)), None);
    assert_eq!(motion.finished(shut + CLOSE.end()), Some(Choice::Confirm));
    assert_eq!(CLOSE.end(), ms(800));
}

#[test]
fn press_is_instant() {
    let start = Instant::now();
    let mut motion = Motion::open(start);
    let shut = start + ms(1_000);
    assert_eq!(motion.pose(shut).chosen, None);
    motion.close(shut, Choice::Confirm);
    assert_eq!(motion.pose(shut).chosen, Some(Choice::Confirm));
    motion.close(shut + ms(10), Choice::Dismiss);
    assert_eq!(motion.pose(shut + ms(10)).chosen, Some(Choice::Confirm));
}

#[test]
fn early_close_holds() {
    let start = Instant::now();
    let mut motion = Motion::open(start);
    let shut = start + ms(300);
    let before = motion.pose(shut);
    motion.close(shut, Choice::Dismiss);
    let after = motion.pose(shut);
    assert_eq!(
        (after.backdrop, after.header, after.topic),
        (before.backdrop, before.header, before.topic)
    );
    assert_eq!(motion.pose(shut + ms(100)).body, 0.0);
    assert_eq!(motion.pose(shut + CLOSE.end()).header, 0.0);
}

fn tap(modal: &Modal<'_, Choice>, held: &mut Held, from: Point, to: Point) -> Option<Choice> {
    let bounds = Rectangle::with_size(SCREEN);
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = modal.update(held, &press, bounds, mouse::Cursor::Available(from));
    let action = modal.update(held, &release, bounds, mouse::Cursor::Available(to))?;
    action.into_inner().0
}

#[test]
fn tap_confirms() {
    let palette = Palette::default();
    let start = Instant::now();
    let pose = Motion::open(start).pose(start + OPEN.end());
    let modal = Modal { spec: spec(), pose, palette: &palette, scale: 1.0 };
    let layout = Layout::new(&modal.spec, SCREEN);
    let mut held = Held::default();
    let confirm = plate(&layout, Choice::Confirm).center();
    let dismiss = plate(&layout, Choice::Dismiss).center();
    assert_eq!(tap(&modal, &mut held, confirm, confirm), Some(Choice::Confirm));
    assert_eq!(tap(&modal, &mut held, dismiss, dismiss), Some(Choice::Dismiss));
    assert_eq!(tap(&modal, &mut held, confirm, layout.body.center()), None);
}

#[test]
fn backdrop_captures() {
    let palette = Palette::default();
    let start = Instant::now();
    let modal = Modal {
        spec: spec(),
        pose: Motion::open(start).pose(start),
        palette: &palette,
        scale: 1.0,
    };
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let cursor = mouse::Cursor::Available(Point::ORIGIN);
    let action = modal.update(&mut Held::default(), &wheel, Rectangle::with_size(SCREEN), cursor);
    let (message, _, status) = action.expect("captured").into_inner();
    assert_eq!(message, None);
    assert_eq!(status, iced::event::Status::Captured);
}

#[test]
fn pressed_coats() {
    let palette = Palette::default();
    let worn = |choice, pressed| {
        let Coat { face, text, .. } = coat(&palette, choice, pressed);
        (face, text)
    };
    assert_eq!(worn(Choice::Confirm, true), (palette.primary, palette.primary_text));
    assert_eq!(worn(Choice::Dismiss, true), (palette.outline, palette.surface));
    assert_eq!(worn(Choice::Alternative, true), (palette.outline, palette.surface));
    assert_eq!(worn(Choice::Dismiss, false), (palette.surface, palette.surface_text));
}

const ROWS: [(Option<&str>, Option<&str>, &str); 9] = [
    (Some("picker-gpu-restart-later"), None, "picker-gpu-restart-confirm"),
    (Some("settings-layout-cancel"), Some("settings-layout-discard"), "settings-layout-save-first"),
    (Some("settings-app-themes-keep"), None, "settings-app-themes-confirm"),
    (Some("settings-wallpapers-processor-cancel"), None, "settings-wallpapers-processor"),
    (Some("drawing-upgrade-later"), None, "drawing-upgrade-prepare"),
    (Some("drawing-upgrade-later"), Some("drawing-upgrade-lighter"), "drawing-upgrade-processor"),
    (Some("drawing-upgrade-later"), None, "drawing-upgrade-switch"),
    (None, None, "drawing-upgrade-got-it"),
    (Some("drawing-upgrade-battery-wait"), None, "drawing-upgrade-battery-prepare"),
];

const SMALLEST: Size = Size::new(1366.0, 768.0);

const NOTICES: [(&str, &[(Option<&str>, &str)]); 5] = [
    (
        "drawing-upgrade-title",
        &[
            (Some("drawing-upgrade-why"), "drawing-upgrade-model"),
            (None, "drawing-upgrade-cleared"),
            (None, "drawing-upgrade-until"),
        ],
    ),
    (
        "drawing-upgrade-choose-title",
        &[
            (Some("drawing-upgrade-why"), "drawing-upgrade-no-gpu"),
            (Some("drawing-upgrade-processor-lead"), "drawing-upgrade-processor-text"),
            (Some("drawing-upgrade-lighter-lead"), "drawing-upgrade-lighter-text"),
            (None, "drawing-upgrade-old"),
        ],
    ),
    (
        "drawing-upgrade-better-title",
        &[
            (Some("drawing-upgrade-why"), "drawing-upgrade-better-why"),
            (None, "drawing-upgrade-better-again"),
        ],
    ),
    (
        "drawing-upgrade-better-title",
        &[
            (Some("drawing-upgrade-why"), "drawing-upgrade-better-card"),
            (None, "drawing-upgrade-better-install"),
        ],
    ),
    (
        "drawing-upgrade-battery-title",
        &[
            (Some("drawing-upgrade-why"), "drawing-upgrade-battery-why"),
            (None, "drawing-upgrade-battery-then"),
        ],
    ),
];

#[test]
fn notices_fit_smallest() {
    let mut args = fluent::FluentArgs::new();
    for (name, value) in [("count", MANY), ("seconds", MANY), ("memory", MANY)] {
        args.set(name, value);
    }
    for language in crate::i18n::LANGUAGES {
        let catalog = crate::i18n::Catalog::for_locale(language.tag);
        let say = |key: &str| catalog.format(key, Some(&args));
        for (title, passages) in NOTICES {
            let title = say(title);
            let owned: Vec<(String, String)> = passages
                .iter()
                .map(|(lead, body)| (lead.map(say).unwrap_or_default(), say(body)))
                .collect();
            let text = owned.iter().map(|(lead, body)| Passage { lead, body }).collect();
            let layout = Layout::new(&Spec { title: &title, text, ..spec() }, SMALLEST);
            let bottom = layout.body.y + layout.body.height;
            assert!(
                layout.header.y >= 0.0 && bottom <= SMALLEST.height,
                "{} {title}",
                language.tag
            );
        }
    }
}

const MANY: u32 = 99_999;

#[test]
fn plates_fit_locales() {
    let mut args = fluent::FluentArgs::new();
    args.set("count", MANY);
    for language in crate::i18n::LANGUAGES {
        let catalog = crate::i18n::Catalog::for_locale(language.tag);
        for (dismiss, alternative, confirm) in ROWS {
            let label = |key| catalog.format(key, Some(&args));
            let (dismiss, confirm) = (dismiss.map(label), label(confirm));
            let alternative = alternative.map(label);
            let spec = Spec {
                dismiss: dismiss.as_deref(),
                alternative: alternative.as_deref(),
                confirm: &confirm,
                ..spec()
            };
            let layout = Layout::new(&spec, SCREEN);
            let first = layout.plates[0].1;
            let last = layout.plates[layout.plates.len() - 1].1;
            let inner = layout.body.shrink(METRICS.body.side);
            let fits = first.x >= inner.x && last.x + last.width <= inner.x + inner.width;
            assert!(fits, "{} {confirm}", language.tag);
        }
    }
}

#[test]
fn scaled_taps_confirm() {
    let palette = Palette::default();
    let start = Instant::now();
    let pose = Motion::open(start).pose(start + OPEN.end());
    let scale = 2.0;
    let modal = Modal { spec: spec(), pose, palette: &palette, scale };
    let layout = Layout::new(&modal.spec, SCREEN * (1.0 / scale));
    let confirm = plate(&layout, Choice::Confirm);
    let y = confirm.center_y() * scale;
    for step in 1..10 {
        let x = (confirm.x + confirm.width * step as f32 / 10.0) * scale;
        let at = Point::new(x, y);
        let mut held = Held::default();
        let bounds = Rectangle::with_size(SCREEN);
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let cursor = mouse::Cursor::Available(at);
        let _ = modal.update(&mut held, &press, bounds, cursor);
        let action = modal.update(&mut held, &release, bounds, cursor).expect("action");
        assert_eq!(action.into_inner().0, Some(Choice::Confirm), "x = {x}");
    }
}
