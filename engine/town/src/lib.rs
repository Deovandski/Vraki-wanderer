//! Raises a town from what the Atlas says about it.
//!
//! In: a layout and the country it lies in, from the `atlas` crate. Out: a [`Town`], which is metres on flat ground:
//! a raster of what one walks on, and a list of [`Thing`]s that stand on it. There are no triangles, colours or
//! controls here, so the same town feeds every painter, the walker and the checks.
//!
//! Three rules hold everywhere in this crate:
//!
//! 1. **The same files raise the same town,** on every computer. Chance comes only from [`Dice`].
//! 2. **Dice are thrown per thing, by its name.** Never one run of dice for a whole town: then one house added in the
//!    Atlas would change the look of every house after it.
//! 3. **Everything can say where it came from.** [`Town::source`] names the Atlas file, item and line, or the rule here
//!    that made it up.

mod animals;
mod arena;
mod baths;
mod bentis;
mod boats;
mod bruntos;
mod castle;
mod cavern;
mod chart;
mod check;
mod city;
mod companions;
mod covers;
mod crossings;
mod dice;
mod doors;
mod end_lake;
mod falls;
mod farms;
mod folk;
mod furniture;
mod geometry;
mod ground;
mod guards;
mod guests;
mod halls;
mod harbour;
mod hills;
mod homes;
mod inns;
mod insides;
mod lamps;
mod line;
mod lookouts;
mod models;
mod monuments;
mod named;
mod outside;
mod passage;
mod people;
mod plan;
mod plants;
mod quarters;
mod raise;
mod resort;
mod rooms;
mod roundies;
mod routes;
mod schools;
mod sights;
mod signs;
mod solid;
mod steed;
mod steps;
mod stings;
mod style;
mod taverns;
mod terraces;
mod thing;
mod told;
mod trades;
mod watched;
mod wells;
mod works;

pub use animals::{Animal, Beast};
pub use arena::{Guest, NARROW as ARENA_NARROW, ROWS as ARENA_ROWS};
pub use bentis::SIZE as BENTI;
pub use castle::DOORS as CASTLE_DOORS;
pub use cavern::{RISE as CAVE_RISE, roof as cave_roof};
pub use chart::{Chart, Pin};
pub use check::{Finding, Flaw, check};
pub use covers::Cover;
pub use crossings::{BOAT, Boat, WAGONS};
pub use dice::{Dice, Drift};
pub use doors::{Door, DoorSide, OPEN, Way};
pub use falls::{Cliff, PIECE as CLIFF_PIECE, TALL};
pub use folk::{Build, Dye, Garment, Guise, Outfit, PAINTS};
pub use furniture::{Kind as FurnitureKind, Look, Piece};
pub use geometry::{V2, middle, over_the_edge};
pub use ground::{Ground, Kind};
pub use hills::{Hill, STEP as HILL_STEP};
pub use homes::{Floor, TREADS};
pub use inns::{ROAD_INN, ROAD_INNS, road_inn};
pub use insides::{STONES, TERRACE, TOWER_WALK};
pub use line::{Line, Rider, SPUR};
pub use lookouts::{GALLERY, LAMP, SIDES as LIGHTHOUSE_SIDES};
pub use models::{Shape, Standing, turned};
pub use named::Named;
pub use outside::{FOOT, LEAN, SLOPE, ridge};
pub use passage::Passage;
pub use people::{LOOKS, Person};
pub use plan::Plan;
pub use plants::{grows, tree};
pub use raise::{Country, Mark, Town, raise};
pub use rooms::Room;
pub use sights::{Crop, Sight};
/// The sizes of a shop's awning and board.
pub mod shops;
pub use signs::{Hangs, Words, says};
pub use solid::{Solid, Solids, TREE_FOOT};
pub use steed::{BIG_WINGA, Steed};
pub use steps::Rising;
pub use stings::Sting;
pub use terraces::{BRINK, Ledge, WALL};
pub use thing::{
    Bay, Building, Finish, Furniture, Gothic, Lot, Roof, Source, SourceId, Sprite, Stand, Thing,
    Wall,
};
pub use told::{BETWEEN, Coat, Face, Fit, Hole, Inner, Leaf, Made, Part, Print};
pub use watched::{Moment, Watched};
pub use wells::{Step, Well};
