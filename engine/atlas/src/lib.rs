//! Reads the files that [Vraki Atlas](https://github.com/Deovandski/vraki-atlas) publishes.
//!
//! This crate is the only door between the Atlas and the engine. It knows the shape of the Atlas's files and nothing
//! about pictures, walking or browsers. A file it doesn't understand is refused with a sentence that says which file,
//! which item and why, so a bad copy never reaches a visitor.
//!
//! Everything read here remembers where it came from: [`Origin`] is a file, a line and the Atlas's own words about it.

mod creatures;
mod daylight;
mod faces;
mod folk;
mod heights;
pub mod homes;
mod houses;
mod layout;
mod life;
mod looks;
mod models;
mod roads;
mod roster;
mod scenery;
mod seasons;
mod shops;
mod sides;
mod sounds;
mod view;
mod weather;
mod wind;
mod world;

pub use creatures::{Creature, Creatures, Hinge, Pose};
pub use daylight::{Calendar, Heavens, Seen, Sky};
pub use faces::Faces;
pub use folk::{
    Both, Colours, Duty, Figure, Folk, Guard, Hold, Holds, Home, Post, Race, Rounds, Stock, colour,
};
pub use heights::{Break, Heights, Wet};
pub use homes::Homes;
pub use houses::{Habits, Houses, Manner, Where};
pub use layout::{Exit, Frame, Layout, Origin, Part, Roads, Shape, Space, Spot, Surface, Told};
pub use life::{Crowd, Life, Trader, dice};
pub use looks::{Look, Looks, Quarters};
pub use models::{
    Below, Body, Corner, Gap, Index, Light, Listed, Model, Opening, Pattern, Placed, Row, Rows,
    Skin, Stood, Things, Word,
};
pub use roads::{End, Fares, OffRoad, Path, Paths, RestStop, Stage, TravelRules, WingaMail};
pub use roster::{
    Haunt, Looks as Appearance, On, Resident, Residents, Roster, Someone, Wear, Worn,
};
pub use scenery::{Scenery, is_wet};
pub use seasons::{Season, Seasons, Turn};
pub use shops::{Colour, Front, Shop, Shops};
pub use sides::{Chamber, Door, Dot, Floor, Join, Measure, Side, Sides};
pub use sounds::{Cue, GROUNDS, Sound, Sounds, Wild};
pub use view::View;
pub use weather::{Climate, HUNKS, Sort, Weather, Weathers, Zones};
pub use wind::{Ground, Wind};
pub use world::{Circle, MapPlace, WorldMap};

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

/// Reads a file that says which format it has. The format comes first: a file in a new one is refused for that, and not
/// for the first field that has moved.
pub(crate) fn read_format<T: serde::de::DeserializeOwned>(
    file: &str,
    text: &str,
    reads: u32,
) -> Result<T, Refused> {
    #[derive(serde::Deserialize)]
    struct Format {
        format: u32,
    }
    let words = |e: serde_json::Error| Refused(format!("{file}: {e}"));
    let Format { format } = serde_json::from_str(text).map_err(words)?;
    if format != reads {
        return refuse(format!(
            "{file}: format {format}, and this engine reads format {reads}"
        ));
    }
    serde_json::from_str(text).map_err(words)
}
