#![cfg(test)]

use iced::advanced::graphics::text::{Editor, Paragraph};
use iced::advanced::text::{self, Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Layout, image, layout, mouse, renderer};
use iced::{Background, Color, Element, Font, Pixels, Point, Rectangle, Size, Transformation};

use super::cloud::{CloudView, TagIntent, TypedField, ghost_text, typed_field, view};
use super::ghost::SeenRoom;
use super::header::{
    HELP_GAP, HELP_SIZE, PANEL_PAD_X, header_growth, help_block, search_bar, toolbar,
};
use crate::app::SearchMode;
use crate::domain::library::search::{QueryChip, TagEntry};
use crate::frontend::theme::Palette;
use crate::frontend::ui::UI_FONT;
use crate::i18n::{LANGUAGES, with_language};

fn entry(tag: &str, count: usize) -> TagEntry {
    TagEntry { tag: tag.into(), count, selected: false, excluded: false }
}

#[test]
fn ghost_prefix() {
    let entries = vec![entry("istanbul", 5), entry("island", 2)];
    assert_eq!(ghost_text("nature ist", &entries, "ist", false), "nature istanbul");
    assert_eq!(ghost_text("Ist", &entries, "Ist", false), "Istanbul");
}

#[test]
fn ghost_rightmost() {
    let entries = vec![entry("istanbul", 5)];
    assert_eq!(ghost_text("ist ist", &entries, "ist", false), "ist istanbul");
}

#[test]
fn ghost_empty() {
    let entries = vec![entry("istanbul", 5)];
    assert_eq!(ghost_text("nature ist", &entries, "", false), "");
    assert_eq!(ghost_text("xyz", &entries, "xyz", false), "");
    let exact = vec![entry("ist", 5)];
    assert_eq!(ghost_text("ist", &exact, "ist", false), "");
}

#[test]
fn ghost_unicode() {
    let entries = vec![entry("stone", 5)];
    let out = ghost_text("\u{1e9e}\u{1e9e}st", &entries, "st", false);
    assert_eq!(out, "\u{1e9e}\u{1e9e}stone");
    let turkish = ghost_text("\u{130}st", &entries, "st", false);
    assert_eq!(turkish, "\u{130}stone");
}

const PANEL_WIDTHS: [f32; 3] = [360.0, 540.0, 760.0];
const SCALES: [f32; 4] = [0.5, 1.0, 1.5, 2.0];
const REFLOW_WIDTHS: std::ops::Range<u16> = 300..900;

fn cloud(pal: &Palette, mode: SearchMode, width: f32, scale: f32) -> CloudView<'_> {
    CloudView {
        entries: std::rc::Rc::default(),
        db_empty: false,
        selected: &[],
        query_chips: vec![QueryChip { label: "width:>1".into(), invalid: false }; 99],
        match_any: false,
        search_mode: mode,
        semantic_model: String::new(),
        semantic_enabled: true,
        search_text: "sea",
        partial: "",
        excluding: false,
        semantic_pending: false,
        semantic_error: Some("gone"),
        semantic_ms: 0.0,
        filtered_count: 99_999,
        sort_az: false,
        matching_tags_open: false,
        entrance: 1.0,
        scroll: 0.0,
        scroll_target: 0.0,
        width,
        height: 0.0,
        scale,
        pal,
        ghost_room: std::rc::Rc::default(),
    }
}

#[test]
fn header_rows_fit() {
    let pal = Palette::default();
    for language in LANGUAGES {
        with_language(language.tag, || {
            for mode in [SearchMode::Tags, SearchMode::Describe] {
                for (width, scale) in
                    PANEL_WIDTHS.iter().flat_map(|width| SCALES.map(|scale| (*width, scale)))
                {
                    let view = cloud(&pal, mode, width * scale, scale);
                    let inner = view.width - PANEL_PAD_X * 2.0 * scale;
                    for used in toolbar(&view).row_widths(inner, scale) {
                        assert!(used <= inner, "{} {width} {scale} {used}", language.tag);
                    }
                }
            }
        });
    }
}

#[test]
fn wrapped_header_grows() {
    let pal = Palette::default();
    with_language("fr-FR", || {
        assert!(header_growth(&cloud(&pal, SearchMode::Tags, 540.0, 1.0)) > 0.0);
        assert_eq!(header_growth(&cloud(&pal, SearchMode::Tags, 2200.0, 1.0)), 0.0);
    });
}

