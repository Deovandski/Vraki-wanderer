//! What a walker asks of whatever it walks on.

use crate::Spot;

/// Something one can walk on.
pub trait Land {
    /// Can one stand here? No in water and over a cliff.
    fn holds(&self, at: Spot) -> bool;

    /// How high the ground is, in metres.
    fn height(&self, at: Spot) -> f32;

    /// Where a walker this wide is pushed to by what stands here, or nothing when nothing is in the way.
    fn push_out(&self, at: Spot, body: f64) -> Option<Spot>;
}
