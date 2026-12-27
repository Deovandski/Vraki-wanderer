//! A town as a land. The only file of this crate that knows what a town is.

use crate::{Land, Spot};
use town::Town;

impl Land for Town {
    fn holds(&self, at: Spot) -> bool {
        self.ground.at(at[0] as f32, at[1] as f32).walkable()
    }

    /// Flat, until the Atlas has heights.
    fn height(&self, _at: Spot) -> f32 {
        0.0
    }

    fn push_out(&self, at: Spot, body: f64) -> Option<Spot> {
        let p = [at[0] as f32, at[1] as f32];
        self.solids
            .near(p, body as f32)
            .find_map(|s| s.push_out(p, body as f32))
            .map(|q| q.map(f64::from))
    }
}
