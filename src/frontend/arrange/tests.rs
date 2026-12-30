use paper_control::Palette;

use super::model::{Anchor, ArrangeMsg, Board, Button, Effect, Grid, Pointer, Step, Target};
use super::state::{Arrange, Hit};
use super::studio::{Object, STAGE, Studio, Zoom, matching, stage};
use crate::app::{
    ENTRY_HEIGHT, ENTRY_PAD, SWATCH_CELL, SWATCH_STACK_GAP, rest_bottom, swatch_height,
};
use crate::domain::strand::{Command, Rect};
use crate::frontend::settings::{Control, Row, StudioCard, StudioFace, StudioSetting};
use crate::frontend::strand::raster::ink;
use crate::frontend::strand::tokens::TIMING;

const OUTPUT: [f32; 2] = [1600.0, 900.0];
const TICK: f32 = 1.0 / 60.0;
const SETTLE: usize = 180;
const PICKER: Rect = Rect::new(160.0, 180.0, 1280.0, 540.0);
const BAR: Rect = Rect::new(500.0, 60.0, 600.0, 40.0);
const SEARCH: Rect = Rect::new(1300.0, 60.0, 200.0, 40.0);
const ENTRY_WIDTH: f32 = 115.0;
const STRIP_CELLS: f32 = 6.0;
const LOWEST: [f32; 2] = [1366.0, 768.0];
const HALF: f32 = 0.5;
const ENTRY: Rect = floats(OUTPUT)[0];
const STRIP: Rect = floats(OUTPUT)[1];

const fn floats(output: [f32; 2]) -> [Rect; 2] {
    let entry =
        Rect::new(ENTRY_PAD, rest_bottom(output[1]) - ENTRY_HEIGHT, ENTRY_WIDTH, ENTRY_HEIGHT);
    let strip = Rect::new(
        ENTRY_PAD,
        entry.y - SWATCH_STACK_GAP - swatch_height(1.0),
        STRIP_CELLS * SWATCH_CELL,
        swatch_height(1.0),
    );
    [entry, strip]
}

fn tones() -> paper_widgets::Tones {
    ink(&Palette { text: [230, 230, 230], accent: [170, 190, 255], shade: [20, 22, 30] }, 0.05)
}

fn board() -> Board {
    Board {
        rects: [PICKER, BAR, SEARCH, ENTRY, STRIP],
        attached: [false; Target::ALL.len()],
        present: [true; Target::ALL.len()],
        buttons: vec![
            Button { id: "type:static".to_owned(), rect: Rect::new(510.0, 64.0, 60.0, 32.0) },
            Button { id: "random".to_owned(), rect: Rect::new(580.0, 64.0, 60.0, 32.0) },
        ],
        grid: None,
        movable: true,
        resizable: true,
        steps: 0,
        conflict: false,
    }
}

fn settle(arrange: &mut Arrange) {
    for _ in 0..SETTLE {
        arrange.tick(TICK);
    }
}

fn editor() -> Arrange {
    let mut arrange = Arrange::new(OUTPUT, board(), tones());
    settle(&mut arrange);
    arrange
}

fn click(arrange: &mut Arrange, at: [f32; 2]) -> Vec<Effect> {
    let mut effects = arrange.update(Pointer::Press(at));
    effects.extend(arrange.update(Pointer::Release(at)));
    effects
}

pub(crate) fn held(arrange: &Arrange, from: [f32; 2], to: [f32; 2]) -> [[f32; 2]; 2] {
    let Some(target) = arrange.object_at(from).filter(|_| !arrange.grips(from)) else {
        return [from, to];
    };
    let edge = [arrange.rect(target).x + 1.0, from[1]];
    [edge, [to[0] + edge[0] - from[0], to[1]]]
}

fn drag(arrange: &mut Arrange, from: [f32; 2], to: [f32; 2]) -> Vec<Effect> {
    let [from, to] = held(arrange, from, to);
    sweep(arrange, from, to)
}

fn sweep(arrange: &mut Arrange, from: [f32; 2], to: [f32; 2]) -> Vec<Effect> {
    let mut effects = arrange.update(Pointer::Press(from));
    let steps = 8;
    for step in 1..=steps {
        let share = step as f32 / steps as f32;
        let at = [from[0] + (to[0] - from[0]) * share, from[1] + (to[1] - from[1]) * share];
        effects.extend(arrange.update(Pointer::Move(at)));
        arrange.tick(TICK);
    }
    effects.extend(arrange.update(Pointer::Release(to)));
    effects
}

