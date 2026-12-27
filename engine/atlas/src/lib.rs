//! Reads the files that [Vraki Atlas](https://github.com/Deovandski/vraki-atlas) publishes.
//!
//! This crate is the only door between the Atlas and the engine. It knows the shape of the Atlas's files and nothing
//! about pictures, walking or browsers. A file it doesn't understand is refused with a sentence that says which file,
//! which item and why, so a bad copy never reaches a visitor.
//!
//! Everything read here remembers where it came from: [`Origin`] is a file, a line and the Atlas's own words about it.

mod layout;
mod looks;
mod scenery;
mod view;
mod world;

pub use layout::{Exit, Frame, Layout, Origin, Part, Shape, Space, Spot};
pub use looks::{Look, Looks};
pub use scenery::{Scenery, is_wet};
pub use view::View;
pub use world::{MapPlace, WorldMap};

/// A point or a corner: x to the east, y to the south, in whatever units its file uses.
pub type Point = [f64; 2];

/// Why a file was refused, in words that help somebody fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

/// Shorthand for a refusal.
pub(crate) fn refuse<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}
