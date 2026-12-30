use super::*;

fn row(name: &str, builtin: bool) -> SceneProperty {
    let origin = if builtin { SceneOrigin::Builtin } else { SceneOrigin::Authored };
    SceneProperty { name: name.into(), label: "Center".into(), origin, ..SceneProperty::default() }
}

#[test]
fn filters_follow_engine_list() {
    let files: Vec<&str> = FILTERS.iter().map(|(file, _)| *file).collect();
    assert_eq!(files, key::LUT_FILES);
}

#[test]
fn builtins_use_wall_strings() {
    assert_eq!(caption(&row(key::FLIP, true)), tr("scene-builtin-flip"));
    assert_eq!(caption(&row(key::FLIP, false)), "Center");
    let centre = SceneChoice { label: "Center".into(), value: ScenePropertyValue::Number(3.0) };
    assert_eq!(
        choice_caption(&row(key::ALIGNMENT, true), &centre),
        tr("scene-builtin-alignment-centre")
    );
    assert_eq!(choice_caption(&row(key::ALIGNMENT, false), &centre), "Center");
    let tower =
        SceneChoice { label: String::new(), value: ScenePropertyValue::Text("tower".into()) };
    assert_eq!(
        choice_caption(&row(key::LUT_FILTER, true), &tower),
        format!("15 {}", tr("scene-builtin-filter-colour-crush"))
    );
}