#[test]
fn opens_on_picker() {
    let arrange = editor();
    assert!(arrange.hits_ready());
    assert_eq!(arrange.selection.id, Some(Target::Picker));
    assert_eq!(arrange.studio.object, Object::Picker);
}

#[test]
fn click_picks_object() {
    let mut arrange = editor();
    assert!(click(&mut arrange, SEARCH.centre()).is_empty());
    assert_eq!(arrange.selection.id, Some(Target::Search));
    assert_eq!(arrange.studio.object, Object::Search);
}

#[test]
fn desktop_click_picks_transitions() {
    let mut arrange = editor();
    click(&mut arrange, [40.0, 860.0]);
    assert!(arrange.selection.id.is_none());
    assert_eq!(arrange.studio.object, Object::Transitions);
}

#[test]
fn button_off_bar_hides() {
    let mut arrange = editor();
    click(&mut arrange, BAR.centre());
    settle(&mut arrange);
    let button = arrange.board.buttons[1].rect.centre();
    assert_eq!(arrange.hit(button), Some(Hit::Button(1)));
    let effects = drag(&mut arrange, button, [button[0], button[1] + 300.0]);
    assert!(matches!(effects.first(), Some(Effect::Reorder { id, .. }) if id == "random"));
    assert_eq!(effects.last(), Some(&Effect::Hide("random".to_owned())));
}

#[test]
fn button_along_bar_drops() {
    let mut arrange = editor();
    click(&mut arrange, BAR.centre());
    settle(&mut arrange);
    let button = arrange.board.buttons[1].rect.centre();
    let effects = drag(&mut arrange, button, [button[0] + 200.0, button[1]]);
    assert_eq!(effects.last(), Some(&Effect::Drop));
}

#[test]
fn zoomed_gem_reach() {
    let mut arrange = editor();
    arrange.set_stage(HALF, [0.0; 2]);
    let frame = arrange.framed().expect("frame");
    let reach = crate::frontend::strand::tokens::FRAME.gem_hit;
    let near = [frame.right() + reach * 1.5, frame.bottom()];
    assert_eq!(arrange.hit(near), Some(Hit::Gem(2)));
    arrange.set_stage(1.0, [0.0; 2]);
    assert_ne!(arrange.hit(near), Some(Hit::Gem(2)));
}

#[test]
fn zoomed_drag_follows_pointer() {
    let mut arrange = editor();
    arrange.set_stage(HALF, [0.0; 2]);
    settle(&mut arrange);
    let frame = arrange.framed().expect("frame");
    let gem = [frame.right(), frame.bottom()];
    let to = [gem[0] - 200.0, gem[1] - 100.0];
    let effects = drag(&mut arrange, gem, to);
    let rect = effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            Effect::Place(Target::Picker, rect) => Some(*rect),
            _ => None,
        })
        .expect("resized");
    assert_eq!([rect.x, rect.y], [PICKER.x, PICKER.y]);
    settle(&mut arrange);
    let after = arrange.framed().expect("frame");
    assert!((after.right() - to[0]).abs() < 1.0, "{after:?} {to:?}");
    assert!((after.bottom() - to[1]).abs() < 1.0, "{after:?} {to:?}");
}

#[test]
fn fit_fills_free_area() {
    let fitted = stage(LOWEST, &Studio::default(), 1.0);
    let free = LOWEST[0] - STAGE.column - 2.0 * STAGE.margin[0];
    assert!((fitted.zoom * LOWEST[0] - free).abs() < 0.01);
    assert_eq!(fitted.at[0], STAGE.margin[0]);
    assert!((2.0 * fitted.at[1] + fitted.zoom * LOWEST[1] - LOWEST[1]).abs() < 0.01, "centred");
    assert_eq!(fitted.content, [LOWEST[0] - STAGE.column, LOWEST[1]]);
}

#[test]
fn hidden_panel_grows_stage() {
    let open = stage(LOWEST, &Studio::default(), 1.0);
    let closed = stage(LOWEST, &Studio { panel: false, ..Studio::default() }, 1.0);
    assert!(closed.zoom > open.zoom);
    assert_eq!(closed.area[0], LOWEST[0] - STAGE.rail);
}

#[test]
fn full_zoom_scrolls() {
    let full = stage(LOWEST, &Studio { zoom: Zoom::Full, ..Studio::default() }, 1.0);
    assert_eq!(full.zoom, 1.0);
    assert!(full.content[0] > full.area[0] && full.content[1] > full.area[1]);
}

