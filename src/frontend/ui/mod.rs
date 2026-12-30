mod bar;
pub(crate) mod browser_bar;
mod browser_wall;
pub(crate) mod calm;
mod chips;
mod chrome;
mod color;
pub(crate) mod cut_field;
mod dropdown;
pub(crate) mod help;
pub(crate) mod icon;
mod misc;
mod pane;
pub(crate) mod probe;
pub(crate) mod reason;
mod slider;
pub(crate) mod studio_kit;
mod theme_bar;
mod tip;

pub use crate::frontend::components::{parallelogram, with_alpha};

#[cfg(test)]
pub use bar::MENU_MAX_ROWS;
pub use bar::edit_id;
pub use bar::{
    BACKEND_MENU, BarAction, BarAudio, BarFacets, BarInput, BarIntent, BarItem, BarModel, BarShow,
    BarVisualStyle, CellFlash, Clause, DIAL, DIAL_MOTION, DialFace, FOLDER_MENU, FilterBar,
    MENU_CHROME_H, MENU_ROW_H, MenuKind, RingLayout, RingPlace, SORTS, TOAST, TYPES, ToastPlate,
    build_bar, cycle_key, facet_axes, folder_caption, ringify_bar, sort_label_key, toast_canvas,
    toast_plate, verticalize_bar,
};
pub(crate) use bar::{
    EditBar, ReorderPreview, control_background, control_border, control_text, draw_edit_bar,
};
pub(crate) use bar::{folder_leaf, folder_short_label, plate_colors};
pub use browser_bar::{BrowserAct, BrowserBar, browser_bar_compact_size};
pub use browser_wall::{BrowserWallInput, BrowserWallInputLayer};
pub(crate) use chips::EXCLUDED_MARK;
pub use chips::{
    TagChips, chip_width, pl_chip, skwd_chip, tag_cloud_body_height, tag_cloud_row_count,
};
pub use chrome::{
    BackControl, BackLayout, ChromeCanvas, PANEL_SKEW, SelectionMarks, back_bounds, back_contains,
    back_covers, back_layout, back_seen, chrome_bounds, chrome_signature, fit_back,
};
pub use color::{
    color_bucket_name, cycle_color_left, cycle_color_right, parse_color_bucket, strip_bucket,
    swatch_color, swatch_title,
};
pub(crate) use dropdown::{DropdownSpec, dropdown};
pub use help::{HelpIntent, help_overlay};
#[cfg(test)]
pub use misc::EYE_CLOSED;
#[cfg(test)]
pub use misc::MIN_VIEWPORT;
pub(crate) use misc::{
    FOLIO_ACCENT_ALPHA, FOLIO_FILL_ALPHA, FOLIO_OUTLINE_ALPHA, WIPE_EDGE_ALPHA, WIPE_FILL_ALPHA,
    anchor_rtl, cached_line_width, column, ellipsize_text, folio_diagonal_edges, folio_wipe,
    has_rtl, row, shapes_across, wrap_text, wrapped_lines,
};
pub use misc::{
    FOLIO_BUTTON_HEIGHT, FOLIO_BUTTON_INSET, FOLIO_BUTTON_MIN_WIDTH, FOLIO_INDEX_WIDTH,
    FOLIO_RULE_ALPHA, FadeFrame, Flow, NERD_FONT, Painted, TWISTY_CLOSED, TWISTY_OPEN, TYPE_SMALL,
    UI_FONT, UI_FONT_FAMILY, bg_style, box_style, container, diamond, end, field_input,
    flat_button_style, folio_action, folio_action_bar, folio_action_rows, folio_action_width,
    folio_action_width_in, folio_action_wrap, folio_button_style, folio_destructive_action,
    folio_details, folio_entry_style, folio_field, folio_ghost_field, folio_ghost_input,
    folio_horizontal_rule, folio_icon_action, folio_index_shell, folio_index_shell_tinted,
    folio_inline_bar, folio_line_button_style, folio_masthead, folio_rail_style, folio_rule,
    folio_scrim_style, folio_scroll_padding, folio_sheet, folio_sheet_dims,
    folio_sheet_panel_style, folio_stack_bar, ghost_input_style, hud, inert_backdrop, label,
    legible_type_scale, logical_padding, mid_text, mirror_x, mirror_x_for, motion_slot,
    outside_press, panel_style, rtl, scrim_style, sentence_case, spinner, start, start_for,
    workbench_input_style, wrap_rows,
};
#[cfg(test)]
pub(crate) use misc::{NERD_FONT_FAMILY, measured_line_width};
pub use pane::{
    BAR_WIDTH, PANE_WHEEL_STEP, outline_scroll, pane_id, scroll_style, smooth_pane, spaced_vbar,
    thin_hbar, thin_vbar,
};
pub use slider::{SliderLook, SliderMetrics, folio_slider};
pub use theme_bar::{THEME_BACKENDS, ThemeBar, backend_menu_options};
#[cfg(test)]
pub use tip::TIP;
pub use tip::{TipLook, inward, tip, tip_spot};
