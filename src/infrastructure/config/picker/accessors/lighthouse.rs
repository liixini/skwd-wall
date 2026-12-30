use crate::contracts::picker::{
    LighthouseEdge, LighthouseExit, LighthouseLook, LighthousePreview, LighthouseScroll,
    LighthouseSlices, LighthouseSwap,
};

use super::super::Config;

impl Config {
    pub fn lighthouse_edge(&self) -> LighthouseEdge {
        LighthouseEdge::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_EDGE))
    }

    pub fn lighthouse_slices(&self) -> LighthouseSlices {
        LighthouseSlices::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_SLICES))
    }

    pub fn lighthouse_scroll(&self) -> LighthouseScroll {
        LighthouseScroll::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_SCROLL))
    }

    pub fn lighthouse_exit(&self) -> LighthouseExit {
        LighthouseExit::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_EXIT))
    }

    pub fn lighthouse_look(&self) -> LighthouseLook {
        LighthouseLook::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_LOOK))
    }

    pub fn lighthouse_swap(&self) -> LighthouseSwap {
        LighthouseSwap::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_SWAP))
    }

    pub fn lighthouse_preview(&self) -> LighthousePreview {
        LighthousePreview::from_key(&self.str_path(skwd_config::keys::selector::LIGHTHOUSE_PREVIEW))
    }
}