fn setting(label: &str, path: &str, reason: Option<&str>) -> StudioSetting {
    let control = Control::Number { key: path.to_owned(), path: path.to_owned(), unit: "px" };
    StudioSetting {
        row: Row::of(label.to_owned(), String::new(), control),
        reason: reason.map(str::to_owned),
        fold: None,
        head: None,
        hint: None,
        place: None,
        was: None,
        shape: crate::frontend::settings::StudioShape::Ruled,
    }
}

fn sample() -> Vec<StudioCard> {
    vec![
        StudioCard {
            key: "studio-card-size",
            title: "Size and layout".to_owned(),
            hint: String::new(),
            face: StudioFace::Rows,
            settings: vec![
                setting("Slant", "selector.skewOffset", None),
                setting("Space between", "selector.sliceSpacing", None),
            ],
        },
        StudioCard {
            key: "studio-card-corners",
            title: "Corners".to_owned(),
            hint: String::new(),
            face: StudioFace::Rows,
            settings: vec![setting(
                "Corner size",
                "selector.cornerAll",
                Some("pick Round corners"),
            )],
        },
    ]
}

fn labels(cards: &[StudioCard]) -> Vec<&str> {
    cards.iter().flat_map(|card| &card.settings).map(|each| each.row.title.as_str()).collect()
}

#[test]
fn search_keeps_card() {
    let found = matching(&sample(), "Slant");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Size and layout");
    assert_eq!(labels(&found), ["Slant"]);
}

#[test]
fn search_title_keeps_rows() {
    assert_eq!(labels(&matching(&sample(), "corners")), ["Corner size"]);
    assert_eq!(matching(&sample(), " ").len(), 2);
    assert!(matching(&sample(), "zebra").is_empty());
}

#[test]
fn search_reads_keys() {
    assert_eq!(labels(&matching(&sample(), "sliceSpacing")), ["Space between"]);
}

#[test]
fn search_everyday_words() {
    crate::i18n::with_language("en-US", || {
        assert_eq!(labels(&matching(&sample(), "gap")), ["Space between"]);
        assert_eq!(labels(&matching(&sample(), "round")), ["Corner size"]);
        assert_eq!(labels(&matching(&sample(), "bigger")).len(), 3);
    });
}

#[test]
fn search_finds_inactive() {
    let found = matching(&sample(), "corner size");
    assert_eq!(found[0].settings[0].reason.as_deref(), Some("pick Round corners"));
}

#[test]
fn drag_snaps_to_centre() {
    let mut arrange = editor();
    let from = PICKER.centre();
    let effects = drag(&mut arrange, from, [from[0] + 7.0, from[1] + 120.0]);
    let placed = effects.iter().rev().find_map(|effect| match effect {
        Effect::Place(Target::Picker, rect) => Some(*rect),
        _ => None,
    });
    assert_eq!(placed.map(|rect| rect.centre()[0]), Some(800.0));
    let committed = effects.last();
    assert!(matches!(
        committed,
        Some(Effect::Commit(Target::Picker, Anchor::Screen([1, _]), Step::Move))
    ));
}

#[test]
fn bar_snapped_to_picker_attaches() {
    let mut arrange = editor();
    let from = [BAR.x + 2.0, BAR.centre()[1]];
    let to = [from[0] + 3.0, PICKER.y - BAR.h / 2.0 - 4.0];
    let effects = drag(&mut arrange, from, to);
    assert!(matches!(
        effects.last(),
        Some(Effect::Commit(Target::Bar, Anchor::Picker(_), Step::Move))
    ));
}

#[test]
fn gem_resize_holds_anchor() {
    let mut arrange = editor();
    click(&mut arrange, PICKER.centre());
    settle(&mut arrange);
    let frame = arrange.selection.frame_rect().expect("frame");
    let gem = [frame.right(), frame.bottom()];
    assert_eq!(arrange.hit(gem), Some(Hit::Gem(2)));
    let effects = drag(&mut arrange, gem, [gem[0] - 237.0, gem[1] - 141.0]);
    let placed = effects.iter().rev().find_map(|effect| match effect {
        Effect::Place(Target::Picker, rect) => Some(*rect),
        _ => None,
    });
    let rect = placed.expect("resized");
    assert_eq!([rect.x, rect.y], [PICKER.x, PICKER.y]);
    assert!(rect.w < PICKER.w && rect.h < PICKER.h);
    assert!(matches!(effects.last(), Some(Effect::Commit(Target::Picker, _, Step::Size))));
}

