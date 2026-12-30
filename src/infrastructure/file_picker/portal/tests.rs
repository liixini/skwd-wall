use std::collections::HashMap;

use zbus::{OwnedVariant, Variant};

use super::*;

fn uris(list: &[&str]) -> HashMap<String, OwnedVariant> {
    let value = OwnedVariant::try_from(Variant::from(list.to_vec())).expect("uri list");
    HashMap::from([(URIS.to_owned(), value)])
}

#[test]
fn decodes_file_uris() {
    let cases = [
        ("file:///walls/a%20b/%C3%A9t%C3%A9.png", "/walls/a b/été.png"),
        ("file:///walls/100%25", "/walls/100%"),
        ("file:///plain/path", "/plain/path"),
    ];
    for (uri, path) in cases {
        assert_eq!(file_path(uri), Ok(PathBuf::from(path)), "{uri}");
    }
}

#[test]
fn drops_trailing_slash() {
    let path = file_path("file:///walls/pack.skwdpack/").expect("folder uri");
    assert_eq!(path.as_os_str(), "/walls/pack.skwdpack");
}

#[test]
fn rejects_remote_uris() {
    for uri in ["https://example.com/a", "file://host/a", "/walls/a", "sftp:///a"] {
        assert!(file_path(uri).is_err(), "{uri}");
    }
}

#[test]
fn keeps_raw_bytes() {
    let path = file_path("file:///walls/%FF").expect("raw byte");
    assert_eq!(path.as_os_str().as_bytes(), b"/walls/\xFF");
}

#[test]
fn converts_filters() {
    let filters = [
        Filter { name: "Packs", patterns: &["*.zip", "semantic-pack.json"] },
        Filter { name: "All files", patterns: &["*"] },
    ];
    assert_eq!(
        super::filters(&filters),
        vec![
            ("Packs", vec![(0, "*.zip"), (0, "semantic-pack.json")]),
            ("All files", vec![(0, "*")]),
        ]
    );
}

#[test]
fn maps_responses() {
    assert_eq!(outcome(0, uris(&["file:///a%20b"])), Ok(Some(PathBuf::from("/a b"))));
    assert_eq!(outcome(1, HashMap::new()), Ok(None));
    assert!(matches!(outcome(2, HashMap::new()), Err(Failure::Failed(_))));
    assert!(matches!(outcome(7, uris(&["file:///a"])), Err(Failure::Failed(_))));
    assert!(matches!(outcome(0, HashMap::new()), Err(Failure::Rejected(_))));
    assert!(matches!(outcome(0, uris(&[])), Err(Failure::Rejected(_))));
    assert!(matches!(outcome(0, uris(&["https://a/b"])), Err(Failure::Rejected(_))));
}

#[test]
fn builds_request_path() {
    assert_eq!(request_path(":1.42"), "/org/freedesktop/portal/desktop/request/1_42/skwd_wall");
}

#[test]
fn folder_bytes_end_nul() {
    assert_eq!(folder(Path::new("/walls")), b"/walls\0");
}
