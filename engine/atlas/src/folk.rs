//! `models/made/folk.json`: the races of Vraki, how many of each live in a place and in which colours, and which guards
//! are on duty there. What they look like is in `models/made/`. The Atlas works all of it out from `models/folk.json` and
//! `people/`.

use crate::{Hinge, Path, Refused, read_format};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Everybody.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Folk {
    #[serde(default)]
    format: u32,
    /// The races that one meets in a town.
    pub races: Vec<Race>,
    /// The skins and the clothes of a part of the country.
    #[serde(default)]
    pub folks: Vec<Stock>,
    /// The kinds of guard.
    pub guards: Vec<Guard>,
    /// Where each model bends, and what of it can have another colour.
    pub bodies: Vec<Figure>,
    /// Who lives where.
    pub places: Vec<Home>,
    /// Which kinds of guard one can meet on the roads around a place. The Atlas has the zones that each patrols, and
    /// `inspect` works this out from them.
    #[serde(default)]
    pub roads: BTreeMap<String, Vec<String>>,
}

/// Colours, as six letters each, and how many in a hundred have each.
pub type Colours = Vec<(String, f32)>;

/// Something that is one way for women and another for men.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Both<T> {
    /// For women.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub female: Option<T>,
    /// For men.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub male: Option<T>,
}

/// One race.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Race {
    /// Its id.
    pub id: String,
    /// The shortest and the tallest grown one, in metres.
    pub tall: [f32; 2],
    /// What they look like. Humans dress by where they grew up, and [`crate::Roster`] has how.
    #[serde(default)]
    pub models: Both<String>,
    /// The colours of their hair.
    #[serde(default)]
    pub hair: Both<Colours>,
    /// And of their eyes.
    #[serde(default)]
    pub eyes: Colours,
}

/// The colours of a part of the country.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stock {
    /// Its id.
    pub id: String,
    /// The colours of their skin.
    pub skins: Colours,
    /// Their clothes, each with its trim.
    pub clothes: Vec<[String; 2]>,
}

/// One kind of guard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Guard {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What one looks like.
    pub model: String,
    /// The race that they are of.
    pub race: String,
    /// The fewest and the most that go together. Nothing for those who go alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub many: Option<[u8; 2]>,
    /// Where they patrol outside of their city.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol: Option<Rounds>,
}

/// The patrols of a kind of guard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rounds {
    /// The fewest and the most that go together.
    pub many: [u8; 2],
    /// How rare they are: on a day one place in so many has one.
    pub every: f32,
    /// The zones of the map that they go through. They may not cross into others.
    #[serde(default, skip_serializing)]
    pub zones: Vec<String>,
}

impl Rounds {
    /// Do they come along this stretch?
    pub fn on(&self, path: &Path) -> bool {
        path.zones.iter().any(|z| self.zones.contains(z))
    }
}

/// How a model moves.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Figure {
    /// The model's id.
    pub model: String,
    /// The paints that somebody has in a colour of their own, by `skin`, `hair`, `eyes`, `clothes` and `trim`.
    #[serde(default)]
    pub paints: BTreeMap<String, Vec<String>>,
    /// Where it bends. A part whose id begins with a longer one of these moves with the shorter one too.
    #[serde(default)]
    pub joints: Vec<Hinge>,
    /// Where something goes that they have on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<Holds>,
}

/// Where a body has its hat and its tool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Holds {
    /// On the head.
    pub head: Hold,
    /// In the hand.
    pub hand: Hold,
}

/// A spot of a body that the zero of another model comes to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hold {
    /// The spot, in the metres of the body.
    pub at: [f32; 3],
    /// How many times as wide as its file the other model has to be.
    #[serde(default = "as_it_is")]
    pub wide: f32,
}

fn as_it_is() -> f32 {
    1.0
}

/// Who lives in one place.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Home {
    /// The place's id.
    pub id: String,
    /// The place whose layout it is a part of.
    #[serde(default, rename = "in", skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    /// How many in a hundred are of each race.
    pub races: BTreeMap<String, f32>,
    /// Whose colours they have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folk: Option<String>,
    /// How many of them are guards.
    #[serde(default)]
    pub city_guards: u32,
    /// The guards who are on duty.
    #[serde(default)]
    pub guards: Vec<Duty>,
    /// The kinds whose patrols come by now and then.
    #[serde(default)]
    pub patrols: Vec<String>,
}

/// Guards of one kind in one place.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Duty {
    /// Which kind.
    pub id: String,
    /// Where they stand. Without one they only walk the streets.
    #[serde(default)]
    pub posts: Vec<Post>,
}

/// Where guards stand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    /// The spot or the way out of the layout.
    pub at: String,
    /// `embassy`, `castle`, or the kind of the way out.
    pub kind: String,
    /// Where that is, in the units of the layout.
    pub xy: [f64; 2],
}

impl Folk {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Folk, Refused> {
        read_format(file, text, 1)
    }

    /// Who lives in a place.
    pub fn home(&self, id: &str) -> Option<&Home> {
        self.places.iter().find(|p| p.id == id)
    }

    /// A race, by its id.
    pub fn race(&self, id: &str) -> Option<&Race> {
        self.races.iter().find(|r| r.id == id)
    }

    /// A kind of guard, by its id.
    pub fn guard(&self, id: &str) -> Option<&Guard> {
        self.guards.iter().find(|g| g.id == id)
    }

    /// How a model moves.
    pub fn body(&self, model: &str) -> Option<&Figure> {
        self.bodies.iter().find(|b| b.model == model)
    }
}

/// A colour that is written as six letters.
pub fn colour(text: &str) -> Option<[u8; 3]> {
    let all = u32::from_str_radix(text.strip_prefix('#').unwrap_or(text), 16).ok()?;
    (all <= 0xff_ffff).then(|| [16, 8, 0].map(|k| (all >> k) as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_six_letters() {
        assert_eq!(colour("2b2430"), Some([0x2b, 0x24, 0x30]));
        assert_eq!(colour("#ffffff"), Some([255; 3]));
        assert_eq!(colour("blue"), None);
        assert_eq!(colour("1ffffff"), None);
    }
}
