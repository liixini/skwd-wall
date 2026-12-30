use super::*;
use crate::infrastructure::semantic::QUERY_DEBOUNCE;

#[test]
fn semantic_result_reorders_and_rolls() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    let mut a = wall("a.png", "static", 1, 0);
    a["tags"] = json!("sunset");
    let b = wall("b.png", "static", 2, 0);
    seed(&mut app, &[a, b]);
    app.scene.seed_filter_cache(2);
    let _ =
        update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("warm sunset over water"))));
    let generation = app.tags.semantic.generation;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation,
        keys: vec![String::from("b.png"), String::from("a.png")],
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });
    assert_eq!(filtered_names(&app), ["b.png", "a.png"]);
    assert!(app.scene.filter_flip_running());
}

#[test]
fn semantic_result_picks_best_sandy() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(
        &mut app,
        &[
            wall("a.png", "static", 1, 0),
            wall("b.png", "static", 2, 0),
            wall("c.png", "static", 3, 0),
        ],
    );
    app.scene.mode = Mode::Sandy;
    app.scene.set_current(2, app.library_session.filtered.len());
    app.scene.filter_storm(Some(2));
    app.tags.semantic.search = String::from("seagulls");
    app.tags.semantic.generation = 4;

    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 4,
        keys: vec![String::from("b.png"), String::from("a.png")],
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });

    assert_eq!(filtered_names(&app), ["b.png", "a.png"]);
    assert_eq!(app.scene.current, 0);
    assert_eq!(app.scene.sandy_displayed(), 0);
}

#[test]
fn sort_reorders_semantic_results() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(
        &mut app,
        &[
            wall("new.png", "static", 1, 30),
            wall("old.png", "static", 2, 10),
            wall("excluded.png", "static", 3, 50),
        ],
    );
    app.tags.semantic.search = String::from("quiet landscape");
    app.tags.semantic.generation = 3;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 3,
        keys: vec![String::from("old.png"), String::from("new.png")],
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });
    assert_eq!(filtered_names(&app), ["old.png", "new.png"]);

    let _ = update(&mut app, Message::SetSort(String::from("date")));

    assert_eq!(filtered_names(&app), ["new.png", "old.png"]);
}

#[test]
fn semantic_result_filters() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(
        &mut app,
        &[
            wall("a.png", "static", 1, 0),
            wall("b.png", "static", 2, 0),
            wall("c.png", "static", 3, 0),
        ],
    );
    app.tags.semantic.search = String::from("sword -anime");
    app.tags.semantic.generation = 4;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 4,
        keys: vec![String::from("b.png")],
        exclusions: vec![String::from("anime")],
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });

    assert_eq!(filtered_names(&app), ["b.png"]);
    assert!(app.tags.semantic.resolved);
}

#[test]
fn empty_semantic_result_no_filler() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    app.tags.semantic.search = String::from("something impossible");
    app.tags.semantic.generation = 5;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 5,
        keys: Vec::new(),
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });

    assert!(filtered_names(&app).is_empty());
    assert!(app.tags.semantic.resolved);
}

#[test]
fn semantic_ranking_with_tag_facets() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    let mut a = wall("a.png", "static", 1, 0);
    a["tags"] = json!("anime");
    let b = wall("b.png", "static", 2, 0);
    let mut c = wall("c.png", "static", 3, 0);
    c["tags"] = json!("anime");
    seed(&mut app, &[a, b, c]);
    app.tags.semantic.search = String::from("quiet room at night");
    app.tags.semantic.generation = 8;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 8,
        keys: vec![String::from("b.png"), String::from("c.png"), String::from("a.png")],
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("anime"), false)));
    assert_eq!(filtered_names(&app), ["c.png", "a.png"]);
    assert_eq!(app.tags.semantic.search, "quiet room at night");
}

#[test]
fn stale_semantic_response_ignored() {
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    app.tags.semantic.search = String::from("new query");
    app.tags.semantic.generation = 12;
    app.tags.semantic.pending = true;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: 11,
        keys: vec![String::from("b.png"), String::from("a.png")],
        exclusions: Vec::new(),
        query_ms: 9.0,
        search_ms: 0.8,
        error: None,
    });
    assert!(app.tags.semantic.pending);
    assert!(app.tags.semantic.ranked.is_empty());
    assert_eq!(filtered_names(&app), ["a.png", "b.png"]);
}

