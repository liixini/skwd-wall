pub(crate) fn tag_input_id() -> iced::widget::Id {
    iced::widget::Id::new("back-tag-input")
}

const CARD_TEXT_INPUT: &str = "back-transition-text";

pub(crate) fn card_text_input_id() -> iced::widget::Id {
    iced::widget::Id::new(CARD_TEXT_INPUT)
}

pub(crate) fn tag_query_id() -> iced::widget::Id {
    iced::widget::Id::new("tag-cloud-search")
}

pub(crate) fn mass_tag_input_id() -> iced::widget::Id {
    iced::widget::Id::new("mass-tag-input")
}

pub(crate) fn sync_library_search(
    tags: &[String],
    fields: &crate::domain::library::search::FieldQuery,
) -> String {
    let mut terms = tags.to_vec();
    let fields = fields.query_text();
    if !fields.is_empty() {
        terms.push(fields);
    }
    if terms.is_empty() { String::new() } else { format!("{} ", terms.join(" ")) }
}

pub(crate) fn tag_search_partial(query: &str) -> &str {
    if query.chars().last().is_some_and(char::is_whitespace) {
        return "";
    }
    match crate::domain::library::search::terms(query).last() {
        Some(term) if !crate::domain::library::search::is_query_term(term) => {
            term.trim_start_matches(crate::domain::library::search::EXCLUDE)
        }
        _ => "",
    }
}
