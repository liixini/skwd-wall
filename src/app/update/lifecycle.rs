use std::ops::ControlFlow;
use std::time::Instant;

use iced::Task;
use log::info;
use paper_control::TransitionAnalysis;
use wall_proto::transitions::{Pair, PairRequest, PairSide};

use super::super::state::{FrameFor, PairStep};
use super::super::{App, Message, Pending, card_text_input_id, tag_input_id};
use crate::infrastructure::desktop;
use crate::infrastructure::runtime::Wake;

const STILL_THREAD: &str = "studio-still";

fn preview_shader(app: &App) -> String {
    crate::frontend::settings::preview_transition(&app.config)
}

pub(crate) fn preview_colours(app: &mut App) -> paper_control::transitions::TransitionColours {
    let shader = preview_shader(app);
    let (root, palette) = (app.config.root(), app.theme.colors.as_ref());
    app.panels
        .transition_preview
        .colours(&shader, || skwd_config::transition_colours(root, palette))
}

pub(crate) fn drive_transition_preview(app: &mut App) {
    if !app.wants_transition_preview() {
        stop_preview(app);
        return;
    }
    let shader = preview_shader(app);
    if shader == wall_proto::transitions::NONE {
        stop_preview(app);
        return;
    }
    let fill_mode = app.config.str_path(skwd_config::keys::display::FILL_MODE);
    let fill_mode = if fill_mode.is_empty() { String::from("fill") } else { fill_mode };
    let duration = app.config.transition_duration_ms();
    let Some(stock) = crate::infrastructure::preview::stock_pair(&app.config.cache_dir()) else {
        stop_preview(app);
        return;
    };
    let studio = super::arrange::preview_size(app).filter(|_| app.studio_plays());
    let once = studio.is_some();
    let analysed = paper_control::transitions::needs_analysis(&shader);
    let Staged { from, to, analysis } = if once {
        let ControlFlow::Continue(answer) = studio_answer(app, analysed) else { return };
        let needs = if analysed {
            Needs::Analysis(answer.as_ref().map(|(pair, still)| Answer {
                effect: &shader,
                still: *still,
                pair,
            }))
        } else {
            Needs::Nothing
        };
        let applied = app.daemon.current_wallpaper_art.as_deref().unwrap_or_default();
        studio_pair(existing(app.selected_picture()), existing(applied), &stock, needs)
    } else {
        let (from, to) = workbench_pair(existing(app.settings_preview_path()), &stock, analysed);
        Staged { from, to, analysis: None }
    };
    let frame_ms = app.config.transition_preview_interval().as_millis() as u64;
    let colours = preview_colours(app);
    let size = studio.unwrap_or([
        crate::infrastructure::preview::PREVIEW_W,
        crate::infrastructure::preview::PREVIEW_H,
    ]);
    let run = crate::infrastructure::preview::PreviewRun {
        from: &from,
        to: &to,
        shader: &shader,
        fill_mode: &fill_mode,
        duration_ms: duration,
        frame_ms: frame_ms.max(4),
        colours: &colours,
        size,
        once,
        analysis: analysis.as_ref(),
    };
    if once && let Some(generation) = app.panels.transition_preview.still_for(&run) {
        ask_still(app, generation, &run);
    }
    app.panels.transition_preview.ensure(&run);
    let target = if once { FrameFor::Studio } else { FrameFor::Workbench };
    app.panels.transition_preview.take_frame(target);
    if once && app.panels.transition_preview.ended() {
        stop_preview(app);
    }
}

fn ask_still(app: &App, generation: u64, run: &crate::infrastructure::preview::PreviewRun<'_>) {
    let sender = app.runtime_state.wake_tx.clone();
    let crop = desktop::Crop::Sampled(desktop::fill_mode(run.fill_mode));
    desktop::crop_apart(STILL_THREAD, run.from.to_owned(), run.size, crop, move |_, shown| {
        let _ =
            sender.unbounded_send(Wake::Still { generation, rgba: shown.rgba, size: shown.size });
    });
}

pub(in crate::app) fn still_delivered(
    app: &mut App,
    generation: u64,
    rgba: Vec<u8>,
    size: [u32; 2],
) -> bool {
    if app.studio_plays() {
        return app.panels.transition_preview.show_still(generation, rgba, size);
    }
    drop(rgba);
    crate::shell::trim_heap();
    false
}

fn existing(path: &str) -> &str {
    if std::path::Path::new(path).is_file() { path } else { "" }
}

#[derive(Debug, PartialEq)]
struct Staged {
    from: String,
    to: String,
    analysis: Option<TransitionAnalysis>,
}

struct Answer<'a> {
    effect: &'a str,
    still: bool,
    pair: &'a Pair,
}

enum Needs<'a> {
    Nothing,
    Analysis(Option<Answer<'a>>),
}

fn studio_answer(app: &mut App, analysed: bool) -> ControlFlow<(), Option<(Pair, bool)>> {
    let selected = app.selected_item().and_then(crate::app::scene::SceneCore::drawing_key);
    let Some(keys) = pair_keys(analysed, selected, app.applied_key()) else {
        return ControlFlow::Continue(None);
    };
    let still = keys[0].starts_with(wall_proto::drawing::STATIC_KEY_PREFIX);
    match app.panels.transition_preview.pair.step(&keys, Instant::now()) {
        PairStep::Play(pair) => ControlFlow::Continue(pair.map(|pair| (pair, still))),
        PairStep::Wait => ControlFlow::Break(()),
        PairStep::Ask(generation) => {
            let [from, to] = keys;
            let request = serde_json::json!(PairRequest { from, to });
            let pending = Pending::TransitionPair { generation };
            if app.call_tracked(wall_proto::rpc::TRANSITION_PAIR, request, pending) == 0 {
                app.panels.transition_preview.pair.adopt(generation, None);
            }
            ControlFlow::Break(())
        }
    }
}

