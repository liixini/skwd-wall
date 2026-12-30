use super::*;

const REPORT_HELPER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/infrastructure/semantic_pack/fixtures/helper-report.sh"
);
const FAILURE_HELPER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/infrastructure/semantic_pack/fixtures/helper-failure.sh"
);

fn import(helper: &str) -> Result<ImportedSemanticPack, String> {
    let directory = tempfile::tempdir().unwrap();
    import_source(
        Path::new(helper),
        Path::new("/runtime.so"),
        Path::new("/source.skwdmodel"),
        directory.path(),
    )
}

#[test]
fn helper_report_decodes() {
    let report = import(REPORT_HELPER).unwrap();
    assert_eq!(report.id, "model/id");
    assert_eq!(report.dimensions, 768);
    assert_eq!(report.bytes, 42);
}

#[test]
fn helper_failure_surfaces() {
    assert_eq!(import(FAILURE_HELPER).unwrap_err(), "bad pack");
}

#[test]
fn deletion_refuses_external_paths_and_symlinked_pack_directories() {
    let directory = tempfile::tempdir().unwrap();
    let models = directory.path().join("models");
    let external = directory.path().join("external");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::create_dir_all(&external).unwrap();
    let manifest = external.join("semantic-pack.json");
    std::fs::write(&manifest, "{}").unwrap();
    let bin = Path::new("/missing-helper");
    assert!(
        remove_pack(bin, &models, &manifest, "model").unwrap_err().contains("only models imported")
    );
    std::os::unix::fs::symlink(&external, models.join("linked")).unwrap();
    assert!(
        remove_pack(bin, &models, &models.join("linked/semantic-pack.json"), "model")
            .unwrap_err()
            .contains("only models imported")
    );
    assert!(manifest.is_file());
}
