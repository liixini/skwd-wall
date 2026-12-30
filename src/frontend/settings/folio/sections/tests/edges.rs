use iced::advanced::widget::{Operation, operation};
use iced::{Rectangle, Vector};

use crate::frontend::settings::{page_keys, settings_reading_id};
use crate::frontend::ui::rtl;
use crate::i18n::{capitals, tr};

use super::super::{BODY, LABEL_ID_PREFIX, section_widget_id};
use super::{SCREEN, UI_FONT, capture_in, fit_states, live_source, owner, pin_language};

const TOUCH: f32 = 1.0;
const OVERVIEW: &str = "settings-overview-title";
const INDEX_TITLE: &str = "settings-index-title";

#[derive(Default)]
struct Placed {
    reading: Rectangle,
    boxes: Vec<(String, Rectangle)>,
    texts: Vec<(String, Rectangle)>,
}

impl Operation for Placed {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&iced::widget::Id>, bounds: Rectangle) {
        if id == Some(&settings_reading_id()) {
            self.reading = bounds;
        }
        self.boxes.extend(id.map(|id| (format!("{id:?}"), bounds)));
    }

    fn text(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle, text: &str) {
        self.texts.push((text.to_string(), bounds));
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        bounds: Rectangle,
        _content: Rectangle,
        _translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        if id == Some(&settings_reading_id()) {
            self.reading = bounds;
        }
    }
}

fn start_gap(outer: Rectangle, inner: Rectangle) -> f32 {
    if rtl() { outer.x + outer.width - inner.x - inner.width } else { inner.x - outer.x }
}

fn holds(outer: Rectangle, inner: Rectangle) -> bool {
    outer.contains(inner.center())
}

impl Placed {
    fn within(&self, outer: Rectangle) -> impl Iterator<Item = &(String, Rectangle)> {
        self.texts
            .iter()
            .filter(move |(text, inner)| !text.trim().is_empty() && holds(outer, *inner))
    }

    fn unfooted(&self, sections: &[super::Section], open: Option<super::SectionId>) -> Vec<String> {
        sections
            .iter()
            .filter(|section| !section.fold || open == Some(section.id))
            .filter_map(|section| section.foot.as_ref())
            .filter(|foot| !self.texts.iter().any(|(text, _)| text == *foot))
            .map(|foot| format!("foot {foot:?}"))
            .collect()
    }

    fn strays(&self, sections: &[super::Section]) -> Vec<String> {
        let mut strays = Vec::new();
        let mut check = |what: &str, text: &str, gap: f32| {
            if gap.abs() > TOUCH {
                strays.push(format!("{what} {text:?} {gap:.1}"));
            }
        };
        let above = Rectangle { y: 0.0, height: self.reading.y, ..self.reading };
        let crumb = self.within(above).find(|(text, _)| text == tr(OVERVIEW)).expect("crumb");
        check("crumb", &crumb.0, start_gap(self.reading, crumb.1));
        for (name, outer) in &self.boxes {
            if name.contains(LABEL_ID_PREFIX) {
                for (text, inner) in self.within(*outer) {
                    check("row", text, start_gap(*outer, *inner));
                }
            }
        }
        let [_, end, _, start] = BODY.heading_padding;
        let inset = if rtl() { end } else { start };
        for section in sections {
            let id = format!("{:?}", section_widget_id(section.id));
            let title = capitals(&section.title);
            for (_, outer) in self.boxes.iter().filter(|(name, _)| *name == id) {
                let heading = self
                    .within(*outer)
                    .filter(|(text, _)| *text == title)
                    .min_by(|one, two| one.1.y.total_cmp(&two.1.y));
                if let Some((text, inner)) = heading {
                    check("heading", text, start_gap(*outer, *inner) - inset);
                }
            }
        }
        let index = Rectangle {
            x: if rtl() { self.reading.x + self.reading.width } else { 0.0 },
            y: 0.0,
            width: if rtl() { SCREEN.width } else { self.reading.x },
            height: SCREEN.height,
        };
        let title = self.within(index).find(|(text, _)| text == tr(INDEX_TITLE)).expect("index");
        let note = self.texts.iter().position(|(text, _)| *text == title.0).expect("title") + 1;
        check("index note", &self.texts[note].0, start_gap(title.1, self.texts[note].1));
        let rail: Vec<_> = crate::frontend::settings::pages::CATEGORIES
            .iter()
            .filter_map(|category| self.within(index).find(|(text, _)| text == tr(category.title)))
            .collect();
        for (text, inner) in &rail {
            check("rail", text, start_gap(rail[0].1, *inner));
        }
        strays
    }
}

#[test]
#[ignore = "offscreen layout probe of every page in both directions"]
fn start_edges_touch() {
    let _renderer = crate::frontend::headless::share(UI_FONT);
    let mut strays = Vec::new();
    for tag in ["en-US", "ar-SA", "ur-PK", "fa-IR"] {
        let language =
            crate::i18n::LANGUAGES.iter().find(|language| language.tag == tag).expect("tag");
        pin_language(Some(tag));
        crate::shell::use_bundled_fonts(language.script);
        for place in page_keys() {
            for fit in fit_states(owner(place)) {
                let live = fit.live();
                let values = std::collections::HashMap::new();
                let sections = live_source(&fit.cfg, &values, &live).place(place).sections;
                let folds =
                    sections.iter().filter(|section| section.fold && section.foot.is_some());
                for open in std::iter::once(None).chain(folds.map(|section| Some(section.id))) {
                    let shot = super::Shot {
                        place,
                        cfg: &fit.cfg,
                        open,
                        pop: None,
                        edit: None,
                        weather: fit.weather.as_ref(),
                    };
                    let mut placed = Placed::default();
                    capture_in(SCREEN, &shot, &live, None, &mut [&mut placed]);
                    let mut found = placed.unfooted(&sections, open);
                    if open.is_none() {
                        found.extend(placed.strays(&sections));
                    }
                    let named = found.iter().map(|row| format!("{tag} {place} {} {row}", fit.name));
                    strays.extend(named);
                }
            }
        }
    }
    pin_language(None);
    assert!(strays.is_empty(), "{} strays {:#?}", strays.len(), &strays[..strays.len().min(60)]);
}