#[test]
fn filter_queue_collapses() {
    let mut app = test_app();
    let mut a = wall("a.png", "static", 1, 0);
    a["tags"] = json!("sunset");
    let mut b = wall("b.png", "static", 2, 0);
    b["tags"] = json!("city");
    let c = wall("c.png", "static", 3, 0);
    seed(&mut app, &[a, b, c]);
    app.scene.seed_filter_cache(3);
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("sunset"), false)));
    assert_eq!(filtered_names(&app), ["a.png"]);
    assert!(app.scene.filter_swap_active());
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("city"), false)));
    assert_eq!(filtered_names(&app), ["a.png"]);
    assert!(app.library_session.filter_transition_pending);
    let _ = update(&mut app, Message::ClearTags);
    assert!(app.library_session.filter_transition_pending);
    assert_eq!(filtered_names(&app), ["a.png"]);
    app.scene.finish_filter_swap();
    app.flush_pending_filter();
    assert!(!app.library_session.filter_transition_pending);
    assert_eq!(app.library_session.filtered.len(), 3);
}

#[test]
fn tag_query_exclusion() {
    let mut app = test_app();
    let mut a = wall("a.png", "static", 1, 0);
    a["tags"] = json!("sunset,beach");
    let mut b = wall("b.png", "static", 2, 0);
    b["tags"] = json!("city");
    seed(&mut app, &[a, b]);
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("sunset"), false)));
    assert_eq!(app.library_session.filters.tags, ["sunset"]);
    assert_eq!(filtered_names(&app), ["a.png"]);
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("sunset"), true)));
    assert_eq!(app.library_session.filters.tags, ["-sunset"]);
    assert_eq!(filtered_names(&app), ["b.png"]);
    let _ = update(&mut app, Message::ClearTags);
    assert!(app.library_session.filters.tags.is_empty());
    assert_eq!(app.library_session.filtered.len(), 2);
}

#[test]
fn numeric_query_filters_indexed_catalog_metadata_live() {
    let mut hd = wall("hd.mp4", "video", 1, 0);
    hd["width"] = json!(1920);
    hd["height"] = json!(1080);
    hd["duration_ms"] = json!(20_000);
    hd["filesize"] = json!(4 * 1024 * 1024);
    let mut uhd = wall("uhd.mp4", "video", 2, 0);
    uhd["width"] = json!(3840);
    uhd["height"] = json!(2160);
    uhd["duration_ms"] = json!(120_000);
    uhd["filesize"] = json!(40 * 1024 * 1024);
    uhd["tags"] = json!("night");
    let mut app = test_app();
    seed(&mut app, &[hd, uhd]);

    let _ = update(
        &mut app,
        Message::Tag(TagMsg::QueryInput(String::from("res:>=2560x1440 duration:<3min "))),
    );

    assert_eq!(filtered_names(&app), ["uhd.mp4"]);
    assert!(app.library_session.filters.fields.is_valid());
    assert_eq!(app.library_session.filters.fields.chips().len(), 2);
    assert!(app.tags.matching_tags_open);

    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("night"), false)));
    assert_eq!(filtered_names(&app), ["uhd.mp4"]);
    assert!(app.tags.tag_search.contains("res:>=2560x1440"));
    assert!(!app.library_session.filters.fields.is_empty());

    let _ = update(&mut app, Message::ClearTags);
    assert!(app.library_session.filters.fields.is_empty());
    assert_eq!(app.library_session.filtered.len(), 2);
}

#[test]
fn malformed_numeric_query_is_visible_and_fail_closed() {
    let mut item = wall("wall.png", "static", 1, 0);
    item["width"] = json!(1920);
    item["height"] = json!(1080);
    let mut app = test_app();
    seed(&mut app, &[item]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("width:3840..1920 "))));

    assert!(app.library_session.filtered.is_empty());
    let chips = app.library_session.filters.fields.chips();
    assert_eq!(chips.len(), 1);
    assert!(chips[0].invalid);
}

#[test]
fn workshop_search_filters_library() {
    let mut scene = wall("Scene", "we", 1, 0);
    scene["key"] = json!("we:1234567890");
    let mut video = wall("Video", "video", 2, 0);
    video["we_id"] = json!("2345678901");
    let mut unrelated = wall("1234567890.mp4", "video", 3, 0);
    unrelated["tags"] = json!("2024");
    let mut app = test_app();
    seed(&mut app, &[scene, video, unrelated]);

    for (query, name) in [
        ("1234567890", "Scene"),
        ("https://steamcommunity.com/sharedfiles/filedetails/?id=2345678901", "Video"),
    ] {
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(query.into())));
        pause(&mut app, QUERY_DEBOUNCE);
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(filtered_names(&app), [name]);
        assert!(app.tags.matching_tags_open);
    }
    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput("9999999999 ".into())));
    pause(&mut app, QUERY_DEBOUNCE);
    super::run_frames(&mut app, SWAP_FRAMES);
    assert!(app.library_session.filtered.is_empty());
    let _ = update(&mut app, Message::ClearTags);
    assert_eq!(app.library_session.filtered.len(), 3);
}

