use std::collections::VecDeque;
use std::ffi::OsStr;
use std::process::Command;

use super::{Handover, Launch};
use crate::shell::launch::{launcher_command, parse_control_command};

fn opened(closing: bool) -> Handover {
    Handover { closing, queued: VecDeque::new(), next: None }
}

fn sent(closing: bool, lines: &[&str]) -> (usize, Option<Launch>) {
    let mut handover = opened(closing);
    let held = lines.iter().filter(|line| handover.hold(&parse_control_command(line))).count();
    (held, handover.next)
}

#[test]
fn open_holds_nothing() {
    assert_eq!(sent(false, &["", "hide", "show"]), (0, None));
}

#[test]
fn requests_pick_next() {
    let profile = || Some(Launch::Profile("work".into()));
    let panel = |line: &str| Some(Launch::Panel(line.into()));
    for (lines, next) in [
        (&["", ""][..], Some(Launch::Plain)),
        (&["toggle"], Some(Launch::Plain)),
        (&["show"], Some(Launch::Plain)),
        (&["widgets"], panel("widgets")),
        (&["open settings", ""], panel("open settings")),
        (&["open mixer", ""], Some(Launch::Mixer)),
        (&["open theme-audition"], Some(Launch::Audition)),
        (&["profile work", ""], profile()),
        (&["", "profile work"], profile()),
        (&["hide"], None),
        (&["", "hide"], None),
        (&["hide", ""], Some(Launch::Plain)),
        (&["state", "stash", "mode hex"], None),
    ] {
        assert_eq!(sent(true, lines), (lines.len(), next), "{lines:?}");
    }
}

#[test]
fn launch_aims_command() {
    for (launch, args, start) in [
        (Launch::Plain, &[][..], None),
        (Launch::Mixer, &["--mixer"], None),
        (Launch::Audition, &[], Some("theme-audition")),
        (Launch::Panel("open tags".into()), &["--open", "open tags"], None),
        (Launch::Profile("work".into()), &["--profile", "work"], None),
    ] {
        let mut command = Command::new("picker");
        launch.aim(&mut command);
        assert_eq!(command.get_args().collect::<Vec<_>>(), args, "{launch:?}");
        let env = command.get_envs().find(|(key, _)| *key == "SKWD_WALL_START");
        assert_eq!(env.and_then(|(_, value)| value), start.map(OsStr::new), "{launch:?}");
    }
}

#[test]
fn queued_requests_replay() {
    for (lines, handled, next) in [
        (&["", "profile work"][..], 0, Some(Launch::Profile("work".into()))),
        (&["", ""], 2, None),
        (&["", "hide"], 1, None),
        (&["hide", ""], 1, Some(Launch::Plain)),
        (&["", "hide"], 0, None),
    ] {
        let mut handover = opened(false);
        for line in lines {
            assert!(!handover.hold(&parse_control_command(line)), "{lines:?}");
        }
        (0..handled).for_each(|_| handover.handled());
        handover.close();
        assert_eq!(handover.next, next, "{lines:?} {handled}");
    }
}

#[test]
fn launcher_shows_closing() {
    let tags = || Some("open tags".to_owned());
    for (start, open, show, sent) in [
        (None, None, false, None),
        (None, None, true, Some("show\n")),
        (None, tags(), true, Some("open tags\n")),
        (Some("mixer"), tags(), true, Some("open mixer\n")),
    ] {
        assert_eq!(launcher_command(start, None, open, show).as_deref(), sent, "{sent:?}");
    }
}
