//! A town as a land. The only file of this crate that knows what a town is.

use crate::{Land, Spot};
use town::Town;

impl Land for Town {
    fn holds(&self, at: Spot) -> bool {
        Town::holds(self, at.map(|v| v as f32))
    }

    /// Flat, until the Atlas has heights, but for the lookouts.
    fn height(&self, at: Spot) -> f32 {
        Town::height(self, at.map(|v| v as f32))
    }

    fn push_out(&self, at: Spot, body: f64) -> Option<Spot> {
        Town::push_out(self, at.map(|v| v as f32), body as f32).map(|q| q.map(f64::from))
    }
}