#[test]
fn workshop_search_bypasses_lens() {
    let mut item = wall("Scene", "we", 1, 0);
    item["we_id"] = json!("1234567890");
    let mut app = test_app();
    seed(&mut app, &[item]);
    app.tags.search_mode = SearchMode::Describe;
    let generation = app.tags.semantic.generation;

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput("1234567890".into())));
    pause(&mut app, QUERY_DEBOUNCE);

    assert_eq!(app.tags.search_mode, SearchMode::Describe);
    assert_eq!(filtered_names(&app), ["Scene"]);
    assert!(app.runtime_state.semantic.is_none());
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation,
        keys: Vec::new(),
        exclusions: Vec::new(),
        query_ms: 0.0,
        search_ms: 0.0,
        error: None,
    });
    assert_eq!(filtered_names(&app), ["Scene"]);
}

#[test]
fn describe_accepts_workshop_syntax() {
    let mut item = wall("Scene", "we", 1, 0);
    item["we_id"] = json!("1234567890");
    let mut app = test_app();
    seed(&mut app, &[item]);
    app.tags.search_mode = SearchMode::Describe;
    for text in [
        "id:1234567890",
        "workshop:1234567890",
        "1234567890",
        "id:1234567890 | id:1",
        "id:1 or id:1234567890",
        "id:1 OR id:1234567890",
        "https://steamcommunity.com/sharedfiles/filedetails/?id=1234567890",
        "steam://url/CommunityFilePage/1234567890",
    ] {
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(text.into())));
        pause(&mut app, QUERY_DEBOUNCE);
        assert_eq!(filtered_names(&app), ["Scene"]);
        assert_eq!(app.tags.search_mode, SearchMode::Describe);
        assert!(app.tags.semantic.resolved);
    }
    for text in ["3", "3d", "3d abstract"] {
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(text.into())));
        assert_eq!(app.tags.search_mode, SearchMode::Describe);
        assert_eq!(app.tags.semantic.search, text);
    }
    assert!(!app.tags.semantic.resolved);
}

#[test]
fn free_form_query_stays_semantic() {
    let mut matching = wall("matching.png", "static", 1, 0);
    matching["tags"] = json!("woman,art,animal,ocean");
    let mut with_people = wall("with-people.png", "static", 2, 0);
    with_people["tags"] = json!("woman,art,animal,ocean,people");
    let mut unrelated = wall("unrelated.png", "static", 3, 0);
    unrelated["tags"] = json!("city,night");
    let mut app = test_app();
    app.tags.search_mode = SearchMode::Describe;
    seed(&mut app, &[matching, with_people, unrelated]);

    let _ = update(
        &mut app,
        Message::Tag(TagMsg::QueryInput(String::from(
            "women drawing animals by the sea with no people",
        ))),
    );

    assert!(app.library_session.filters.tags.is_empty());
    assert_eq!(app.library_session.filtered.len(), 3);
    let generation = app.tags.semantic.generation;
    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation,
        keys: vec![
            String::from("matching.png"),
            String::from("with-people.png"),
            String::from("unrelated.png"),
        ],
        exclusions: vec![String::from("people")],
        query_ms: 7.5,
        search_ms: 0.5,
        error: None,
    });
    assert_eq!(filtered_names(&app), ["matching.png", "unrelated.png"]);
}

#[test]
fn tag_search_controls_set_state() {
    let mut app = test_app();
    let _ = update(&mut app, Message::Tag(TagMsg::MatchMode(true)));
    let _ = update(&mut app, Message::Tag(TagMsg::SortAz(true)));
    let _ = update(&mut app, Message::Tag(TagMsg::ToggleMatchingTags));
    assert!(app.library_session.filters.tags_match_any);
    assert!(app.tags.sort_az);
    assert!(app.tags.matching_tags_open);

    let _ = update(&mut app, Message::Tag(TagMsg::MatchMode(false)));
    let _ = update(&mut app, Message::Tag(TagMsg::SortAz(false)));
    let _ = update(&mut app, Message::Tag(TagMsg::ToggleMatchingTags));
    assert!(!app.library_session.filters.tags_match_any);
    assert!(!app.tags.sort_az);
    assert!(!app.tags.matching_tags_open);
}

#[test]
fn tag_search_skips_semantic() {
    let mut app = test_app();
    let mut sunset = wall("sunset.png", "static", 1, 0);
    sunset["tags"] = json!("sunset,orange");
    let mut forest = wall("forest.png", "static", 2, 0);
    forest["tags"] = json!("forest,green");
    seed(&mut app, &[sunset, forest]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("sun"))));

    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    assert_eq!(app.tags.tag_search, "sun");
    assert!(app.tags.semantic.search.is_empty());
    assert!(app.runtime_state.semantic.is_none());
    assert_eq!(
        app.tag_cloud_entries().iter().map(|entry| entry.tag.as_str()).collect::<Vec<_>>(),
        ["sunset"]
    );
}

