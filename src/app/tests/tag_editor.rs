use super::*;

#[test]
fn tag_editor_commits() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    app.scene.set_flipped_for_test(Some(0));
    app.tags.editing = true;
    super::begin_card_tag_edit(&mut app, &[]);
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("beach "))));
    assert_eq!(
        app.library_session.library.catalog().tags.get("a.png").map(Vec::as_slice),
        Some(&[String::from("beach")][..])
    );
    assert!(app.tags.input.is_empty());
    assert_eq!(app.tags.card_locked, ["beach"]);
    assert!(app.tags.editing);

    app.scene.toggle_flip(0);
    app.tags.input = String::from("Calm");
    let _ = update(&mut app, Message::Exit);
    assert_eq!(
        app.library_session.library.catalog().tags["a.png"],
        vec![String::from("beach"), String::from("calm")]
    );
    assert!(!app.tags.editing);
    assert!(app.scene.flip_open());
    let _ = update(&mut app, Message::Exit);
    assert!(!app.scene.flip_open());
}

#[test]
fn tag_editor_locks_on_space() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    app.scene.set_flipped_for_test(Some(0));
    app.tags.editing = true;
    super::begin_card_tag_edit(&mut app, &[]);

    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("beach calm "))));
    assert_eq!(app.library_session.library.catalog().tags["a.png"], ["beach", "calm"]);
    assert!(app.tags.input.is_empty());
    assert_eq!(app.tags.card_locked, ["beach", "calm"]);

    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("ultraviolet"))));
    assert_eq!(app.library_session.library.catalog().tags["a.png"], ["beach", "calm"]);
    assert_eq!(app.tags.input, "ultraviolet");
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("ultraviolet "))));
    assert_eq!(
        app.library_session.library.catalog().tags["a.png"],
        ["beach", "calm", "ultraviolet"]
    );
    assert!(app.tags.input.is_empty());
    assert_eq!(app.tags.card_locked, ["beach", "calm", "ultraviolet"]);
}

#[test]
fn tag_filter_closes() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    app.library_session.library.replace_tags("a.png", vec!["target".into(), "keep".into()]);
    app.library_session.filters.tags = vec!["target".into()];
    app.refilter_from_start();
    app.scene.set_flipped_for_test(Some(0));
    app.tags.editing = true;
    super::begin_card_tag_edit(&mut app, &["target".into(), "keep".into()]);

    let _ = update(&mut app, Message::Tag(TagMsg::Remove(0)));
    assert_eq!(filtered_names(&app), ["a.png"]);
    assert_eq!(app.library_session.library.catalog().tags["a.png"], ["keep"]);
    let _ = update(&mut app, Message::Exit);
    assert!(app.library_session.filtered.is_empty());
    assert_eq!(app.library_session.visible_count, 0);
    assert_eq!(app.library_session.filters.tags, ["target"]);
}

#[test]
fn unrelated_tags_survive_edit() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    app.library_session.library.replace_tags("a.png", vec!["target".into(), "keep".into()]);
    app.library_session.filters.tags = vec!["target".into()];
    app.refilter_from_start();
    app.scene.set_flipped_for_test(Some(0));
    app.tags.editing = true;
    super::begin_card_tag_edit(&mut app, &["target".into(), "keep".into()]);

    let _ = update(&mut app, Message::Tag(TagMsg::Remove(1)));
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged("new ".into())));
    let _ = update(&mut app, Message::Exit);
    assert_eq!(filtered_names(&app), ["a.png"]);
    assert_eq!(app.library_session.library.catalog().tags["a.png"], ["target", "new"]);
    let calls = drain_calls(&app);
    assert!(calls.iter().any(|(method, args)| method == "wall.update_tags"
        && args["key"] == "a.png"
        && args["tags"] == "target,new"));
}

#[test]
fn known_partial_waits_for_space() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    edit_catalog(&mut app, |catalog| {
        catalog.tag_vocab = [String::from("a"), String::from("aircraft")].into_iter().collect();
    });
    app.scene.set_flipped_for_test(Some(0));
    app.tags.editing = true;
    super::begin_card_tag_edit(&mut app, &[]);

    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("a"))));
    assert!(app.library_session.library.catalog().tags.get("a.png").is_none_or(Vec::is_empty));
    assert_eq!(app.tags.input, "a");

    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("a "))));
    assert_eq!(app.library_session.library.catalog().tags["a.png"], ["a"]);
}

