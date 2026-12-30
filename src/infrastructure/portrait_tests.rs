use super::*;

const RED: [u8; 3] = [200, 20, 10];
const BLUE: [u8; 3] = [5, 40, 220];

fn texels(bgra: bool) -> Vec<u8> {
    let row = |pixels: [[u8; 3]; 2]| {
        let mut row: Vec<u8> = pixels
            .iter()
            .flat_map(|&[r, g, b]| if bgra { [b, g, r, 255] } else { [r, g, b, 255] })
            .collect();
        row.resize(16, 77);
        row
    };
    [row([RED, BLUE]), row([BLUE, RED])].concat()
}

fn save(dir: &Path, bgra: bool) -> Portrait {
    let texels = texels(bgra);
    Portrait::save(dir, &Frame { size: [2, 2], stride: 16, bgra, texels: &texels }).expect("saved")
}

#[test]
fn colours_survive() {
    for bgra in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let portrait = save(dir.path(), bgra);
        let read = image::open(portrait.path()).expect("picture").to_rgb8();
        assert_eq!(read.dimensions(), (2, 2));
        assert_eq!(read.into_raw(), [RED, BLUE, BLUE, RED].concat(), "bgra {bgra}");
    }
}

#[test]
fn file_leaves_with_owner() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let portrait = save(dir.path(), false);
    let mode = std::fs::metadata(portrait.path()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    drop(portrait);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn failed_save_cleans_up() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let texels = texels(false);
    let frame = Frame { size: [2, 2], stride: 16, bgra: false, texels: &texels };
    assert!(Portrait::save(&missing, &frame).is_err());
}

#[test]
fn dead_files_swept() {
    let dir = tempfile::tempdir().unwrap();
    let dead = dir.path().join(format!("skwd-wall-portrait-{}-1.tiff", i32::MAX));
    let foreign = dir.path().join(format!("skwd-other-{}-1.tiff", i32::MAX));
    std::fs::write(&dead, "").unwrap();
    std::fs::write(&foreign, "").unwrap();
    let live = save(dir.path(), false);
    let next = save(dir.path(), false);
    assert!(!dead.exists());
    assert!(foreign.exists());
    assert!(live.path().exists());
    assert_ne!(live.path(), next.path());
}
