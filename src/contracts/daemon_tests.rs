use super::OutputStatus;

fn offline(monitor: &str, target: &str) -> OutputStatus {
    OutputStatus {
        name: String::from("DP-3"),
        monitor: monitor.to_string(),
        target: target.to_string(),
        connected: false,
        ..OutputStatus::default()
    }
}

#[test]
fn records_only_offline() {
    let gone = offline("AOC 2590G4 @ DP-3", "@monitor:AOC 2590G4 @ DP-3");
    assert_eq!(gone.record(), Some("AOC 2590G4 @ DP-3"));
    let live = OutputStatus { connected: true, ..gone };
    assert_eq!(live.record(), None);
}

#[test]
fn offline_names_model() {
    for (monitor, shown) in [
        ("AOC 2590G4 @ DP-3", "AOC 2590G4"),
        ("PNP(AOC) 2590G4 0x00002AB6", "PNP(AOC) 2590G4 0x00002AB6"),
        (" @ DP-3", "DP-3"),
    ] {
        assert_eq!(offline(monitor, "@monitor:x").shown_name(), shown, "{monitor}");
    }
    let live = OutputStatus { connected: true, ..offline("AOC 2590G4 @ DP-3", "DP-3") };
    assert_eq!(live.shown_name(), "DP-3");
}

#[test]
fn confirm_matches_deck() {
    assert_eq!(super::APP_THEME_CONFIRM, wall_proto::APP_THEME_CONFIRM);
}