#[test]
fn fixed_picker_keeps_size() {
    let mut start = board();
    start.resizable = false;
    let mut arrange = Arrange::new(OUTPUT, start, tones());
    settle(&mut arrange);
    click(&mut arrange, PICKER.centre());
    settle(&mut arrange);
    let frame = arrange.selection.frame_rect().expect("frame");
    assert_ne!(arrange.hit([frame.right(), frame.bottom()]), Some(Hit::Gem(2)));
    assert!(arrange.command(Command::Detent(true)).is_empty());
    assert!(arrange.shake.is_some());
}

#[test]
fn grid_resize_counts_cells() {
    let mut start = board();
    start.grid = Some(Grid { cell: [180.0, 120.0], gap: [20.0, 20.0], cells: [6, 4] });
    let mut arrange = Arrange::new(OUTPUT, start, tones());
    settle(&mut arrange);
    click(&mut arrange, PICKER.centre());
    settle(&mut arrange);
    let frame = arrange.selection.frame_rect().expect("frame");
    let gem = [frame.right(), frame.bottom()];
    let effects = drag(&mut arrange, gem, [PICKER.x + 595.0, PICKER.y + 265.0]);
    let grid = effects.iter().rev().find_map(|effect| match effect {
        Effect::Grid(rect, cells) => Some((*rect, *cells)),
        _ => None,
    });
    let (rect, cells) = grid.expect("grid resize");
    assert_eq!(cells, [3, 2]);
    assert_eq!([rect.w, rect.h], [580.0, 260.0]);
    assert!(matches!(effects.last(), Some(Effect::Commit(Target::Picker, _, Step::Grid))));
}

#[test]
fn escape_deselects_then_cancels() {
    let mut arrange = editor();
    click(&mut arrange, SEARCH.centre());
    assert!(arrange.command(Command::Deselect).is_empty());
    assert!(arrange.selection.id.is_none());
    assert_eq!(arrange.command(Command::Cancel), vec![Effect::Message(ArrangeMsg::Cancel)]);
    assert!(arrange.reverting);
    for _ in 0..((TIMING.revert_hold + 1.0) / TICK) as usize {
        arrange.tick(TICK);
    }
    assert!(arrange.finished());
}

#[test]
fn undo_selects_restored_object() {
    let mut arrange = editor();
    assert_eq!(arrange.command(Command::Undo), vec![Effect::Message(ArrangeMsg::Undo)]);
    let mut restored = board();
    restored.rects[1] = Rect::new(400.0, 60.0, 600.0, 40.0);
    arrange.sync(restored, tones());
    assert_eq!(arrange.selection.id, Some(Target::Bar));
    settle(&mut arrange);
    assert_eq!(arrange.rect(Target::Bar).x, 400.0);
}

#[test]
fn nudges_coalesce() {
    let mut arrange = editor();
    click(&mut arrange, SEARCH.centre());
    let first = arrange.command(Command::Nudge([1.0, 0.0]));
    assert!(matches!(first.as_slice(), [Effect::Nudge(Target::Search, _, _, false)]));
    let mut moved = board();
    moved.steps = 1;
    moved.rects[2].x += 1.0;
    arrange.sync(moved, tones());
    let second = arrange.command(Command::Nudge([1.0, 0.0]));
    assert!(
        matches!(second.as_slice(), [Effect::Nudge(Target::Search, rect, _, true)] if rect.x == SEARCH.x + 2.0)
    );
}

#[test]
fn idle_after_settle() {
    let mut arrange = editor();
    click(&mut arrange, PICKER.centre());
    settle(&mut arrange);
    assert!(!arrange.animating());
    assert!(arrange.shown(Target::Picker).is_none());
}

fn hidden_board() -> Board {
    let mut hidden = board();
    hidden.present[Target::Arrange.index()] = false;
    hidden
}

fn tab(arrange: &mut Arrange) -> Option<Target> {
    arrange.command(Command::Tab(true));
    arrange.selection.id
}

#[test]
fn floating_plate_drags() {
    let mut arrange = editor();
    let from = [ENTRY.x + 4.0, ENTRY.centre()[1]];
    assert_eq!(arrange.hit(from), Some(Hit::Object(Target::Arrange)));
    let effects = drag(&mut arrange, from, [700.0, 300.0]);
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Place(Target::Arrange, _))));
    assert!(matches!(
        effects.last(),
        Some(Effect::Commit(Target::Arrange, Anchor::Screen(_), Step::Move))
    ));
}

#[test]
fn swatch_drags() {
    let mut arrange = editor();
    let from = [STRIP.right() - 4.0, STRIP.centre()[1]];
    assert_eq!(arrange.hit(from), Some(Hit::Object(Target::Swatch)));
    let effects = drag(&mut arrange, from, [from[0] + 200.0, from[1] + 10.0]);
    assert!(matches!(effects.last(), Some(Effect::Commit(Target::Swatch, _, Step::Move))));
}