type FieldState = iced::widget::text_input::State<Paragraph>;

fn field_path(tree: &Tree) -> Option<Vec<usize>> {
    if tree.tag == tree::Tag::of::<FieldState>() {
        return Some(Vec::new());
    }
    tree.children.iter().enumerate().find_map(|(index, child)| {
        let mut path = field_path(child)?;
        path.insert(0, index);
        Some(path)
    })
}

#[test]
fn reflow_keeps_field() {
    let pal = Palette::default();
    let view_at = |width: f32, chips: usize| CloudView {
        query_chips: vec![QueryChip { label: "width:>1".into(), invalid: false }; chips],
        semantic_error: None,
        ..cloud(&pal, SearchMode::Tags, width, 1.0)
    };
    let rows =
        |view: CloudView<'_>| toolbar(&view).row_widths(view.width - PANEL_PAD_X * 2.0, 1.0).len();
    let width = REFLOW_WIDTHS
        .map(f32::from)
        .find(|&width| rows(view_at(width, 0)) < rows(view_at(width, 1)))
        .expect("reflow width");
    let path = |chips| field_path(&Tree::new(view(view_at(width, chips)).as_widget()));

    assert!(path(0).is_some());
    assert_eq!(path(0), path(1));
}

#[test]
fn search_rows_fit() {
    let pal = Palette::default();
    for language in LANGUAGES {
        with_language(language.tag, || {
            for mode in [SearchMode::Tags, SearchMode::Describe] {
                for (width, scale) in
                    PANEL_WIDTHS.iter().flat_map(|width| SCALES.map(|scale| (*width, scale)))
                {
                    let mut view = cloud(&pal, mode, width * scale, scale);
                    view.semantic_model = crate::i18n::tr("tags-search-model-default").into();
                    let inner = view.width - PANEL_PAD_X * 2.0 * scale;
                    for (used, room) in search_bar(&view).row_widths(inner, scale) {
                        assert!(used <= room, "{} {width} {scale} {used}", language.tag);
                    }
                }
            }
        });
    }
}

fn help_paragraph(block: &str, room: f32, scale: f32) -> Paragraph {
    Paragraph::with_text(Text {
        content: block,
        bounds: iced::Size::new(room, f32::INFINITY),
        size: (HELP_SIZE * scale).into(),
        line_height: LineHeight::default(),
        font: Font::MONOSPACE,
        align_x: Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: Shaping::default(),
        wrapping: Wrapping::default(),
    })
}

fn each_help(check: impl Fn(&str, &str, f32, &Paragraph)) {
    for language in LANGUAGES {
        with_language(language.tag, || {
            for filtered in [false, true] {
                for (width, scale) in
                    PANEL_WIDTHS.iter().flat_map(|width| SCALES.map(|scale| (*width, scale)))
                {
                    let inner = width * scale - PANEL_PAD_X * 2.0 * scale;
                    let room = inner - HELP_GAP * scale;
                    let block = help_block(filtered, inner, scale);
                    let paragraph = help_paragraph(&block, room, scale);
                    let case = format!("{} {width} {scale}", language.tag);
                    check(&case, &block, room, &paragraph);
                }
            }
        });
    }
}

#[test]
fn help_lines_fit() {
    each_help(|case, _, room, paragraph| {
        let used = paragraph.min_bounds().width;
        assert!(used <= room, "{case} {used}");
    });
}

#[test]
fn help_lines_counted() {
    each_help(|case, block, _, paragraph| {
        let lines = paragraph.buffer().layout_runs().count();
        assert_eq!(lines, block.lines().count(), "{case}");
    });
}

#[test]
fn rtl_help_reads() {
    let token = "f:\"name\"";
    for language in LANGUAGES.iter().filter(|language| language.rtl) {
        with_language(language.tag, || {
            let block = help_block(false, 2000.0, 1.0);
            let at = block.find(token).expect(language.tag);
            let paragraph = help_paragraph(&block, 2000.0, 1.0);
            let run = paragraph.buffer().layout_runs().next().expect("help line");
            let mut glyphs: Vec<(usize, f32)> = run
                .glyphs
                .iter()
                .filter(|glyph| (at..at + token.len()).contains(&glyph.start))
                .map(|glyph| (glyph.start, glyph.x))
                .collect();
            glyphs.sort_by_key(|&(start, _)| start);
            assert!(glyphs.is_sorted_by(|lhs, rhs| lhs.1 < rhs.1), "{} {glyphs:?}", language.tag);
        });
    }
}

