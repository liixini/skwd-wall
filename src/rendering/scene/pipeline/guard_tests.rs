use std::path::Path;

const SOURCES: &str = "src/rendering/scene/pipeline";
const HOOKS: [&str; 2] = ["on_uncaptured_error", "push_error_scope"];
const OWN_DEVICE: &str = "own_gpu(";
const TEST: &str = "#[test]";

#[test]
fn hooks_stay_private() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join(SOURCES);
    let guard = Path::new(file!()).file_name();
    for entry in std::fs::read_dir(sources).expect("sources") {
        let path = entry.expect("entry").path();
        if !path.to_string_lossy().ends_with("tests.rs") || path.file_name() == guard {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("source");
        for test in source.split(TEST) {
            let hooked = HOOKS.iter().any(|hook| test.contains(hook));
            assert!(!hooked || test.contains(OWN_DEVICE), "shared device: {}", path.display());
        }
    }
}
