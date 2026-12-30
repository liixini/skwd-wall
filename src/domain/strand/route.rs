use super::layout::{MARGIN, thread_y};

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub lane: f32,
    pub margin: f32,
    pub spans: Vec<[f32; 2]>,
    pub dock: Vec<[f32; 2]>,
}

impl Route {
    pub fn rest(height: f32, spans: Vec<[f32; 2]>) -> Self {
        Self { lane: thread_y(height), margin: MARGIN, spans, dock: Vec::new() }
    }
}
