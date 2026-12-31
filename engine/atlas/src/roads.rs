//! `world/paths.json` and `world/travel.json`: which ways there are between the places, and how fast one goes.

use crate::{Point, Refused, read_format};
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
    /// Who goes there, such as `shared` for the Shared Wagon and the Shared Boat.
    #[serde(default)]
    pub who: Vec<String>,
    /// What it goes over in between, in map pixels, where the Atlas has that.
    #[serde(default)]
    pub line: Vec<Point>,
    /// The numbers of its corners that a boat's way gets to over land, from 0. There a wagon goes.
    #[serde(default)]
    pub dry: Vec<usize>,
    /// The roads that it is a part of, by their two ends: `forway~sanbi`.
    #[serde(default)]
    pub roads: Vec<String>,
    /// The zones of the map that it goes through.
    #[serde(default)]
    pub zones: Vec<String>,
}

/// Every stretch there is.
#[derive(Debug, Clone, Deserialize)]
pub struct Paths {
    /// In the file's order.
    pub paths: Vec<Path>,
}

impl Paths {
    /// Where the ways that have a line of their own meet at a circle: beside it, where that is drawn on the shore.
    pub fn berth(&self, circle: u32) -> Option<Point> {
        let end = End::Circle(circle);
        self.paths.iter().find_map(|p| {
            let first = (p.a == end).then(|| p.line.first());
            let last = (p.b == end).then(|| p.line.last());
            first.or(last).flatten().copied()
        })
    }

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

/// What a seat costs, in pearls for every circle.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Fares {
    /// On the main roads between the kingdoms.
    pub main: u32,
    /// On every other one, and on the water.
    pub other: u32,
    /// Which roads the main ones are, by their two ends.
    pub main_roads: Vec<[String; 2]>,
}

impl Fares {
    /// The fare for a stretch of road.
    pub fn of(&self, path: &Path) -> u32 {
        let main = |[a, b]: &[String; 2]| {
            let names = [format!("{a}~{b}"), format!("{b}~{a}")];
            path.roads.iter().any(|r| names.contains(r))
        };
        if self.main_roads.iter().any(main) {
            self.main
        } else {
            self.other
        }
    }
}

/// Somewhere on the way where a Winga of the mail rests.
#[derive(Debug, Clone, Deserialize)]
pub struct RestStop {
    /// The id of its place on the world map.
    pub id: String,
    /// `inn`, `tower`, `village`, `lighthouse`, `landmark` or `winga-rest`.
    pub kind: String,
    /// The circles it stands beside, or the place that it is itself.
    pub by: Vec<End>,
}

/// The part of the rules of the Winga mail that this engine reads.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WingaMail {
    /// Where its Wingas rest.
    #[serde(default)]
    pub rest_stops: Vec<RestStop>,
}

/// The part of the travel rules that this engine reads.
#[derive(Debug, Clone, Deserialize)]
pub struct TravelRules {
    /// On the roads.
    pub stage: Stage,
    /// Off them.
    pub off_road: OffRoad,
    /// The Shared Wagon's and the Shared Boat's.
    #[serde(default)]
    pub fares: Fares,
    /// The Winga mail.
    #[serde(default)]
    pub winga_mail: WingaMail,
}

impl TravelRules {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<TravelRules, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }
}