#[test]
fn space_commits_backspace_removes_tokens() {
    let mut app = test_app();
    let mut beach = wall("beach.png", "static", 1, 0);
    beach["tags"] = json!("seagull,ocean");
    let mut lake = wall("lake.png", "static", 2, 0);
    lake["tags"] = json!("ocean");
    seed(&mut app, &[beach, lake]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagull"))));
    assert!(app.library_session.filters.tags.is_empty());

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagull "))));
    assert_eq!(app.library_session.filters.tags, ["seagull"]);
    assert!(app.tags.matching_tags_open);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagull oce"))));
    assert_eq!(app.library_session.filters.tags, ["seagull"]);
    assert!(app.tags.matching_tags_open);
    assert_eq!(
        app.tag_cloud_entries()
            .iter()
            .filter(|entry| !entry.selected && !entry.excluded)
            .map(|entry| entry.tag.as_str())
            .collect::<Vec<_>>(),
        ["ocean"]
    );

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagull ocean "))));
    assert_eq!(app.library_session.filters.tags, ["seagull", "ocean"]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagull ocea"))));
    assert_eq!(app.library_session.filters.tags, ["seagull"]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("seagul"))));
    assert!(app.library_session.filters.tags.is_empty());
}

#[test]
fn extra_space_keeps_combinations_visible() {
    let mut app = test_app();
    let mut mountain_ocean = wall("coast.png", "static", 1, 0);
    mountain_ocean["tags"] = json!("mountain,ocean");
    let mut mountain_forest = wall("forest.png", "static", 2, 0);
    mountain_forest["tags"] = json!("mountain,forest");
    seed(&mut app, &[mountain_ocean, mountain_forest]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain "))));
    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain  "))));
    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain "))));

    assert_eq!(app.library_session.filters.tags, ["mountain"]);
    assert!(app.tags.matching_tags_open);
    let entries = app.tag_cloud_entries();
    let combinations: Vec<&str> = entries
        .iter()
        .filter(|entry| !entry.selected && !entry.excluded)
        .map(|entry| entry.tag.as_str())
        .collect();
    assert_eq!(combinations, ["forest", "ocean"]);
}

#[test]
fn tab_completion_preserves_other_tags() {
    let mut app = test_app();
    let mut landscape = wall("landscape.png", "static", 1, 0);
    landscape["tags"] = json!("mountain,ocean,forest");
    seed(&mut app, &[landscape]);
    app.tags.cloud_open = true;

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain "))));
    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain oce"))));
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    assert_eq!(app.library_session.filters.tags, ["mountain", "ocean"]);
    assert_eq!(app.tags.tag_search, "mountain ocean ");

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("mountain ocean for"))));
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    assert_eq!(app.library_session.filters.tags, ["mountain", "ocean", "forest"]);

    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("ocean"), false)));
    assert_eq!(app.library_session.filters.tags, ["mountain", "forest"]);
    assert_eq!(app.tags.tag_search, "mountain forest ");
}

#[test]
fn file_name_search() {
    let mut naruto = wall("art/Naruto_Dark-Forest.png", "static", 1, 0);
    naruto["tags"] = json!("sunset");
    let mut forest = wall("forest.png", "static", 2, 0);
    forest["tags"] = json!("sunset");
    let mut app = test_app();
    seed(&mut app, &[naruto, forest]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("f:\"dark fo"))));
    assert_eq!(filtered_names(&app), ["art/Naruto_Dark-Forest.png"]);
    assert_eq!(crate::app::tag_search_partial(&app.tags.tag_search), "");

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("-f:naruto sunset "))));
    assert_eq!(filtered_names(&app), ["forest.png"]);
    assert_eq!(app.library_session.filters.tags, ["sunset"]);

    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("f:art"))));
    assert_eq!(filtered_names(&app).len(), 0);
    let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("f:"))));
    assert_eq!(filtered_names(&app).len(), 2);
}

#[test]
fn enter_skips_filter_terms() {
    let mut item = wall("sunset.png", "static", 1, 0);
    item["tags"] = json!("sunset");
    item["width"] = json!(1920);
    item["height"] = json!(1080);
    let mut app = test_app();
    seed(&mut app, &[item]);
    app.tags.cloud_open = true;

    for text in ["res:>=1920x1080", "f:\"sun", "f:sun ", "width:1920 |"] {
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from(text))));
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert!(app.library_session.filters.tags.is_empty(), "{text}");
        assert_eq!(app.tags.tag_search, text);
    }
}