fn pair_keys(analysed: bool, selected: Option<&str>, applied: Option<&str>) -> Option<[String; 2]> {
    let (selected, applied) = (selected?, applied?);
    (analysed && selected != applied).then(|| [selected.to_string(), applied.to_string()])
}

fn studio_pair(
    selected: &str,
    applied: &str,
    stock: &(String, String),
    needs: Needs<'_>,
) -> Staged {
    match needs {
        Needs::Nothing => {
            let from = if selected.is_empty() || selected == applied { &stock.0 } else { selected };
            let to = if applied.is_empty() { &stock.1 } else { applied };
            Staged { from: from.to_string(), to: to.to_string(), analysis: None }
        }
        Needs::Analysis(answer) => {
            answer.and_then(|answer| prepared(selected, answer)).unwrap_or_else(|| Staged {
                from: stock.0.clone(),
                to: stock.1.clone(),
                analysis: None,
            })
        }
    }
}

fn prepared(selected: &str, Answer { effect, still, pair }: Answer<'_>) -> Option<Staged> {
    let PairSide::Ready(to) = &pair.to else { return None };
    let leaving = paper_control::transitions::leaving(effect);
    let wanted = if still { leaving.reads_still() } else { leaving.reads_media() };
    let from = match &pair.from {
        PairSide::Ready(from) if wanted => Some(from),
        PairSide::Unready { .. } if wanted => return None,
        _ => None,
    };
    let picture = match from {
        Some(from) => from.source.to_str()?,
        None if selected.is_empty() => return None,
        None => selected,
    };
    Some(Staged {
        from: picture.to_string(),
        to: to.source.to_str()?.to_string(),
        analysis: Some(TransitionAnalysis {
            from: from.map(|from| from.analysis.clone()),
            to: to.analysis.clone(),
            from_source: None,
            to_source: None,
        }),
    })
}

fn workbench_pair(backdrop: &str, stock: &(String, String), analysed: bool) -> (String, String) {
    let from = if analysed || backdrop.is_empty() { &stock.0 } else { backdrop };
    (from.to_string(), stock.1.clone())
}

fn stop_preview(app: &mut App) {
    app.panels.transition_preview.stop();
    let Some(session) = app.panels.arrange.as_mut() else { return };
    if std::mem::take(&mut session.editor.studio.playing) {
        crate::shell::trim_heap();
    }
}

pub(super) fn tick(app: &mut App, now: Instant) -> Task<Message> {
    let animating = app.animating();
    let studio_due = app
        .panels
        .colour_studio
        .as_ref()
        .and_then(|studio| crate::app::runtime::studio_deadline(now, &studio.model))
        .is_some_and(|deadline| deadline <= now);
    let minute_due =
        app.panels.strand.as_ref().and_then(|strand| strand.minute).is_some_and(|due| due <= now);
    let exit_due = app.scene.exit_deadline().is_some_and(|due| due <= now);
    let portrait_due = crate::app::helpers::handover::deadline(app).is_some_and(|due| due <= now);
    let sharp_due = app.scene.sharp_due().is_some_and(|due| due <= now);
    let planes_due = app.scene.planes_deadline().is_some_and(|due| due <= now);
    let value_due = app.tags.value_due().is_some_and(|due| due <= now);
    let wake_due = animating
        || app.scene.preview_deadline_due(now)
        || exit_due
        || portrait_due
        || sharp_due
        || planes_due
        || studio_due
        || minute_due
        || value_due;
    if !crate::app::scene::animation_tick_due(wake_due, app.runtime_state.next_animation_tick, now)
    {
        app.preview_resources.render_loop_active = animating;
        return Task::none();
    }
    if value_due {
        super::tags::apply_pause(app);
    }
    app.run_tick(now);
    let mut tasks: Vec<Task<Message>> = Vec::new();
    if app.tags.focus_pending
        && app.tags.editing
        && app.scene.render.back.as_ref().is_some_and(|back| back.add_open > 0.85)
    {
        app.tags.focus_pending = false;
        tasks.push(iced::widget::operation::focus(tag_input_id()));
    }
    for (key, pane) in &mut app.chrome.pane_scrolls {
        if pane.dirty {
            pane.dirty = false;
            tasks.push(iced::widget::operation::scroll_to(
                crate::frontend::ui::pane_id(key),
                iced::widget::scrollable::AbsoluteOffset { x: 0.0, y: pane.spring.x },
            ));
        }
    }
    Task::batch(tasks)
}

pub(super) fn exit(app: &mut App) -> Task<Message> {
    if app.panels.strand.is_some() {
        return super::strand::escape(app);
    }
    if app.panels.arrange.is_some() {
        return super::arrange::update(app, crate::frontend::arrange::ArrangeMsg::Escape);
    }
    if super::scene_properties::cancel_number(app) {
        return Task::none();
    }
    if app.theme.audition_open && app.theme.audition_focused {
        super::warm::exit_picker(app);
    }
    if app.close_topmost_overlay() {
        if app.panels.card_text.is_some() {
            return iced::widget::operation::focus(card_text_input_id());
        }
        return Task::none();
    }
    if app.scene.close_collection() {
        app.retick();
        return Task::none();
    }
    app.runtime_state.metrics.exit_summary();
    info!("close requested, rss = {}", crate::infrastructure::observability::rss_label());
    super::warm::exit_picker(app)
}

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod tests;
