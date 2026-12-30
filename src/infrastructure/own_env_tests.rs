use std::ffi::OsStr;
use std::process::Command;

const FRESH: &str = "SKWD_OWN_ENV_FRESH";
const HELD: &str = "SKWD_OWN_ENV_HELD";

#[test]
fn restores_prior_env() {
    unsafe { std::env::set_var(HELD, "user") };
    super::set(FRESH, "picker");
    super::set(HELD, "picker");
    let mut command = Command::new("true");
    let envs: Vec<_> = super::restore(&mut command).get_envs().collect();
    assert!(envs.contains(&(OsStr::new(FRESH), None)));
    assert!(envs.contains(&(OsStr::new(HELD), Some(OsStr::new("user")))));
    assert_eq!(std::env::var(HELD).as_deref(), Ok("picker"));
}