#[test]
fn tag_focus_deferred() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    app.scene.viewport = (800.0, 600.0);
    app.scene.set_visible(true);
    app.scene.toggle_flip(0);
    app.tags.editing = true;
    app.tags.focus_pending = true;
    app.scene.set_tag_editing(true);
    let t0 = Instant::now();
    frame(&mut app, t0, 800.0, 600.0);
    assert!(app.tags.focus_pending);
    for i in 1..=60u64 {
        frame(&mut app, t0 + Duration::from_millis(i * 16), 800.0, 600.0);
    }
    let dbg = (
        app.scene.render.back.as_ref().map(|back| back.add_open),
        app.scene.render.instances.len(),
        app.scene.render.vis,
        app.scene.flipped(),
    );
    assert!(!app.tags.focus_pending, "back={dbg:?}");
}

#[test]
fn tag_chip_clicks() {
    let mut app = test_app();
    let mut a = wall("a.png", "static", 1, 0);
    a["tags"] = json!("calm,vibrant,serene");
    seed(&mut app, &[a]);
    app.scene.viewport = (800.0, 600.0);
    app.scene.set_visible(true);
    app.scene.toggle_flip(0);
    let t0 = Instant::now();
    for i in 0..=30u64 {
        frame(&mut app, t0 + Duration::from_millis(i * 16), 800.0, 600.0);
    }
    let chip = |app: &App, idx: usize| {
        let panel = app.scene.render.back.clone().expect("back panel present");
        let layout = crate::frontend::ui::back_layout(&panel);
        let (rx, ry, rw, rh) = layout.tags[idx];
        (rx + rw - 17.0, ry + rh / 2.0)
    };
    let (x, y) = chip(&app, 0);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    assert_eq!(
        app.library_session.library.catalog().tags["a.png"],
        vec![String::from("vibrant"), String::from("serene")]
    );
    frame(&mut app, t0 + Duration::from_millis(496), 800.0, 600.0);
    let (x, y) = chip(&app, 0);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Right));
    assert_eq!(app.library_session.library.catalog().tags["a.png"], vec![String::from("serene")]);
    frame(&mut app, t0 + Duration::from_millis(512), 800.0, 600.0);
    app.tags.editing = true;
    let (x, y) = chip(&app, 0);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    assert!(app.library_session.library.catalog().tags["a.png"].is_empty());
}

#[test]
fn dense_tag_summary_discloses_inventory() {
    let mut app = test_app();
    let tags: Vec<String> = (0..28).map(|index| format!("folio-tag-{index:02}")).collect();
    let mut item = wall("a.png", "static", 1, 0);
    item["tags"] = json!(tags.join(","));
    seed(&mut app, &[item]);
    app.scene.viewport = (800.0, 600.0);
    app.scene.set_visible(true);
    app.scene.toggle_flip(0);
    let t0 = Instant::now();
    for i in 0..=30u64 {
        frame(&mut app, t0 + Duration::from_millis(i * 16), 800.0, 600.0);
    }

    let panel = app.scene.render.back.clone().expect("back panel present");
    let layout = crate::frontend::ui::back_layout(&panel);
    let overflow = layout.tag_overflow.expect("overflow chip");
    let _ = update(
        &mut app,
        Message::Click(
            overflow.0 + overflow.2 * 0.5,
            overflow.1 + overflow.3 * 0.5,
            crate::domain::input::MouseButton::Left,
        ),
    );
    assert!(app.tags.card_drawer_open);
    assert!(!app.tags.editing);
    assert_eq!(app.tags.card_locked.len(), 28);
    assert_eq!(app.tags.card_key.as_deref(), Some("a.png"));

    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("drawer-added "))));
    assert!(app.tags.card_locked.contains(&String::from("drawer-added")));

    let _ = update(&mut app, Message::Tag(TagMsg::Remove(20)));
    assert_eq!(app.tags.card_locked.len(), 28);
    assert!(!app.library_session.library.catalog().tags["a.png"].contains(&tags[20]));

    let _ = update(&mut app, Message::Exit);
    assert!(!app.tags.card_drawer_open);
    assert!(app.scene.flip_open());
}

#[test]
fn cloud_fit_widths() {
    use super::view::cloud_fit_width;
    assert_eq!(cloud_fit_width(None, Some(1200.0), 760.0, 2000.0), 874.0);
    assert_eq!(cloud_fit_width(None, Some(500.0), 760.0, 2000.0), 760.0);
    assert_eq!(cloud_fit_width(Some(900.0), Some(1400.0), 760.0, 2000.0), 900.0);
    assert_eq!(cloud_fit_width(None, Some(3000.0), 760.0, 1000.0), 874.0);
    assert_eq!(cloud_fit_width(None, None, 760.0, 2000.0), 760.0);
}

