//! Walking.
//!
//! A [`Walker`] goes over a [`Land`] with a [`Gait`]. None of the three knows the others' insides: a town is one land
//! (`town.rs` here is the only file that knows it), and a stretch of road can be another one. Walking and running are
//! two gaits, and a wagon can be a third.
//!
//! Time goes in steps of [`STEP`], however fast the screen is, so everybody walks the same way.

mod clock;
mod flight;
mod gait;
mod land;
mod town;
mod walker;

pub use clock::Clock;
pub use flight::{Flight, Sky, Wings};
pub use gait::Gait;
pub use land::Land;
pub use walker::{Intent, Walker};

/// A spot: metres east and south of its place's middle. In 64 bits, so that it stays exact far from the middle too.
pub type Spot = [f64; 2];

/// How long one step of time is, in seconds.
pub const STEP: f64 = 1.0 / 120.0;
