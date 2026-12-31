//! `world/paths.json` and `world/travel.json`: which ways there are between the places, and how fast one goes.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};

const FORMAT: u32 = 1;

/// Where a stretch of road ends: at a place, or at one of the numbered circles on the way.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum End {
    /// A circle, by its number.
    Circle(u32),
    /// A place, by its id.
    Place(String),
}

/// One stretch of road, lane or flight.
#[derive(Debug, Clone, Deserialize)]
pub struct Path {
    /// Its one end.
    pub a: End,
    /// Its other end.
    pub b: End,
    /// `land`, `sea`, `lake`, `swamp` or `air`.
    pub on: String,
}

/// Every stretch there is.
#[derive(Debug, Clone, Deserialize)]
pub struct Paths {
    /// In the file's order.
    pub paths: Vec<Path>,
}

impl Paths {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Paths, Refused> {
        read_format(file, text, FORMAT)
    }
}

/// How fast one goes on the roads.
#[derive(Debug, Clone, Deserialize)]
pub struct Stage {
    /// How many days it takes from one circle to the next.
    pub days_per_circle: f64,
}

/// How fast one goes where there is no road.
#[derive(Debug, Clone, Deserialize)]
pub struct OffRoad {
    /// Kilometres in a day.
    pub km_per_day: f64,
    /// A place this close to a circle sits on it.
    pub join_km: f64,
}

/// The part of the travel rules that this engine reads.
#[derive(Debug, Clone, Deserialize)]
pub struct TravelRules {
    /// On the roads.
    pub stage: Stage,
    /// Off them.
    pub off_road: OffRoad,
}

impl TravelRules {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<TravelRules, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }
}
