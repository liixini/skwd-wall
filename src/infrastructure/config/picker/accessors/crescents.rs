use crate::contracts::picker::{CrescentsExit, LighthousePreview};

use super::super::Config;

impl Config {
    pub fn crescents_preview(&self) -> LighthousePreview {
        LighthousePreview::from_key(&self.str_path(skwd_config::keys::selector::CRESCENTS_PREVIEW))
    }

    pub fn crescents_exit(&self) -> CrescentsExit {
        CrescentsExit::from_key(&self.str_path(skwd_config::keys::selector::CRESCENTS_EXIT))
    }
}
