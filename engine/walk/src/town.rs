//! A town as a land. The only file of this crate that knows what a town is.

use crate::{Land, Spot};
use town::Town;

impl Land for Town {
    fn holds(&self, at: Spot) -> bool {
        Town::holds(self, at.map(|v| v as f32))
    }

    /// Flat, until the Atlas has heights, but for the lookouts.
    fn height(&self, at: Spot) -> f32 {
        let at = at.map(|v| v as f32);
        Town::height(self, at) + self.rise(at)
    }

    fn step(&self, at: Spot, from: f64) -> f64 {
        Town::step(self, at.map(|v| v as f32), from as f32).into()
    }

    fn push_out(&self, at: Spot, up: f64, body: f64) -> Option<Spot> {
        let out = self.push_out_at(at.map(|v| v as f32), up as f32, body as f32);
        out.map(|q| q.map(f64::from))
    }

    fn climbs(&self, at: Spot, up: f64) -> Option<(Spot, f64)> {
        let (to, up) = Town::climbs(self, at.map(|v| v as f32), up as f32)?;
        Some((to.map(f64::from), up.into()))
    }
}