#[test]
fn tag_click_mirrors_search_field() {
    let mut app = test_app();
    let mut beach = wall("beach.png", "static", 1, 0);
    beach["tags"] = json!("seagull,ocean");
    seed(&mut app, &[beach]);

    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("seagull"), false)));

    assert_eq!(app.library_session.filters.tags, ["seagull"]);
    assert_eq!(app.tags.tag_search, "seagull ");
}

#[test]
fn search_modes_keep_separate_text() {
    let mut app = test_app();
    app.tags.tag_search = String::from("forest");

    let _ = update(&mut app, Message::Tag(TagMsg::SearchMode(SearchMode::Describe)));
    assert_eq!(app.tags.search_mode, SearchMode::Describe);
    assert_eq!(app.tags.tag_search, "forest");
    app.tags.semantic.search = String::from("quiet lake at night");

    let _ = update(&mut app, Message::Tag(TagMsg::SearchMode(SearchMode::Tags)));
    assert_eq!(app.tags.search_mode, SearchMode::Tags);
    assert_eq!(app.tags.semantic.search, "quiet lake at night");
    assert!(app.runtime_state.semantic.is_none());
}

#[test]
fn settings_hide_tag_search() {
    let mut app = test_app();
    app.tags.cloud_open = true;
    app.tags.tag_search = String::from("sunset");
    assert!(super::view::tag_cloud_visible(app.tags.cloud_open, app.panels.settings.open, 1080.0));

    let _ = update(&mut app, Message::ToggleSettings);
    assert!(app.tags.cloud_open);
    assert_eq!(app.tags.tag_search, "sunset");
    assert!(!super::view::tag_cloud_visible(app.tags.cloud_open, app.panels.settings.open, 1080.0));

    let _ = update(&mut app, Message::ToggleSettings);
    assert!(super::view::tag_cloud_visible(app.tags.cloud_open, app.panels.settings.open, 1080.0));
    assert_eq!(app.tags.tag_search, "sunset");
}

#[test]
fn warmup_generation_dropped() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    app.tags.search_mode = SearchMode::Describe;
    let before = app.library_session.filtered.clone();

    app.apply_semantic_result(crate::infrastructure::semantic::SemanticResult {
        generation: u64::MAX,
        keys: vec![String::from("a.png")],
        exclusions: Vec::new(),
        query_ms: 8.0,
        search_ms: 0.7,
        error: None,
    });

    assert!(app.tags.semantic.ranked.is_empty());
    assert!(!app.tags.semantic.resolved);
    assert_eq!(app.library_session.filtered, before);
}

#[test]
fn close_tag_cloud_routes_overlay() {
    let mut app = test_app();
    seed(&mut app, &[wall("a.png", "static", 1, 0), wall("b.png", "static", 2, 0)]);
    let _ = update(&mut app, Message::OpenTagCloud);
    assert!(app.tags.cloud_open);
    app.tags.matching_tags_open = true;
    app.tags.semantic.search = String::from("sunset");
    app.tags.tag_search = String::from("sun");
    let _ = update(&mut app, Message::CloseTagCloud);
    assert!(!app.tags.cloud_open);
    assert!(!app.tags.matching_tags_open);
    assert!(app.tags.semantic.search.is_empty());
    assert!(app.tags.tag_search.is_empty());
    assert!(app.tags.semantic.ranked.is_empty());
    let dispatcher = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app/update/dispatcher.rs"),
    )
    .expect("read dispatcher.rs");
    assert!(!dispatcher.contains("cloud_open = false"));
}

fn ocean_app() -> App {
    let walls = ["ocean", "ocean", "oceanic,north,anime"].map(|tags| {
        let mut item = wall(&format!("{tags}.png"), "static", 1, 0);
        item["tags"] = json!(tags);
        item
    });
    let mut app = test_app();
    seed(&mut app, &walls);
    app.tags.cloud_open = true;
    app
}

#[test]
fn ghost_matches_exclusion() {
    for word in ["not", "no"] {
        let mut app = ocean_app();
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from("ocean "))));
        let text = format!("ocean {word} oce");
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(text.clone())));
        assert_eq!(ghost_shown(&app), format!("{text}an"), "{word}");
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert_eq!(app.library_session.filters.tags, ["-ocean"], "{word}");
    }
}

#[test]
fn negation_adds_nothing() {
    for text in ["not", "no", "not ", "ocean not ", "not a", "-ocean without"] {
        let mut app = ocean_app();
        let _ = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from(text))));
        let held = app.library_session.filters.tags.clone();
        assert_eq!(ghost_shown(&app), "", "{text}");
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert_eq!(app.library_session.filters.tags, held, "{text}");
        assert_eq!(app.tags.tag_search, text);
    }
}

