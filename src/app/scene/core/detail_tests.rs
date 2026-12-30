use std::sync::Arc;

use crate::domain::library::catalog::Wallpaper;

use super::BackContent;

type Text<'a> = Option<(Option<&'a str>, bool)>;

const SAVED: Text<'static> = Some((Some("Harbour"), false));

fn harbour() -> Wallpaper {
    Wallpaper {
        key: "static:/walls/harbour.png".into(),
        name: "/walls/harbour.png".into(),
        path: "/walls/harbour.png".into(),
        width: 1920,
        height: 1080,
        filesize: 46_000,
        mtime: 1_764_000_000,
        apply_count: 12,
        ..Wallpaper::default()
    }
}

fn built(item: &Wallpaper, tags: &[String], text: Text<'_>) -> BackContent {
    let mut content = BackContent::default();
    content.refresh(item, tags, text);
    content
}

fn same(content: &BackContent, fresh: &BackContent) -> bool {
    content.title == fresh.title
        && content.fields == fresh.fields
        && content.tags == fresh.tags
        && content.text == fresh.text
}

#[test]
fn unchanged_content_shared() {
    let tags = ["nature".to_owned()];
    crate::i18n::with_language("en-US", || {
        let mut content = built(&harbour(), &tags, SAVED);
        let title = content.title.clone();
        let fields = content.fields.clone();
        let shared = content.tags.clone();
        let text = content.text.clone().expect("card text");
        content.refresh(&harbour(), &tags, SAVED);
        assert!(Arc::ptr_eq(&title, &content.title));
        assert!(Arc::ptr_eq(&fields, &content.fields));
        assert!(Arc::ptr_eq(&shared, &content.tags));
        assert!(content.text.as_ref().is_some_and(|now| Arc::ptr_eq(&text, now)));
    });
}

#[test]
fn content_tracks_inputs() {
    let base = harbour();
    let renamed = Wallpaper { name: "/walls/ferry.png".into(), ..harbour() };
    let applied = Wallpaper { apply_count: 13, ..harbour() };
    let resized = Wallpaper { width: 3840, ..harbour() };
    let other = Wallpaper { key: "static:/walls/ferry.png".into(), ..renamed.clone() };
    let tags = ["nature".to_owned()];
    let more = ["nature".to_owned(), "ferry".to_owned()];
    let cases: [(&Wallpaper, &[String], Text<'_>); 10] = [
        (&renamed, &tags, SAVED),
        (&applied, &tags, SAVED),
        (&resized, &tags, SAVED),
        (&other, &tags, SAVED),
        (&base, &more, SAVED),
        (&base, &[], SAVED),
        (&base, &tags, Some((None, false))),
        (&base, &tags, Some((Some("Ferry"), false))),
        (&base, &tags, Some((Some("Harbour"), true))),
        (&base, &tags, None),
    ];
    crate::i18n::with_language("en-US", || {
        for (index, (item, changed, text)) in cases.into_iter().enumerate() {
            let mut content = built(&base, &tags, SAVED);
            content.refresh(item, changed, text);
            assert!(same(&content, &built(item, changed, text)), "case {index}");
        }
    });
}

#[test]
fn content_tracks_locale() {
    let tags = ["nature".to_owned()];
    let mut content = crate::i18n::with_language("en-US", || built(&harbour(), &tags, SAVED));
    let english = content.fields.clone();
    let french = crate::i18n::with_language("fr-FR", || {
        content.refresh(&harbour(), &tags, SAVED);
        built(&harbour(), &tags, SAVED)
    });
    assert!(same(&content, &french));
    assert_ne!(content.fields, english);
}