#[test]
fn wrapped_search_grows() {
    let pal = Palette::default();
    with_language("es-ES", || {
        let growth = |width, semantic_enabled| {
            let mut view = cloud(&pal, SearchMode::Tags, width, 1.0);
            view.semantic_enabled = semantic_enabled;
            header_growth(&view)
        };
        assert!(growth(360.0, true) > growth(360.0, false));
        assert_eq!(growth(760.0, true), growth(760.0, false));
    });
}

#[derive(Default)]
struct Recorder {
    drawn: Vec<(Font, Pixels, Point)>,
}

impl iced::advanced::Renderer for Recorder {
    fn start_layer(&mut self, _: Rectangle) {}
    fn end_layer(&mut self) {}
    fn start_transformation(&mut self, _: Transformation) {}
    fn end_transformation(&mut self) {}
    fn reset(&mut self, _: Rectangle) {}
    fn fill_quad(&mut self, _: renderer::Quad, _: impl Into<Background>) {}
    fn allocate_image(
        &mut self,
        _: &image::Handle,
        _: impl FnOnce(Result<image::Allocation, image::Error>) + Send + 'static,
    ) {
    }
}

impl text::Renderer for Recorder {
    type Font = Font;
    type Paragraph = Paragraph;
    type Editor = Editor;

    const ICON_FONT: Font = Font::DEFAULT;
    const CHECKMARK_ICON: char = ' ';
    const ARROW_DOWN_ICON: char = ' ';
    const SCROLL_UP_ICON: char = ' ';
    const SCROLL_DOWN_ICON: char = ' ';
    const SCROLL_LEFT_ICON: char = ' ';
    const SCROLL_RIGHT_ICON: char = ' ';
    const ICED_LOGO: char = ' ';

    fn default_font(&self) -> Font {
        UI_FONT
    }

    fn default_size(&self) -> Pixels {
        Pixels::ZERO
    }

    fn fill_paragraph(&mut self, paragraph: &Paragraph, at: Point, _: Color, _: Rectangle) {
        self.drawn.push((paragraph.font(), paragraph.size(), at));
    }

    fn fill_editor(&mut self, _: &Editor, _: Point, _: Color, _: Rectangle) {}

    fn fill_text(&mut self, _: Text, _: Point, _: Color, _: Rectangle) {}
}

fn drawn(value: &str, ghost: &str, scale: f32, seen: SeenRoom) -> Vec<(Font, Pixels, Point)> {
    let pal = Palette::default();
    let room = Size::new(600.0, 200.0);
    let mut field: Element<'_, TagIntent, iced::Theme, Recorder> = typed_field(TypedField {
        value,
        ghost: ghost.into(),
        mode: SearchMode::Tags,
        scale,
        pal: &pal,
        seen,
    });
    let mut tree = Tree::new(field.as_widget());
    let mut painted = Recorder::default();
    let limits = layout::Limits::new(Size::ZERO, room);
    let node = field.as_widget_mut().layout(&mut tree, &painted, &limits);
    field.as_widget().draw(
        &tree,
        &mut painted,
        &iced::Theme::Dark,
        &renderer::Style { text_color: Color::WHITE },
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &Rectangle::with_size(room),
    );
    painted.drawn
}

#[test]
fn ghost_lines_up() {
    for scale in SCALES {
        let painted = drawn("nature ist", "nature istanbul", scale, SeenRoom::default());
        let [ghost, typed] = painted[..] else {
            panic!("{painted:?}");
        };
        assert_eq!(ghost, typed, "scale {scale}");
    }
}

#[test]
fn long_ghost_hides() {
    let typed = "wallpaper ".repeat(12) + "ist";
    let ghost = typed.clone() + "anbul";
    let seen = SeenRoom::default();
    assert_eq!(drawn(&typed, &ghost, 1.0, seen.clone()).len(), 1);
    assert!(!seen.get().expect("room").fits(&ghost));
}