fn sized_app(mode: &str) -> App {
    let walls = [("small.png", 1280, 720), ("large.png", 2560, 1440)].map(|(name, wide, tall)| {
        let mut item = wall(name, "static", 1, 0);
        item["tags"] = json!("night");
        item["width"] = json!(wide);
        item["height"] = json!(tall);
        item
    });
    let mut app = test_app();
    seed(&mut app, &walls);
    let _ = update(&mut app, Message::SetViewMode(String::from(mode)));
    app.tags.cloud_open = true;
    app
}

fn query(app: &mut App, text: &str) {
    let _ = update(app, Message::Tag(TagMsg::QueryInput(String::from(text))));
}

fn pause(app: &mut App, wait: std::time::Duration) {
    let at = app.runtime_state.clock.now() + wait;
    super::frame(app, at, 1280.0, 720.0);
}

fn shown(app: &App) -> Vec<String> {
    let mut names = filtered_names(app);
    names.sort();
    names
}

const EVERY: &[&str] = &["large.png", "small.png"];
const SWAP_FRAMES: usize = 120;
const CLOCK_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

#[test]
fn unfinished_value_waits() {
    for text in ["res:", "res:12", "res:1280x", "-dur:", "id:", "size:1m", "night width:"] {
        let mut app = sized_app("grid");
        query(&mut app, text);
        pause(&mut app, QUERY_DEBOUNCE);
        assert_eq!(shown(&app), EVERY, "{text}");
        assert!(app.library_session.filters.fields.chips().is_empty(), "{text}");
    }
}

#[test]
fn pause_applies_value() {
    let short = QUERY_DEBOUNCE.checked_sub(std::time::Duration::from_millis(1)).unwrap();
    for mode in ["grid", "crescents"] {
        for (text, before, after) in [
            ("width:1280", EVERY, &["small.png"][..]),
            ("-res:1280x720", EVERY, &["large.png"]),
            ("f:png height:720", EVERY, &["small.png"]),
            ("width:640 | width:2560", EVERY, &["large.png"]),
        ] {
            let mut app = sized_app(mode);
            query(&mut app, text);
            pause(&mut app, short);
            assert_eq!(shown(&app), before, "{mode} {text}");
            pause(&mut app, QUERY_DEBOUNCE);
            super::run_frames(&mut app, SWAP_FRAMES);
            assert_eq!(shown(&app), after, "{mode} {text}");
        }
    }
}

#[test]
fn finishing_applies_value() {
    let finish = Message::Tag(TagMsg::Autocomplete);
    for (text, key, after) in [
        ("width:1280 ", None, &["small.png"][..]),
        ("width:1280", Some(&finish), &["small.png"]),
        ("res:abc ", None, &[]),
        ("res:abc", Some(&finish), &[]),
    ] {
        let mut app = sized_app("grid");
        query(&mut app, text);
        if let Some(key) = key {
            let _ = update(&mut app, key.clone());
        }
        assert_eq!(shown(&app), after, "{text}");
        assert_eq!(app.tags.tag_search, text);
    }
}

#[test]
fn backspacing_keeps_wall() {
    let mut app = sized_app("grid");
    let full = "res:2560x1440 ";
    query(&mut app, full);
    for end in (0..full.len()).rev() {
        query(&mut app, &full[..end]);
        assert_eq!(app.filtered_indices().len(), 1, "{}", &full[..end]);
    }
    pause(&mut app, QUERY_DEBOUNCE);
    assert!(app.library_session.filters.fields.is_empty());
}

#[test]
fn stale_value_dropped() {
    for discard in [
        Message::Tag(TagMsg::QueryInput(String::from("night"))),
        Message::Tag(TagMsg::SearchMode(SearchMode::Describe)),
        Message::ClearTags,
        Message::OpenTagCloud,
    ] {
        let mut app = sized_app("grid");
        query(&mut app, "width:1280");
        let _ = update(&mut app, discard.clone());
        pause(&mut app, QUERY_DEBOUNCE);
        assert!(app.library_session.filters.fields.is_empty(), "{discard:?}");
        assert!(app.tags.value_due().is_none(), "{discard:?}");
    }
}

#[test]
fn click_finishes_value() {
    let mut app = sized_app("grid");
    query(&mut app, "width:1280");
    let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("night"), false)));
    assert_eq!(app.tags.tag_search, "night width:1280 ");
    assert_eq!(shown(&app), ["small.png"]);
}

#[test]
fn timer_only_pending() {
    for (text, armed) in [("f:sm", false), ("night ", false), ("res:12", false), ("width:12", true)]
    {
        let mut app = sized_app("grid");
        query(&mut app, text);
        assert_eq!(app.tags.value_due().is_some(), armed, "{text}");
        pause(&mut app, QUERY_DEBOUNCE);
        assert!(app.tags.value_due().is_none(), "{text}");
    }
}

