//! Where the on-screen bar has no window yet: Windows and macOS. Opening
//! it fails, and Gesit then says what it has to say in notifications, as it
//! does on a Linux desktop without X11.

use anyhow::{Result, bail};

use super::paint::{Area, Canvas, Rect};
use crate::config::Edge;
use crate::frames::Zone;

/// What the pointer did on the buttons of a question, with its place in the
/// window in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code, reason = "only a window makes these; the tests do too")]
pub enum Pointer {
    Moved(i16, i16),
    Left,
    Pressed(i16, i16),
    Released(i16, i16),
}

pub struct Bar {
    pub scale: f32,
}

impl Bar {
    pub fn open(_edge: Edge) -> Result<Self> {
        // Written as a choice so that the day one of these systems gets a
        // window, this is the line that changes.
        let supported = false;
        if supported {
            return Ok(Self { scale: 1.0 });
        }
        bail!("the on-screen bar is not on this system yet")
    }

    pub fn show(&mut self) -> Result<Zone> {
        bail!("the on-screen bar is not on this system yet")
    }

    pub fn scale_known(&self) -> bool {
        true
    }

    pub fn rescale(&mut self) -> Result<bool> {
        Ok(false)
    }

    pub fn hide(&mut self) -> Result<()> {
        Ok(())
    }

    pub fn is_shown(&self) -> bool {
        false
    }

    pub fn take_pointer(&self, _spots: &[Rect]) -> Result<()> {
        Ok(())
    }

    pub fn pointer(&self) -> Result<Vec<Pointer>> {
        Ok(Vec::new())
    }

    pub fn put(&self, _canvas: &Canvas, _area: Area) -> Result<()> {
        Ok(())
    }
}
