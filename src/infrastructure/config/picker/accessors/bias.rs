use crate::contracts::picker::{BiasExit, BiasOrigin, BiasSwap};

use super::super::Config;

impl Config {
    pub fn bias_swap(&self) -> BiasSwap {
        BiasSwap::from_key(&self.str_path(skwd_config::keys::selector::BIAS_SWAP))
    }

    pub fn bias_origin(&self) -> BiasOrigin {
        BiasOrigin::from_key(&self.str_path(skwd_config::keys::selector::BIAS_ORIGIN))
    }

    pub fn bias_exit(&self) -> BiasExit {
        BiasExit::from_key(&self.str_path(skwd_config::keys::selector::BIAS_EXIT))
    }
}
