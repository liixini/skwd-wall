use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use paper_control::VideoStart;
use paper_geom::{Background, FillMode};

use super::video::DeviceFrame;
use super::yuv::Colour;

pub struct Plane<'a> {
    pub bytes: &'a [u8],
    pub stride: u32,
}

pub enum Pixels<'a> {
    Memory { luma: Plane<'a>, chroma: Plane<'a> },
    Device(&'a dyn DeviceFrame),
}

pub trait Planes: Send + Sync {
    fn size(&self) -> [u32; 2];
    fn pixels(&self) -> Pixels<'_>;
    fn colour(&self) -> Colour;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLayout {
    pub size: [u32; 2],
    pub fill: FillMode,
    pub background: Background,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub bounds: (i32, i32, u32, u32),
    pub output: (i32, i32, u32, u32),
}

impl FrameLayout {
    pub fn crop(&self, [width, height]: [u32; 2]) -> [u32; 4] {
        if let Some(span) = self.span {
            return span.crop([width, height]);
        }
        if self.fill == FillMode::Stretch {
            return [0, 0, width, height];
        }
        let [screen, high] = self.size;
        let (x, y, columns, rows) = paper_geom::fill_crop_rect(width, height, screen, high);
        [x, y, columns, rows]
    }
}

pub fn placed(fill: FillMode, span: Option<Span>) -> bool {
    fill != FillMode::Span || span.is_some()
}

impl Span {
    pub fn crop(self, [width, height]: [u32; 2]) -> [u32; 4] {
        let (x, y, columns, rows) =
            paper_geom::span_crop_rect(width, height, self.bounds, self.output);
        [x, y, columns, rows]
    }
}

pub struct FramePicture {
    pub id: u64,
    pub blend: f32,
    planes: Mutex<Option<Arc<dyn Planes>>>,
}

impl FramePicture {
    pub fn new(id: u64, planes: Arc<dyn Planes>, blend: f32) -> Self {
        Self { id, blend, planes: Mutex::new(Some(planes)) }
    }

    pub fn live(id: u64) -> Self {
        Self { id, blend: 1.0, planes: Mutex::new(None) }
    }

    pub fn take(&self) -> Option<Arc<dyn Planes>> {
        self.planes.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

impl std::fmt::Debug for FramePicture {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "frame {}", self.id)
    }
}

pub const FEED_LAG: Duration = Duration::from_millis(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canvas {
    Layer(u32),
    Bake(u32),
    Card,
    Outgoing,
}

pub struct LiveFrame {
    pub token: u64,
    pub planes: Arc<dyn Planes>,
    pub blend: f32,
    pub at: Duration,
}

#[derive(Debug)]
pub struct Lane {
    pub token: u64,
    pub canvas: Canvas,
    pub frame: Option<LiveFrame>,
    pub next: Option<Instant>,
    pub shown: Option<VideoStart>,
}

#[derive(Debug, Default)]
pub struct Feed {
    pub lanes: Vec<Lane>,
}

impl Feed {
    pub fn redraw_at(&self, now: Instant) -> Option<Instant> {
        let due = self.lanes.iter().map(|lane| lane.next.filter(|next| *next > now).unwrap_or(now));
        due.min().map(|due| due + FEED_LAG)
    }

    pub fn stop(&mut self, keep: impl Fn(u64) -> bool) -> bool {
        let held = self.lanes.len();
        self.lanes.retain(|lane| keep(lane.token));
        self.lanes.len() != held
    }

    pub fn route(&mut self, token: u64, canvas: Canvas) -> &mut Lane {
        self.lanes.retain(|lane| lane.token == token || lane.canvas != canvas);
        let at = self.lanes.iter().position(|lane| lane.token == token).unwrap_or_else(|| {
            self.lanes.push(Lane { token, canvas, frame: None, next: None, shown: None });
            self.lanes.len() - 1
        });
        let lane = &mut self.lanes[at];
        lane.canvas = canvas;
        lane
    }

    pub fn lane(&mut self, token: u64) -> Option<&mut Lane> {
        self.lanes.iter_mut().find(|lane| lane.token == token)
    }

    pub fn showed(&mut self, token: u64, at: Duration, anchor_ms: u64) {
        if let Some(lane) = self.lane(token) {
            lane.shown =
                Some(VideoStart { start_ms: at.as_millis() as u64, anchor_ms: Some(anchor_ms) });
        }
    }

    pub fn card_shown(&self) -> Option<u64> {
        self.lanes
            .iter()
            .find(|lane| lane.canvas == Canvas::Card && lane.shown.is_some())
            .map(|lane| lane.token)
    }

    pub fn shown(&self, token: u64) -> Option<VideoStart> {
        self.lanes.iter().find(|lane| lane.token == token).and_then(|lane| lane.shown)
    }
}

impl std::fmt::Debug for LiveFrame {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "live frame {}", self.token)
    }
}

pub type SharedFeed = Arc<Mutex<Feed>>;

#[cfg(test)]
#[path = "footage_tests.rs"]
mod tests;