#[test]
fn clock_delivers_value() {
    let mut app = sized_app("grid");
    app.scene.viewport = (1280.0, 720.0);
    let mut now = std::time::Instant::now();
    super::tick_frames(&mut app, &mut now, SWAP_FRAMES);
    let (wake, mut woken) = futures_channel::mpsc::unbounded();
    app.runtime_state.frame_clock = crate::infrastructure::runtime::FrameClock::start(wake);

    query(&mut app, "width:1280");
    super::tick_frames(&mut app, &mut now, 1);
    let limit = std::time::Instant::now() + CLOCK_LIMIT;
    while app.tags.value_due().is_some() {
        assert!(std::time::Instant::now() < limit, "no wake");
        match woken.try_recv() {
            Ok(wake) => {
                let _ = update(&mut app, Message::Daemon(wake));
                app.runtime_state.frame_clock.acknowledge_redraw();
            }
            Err(_) => std::thread::yield_now(),
        }
    }
    super::run_frames(&mut app, SWAP_FRAMES);
    assert_eq!(shown(&app), ["small.png"]);
}

fn described_app() -> App {
    let mut scene = wall("Scene", "we", 1, 0);
    scene["key"] = json!("we:1234567890");
    let mut app = test_app();
    seed(&mut app, &[scene, wall("Other", "static", 2, 0)]);
    app.tags.search_mode = SearchMode::Describe;
    app.tags.cloud_open = true;
    app
}

#[test]
fn described_id_waits() {
    let finish = Message::Tag(TagMsg::Autocomplete);
    for key in [None, Some(&finish)] {
        let mut app = described_app();
        for text in ["1", "123", "id:", "id:1", "id:12345", "workshop:1234567890", "1234567890"] {
            query(&mut app, text);
            assert_eq!(shown(&app), ["Other", "Scene"], "{text}");
        }
        match key {
            Some(key) => {
                let _ = update(&mut app, key.clone());
            }
            None => pause(&mut app, QUERY_DEBOUNCE),
        }
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), ["Scene"], "{key:?}");
    }
}

#[test]
fn described_id_cancels() {
    let mut app = described_app();
    query(&mut app, "sunset");
    let stale = app.tags.semantic.generation;
    query(&mut app, "1");
    assert_ne!(app.tags.semantic.generation, stale);
    assert!(!app.tags.semantic.pending);
}

fn settled_app(text: &str) -> App {
    let mut app = sized_app("grid");
    query(&mut app, text);
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    super::run_frames(&mut app, SWAP_FRAMES);
    app
}

#[test]
fn edit_keeps_values() {
    for (from, to) in [
        ("width:2560 night", "width:256 night"),
        ("width:2560 night ", "width:256 night "),
        ("width:2560 ", "width:250 "),
        ("width:2560 height:1440", "width:256 height:1440"),
        ("night ", "res: night "),
    ] {
        let mut app = settled_app(from);
        let before = shown(&app);
        query(&mut app, to);
        super::run_frames(&mut app, 1);
        assert!(!app.filtered_indices().is_empty(), "{to}");
        assert_eq!(shown(&app), before, "{to}");
    }
}

#[test]
fn pause_skips_invalid() {
    for (from, to, after, chips) in [
        ("night ", "res: night ", EVERY, 0),
        ("width:2560 night ", "width: night ", EVERY, 0),
        ("res:abc ", "res:abc x", &[], 1),
    ] {
        let mut app = settled_app(from);
        query(&mut app, to);
        pause(&mut app, QUERY_DEBOUNCE);
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), after, "{to}");
        assert_eq!(app.library_session.filters.fields.chips().len(), chips, "{to}");
    }
}

#[test]
fn names_stay_live() {
    let mut app = settled_app("width:1280 ");
    query(&mut app, "width:128 f:png");
    let chips: Vec<String> =
        app.library_session.filters.fields.chips().into_iter().map(|chip| chip.label).collect();
    assert_eq!(chips, ["width:1280", "f:png"]);
}

#[test]
fn mixed_or_keeps_name() {
    for (text, held, after) in
        [("f:small | width:2560", &["small.png"][..], EVERY), ("f:small | f:large", EVERY, EVERY)]
    {
        let mut app = settled_app("f:small ");
        query(&mut app, text);
        super::run_frames(&mut app, 1);
        assert_eq!(shown(&app), held, "{text}");
        pause(&mut app, QUERY_DEBOUNCE);
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), after, "{text}");
    }
}

#[test]
fn click_keeps_unfinished() {
    for text in ["res:", "res:12"] {
        let mut app = sized_app("grid");
        query(&mut app, text);
        let _ = update(&mut app, Message::Tag(TagMsg::CloudClick(String::from("night"), false)));
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), EVERY, "{text}");
        assert_eq!(app.tags.tag_search, format!("night {text}"));
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        super::run_frames(&mut app, SWAP_FRAMES);
        assert!(shown(&app).is_empty(), "{text}");
    }
}

