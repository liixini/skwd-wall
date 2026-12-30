use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::super::ipc::IpcMsg;

pub use wall_proto::picker_control::{CONTROLS_QUERY, FUNCTIONS_QUERY};

#[derive(Debug, Clone)]
pub enum Wake {
    Frame(Instant),
    Ipc(IpcMsg),
    Decoded,
    BrowserPreview {
        key: crate::contracts::browser::PreviewIdentity,
        generation: u64,
        size: crate::contracts::browser::PreviewSize,
        result: Result<crate::contracts::browser::PreviewFrames, String>,
    },
    SelfTest(u32),
    HudTick,
    Toggle,
    Hide,
    Command(String),
    Query(String, Reply),
    EffectSrc {
        card: usize,
        source: String,
        rgba: Arc<Vec<u8>>,
        w: u32,
        h: u32,
        original: [u32; 2],
    },
    Desk {
        source: String,
        rgba: Vec<u8>,
        size: [u32; 2],
    },
    Still {
        generation: u64,
        rgba: Vec<u8>,
        size: [u32; 2],
    },
    Display {
        source: String,
        rgba: Vec<u8>,
        size: [u32; 2],
    },
    Semantic(crate::infrastructure::semantic::SemanticResult),
    Desktop(Arc<crate::infrastructure::desktop::Desktop>),
    Mirror(
        u64,
        Result<Arc<crate::infrastructure::mirror::Picture>, crate::infrastructure::mirror::Miss>,
    ),
    Portrait(Instant, Option<Arc<crate::infrastructure::portrait::Portrait>>),
    Sharp(
        u32,
        crate::infrastructure::sharp::Lane,
        Option<Arc<crate::infrastructure::sharp::Source>>,
    ),
    Footage(u64),
    Shown(u64),
    Compiled(Result<(), String>),
    Graphics,
    WeAssets(crate::infrastructure::capabilities::AssetsKey, bool),
    Saved,
}

type ReplyFn = Box<dyn FnOnce(&str) + Send>;

#[derive(Clone)]
pub struct Reply(Arc<Mutex<Option<ReplyFn>>>);

impl Reply {
    pub fn new(func: ReplyFn) -> Self {
        Self(Arc::new(Mutex::new(Some(func))))
    }

    pub fn send(&self, response: &str) {
        if let Some(func) = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
        {
            func(response);
        }
    }
}

impl std::fmt::Debug for Reply {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Reply")
    }
}
