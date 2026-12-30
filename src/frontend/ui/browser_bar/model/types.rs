#[derive(Clone)]
#[cfg_attr(test, derive(Debug))]
pub enum BrowserAct {
    Close,
    Label,
    MaxDuration(&'static str),
    CatalogFilter(&'static str, String),
}
