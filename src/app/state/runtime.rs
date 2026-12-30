use std::time::{Duration, Instant};

use futures_channel::mpsc::UnboundedSender;

use crate::infrastructure::observability::metrics::Metrics;
use crate::infrastructure::runtime::{FrameClock, Wake};

use super::DemoSession;

pub(crate) struct AppRuntimeState {
    pub(crate) picker_output: Option<String>,
    pub(crate) overlay: Option<iced::window::Id>,
    pub(crate) stashed: bool,
    pub(crate) input_released: bool,
    pub(crate) start_command: Option<String>,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) notice_handed: bool,
    pub(crate) metrics: Metrics,
    pub(crate) last_tick: Option<Instant>,
    pub(crate) next_animation_tick: Option<Instant>,
    pub(crate) animation_interval: Option<Duration>,
    pub(crate) demo: Option<DemoSession>,
    pub(crate) semantic: Option<crate::infrastructure::semantic::SemanticService>,
    pub(crate) frame_clock: FrameClock,
    pub(crate) wake_tx: UnboundedSender<Wake>,
    pub(crate) mirror: MirrorLink,
    pub(crate) sharp: Option<crate::infrastructure::sharp::Loader>,
    pub(crate) shelf: crate::infrastructure::sharp::Shelf,
    pub(crate) footage: Option<crate::infrastructure::footage::Player>,
    pub(crate) footage_start: crate::app::helpers::footage::Start,
    pub(crate) home: String,
    pub(crate) we_assets_env: Option<String>,
    pub(crate) we_assets: crate::infrastructure::capabilities::AssetsCache,
    pub(crate) studio_clock: Option<(Instant, crate::domain::studio::Mode)>,
    pub(crate) gpu: crate::app::helpers::gpu::GpuWatch,
    pub(crate) modals: crate::app::helpers::modal::Modals,
    pub(crate) upgrade: crate::app::helpers::upgrade::UpgradeWatch,
    pub(crate) layer_asking: bool,
    pub(crate) opened_on_applied: bool,
    pub(crate) clock: Clock,
}

#[derive(Default)]
pub(crate) struct Clock {
    pinned: Option<Instant>,
}

impl Clock {
    #[cfg(test)]
    pub(crate) fn pin(&mut self, at: Instant) {
        self.pinned = Some(at);
    }

    pub(crate) fn now(&self) -> Instant {
        self.pinned.unwrap_or_else(Instant::now)
    }

    pub(crate) fn frame(&mut self, sent_at: Instant) -> Instant {
        let now = self.now().max(sent_at);
        if self.pinned.is_some() {
            self.pinned = Some(now);
        }
        now
    }
}

pub(crate) struct MirrorLink {
    pub(crate) dir: Option<std::path::PathBuf>,
    pub(crate) feed: Option<crate::infrastructure::mirror::Feed>,
    pub(crate) requested: Option<String>,
    pub(crate) picked: Option<Pick>,
    pub(crate) unsent: Option<Unsent>,
    pub(crate) portrait: Option<std::sync::Arc<crate::infrastructure::portrait::Portrait>>,
}

pub(crate) struct Unsent {
    pub(crate) params: serde_json::Value,
    pub(crate) picked: Instant,
    pub(crate) due: Option<Instant>,
}

pub(crate) struct Pick {
    pub(crate) key: String,
    pub(crate) applied_key: String,
    pub(crate) path: String,
}

impl AppRuntimeState {
    pub(crate) fn new(frame_clock: FrameClock, wake_tx: UnboundedSender<Wake>) -> Self {
        Self {
            picker_output: None,
            overlay: None,
            stashed: false,
            input_released: false,
            start_command: None,
            toast: None,
            notice_handed: false,
            metrics: Metrics::new(),
            last_tick: None,
            next_animation_tick: None,
            animation_interval: None,
            demo: None,
            semantic: None,
            frame_clock,
            wake_tx,
            mirror: MirrorLink {
                dir: crate::infrastructure::runtime_file::directory(),
                feed: None,
                requested: None,
                picked: None,
                unsent: None,
                portrait: None,
            },
            sharp: None,
            shelf: crate::infrastructure::sharp::Shelf::default(),
            footage: None,
            footage_start: crate::app::helpers::footage::hardware,
            home: skwd_config::home(),
            we_assets_env: std::env::var(paper_control::we_project::WE_ASSETS_ENV).ok(),
            we_assets: crate::infrastructure::capabilities::AssetsCache::default(),
            studio_clock: None,
            gpu: crate::app::helpers::gpu::GpuWatch::new(),
            modals: crate::app::helpers::modal::Modals::default(),
            upgrade: crate::app::helpers::upgrade::UpgradeWatch::default(),
            layer_asking: false,
            opened_on_applied: false,
            clock: Clock::default(),
        }
    }

    pub(crate) fn overlay_output(&self) -> Option<String> {
        self.overlay.and_then(crate::shell::picker_output)
    }

    pub(crate) fn picker_output(&self) -> Option<String> {
        self.picker_output.clone().or_else(|| self.overlay_output())
    }
}
