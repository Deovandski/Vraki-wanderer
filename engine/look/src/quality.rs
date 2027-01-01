//! How much work a picture may be. The same things stand in it, finer or coarser.

use crate::{LINES, TAPS};

/// What a picture may cost: for a painter, and for what picks the triangles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quality {
    /// How many lines high the picture is. The page enlarges it with hard pixels.
    pub lines: usize,
    /// How much farther than usual one still sees the models themselves, and not their light ones or blocks.
    pub detail: f32,
    /// The most spots that a dot of the picture takes the mean of, where it covers more than one.
    pub taps: u8,
}

impl Quality {
    /// What everything was made for.
    pub const USUAL: Quality = Quality {
        lines: LINES,
        detail: 1.0,
        taps: TAPS as u8,
    };
}