#[test]
fn scaled_cloud_widths() {
    use super::view::cloud_fit_width;
    for (base, scale, expected) in [
        (760.0_f32, 1.3, 987.99994),
        (760.0, 1.5, 1140.0),
        (760.0, 2.0, 1520.0),
        (540.0, 2.0, 1080.0),
    ] {
        for content in [500.0, 1200.0, 3000.0] {
            assert_eq!(cloud_fit_width(None, Some(content), base * scale, 1920.0), expected);
        }
    }
}

#[test]
fn cloud_width_scale_range() {
    use super::view::cloud_fit_width;
    for scale in [0.5, 0.75, 1.0, 1.2, 1.21, 1.22, 1.3, 1.5, 2.0] {
        for base in [360.0, 540.0, 760.0, 2200.0] {
            let width = base * scale;
            for content in [0.0, 500.0, 1200.0, 5000.0] {
                let fitted = cloud_fit_width(None, Some(content), width, 5000.0);
                assert!(fitted.is_finite() && (width..=4960.0).contains(&fitted));
            }
        }
    }
}

#[test]
fn scaled_cloud_fits_viewport() {
    use super::view::cloud_fit_width;
    let width = 760.0_f32 * 1.3;
    for content in [None, Some(500.0), Some(1200.0)] {
        assert_eq!(cloud_fit_width(None, content, width, 1000.0), 960.0);
        assert_eq!(cloud_fit_width(Some(900.0), content, width, 1000.0), 900.0);
    }
}

#[test]
fn tag_search_height_tracks_rows() {
    use super::view::cloud_fit_height;
    assert_eq!(cloud_fit_height(false, false, 3, 8, 768.0, 1.0), 126.0);
    assert_eq!(cloud_fit_height(false, true, 3, 8, 768.0, 1.0), 126.0);
    assert_eq!(cloud_fit_height(true, false, 2, 1, 768.0, 1.0), 161.0);
    assert_eq!(cloud_fit_height(true, false, 2, 8, 768.0, 1.0), 194.0);
    assert_eq!(cloud_fit_height(true, true, 2, 8, 768.0, 1.0), 194.0);
    assert_eq!(cloud_fit_height(true, false, 3, 8, 768.0, 1.0), 227.0);
    assert_eq!(cloud_fit_height(true, false, 1, 8, 768.0, 1.0), 161.0);
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn chip_keeps_focus() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    app.scene.viewport = (1280.0, 740.0);
    app.scene.set_visible(true);
    let mut live = live_ui();
    live.send(&mut app, Message::KeyFlip);
    for _ in 0..20 {
        live.frames(&mut app);
    }
    let add = add_point(&app);
    live.click(&mut app, add);
    for _ in 0..10 {
        live.frames(&mut app);
    }
    for letter in ["s", "e", "a", " ", "e", "v"] {
        live.key(&mut app, add, keyboard::Key::Character(letter.into()));
    }
    assert_eq!(app.tags.card_locked, ["sea"]);
    assert_eq!(app.tags.input, "ev");
    assert!(app.panels.strand.is_none());
}

fn add_point(app: &App) -> (f32, f32) {
    let panel = app.scene.render.back.as_ref().expect("card back");
    let layout = crate::frontend::ui::back_layout(panel);
    let (x, y, width, height) = crate::frontend::ui::back_bounds(panel, &layout, layout.add);
    (x + width * 0.5, y + height * 0.5)
}

type InputState =
    iced::widget::text_input::State<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>;

fn each_input(tree: &mut iced::advanced::widget::Tree, visit: &mut impl FnMut(&mut InputState)) {
    if tree.tag == iced::advanced::widget::tree::Tag::of::<InputState>() {
        visit(tree.state.downcast_mut());
    }
    for child in &mut tree.children {
        each_input(child, visit);
    }
}

#[test]
fn chip_keeps_input() {
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    app.scene.viewport = (1280.0, 720.0);
    app.scene.set_visible(true);
    let _ = update(&mut app, Message::KeyFlip);
    super::functions::settle(&mut app);
    let (x, y) = add_point(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    super::functions::settle(&mut app);
    let mut tree = iced::advanced::widget::Tree::new(crate::app::view::view_single(&app));
    let mut inputs = 0;
    each_input(&mut tree, &mut |input| {
        input.focus();
        inputs += 1;
    });
    assert!(inputs > 0);
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("sea "))));
    super::functions::settle(&mut app);
    assert_eq!(app.tags.card_locked, ["sea"]);
    tree.diff(crate::app::view::view_single(&app));
    let mut focused = Vec::new();
    each_input(&mut tree, &mut |input| focused.push(input.is_focused()));
    assert_eq!(focused, vec![true; inputs]);
}

