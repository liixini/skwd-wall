#![cfg(test)]

pub(crate) fn tool_env<const N: usize>(names: [&str; N]) -> [String; N] {
    let missing: Vec<&str> =
        names.into_iter().filter(|name| std::env::var_os(name).is_none()).collect();
    assert!(missing.is_empty(), "set {missing:?}");
    names.map(|name| std::env::var(name).expect(name))
}
