use super::*;
use paper_control::transitions::{PAPERCUT, PUNCH_IN, TOPO_LINES};

fn stock() -> (String, String) {
    ("stock-a".into(), "stock-b".into())
}

fn pair(from: &str, to: &str) -> (String, String) {
    (from.into(), to.into())
}

fn staged(from: &str, to: &str) -> Staged {
    Staged { from: from.into(), to: to.into(), analysis: None }
}

fn plain(selected: &str, applied: &str) -> Staged {
    studio_pair(selected, applied, &stock(), Needs::Nothing)
}

#[test]
fn studio_selected_to_applied() {
    assert_eq!(plain("sel", "app"), staged("sel", "app"));
}

#[test]
fn studio_same_picture() {
    assert_eq!(plain("app", "app"), staged("stock-a", "app"));
}

#[test]
fn studio_missing_sides() {
    let cases = [
        ("", "app", pair("stock-a", "app")),
        ("sel", "", pair("sel", "stock-b")),
        ("", "", pair("stock-a", "stock-b")),
    ];
    for (selected, applied, (from, to)) in cases {
        assert_eq!(plain(selected, applied), staged(&from, &to));
    }
}

#[test]
fn unprepared_plays_stock() {
    let unprepared = studio_pair("sel", "app", &stock(), Needs::Analysis(None));
    assert_eq!(unprepared, staged("stock-a", "stock-b"));
}

fn ready(name: &str) -> PairSide {
    PairSide::Ready(wall_proto::transitions::Prepared {
        analysis: format!("/cache/{name}/analysis.json").into(),
        source: format!("/wall/{name}.png").into(),
    })
}

fn unready() -> PairSide {
    PairSide::Unready { reason: wall_proto::transitions::Reason::NotPrepared }
}

fn analysed(effect: &str, still: bool, from: PairSide, to: PairSide) -> Staged {
    let pair = Pair { from, to };
    let answer = Answer { effect, still, pair: &pair };
    studio_pair("/thumb/sel.png", "/wall/app.png", &stock(), Needs::Analysis(Some(answer)))
}

fn played(from: &str, to: &str, outgoing: bool) -> Staged {
    Staged {
        from: from.into(),
        to: "/wall/b.png".into(),
        analysis: Some(TransitionAnalysis {
            from: outgoing.then(|| "/cache/a/analysis.json".into()),
            to: format!("/cache/{to}/analysis.json").into(),
            from_source: None,
            to_source: None,
        }),
    }
}

#[test]
fn prepared_pair_plays() {
    let cases = [
        (TOPO_LINES, true, ready("a"), ready("b"), played("/wall/a.png", "b", true)),
        (TOPO_LINES, false, ready("a"), ready("b"), played("/wall/a.png", "b", true)),
        (TOPO_LINES, true, unready(), ready("b"), staged("stock-a", "stock-b")),
        (TOPO_LINES, false, unready(), ready("b"), staged("stock-a", "stock-b")),
        (PAPERCUT, true, unready(), ready("b"), staged("stock-a", "stock-b")),
        (PAPERCUT, false, unready(), ready("b"), played("/thumb/sel.png", "b", false)),
        (PAPERCUT, false, ready("a"), ready("b"), played("/thumb/sel.png", "b", false)),
        (PUNCH_IN, true, unready(), ready("b"), played("/thumb/sel.png", "b", false)),
        (PUNCH_IN, true, ready("a"), ready("b"), played("/thumb/sel.png", "b", false)),
        (TOPO_LINES, true, ready("a"), unready(), staged("stock-a", "stock-b")),
        (TOPO_LINES, true, unready(), unready(), staged("stock-a", "stock-b")),
    ];
    for (effect, still, from, to, want) in cases {
        assert_eq!(
            analysed(effect, still, from.clone(), to.clone()),
            want,
            "{effect} {from:?} {to:?}"
        );
    }
}

#[test]
fn pair_keys_asked() {
    let cases = [
        (true, Some("static:a.png"), Some("we:42"), true),
        (false, Some("static:a.png"), Some("we:42"), false),
        (true, Some("static:a.png"), Some("static:a.png"), false),
        (true, None, Some("we:42"), false),
        (true, Some("static:a.png"), None, false),
    ];
    for (needs, selected, applied, asked) in cases {
        assert_eq!(
            pair_keys(needs, selected, applied).is_some(),
            asked,
            "{selected:?} {applied:?}"
        );
    }
}

#[test]
fn workbench_pair_kept() {
    let cases = [
        ("back", false, pair("back", "stock-b")),
        ("", false, pair("stock-a", "stock-b")),
        ("back", true, pair("stock-a", "stock-b")),
    ];
    for (backdrop, analysed, want) in cases {
        assert_eq!(workbench_pair(backdrop, &stock(), analysed), want);
    }
}

#[test]
fn existing_needs_file() {
    assert_eq!(existing("/nowhere/at/all.png"), "");
    assert_eq!(existing(""), "");
    assert_eq!(existing(file!()), file!());
}
