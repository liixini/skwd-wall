use crate::app::scene::SceneCore;
use crate::contracts::preview::UploadQueue;
use crate::contracts::rendering::{SharedCompiler, SharedFeed};
use crate::infrastructure::preview::DecodePool;
use crate::rendering::scene::atlas::AtlasMap;

pub(crate) struct PreviewResources {
    pub(crate) decoder: DecodePool,
    pub(crate) uploads: UploadQueue,
    pub(crate) feed: SharedFeed,
    pub(crate) compiler: SharedCompiler,
    pub(crate) atlas: Option<AtlasMap>,
    pub(crate) decoder_was_busy: bool,
    pub(crate) render_loop_active: bool,
}

impl PreviewResources {
    pub(crate) fn new(decoder: DecodePool, uploads: UploadQueue, compiler: SharedCompiler) -> Self {
        Self {
            decoder,
            uploads,
            feed: SharedFeed::default(),
            compiler,
            atlas: None,
            decoder_was_busy: false,
            render_loop_active: false,
        }
    }
}

impl PreviewResources {
    pub(crate) fn carry_atlas(
        &mut self,
        scene: &SceneCore,
        count: usize,
        moved: impl Fn(u32) -> Option<u32>,
    ) {
        let atlas = self.atlas.get_or_insert_with(|| AtlasMap::new(count.max(1)));
        atlas.hold(scene.outgoing());
        atlas.carry(count, |idx| moved(idx as u32).map(|idx| idx as usize));
        self.decoder.reset();
    }
}
