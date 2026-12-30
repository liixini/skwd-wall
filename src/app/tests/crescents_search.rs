use super::*;
use crate::frontend::tagcloud::GhostRoom;

fn searching_app() -> App {
    let mut app = test_app();
    let mut sunset = wall("sunset.png", "static", 1, 0);
    sunset["tags"] = json!("sunset,orange");
    let mut sun = wall("sun.png", "static", 2, 0);
    sun["tags"] = json!("sunrise,orange");
    let mut forest = wall("forest.png", "static", 3, 0);
    forest["tags"] = json!("forest,green");
    seed(&mut app, &[sunset, sun, forest]);
    let _ = update(&mut app, Message::SetViewMode(String::from("crescents")));
    app
}

fn typed(app: &mut App, text: &str) {
    let _ = update(app, Message::Tag(TagMsg::QueryInput(text.into())));
}

#[test]
fn typed_text_keeps_filter() {
    let mut app = searching_app();
    let visible = app.library_session.visible_count;
    typed(&mut app, "sun");
    assert!(app.library_session.filters.tags.is_empty());
    assert_eq!(app.library_session.visible_count, visible);
}

#[test]
fn typing_narrows() {
    for mode in ["crescents", "bias", "grid"] {
        let mut app = searching_app();
        let _ = update(&mut app, Message::SetViewMode(mode.into()));
        typed(&mut app, "sun");
        assert_eq!(app.tag_cloud_entries().len(), 2, "{mode}");
    }
}

#[test]
fn enter_takes_match() {
    let mut app = searching_app();
    app.tags.cloud_open = true;
    typed(&mut app, "sunr");
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    assert_eq!(app.library_session.filters.tags, ["sunrise"]);
    typed(&mut app, "sunrise zzz");
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    assert_eq!(app.library_session.filters.tags, ["sunrise"]);
}

#[test]
fn enter_takes_ghost() {
    for mode in ["crescents", "grid"] {
        let mut app = test_app();
        let walls =
            [("a.png", "more"), ("b.png", "more"), ("c.png", "forest")].map(|(name, tag)| {
                let mut item = wall(name, "static", 1, 0);
                item["tags"] = json!(tag);
                item
            });
        seed(&mut app, &walls);
        let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
        app.tags.cloud_open = true;
        typed(&mut app, "fore");
        let entries = app.tag_cloud_entries();
        assert_eq!(
            crate::frontend::tagcloud::ghost_text("fore", &entries, "fore", false),
            "forest"
        );
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert_eq!(app.library_session.filters.tags, ["forest"], "{mode}");
    }
}

fn forest_app(mode: &str) -> App {
    tagged_app(mode, ["more", "more", "forest"])
}

fn tagged_app(mode: &str, tags: [&str; 3]) -> App {
    let mut app = test_app();
    let walls = [("a.png", tags[0]), ("b.png", tags[1]), ("c.png", tags[2])].map(|(name, tag)| {
        let mut item = wall(name, "static", 1, 0);
        item["tags"] = json!(tag);
        item
    });
    seed(&mut app, &walls);
    let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
    app.tags.cloud_open = true;
    app
}

#[test]
fn enter_excludes_ghost() {
    for mode in ["crescents", "grid"] {
        for steps in [
            &["-fore"][..],
            &["-forest"],
            &["forest ", "forest -fore"],
            &["forest ", "forest -forest"],
            &["-forest ", "-forest -fore"],
        ] {
            let mut app = forest_app(mode);
            for text in steps {
                typed(&mut app, text);
            }
            let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
            assert_eq!(app.library_session.filters.tags, ["-forest"], "{mode} {steps:?}");
        }
    }
}

#[test]
fn capital_takes_ghost() {
    for mode in ["crescents", "grid"] {
        for (text, ghost, tag) in [("Fore", "Forest", "forest"), ("-FOre", "-FOrest", "-forest")] {
            let mut app = forest_app(mode);
            typed(&mut app, text);
            assert_eq!(ghost_shown(&app), ghost);
            let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
            assert_eq!(app.library_session.filters.tags, [tag], "{mode}");
        }
    }
}

#[test]
fn enter_skips_hidden() {
    for mode in ["crescents", "grid"] {
        let mut app = forest_app(mode);
        typed(&mut app, "fore");
        app.tags.ghost_room.set(Some(GhostRoom::new(1.0, 13.0)));
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert!(app.library_session.filters.tags.is_empty(), "{mode}");
        app.tags.ghost_room.set(Some(GhostRoom::new(600.0, 13.0)));
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert_eq!(app.library_session.filters.tags, ["forest"], "{mode}");
    }
}

#[test]
fn enter_keeps_held() {
    for mode in ["crescents", "grid"] {
        let mut app = tagged_app(mode, ["forest,more", "forest,more", "forest"]);
        typed(&mut app, "forest ");
        typed(&mut app, "forest fore");
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert_eq!(app.library_session.filters.tags, ["forest"], "{mode}");
        assert_eq!(app.tags.tag_search, "forest fore", "{mode}");
    }
}

#[test]
fn enter_reads_negation() {
    for mode in ["crescents", "grid"] {
        for steps in [
            &["not fore"][..],
            &["no fore"],
            &["not a fore"],
            &["without forest"],
            &["forest ", "forest not fore"],
        ] {
            let mut app = forest_app(mode);
            for text in steps {
                typed(&mut app, text);
            }
            let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
            assert_eq!(app.library_session.filters.tags, ["-forest"], "{mode} {steps:?}");
        }
    }
}

#[test]
fn bare_dash_ignored() {
    for mode in ["crescents", "grid"] {
        let mut app = forest_app(mode);
        typed(&mut app, "-");
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert!(app.library_session.filters.tags.is_empty(), "{mode}");
        assert_eq!(app.tags.tag_search, "-", "{mode}");
    }
}

#[test]
fn empty_word_ignored() {
    for mode in ["crescents", "grid"] {
        for text in ["", "forest ", "-", "forest -"] {
            let mut app = forest_app(mode);
            typed(&mut app, text);
            let held = app.library_session.filters.tags.clone();
            let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
            assert_eq!(app.library_session.filters.tags, held, "{mode} {text:?}");
            assert_eq!(app.tags.tag_search, text, "{mode}");
        }
    }
}
