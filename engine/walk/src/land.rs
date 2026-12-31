//! What a walker asks of whatever it walks on.

use crate::Spot;

/// Something one can walk on.
pub trait Land {
    /// Can one stand here? No in water and over a cliff.
    fn holds(&self, at: Spot) -> bool;

    /// How high the ground is, in metres.
    fn height(&self, at: Spot) -> f32;

    /// How high over that the feet of somebody are who comes to a spot from this high: on a step, say.
    fn step(&self, _at: Spot, _from: f64) -> f64 {
        0.0
    }

    /// Where a walker this wide is pushed to by what stands here, or nothing when nothing is in the way. `up` is how high
    /// over the ground their feet are.
    fn push_out(&self, at: Spot, up: f64, body: f64) -> Option<Spot>;

    /// Where whoever comes to this spot this high goes on, and how high there, when that is somewhere else: the next
    /// floor of a house.
    fn climbs(&self, _at: Spot, _up: f64) -> Option<(Spot, f64)> {
        None
    }
}
