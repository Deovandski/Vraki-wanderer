//! `drafts/pixel.json`: how each town looks, in names of colours and kinds of land.

use crate::Refused;
use serde::Deserialize;
use std::collections::BTreeMap;

/// How one town looks. Every key can be left out.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Look {
    /// `forest`, `plains`, `desert`, `snow` and so on.
    pub land: Option<String>,
    /// Names of roof colours. A name twice is twice as likely.
    #[serde(default)]
    pub roofs: Vec<String>,
    /// Wall colours, as `rrggbb`.
    #[serde(default)]
    pub walls: Vec<String>,
    /// How full of houses the blocks are; 1 when left out.
    pub houses: Option<f32>,
    /// How full of trees the open country is; 1 when left out.
    pub wild: Option<f32>,
    /// Reads one kind of ground on the map as another, where Deovandski says the country is different.
    #[serde(default)]
    pub swap: BTreeMap<String, String>,
    /// Whose water it is inside the layout: `layout` or `map`.
    pub sea: Option<String>,
    /// False: streets stop at the water instead of crossing it on bridges.
    pub bridges: Option<bool>,
    /// Which trees grow here, when it isn't the country that decides: `redtree`, `forest`, `plains` and so on.
    pub trees: Option<String>,
    /// The letter of the ground right around the town, where the map only shows what the artist put on it.
    pub ground: Option<String>,
    /// Streets with no houses along them, by id.
    #[serde(default)]
    pub bare: Vec<String>,
    /// Is the town inside a mountain?
    #[serde(default)]
    pub cave: bool,
    /// `mild` where it never gets cold: a little of every season, and no snow.
    pub seasons: Option<String>,
    /// The quarters of Forway, inside one of its ring roads.
    pub quarters: Option<Quarters>,
    /// How many Sweet Stings fly around the nests.
    pub swarm: Option<u16>,
    /// How many flowers as tall as a person grow there.
    pub flowers: Option<u16>,
}

/// The four quarters of a town, clockwise from the north west.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Quarters {
    /// The way around them, by its id.
    pub inside: String,
    /// The roof most houses of each quarter have, by name.
    pub roofs: [String; 4],
}

/// How a spot of a town looks.
#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct Thing {
    draw: Option<String>,
    roof: Option<String>,
}

/// The whole file.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Looks {
    places: BTreeMap<String, Look>,
    #[serde(default)]
    things: BTreeMap<String, Thing>,
}

impl Looks {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Looks, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }

    /// One town's look. A town the file doesn't name has the default one.
    pub fn of(&self, place: &str) -> Look {
        self.places.get(place).cloned().unwrap_or_default()
    }

    /// What the Atlas draws a spot as, when it says: `castle`, `stadium`, `ruin` and so on.
    pub fn drawn_as(&self, place: &str, item: &str) -> Option<&str> {
        self.thing(place, item)?.draw.as_deref()
    }

    /// The roof a spot has, when the Atlas says.
    pub fn roof_of(&self, place: &str, item: &str) -> Option<&str> {
        self.thing(place, item)?.roof.as_deref()
    }

    fn thing(&self, place: &str, item: &str) -> Option<&Thing> {
        self.things
            .get(&format!("{place}/{item}"))
            .or_else(|| self.things.get(item))
    }
}
