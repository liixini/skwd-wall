use serde_json::Value;

use crate::domain::library::catalog::Catalog;
use crate::infrastructure::library::LibraryPaths;

use super::common::{DecodeResult, envelope, required_typed};
use wall_proto::random_deal::DealtKeys;

const DEALT_FIELD: &str = "keys";
const DEALT_SHAPE: &str = "key array";
const ON_SCREEN_FIELD: &str = "on_screen";

pub fn decode_random_dealt(value: &Value) -> DecodeResult<DealtKeys> {
    let family = wall_proto::rpc::WALL_RANDOM_DEALT;
    let object = envelope(family, value)?;
    let keys = required_typed(family, object, DEALT_FIELD, DEALT_SHAPE)?;
    let on_screen = object.get(ON_SCREEN_FIELD).and_then(Value::as_str).map(str::to_string);
    Ok(DealtKeys { keys, on_screen })
}

pub fn decode_library_list(value: &Value, paths: LibraryPaths<'_>) -> DecodeResult<Catalog> {
    let object = envelope("wall.list", value)?;
    let rows = required_typed::<Vec<wall_proto::WallpaperItem>>(
        "wall.list",
        object,
        "wallpapers",
        "wallpaper array",
    )?;
    Ok(crate::infrastructure::library::decode_rows(&rows, paths))
}
