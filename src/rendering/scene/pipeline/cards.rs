use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use crate::contracts::rendering::Compiler;
use crate::rendering::programs::Program;

type Built = Result<wgpu::RenderPipeline, String>;

pub(super) struct Recipe {
    pub(super) device: wgpu::Device,
    pub(super) format: wgpu::TextureFormat,
}

pub(super) enum CardPipeline {
    Waiting(Recipe),
    Compiling(Mutex<Receiver<Built>>),
    Ready(wgpu::RenderPipeline),
    Failed,
}

impl CardPipeline {
    pub(super) fn ready(&self) -> Option<&wgpu::RenderPipeline> {
        match self {
            Self::Ready(pipeline) => Some(pipeline),
            _ => None,
        }
    }

    pub(super) fn advance(&mut self, compiler: &dyn Compiler) {
        let state = match std::mem::replace(self, Self::Failed) {
            Self::Waiting(recipe) => Self::Compiling(Mutex::new(spawn(recipe, compiler))),
            state => state,
        };
        *self = match state {
            Self::Compiling(built) => settle(built),
            state => state,
        };
    }
}

fn settle(mut built: Mutex<Receiver<Built>>) -> CardPipeline {
    let received = built.get_mut().unwrap_or_else(PoisonError::into_inner).try_recv();
    match received {
        Ok(Ok(pipeline)) => CardPipeline::Ready(pipeline),
        Ok(Err(error)) => {
            log::error!("scene: card pipeline failed: {error}");
            CardPipeline::Failed
        }
        Err(TryRecvError::Empty) => CardPipeline::Compiling(built),
        Err(TryRecvError::Disconnected) => {
            log::error!("scene: card pipeline compile never ran");
            CardPipeline::Failed
        }
    }
}

fn spawn(recipe: Recipe, compiler: &dyn Compiler) -> Receiver<Built> {
    let (sender, built) = mpsc::channel();
    compiler.compile(Box::new(move || {
        let started = Instant::now();
        let pipeline = build(&recipe);
        let outcome = pipeline.as_ref().map(|_| ()).map_err(Clone::clone);
        if outcome.is_ok() {
            log::info!("scene: card pipeline ready in {} ms", started.elapsed().as_millis());
        }
        let _ = sender.send(pipeline);
        outcome
    }));
    built
}

fn build(recipe: &Recipe) -> Built {
    check(recipe)?;
    Ok(Program::Cards.create(&recipe.device, recipe.format))
}

fn check(recipe: &Recipe) -> Result<(), String> {
    let features = recipe.format.guaranteed_format_features(recipe.device.features());
    let drawable = features.allowed_usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        && features.flags.contains(wgpu::TextureFormatFeatureFlags::BLENDABLE);
    if drawable { Ok(()) } else { Err(format!("{:?} cannot take blended cards", recipe.format)) }
}
