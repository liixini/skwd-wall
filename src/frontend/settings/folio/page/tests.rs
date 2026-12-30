use super::{OPEN_GLYPH, SHUT_GLYPH, STUDIO_GLYPH, glyph_room};
use crate::frontend::settings::folio::appearance::INDEX;
use crate::frontend::ui::{UI_FONT, cached_line_width};

#[test]
fn glyph_room_fits() {
    let size = INDEX.glyph_width * 4.0;
    for glyphs in [[STUDIO_GLYPH, STUDIO_GLYPH], [OPEN_GLYPH, SHUT_GLYPH]] {
        let room = glyph_room(&glyphs, size, 1.0);
        let widest = glyphs.map(|glyph| cached_line_width(glyph, size, UI_FONT));
        assert!(widest.iter().all(|width| room >= *width), "{room} {widest:?}");
    }
}

#[test]
fn glyph_room_floor() {
    assert_eq!(glyph_room(&[SHUT_GLYPH], 1.0, 2.0), INDEX.glyph_width * 2.0);
}