#[test]
fn hidden_plate_absent() {
    let mut arrange = Arrange::new(OUTPUT, hidden_board(), tones());
    settle(&mut arrange);
    assert_ne!(arrange.hit(ENTRY.centre()), Some(Hit::Object(Target::Arrange)));
    let expected = [Target::Bar, Target::Search, Target::Swatch, Target::Picker, Target::Bar];
    let order: Vec<_> = expected.iter().map(|_| tab(&mut arrange)).collect();
    assert_eq!(order, expected.map(Some));
}

#[test]
fn hidden_selection_drops() {
    let mut arrange = editor();
    click(&mut arrange, [ENTRY.x + 4.0, ENTRY.centre()[1]]);
    arrange.sync(hidden_board(), tones());
    assert!(arrange.selection.id.is_none());
}

#[test]
fn column_fits_locales() {
    use super::view::{CANCEL, COLUMN, FINDS, FIT, FULL, HIDE, PLAYS, TITLE, ZOOM, object_label};
    use crate::frontend::strand::labels::DONE;
    use crate::frontend::ui::studio_kit::{KIT, TYPE};
    use crate::frontend::ui::{UI_FONT, cached_line_width};
    let wide = |text: &str, size: f32| cached_line_width(text, size, UI_FONT);
    let inner = STAGE.column - 2.0 * COLUMN.side;
    let mut faults = Vec::new();
    for language in crate::i18n::LANGUAGES {
        crate::i18n::with_language(language.tag, || {
            let tr = crate::i18n::tr;
            let cell = (inner - 3.0 * KIT.segment_gap) / 4.0 - 2.0 * (COLUMN.switch[1] + KIT.edge);
            for object in Object::ALL {
                let words = crate::frontend::settings::unbreakable(object_label(object));
                let word = words.iter().map(|part| wide(part, TYPE.control)).fold(0.0, f32::max);
                if word > cell {
                    faults.push(format!("{} switch {}", language.tag, object_label(object)));
                }
                if wide(tr(FINDS[object.page()]), TYPE.control)
                    > inner - COLUMN.glass - COLUMN.item_gap - 2.0 * COLUMN.field[1]
                {
                    faults.push(format!("{} search {:?}", language.tag, object));
                }
            }
            let plays =
                PLAYS.iter().flatten().map(|key| wide(tr(key), TYPE.control)).fold(0.0, f32::max);
            let play = plays + COLUMN.play[1] + COLUMN.play[3] + COLUMN.play_icon + COLUMN.gap;
            if play > inner / 2.0 {
                faults.push(format!("{} play {play}", language.tag));
            }
            let zoom = [FIT, FULL].map(|key| wide(tr(key), TYPE.control) + 2.0 * COLUMN.zoom[1]);
            let cancel = wide(&crate::i18n::tr_args!(CANCEL, count => "99".to_owned()), TYPE.row);
            let footer = wide(tr(ZOOM), TYPE.control)
                + zoom.iter().sum::<f32>()
                + cancel
                + wide(tr(DONE), TYPE.row)
                + 4.0 * COLUMN.plate[1]
                + 4.0 * COLUMN.footer_gap;
            if footer > inner {
                faults.push(format!("{} footer {footer}", language.tag));
            }
            let title = wide(&crate::i18n::capitals(tr(TITLE)), TYPE.mark)
                + wide(tr(HIDE), TYPE.control)
                + COLUMN.hide_icon
                + 3.0 * COLUMN.title_gap;
            if title > inner {
                faults.push(format!("{} title {title}", language.tag));
            }
        });
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn gem_drag_stays_editor() {
    let arrange = editor();
    let frame = arrange.framed().expect("frame");
    assert!(arrange.grips([frame.right(), frame.bottom()]));
}

#[test]
fn picker_inside_stays_live() {
    let mut arrange = editor();
    arrange.deselect();
    settle(&mut arrange);
    assert!(!arrange.grips(PICKER.centre()));
    let effects = sweep(&mut arrange, PICKER.centre(), [PICKER.centre()[0] + 120.0, 300.0]);
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::Place(..))));
    assert_eq!(arrange.selection.id, Some(Target::Picker));
}

#[test]
fn picker_edge_moves_frame() {
    let mut arrange = editor();
    let edge = [PICKER.x + 2.0, PICKER.centre()[1]];
    assert!(arrange.grips(edge));
    let effects = drag(&mut arrange, edge, [edge[0] + 80.0, edge[1]]);
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Place(Target::Picker, _))));
}
