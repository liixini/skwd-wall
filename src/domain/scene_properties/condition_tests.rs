use super::*;

fn values(name: &str) -> Option<ScenePropertyValue> {
    Some(match name {
        "fountainspoilers" => ScenePropertyValue::Text("2".into()),
        "hidesusie" | "appdock" | "av_enable" => ScenePropertyValue::Flag(true),
        "enablewaving" => ScenePropertyValue::Number(1.0),
        "color_mode" => ScenePropertyValue::Text("blue".into()),
        "mode" => ScenePropertyValue::Text("clock".into()),
        "show_clock_text" => ScenePropertyValue::Flag(false),
        "newproperty" => ScenePropertyValue::Number(12.0),
        "ruleset" => ScenePropertyValue::Text("10/2".into()),
        "count" => ScenePropertyValue::Number(3.0),
        "caption" => ScenePropertyValue::Text("Hello world".into()),
        "tint" => ScenePropertyValue::Vector(vec![1.0, 0.0, 0.5]),
        _ => return None,
    })
}

fn check(condition: &str) -> Option<bool> {
    evaluate(condition, values)
}

#[test]
fn corpus_conditions() {
    let cases = [
        ("fountainspoilers.value == 2", Some(true)),
        ("fountainspoilers.value == 1 && hidesusie.value == true", Some(false)),
        ("fountainspoilers.value == 0 || fountainspoilers.value == 2", Some(true)),
        ("fountainspoilers.value == 0 && enablewaving.value < 2", Some(false)),
        ("fountainspoilers.value === 2", Some(false)),
        ("fountainspoilers.value === '2'", Some(true)),
        ("color_mode.value === 'blue' && av_enable.value === true", Some(true)),
        ("color_mode.value === 'black' && av_enable.value === true", Some(false)),
        ("mode.value == \"clock\" && show_clock_text.value == true", Some(false)),
        ("[10, 11, 12, 13].includes(newproperty.value)", Some(true)),
        ("appdock.value == true &&[1, 2, 3].includes(newproperty.value)", Some(false)),
        ("ruleset.value.split('/')[0].includes('0')", Some(true)),
        ("ruleset.value.split('/')[1].includes('0')", Some(false)),
    ];
    for (condition, shown) in cases {
        assert_eq!(check(condition), shown, "{condition}");
    }
}

#[test]
fn javascript_semantics() {
    let cases = [
        ("count.value > 2 ? caption.value.length == 11 : false", Some(true)),
        ("caption.value.startsWith('Hello') && caption.value.endsWith('world')", Some(true)),
        ("caption.value.indexOf('world') == 6", Some(true)),
        ("caption.value.split(' ').length == 2", Some(true)),
        ("caption.value[0] == 'H'", Some(true)),
        ("missing.value == undefined", Some(true)),
        ("missing.value == null && missing.value !== null", Some(true)),
        ("hidesusie.value == 1 && hidesusie.value !== 1", Some(true)),
        ("'10' > '9'", Some(false)),
        ("'10' > 9", Some(true)),
        ("count.value + '1' == '31'", Some(true)),
        ("-count.value < 0 && !show_clock_text.value", Some(true)),
        ("tint.value == '1.000 0.000 0.500'", Some(true)),
        ("'0x10' == 16 && '' == 0 && ' 3 ' == count.value", Some(true)),
        ("count.value / 0 == count.value * 1e400", Some(true)),
        ("caption.value;", Some(true)),
    ];
    for (condition, shown) in cases {
        assert_eq!(check(condition), shown, "{condition}");
    }
}

#[test]
fn unsupported_fails_open() {
    for condition in [
        "customnpctemplatelink.value = \"https://example.com\"",
        "showclock",
        "!showclock",
        "Math.max(count.value, 1) > 2",
        "caption.value.toUpperCase() == 'X'",
        "caption.value | uppercase",
        "count.value == 1; caption.value",
        "count.value ==",
        "this.value == 1",
        "checkPositionVisibility()",
        "[1, 2].includes",
        "caption.value[-1] == 'd'",
        "[1, 2]",
        "count.value & 1",
    ] {
        assert_eq!(check(condition), None, "{condition}");
    }
}

#[test]
fn names_case_sensitive() {
    assert_eq!(check("Count.value == 3"), Some(false));
    assert_eq!(check("count.value == 3"), Some(true));
}

#[test]
fn numbers_print_like_js() {
    let cases = [(1.0, "1"), (0.5, "0.5"), (-0.0, "0"), (1e21, "1e+21"), (1e-7, "1e-7")];
    for (number, shown) in cases {
        assert_eq!(to_text(&Js::Number(number)), shown, "{number}");
    }
    assert_eq!(to_text(&Js::Number(f64::NAN)), "NaN");
}

#[test]
fn deep_nesting_fails_open() {
    let depth = 1000;
    let cases = [
        format!("{}a.value{}", "(".repeat(depth), ")".repeat(depth)),
        format!("{}a.value", "!".repeat(depth)),
        format!("{}{}", "[".repeat(depth), "]".repeat(depth)),
        format!("a.value{}", "?a.value".repeat(depth / 4) + &":0".repeat(depth / 4)),
        format!("a{}", ".b".repeat(depth)),
        format!("a.value{}", "[0]".repeat(depth / 2)),
    ];
    let parsed = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || cases.map(|case| check(&case)))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(parsed, [None; 6]);
}
