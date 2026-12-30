use std::path::Path;
use std::time::Duration;

use crate::contracts::rendering::{Colour, Pixels, Planes};

pub struct Frame<P> {
    pub picture: P,
    pub at: Duration,
    pub blend: f32,
}

impl<P: Planes> Planes for Frame<P> {
    fn size(&self) -> [u32; 2] {
        self.picture.size()
    }

    fn pixels(&self) -> Pixels<'_> {
        self.picture.pixels()
    }

    fn colour(&self) -> Colour {
        self.picture.colour()
    }
}

pub trait Clip: 'static {
    type Picture: Planes + 'static;
    type Error: std::fmt::Display;

    fn estimated_bytes(&self) -> usize {
        0
    }
    fn hardware(&self) -> bool;
    fn shared(&self) -> bool {
        false
    }
    fn period(&self) -> Duration;
    fn transfer(&self) -> Duration;
    fn limit(&mut self, fps: u32);
    fn restart(&mut self, start: Duration) -> Result<Frame<Self::Picture>, Self::Error>;
    fn rewind(&mut self) -> Result<(), Self::Error>;
    fn next(&mut self) -> Result<Option<Frame<Self::Picture>>, Self::Error>;
}

pub type Opened<C> = (C, Frame<<C as Clip>::Picture>);

pub trait Source: Send + 'static {
    type Clip: Clip;

    fn open(
        &mut self,
        path: &Path,
        start: Duration,
    ) -> Result<Opened<Self::Clip>, <Self::Clip as Clip>::Error>;

    fn demote(&mut self) {}
}
