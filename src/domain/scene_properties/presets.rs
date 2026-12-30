use super::ScenePropertyValue;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkshopPreset {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScenePresets {
    pub local: Vec<String>,
    pub workshop: Vec<WorkshopPreset>,
    pub shared: Vec<(String, ScenePropertyValue)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pasted {
    Ready { text: String, count: usize },
    Empty,
    Unreadable,
    TooLong,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareText {
    pub json: String,
    pub base64: String,
}