#[test]
fn text_keeps_input() {
    let mut app = test_app();
    super::settings::texted_card(&mut app, None);
    let (x, y) = add_point(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("sea "))));
    super::functions::settle(&mut app);
    assert_eq!(app.tags.card_locked, ["sea"]);
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("a"))));
    super::functions::settle(&mut app);
    let (x, y) = super::settings::text_plate(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    super::functions::settle(&mut app);
    assert!(app.tags.editing && app.panels.card_text.is_some());

    let mut tree = iced::advanced::widget::Tree::new(crate::app::view::view_single(&app));
    let mut idx = 0;
    each_input(&mut tree, &mut |input| {
        if idx == 1 {
            input.focus();
        } else {
            input.unfocus();
        }
        idx += 1;
    });
    assert_eq!(idx, 2);
    let _ = update(&mut app, Message::Exit);
    super::functions::settle(&mut app);
    assert!(!app.tags.editing && app.panels.card_text.is_some());
    tree.diff(crate::app::view::view_single(&app));
    let mut focused = Vec::new();
    each_input(&mut tree, &mut |input| focused.push(input.is_focused()));
    assert_eq!(focused, [true]);
    let _ = update(&mut app, Message::CardTextInput(String::from("xy")));
    assert_eq!(super::settings::card_text(&app)["input"], "xy");
}

#[test]
fn escape_refocuses_text() {
    let mut app = test_app();
    super::settings::texted_card(&mut app, None);
    let (x, y) = add_point(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    let _ = update(&mut app, Message::Tag(TagMsg::InputChanged(String::from("a"))));
    super::functions::settle(&mut app);
    let (x, y) = super::settings::text_plate(&app);
    let _ = update(&mut app, Message::Click(x, y, crate::domain::input::MouseButton::Left));
    super::functions::settle(&mut app);
    let task = update(&mut app, Message::Exit);
    assert!(!app.tags.editing && app.panels.card_text.is_some());
    assert!(super::settings::focuses(task, &crate::app::card_text_input_id()));
}

#[test]
#[ignore = "needs a Vulkan adapter"]
fn escape_keeps_typing() {
    let _gpu = crate::frontend::headless::share(crate::frontend::ui::UI_FONT);
    let mut app = test_app();
    seed(&mut app, &[static_wall("a.png", 1)]);
    app.scene.viewport = (1280.0, 740.0);
    app.scene.set_visible(true);
    let mut live = live_ui();
    live.send(&mut app, Message::KeyFlip);
    for _ in 0..20 {
        live.frames(&mut app);
    }
    let key = app.flipped_pin_key().expect("pinnable card").to_string();
    app.adopt_drawing_status(wall_proto::drawing::Status { key, ..Default::default() });
    app.run_tick(Instant::now() + Duration::from_secs(3));
    live.frames(&mut app);
    let add = add_point(&app);
    live.click(&mut app, add);
    for _ in 0..10 {
        live.frames(&mut app);
    }
    live.key(&mut app, add, keyboard::Key::Character("a".into()));
    let plate = super::settings::text_plate(&app);
    live.click(&mut app, plate);
    assert!(app.tags.editing && app.panels.card_text.is_some(), "both open");
    live.key(&mut app, plate, keyboard::Key::Named(keyboard::key::Named::Escape));
    assert!(!app.tags.editing && app.panels.card_text.is_some(), "text only");
    for letter in ["x", "y"] {
        live.key(&mut app, plate, keyboard::Key::Character(letter.into()));
    }
    assert_eq!(super::settings::card_text(&app)["input"], "xy");
    assert!(app.tags.input.is_empty());
}

#[test]
fn cross_removes_unedited() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0)]);
    edit_catalog(&mut app, |catalog| {
        catalog.tags.insert(String::from("a.png"), vec![String::from("beach")]);
    });
    app.scene.set_flipped_for_test(Some(0));
    let _ = update(&mut app, Message::Tag(TagMsg::Remove(0)));
    assert!(
        drain_calls(&app).iter().any(|(method, _)| method == wall_proto::rpc::WALL_UPDATE_TAGS)
    );
    assert!(app.library_session.library.catalog().tags.get("a.png").is_none_or(Vec::is_empty));
}