#[test]
fn described_id_never_searched() {
    for text in ["1234567890", "id:1234567890"] {
        let mut app = described_app();
        query(&mut app, text);
        pause(&mut app, QUERY_DEBOUNCE);
        app.request_semantic_search();
        let _ = update(&mut app, Message::Tag(TagMsg::SearchMode(SearchMode::Tags)));
        let _ = update(&mut app, Message::Tag(TagMsg::SearchMode(SearchMode::Describe)));
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), ["Scene"], "{text}");
        assert!(app.tags.semantic.resolved, "{text}");
    }
}

#[test]
fn numbered_words_searched() {
    let searched = |app: &App| app.tags.semantic.pending || app.tags.semantic.error.is_some();
    for text in [
        "cyberpunk 2077",
        "blade runner 2049",
        "3 girls",
        "a sunny workshop: tools",
        "the id: card",
        "or",
        "|",
        "or |",
    ] {
        let mut app = described_app();
        query(&mut app, text);
        assert!(searched(&app), "{text}");
        pause(&mut app, QUERY_DEBOUNCE);
        super::run_frames(&mut app, SWAP_FRAMES);
        assert_eq!(shown(&app), ["Other", "Scene"], "{text}");
        let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
        assert!(searched(&app), "{text}");
        assert!(!app.tags.semantic.resolved, "{text}");
    }
}

#[test]
fn held_id_survives_refresh() {
    let mut app = described_app();
    query(&mut app, "id:1234567890");
    app.request_semantic_search();
    assert!(!app.tags.semantic.pending);
    assert!(app.tags.value_due().is_some());
    pause(&mut app, QUERY_DEBOUNCE);
    super::run_frames(&mut app, SWAP_FRAMES);
    assert_eq!(shown(&app), ["Scene"]);
}

fn worded_app() -> App {
    let walls = ["night", "night,cat", "night,forest"].map(|tags| {
        let mut item = wall(&format!("{tags}.png"), "static", 1, 0);
        item["tags"] = json!(tags);
        item
    });
    let mut app = test_app();
    seed(&mut app, &walls);
    app.tags.cloud_open = true;
    app
}

fn tags(app: &App) -> Vec<String> {
    let mut tags = app.library_session.filters.tags.clone();
    tags.sort();
    tags
}

#[test]
fn mid_edit_adds_nothing() {
    let mut app = worded_app();
    query(&mut app, "night ");
    for text in ["c night ", "ca night ", "cat night "] {
        query(&mut app, text);
        assert_eq!(tags(&app), ["night"], "{text}");
    }
    query(&mut app, "cat  night ");
    assert_eq!(tags(&app), ["cat", "night"]);
}

#[test]
fn enter_adds_mid_word() {
    let mut app = worded_app();
    for text in ["night ", "c night ", "ca night ", "cat night "] {
        query(&mut app, text);
    }
    let _ = update(&mut app, Message::Tag(TagMsg::Autocomplete));
    assert_eq!(tags(&app), ["cat", "night"]);
}

#[test]
fn deleting_only_removes() {
    for (from, typed, to, left) in [
        ("night forest ", "night forest ", "night fores", &["night"][..]),
        ("night forest ", "night forest ", "night forest", &["forest", "night"]),
        ("night forest ", "night forest", "night forests", &["forest", "night"]),
        ("night ", "night catx", "night cat", &["night"]),
    ] {
        let mut app = worded_app();
        query(&mut app, from);
        query(&mut app, typed);
        query(&mut app, to);
        assert_eq!(tags(&app), left, "{to}");
    }
}

fn operates(task: iced::Task<Message>) -> bool {
    use iced::futures::{FutureExt, StreamExt};
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return false;
    };
    while let Some(Some(action)) = stream.next().now_or_never() {
        if matches!(action, iced_runtime::Action::Widget(_)) {
            return true;
        }
    }
    false
}

#[test]
fn typing_leaves_cursor() {
    let mut app = sized_app("grid");
    for text in ["w", "width:128", "width:1280 ", "night width:1280 "] {
        let task = update(&mut app, Message::Tag(TagMsg::QueryInput(String::from(text))));
        assert!(!operates(task), "{text}");
    }
}

#[test]
fn actions_refocus_field() {
    let mut app = sized_app("grid");
    for message in [
        Message::Tag(TagMsg::CloudClick(String::from("night"), false)),
        Message::Tag(TagMsg::Autocomplete),
        Message::ClearTags,
    ] {
        assert!(operates(update(&mut app, message.clone())), "{message:?}");
    }
}
