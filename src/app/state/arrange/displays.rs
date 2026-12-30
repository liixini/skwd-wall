use skwd_config::picker_layout::Size;

pub(in crate::app) struct OutputReview {
    pub viewport: Size,
}

#[derive(Default)]
pub(in crate::app) struct OutputRefresh {
    pub request: u64,
    pub action: Option<crate::frontend::arrange::ArrangeMsg>,
    pub document: Option<serde_json::Value>,
    pub ready: bool,
}
