use std::collections::HashMap;
use std::sync::LazyLock;

use iced::Size;
use iced::widget::image::Handle;

use crate::contracts::daemon::OutputStatus;
use crate::contracts::media::MediaKind;
use crate::frontend::settings::page as key;
use crate::frontend::settings::test_source::FakeSettingsSource;
use crate::frontend::settings::{Art, Pictures};

use super::{Live, Shot, capture_in, localized};

const ART: &str = "SKWD_BOARD_ART";
const TALL: [Size; 2] = [Size::new(768.0, 1366.0), Size::new(1080.0, 1920.0)];
const DENSE: [&str; 6] = [
    key::WALLPAPERS_DISPLAYS,
    key::SYSTEM_PERFORMANCE,
    key::DESKTOP_LOCK_SCREENS,
    key::DESKTOP_NIRI_OVERVIEW,
    key::WALLPAPERS_PLAYBACK,
    key::AUTOMATION_LOCATION_AND_WEATHER,
];
const FOLDED: [&str; 3] = [
    key::LIBRARY_FOLDERS_AND_PROFILES,
    key::COLOURS_APP_THEMES,
    key::AUTOMATION_LOCATION_AND_WEATHER,
];
const INDEXED: [&str; 2] = [crate::frontend::settings::place::HOME, key::WALLPAPERS_SOUND];
const PSEUDO: [&str; 6] = [
    crate::frontend::settings::place::HOME,
    key::WALLPAPERS_DISPLAYS,
    key::WALLPAPERS_PLAYBACK,
    key::SYSTEM_PERFORMANCE,
    key::SOURCES_WALLHAVEN_FILTERS,
    key::KEYBINDS_ALL_KEYS,
];
const SURF: &str = "/home/user/Pictures/Wallpapers/Surf at noon.jpg";
const DUSK: &str = "/home/user/Videos/Loops/Dolomites dusk.mp4";
const HDMI: &str = "HDMI-A-1";

fn board() -> Vec<OutputStatus> {
    let shown = |name: &str, [width, height]: [i32; 2], at: i32, kind: MediaKind, file: &str| {
        OutputStatus {
            name: name.to_string(),
            kind,
            path: file.to_string(),
            current: file.to_string(),
            width,
            height,
            logical_width: width,
            logical_height: height,
            position: Some((at, 0)),
            mute: true,
            ..Default::default()
        }
    };
    vec![
        shown("DP-1", [2560, 1440], 0, MediaKind::Static, SURF),
        shown("DP-3", [1920, 1080], 2560, MediaKind::Video, DUSK),
        OutputStatus {
            name: HDMI.to_string(),
            monitor: HDMI.to_string(),
            target: format!("@monitor:{HDMI}"),
            connected: false,
            width: 1920,
            height: 1080,
            ..Default::default()
        },
    ]
}

fn pictured(name: &str, folder: &str) -> Art {
    let [dir] = crate::infrastructure::tool_env::tool_env([ART]);
    Art { image: Some(format!("{dir}/{name}")), title: None, folder: Some(folder.to_string()) }
}

static BOARD: LazyLock<HashMap<String, Art>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("DP-1"), pictured("dp1.jpg", "Wallpapers folder")),
        (String::from("DP-3"), pictured("dp3.jpg", "Wallpapers folder")),
    ])
});

static PICTURES: LazyLock<Pictures> = LazyLock::new(|| {
    let paths = BOARD.values().filter_map(|art| art.image.clone());
    paths.map(|path| (path.clone(), Some(Handle::from_path(path)))).collect()
});

fn shot<'a>(place: &'static str, cfg: &'a FakeSettingsSource) -> Shot<'a> {
    Shot { place, cfg, open: None, pop: None, edit: None, weather: None }
}

#[test]
#[ignore = "manual offscreen render of the display picture and tall windows"]
fn render_boards() {
    let (out, _gpu) = localized();
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let cfg = FakeSettingsSource::default();
    let statuses = board();
    let live = Live {
        statuses: &statuses,
        previews: Some(&BOARD),
        pictures: Some(&PICTURES),
        ..Live::default()
    };
    let displays = shot(key::WALLPAPERS_DISPLAYS, &cfg);
    let path = format!("{out}/displays-board.png");
    capture_in(super::SCREEN, &displays, &live, Some(&path), &mut []);
    let picked = Live { display: Some(1), ..live };
    let path = format!("{out}/displays-board-dp3.png");
    capture_in(super::SCREEN, &displays, &picked, Some(&path), &mut []);
    let detecting = format!("{out}/displays-detecting.png");
    capture_in(super::SCREEN, &displays, &Live::default(), Some(&detecting), &mut []);
    for place in FOLDED {
        let empty = HashMap::new();
        let sections = super::source(&cfg, &empty).place(place).sections;
        for section in sections.iter().filter(|section| section.fold) {
            let open = Shot { open: Some(section.id), ..shot(place, &cfg) };
            let path = format!("{out}/{place}-{}.png", section.id.key);
            capture_in(super::SCREEN, &open, &Live::default(), Some(&path), &mut []);
        }
    }
    for size in TALL {
        let tall = format!("{}x{}", size.width, size.height);
        for place in INDEXED {
            let open = Live { drawer: true, ..live };
            capture_in(
                size,
                &shot(place, &cfg),
                &live,
                Some(&format!("{out}/{tall}-{place}.png")),
                &mut [],
            );
            let path = format!("{out}/{tall}-{place}-index.png");
            capture_in(size, &shot(place, &cfg), &open, Some(&path), &mut []);
        }
        for place in DENSE {
            let path = format!("{out}/{tall}-{place}.png");
            capture_in(size, &shot(place, &cfg), &live, Some(&path), &mut []);
        }
    }
}

#[test]
#[ignore = "manual offscreen render of the densest pages with 35 % longer text"]
fn render_pseudo() {
    let (out, _gpu) = localized();
    let _renderer = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let cfg = FakeSettingsSource::default();
    let statuses = board();
    let live = Live {
        statuses: &statuses,
        previews: Some(&BOARD),
        pictures: Some(&PICTURES),
        ..Live::default()
    };
    let heights: Vec<String> = crate::i18n::with_pseudo(|| {
        PSEUDO
            .iter()
            .map(|place| {
                let path = format!("{out}/pseudo-{place}.png");
                let fit =
                    capture_in(super::SCREEN, &shot(place, &cfg), &live, Some(&path), &mut []);
                format!("{place}: used {:.0} of {:.0}", fit.used, fit.view)
            })
            .collect()
    });
    std::fs::write(format!("{out}/pseudo-heights.txt"), heights.join("\n")).expect("heights");
}
