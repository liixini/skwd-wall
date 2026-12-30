use super::*;

fn query<'a>(setting: &'a str, env: Option<&'a str>, scene: &'a str) -> AssetsQuery<'a> {
    AssetsQuery { home: "", setting, env, scene }
}

fn assets() -> tempfile::TempDir {
    let assets = tempfile::tempdir().unwrap();
    std::fs::create_dir(assets.path().join("shaders")).unwrap();
    assets
}

#[test]
fn configured_found() {
    let assets = assets();
    let setting = assets.path().to_str().unwrap();
    assert!(!we_assets_missing(&query(setting, None, "")));
}

#[test]
fn env_order() {
    let assets = assets();
    let found = assets.path().to_str().unwrap();
    for (setting, env, missing) in
        [("", Some(found), false), ("/nonexistent", Some(found), true), ("", None, true)]
    {
        assert_eq!(we_assets_missing(&query(setting, env, "")), missing, "{setting} {env:?}");
    }
}

#[test]
fn scene_library_found() {
    let library = tempfile::tempdir().unwrap();
    let scene = library.path().join("steamapps/workshop/content/431960/1");
    std::fs::create_dir_all(&scene).unwrap();
    let shaders = library.path().join("steamapps/common/wallpaper_engine/assets/shaders");
    std::fs::create_dir_all(shaders).unwrap();
    assert!(!we_assets_missing(&query("", None, scene.to_str().unwrap())));
}
