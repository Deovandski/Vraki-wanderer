//! `models/made/roster.json`: the people one meets by name, and what everybody wears.
//!
//! The Atlas dresses them all: those whom its World Lore knows, with where one finds them, and for every town some of the
//! people that it made up for it. This engine only reads what it needs of each.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Everybody whom one meets by name.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Roster {
    #[serde(default)]
    format: u32,
    /// The year that they are all in.
    pub year: i32,
    /// What goes on a body.
    #[serde(default)]
    pub wears: Vec<Wear>,
    /// Those of the World Lore.
    #[serde(default)]
    pub named: Vec<Someone>,
    /// Some of those who live in each town.
    #[serde(default)]
    pub places: Vec<Residents>,
}

/// Where something goes that somebody has on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum On {
    /// A hat, hair or a beard.
    Head,
    /// An apron.
    Body,
    /// A tool.
    Hand,
}

/// A hat, hair, a beard, an apron or a tool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wear {
    /// Its model.
    pub model: String,
    /// Where it goes.
    pub on: On,
    /// How the ids of the parts of the body begin that it takes the place of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hides: Vec<String>,
}

/// Something that somebody has on, in their own colours.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worn {
    /// Its model.
    pub model: String,
    /// The colours of its paints. The others are the model's own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paints: BTreeMap<String, String>,
}

/// What somebody looks like.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Looks {
    /// Their model. Nothing for whoever has none.
    #[serde(default)]
    pub model: Option<String>,
    /// How tall they are, in metres.
    #[serde(default)]
    pub tall: Option<f32>,
    /// How much wider and higher than its file the model is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 2]>,
    /// `slim`, `usual` or `fat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    /// Their colours, by `skin`, `hair`, `eyes`, `clothes` and `trim`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub colours: BTreeMap<String, String>,
    /// Have they no hair?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bald: bool,
    /// What they have on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wears: Vec<Worn>,
}

/// Somebody of the World Lore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Someone {
    /// Their id, which their profile has too.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// Their race.
    pub race: String,
    /// What they look like.
    #[serde(flatten)]
    pub looks: Looks,
    /// Where one finds them. Nobody finds whoever has none of these.
    #[serde(default, rename = "where")]
    pub haunts: Vec<Haunt>,
}

/// Where somebody is, and when.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Haunt {
    /// The town.
    pub place: String,
    /// A second view of it. Without one, `point` is in the town itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// The room there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    /// Or the named spot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<String>,
    /// From when until when, in parts of a day. Without these they are here whenever they are nowhere else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<[f32; 2]>,
    /// The first day: a year, a month from 0, and a date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<[i32; 3]>,
    /// The day that they are gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<[i32; 3]>,
}

/// Some of the people of a town.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Residents {
    /// The town.
    pub id: String,
    /// How many in a hundred of its humans are fat.
    #[serde(default)]
    pub fat: f32,
    /// The people.
    pub people: Vec<Resident>,
}

/// One of the people that the Atlas made up for a town.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resident {
    /// The list of people that they are in, and their number there: it is always the same person.
    pub region: String,
    /// The number.
    pub who: u32,
    /// What they are called.
    pub name: String,
    /// Do they look like the women of their race?
    pub female: bool,
    /// Their race.
    pub race: String,
    /// The year of their birth.
    #[serde(default)]
    pub born: i32,
    /// What they do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trade: Option<String>,
    /// What they are like.
    #[serde(default)]
    pub traits: Vec<String>,
    /// What they look like.
    #[serde(flatten)]
    pub looks: Looks,
}

impl Resident {
    /// A name for them that nobody else has.
    pub fn id(&self) -> String {
        format!("{}-{}", self.region, self.who)
    }
}

impl Haunt {
    /// Is it so at an hour, on the day of the year that is a month from 0 and a date?
    pub fn holds(&self, year: i32, [month, date]: [i32; 2], hour: f32) -> bool {
        let day = [year, month, date];
        let part = hour / 24.0;
        self.from.is_none_or(|from| from <= day)
            && self.until.is_none_or(|until| day < until)
            && self.hours.is_none_or(|[a, b]| {
                if b < a {
                    // Over midnight.
                    part >= a || part < b
                } else {
                    part >= a && part < b
                }
            })
    }
}

impl Roster {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Roster, Refused> {
        read_format(file, text, 1)
    }

    /// Only what one needs in some places: a town, and the others that lie within it.
    pub fn of(&self, places: &[&str]) -> Roster {
        let here = |id: &str| places.contains(&id);
        let named = self.named.iter().filter(|s| {
            let mut there = s.haunts.iter().map(|h| h.place.as_str());
            there.any(here)
        });
        Roster {
            format: self.format,
            year: self.year,
            wears: self.wears.clone(),
            named: named.cloned().collect(),
            places: self
                .places
                .iter()
                .filter(|p| p.id == places[0])
                .cloned()
                .collect(),
        }
    }

    /// Those who live in a town.
    pub fn residents(&self, place: &str) -> Option<&Residents> {
        self.places.iter().find(|p| p.id == place)
    }

    /// Something that goes on a body.
    pub fn wear(&self, model: &str) -> Option<&Wear> {
        self.wears.iter().find(|w| w.model == model)
    }

    /// The parts of a body that are its own hair.
    pub fn hair(&self) -> &[String] {
        let hides = self.wears.iter().map(|w| &w.hides[..]);
        hides.max_by_key(|h| h.len()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somebody_is_there_at_their_hours_and_on_their_days() {
        let there = |haunt: &Haunt, day, hour| haunt.holds(1039, day, hour);
        let night = Haunt {
            hours: Some([0.75, 0.25]),
            ..Haunt::default()
        };
        let all = [0.0, 5.0, 7.0, 12.0, 19.0].map(|h| there(&night, [3, 1], h));
        assert_eq!(all, [true, true, false, false, true]);
        let until = Haunt {
            until: Some([1039, 1, 14]),
            ..Haunt::default()
        };
        let from = Haunt {
            from: until.until,
            ..Haunt::default()
        };
        for (day, before) in [([0, 90], true), ([1, 13], true), ([1, 14], false)] {
            assert_eq!(there(&until, day, 12.0), before);
            assert_eq!(there(&from, day, 12.0), !before);
        }
    }
}
