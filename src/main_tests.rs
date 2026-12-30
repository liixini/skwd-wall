#![cfg(test)]

use super::{Args, Leading, parse_args};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

#[test]
fn flags_from_argv() {
    let parsed = parse_args(args(&["--debug", "--version"]));
    assert!(parsed.debug);
    assert!(parsed.version);
    assert_eq!(parsed.leading, None);
    assert_eq!(parsed.arguments, args(&["--debug", "--version"]));
    let short = parse_args(args(&["-V"]));
    assert!(short.version);
    assert!(!short.debug);
}

#[test]
fn help_leading_only() {
    assert_eq!(parse_args(args(&["--help"])).leading, Some(Leading::Help));
    assert_eq!(parse_args(args(&["-h"])).leading, Some(Leading::Help));
    assert_eq!(parse_args(args(&["--debug", "--help"])).leading, None);
    let Args { arguments, leading, debug, version } = parse_args(Vec::new());
    assert!(arguments.is_empty() && leading.is_none());
    assert!(!debug && !version);
}

#[test]
fn warm_leading_only() {
    let warm = parse_args(args(&["--warm-shaders", "--version"]));
    assert_eq!(warm.leading, Some(Leading::WarmShaders));
    assert_eq!(parse_args(args(&["--debug", "--warm-shaders"])).leading, None);
}

#[test]
#[should_panic(expected = "hard_exit(0) reached under test")]
fn exit_panics_in_tests() {
    super::hard_exit(0);
}
