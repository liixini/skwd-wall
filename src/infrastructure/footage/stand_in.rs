use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::clip::{Clip, Frame, Opened, Source};
use crate::contracts::rendering::{Colour, Pixels, Plane, Planes};

const SIDE: u32 = 2;
const LUMA: [u8; 4] = [16; 4];
const CHROMA: [u8; 2] = [128; 2];
const PERIOD: Duration = Duration::from_millis(33);
const LENGTH: Duration = Duration::from_millis(330);
const FFMPEG: &str = "ffmpeg";
const LAVFI_INPUT: [&str; 5] = ["-v", "error", "-f", "lavfi", "-i"];
const ONE_SECOND: [&str; 2] = ["-t", "1"];
pub const TURNING: &str = "color=c=red:s=32x16:r=12:d=1,format=rgb24,\
    drawbox=c=blue:t=fill:enable='gte(t,0.5)',scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
pub const TURNED: Duration = Duration::from_millis(750);

pub fn encode(dir: &Path, name: &str, graph: &str, args: &[&str]) -> PathBuf {
    let path = dir.join(name);
    let status = Command::new(FFMPEG)
        .args(LAVFI_INPUT)
        .arg(graph)
        .args(args)
        .args(ONE_SECOND)
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    path
}

pub struct StandIn;

pub struct Blank;

pub struct Still {
    at: Duration,
}

impl Planes for Blank {
    fn size(&self) -> [u32; 2] {
        [SIDE, SIDE]
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels::Memory {
            luma: Plane { bytes: &LUMA, stride: SIDE },
            chroma: Plane { bytes: &CHROMA, stride: SIDE },
        }
    }

    fn colour(&self) -> Colour {
        Colour::Bt709Limited
    }
}

impl Source for StandIn {
    type Clip = Still;

    fn open(&mut self, path: &Path, start: Duration) -> Result<Opened<Still>, &'static str> {
        if !path.is_file() {
            return Err("no file");
        }
        let mut clip = Still { at: start };
        let frame = clip.restart(start)?;
        Ok((clip, frame))
    }
}

impl Clip for Still {
    type Picture = Blank;
    type Error = &'static str;

    fn hardware(&self) -> bool {
        false
    }

    fn period(&self) -> Duration {
        PERIOD
    }

    fn transfer(&self) -> Duration {
        Duration::ZERO
    }

    fn limit(&mut self, _fps: u32) {}

    fn restart(&mut self, start: Duration) -> Result<Frame<Blank>, &'static str> {
        self.at = start;
        self.next()?.ok_or("past the end")
    }

    fn rewind(&mut self) -> Result<(), &'static str> {
        self.at = Duration::ZERO;
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Frame<Blank>>, &'static str> {
        if self.at >= LENGTH {
            return Ok(None);
        }
        let at = self.at;
        self.at += PERIOD;
        Ok(Some(Frame { picture: Blank, at, blend: 1.0 }))
    }
}
