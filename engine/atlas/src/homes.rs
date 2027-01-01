//! `models/homes.json`: what is inside of a house that has no name.
//!
//! "Let use a modular system where the facts are stored on atlas and you raise the towns from those facts" (Deovandski,
//! 2026-12-31). A plan puts rooms on floors, and a room is a list of things. Until the Atlas has this file, the one in
//! `proposals/` stands in for it. As with `houses.json`, a line with a word that isn't here is left out, and
//! [`Homes::unknown`] says which.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Which room is on which floor.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Plan {
    id: String,
    /// The town it is for, or else the kingdom, or else everywhere.
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    kingdom: Option<String>,
    walls: String,
    only: String,
    ground: String,
    over: String,
    top: String,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// A room, as the file has it.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Room {
    id: String,
    things: Vec<Value>,
}

/// All of the file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Homes {
    #[serde(default)]
    format: u32,
    #[serde(default)]
    woods: Vec<String>,
    #[serde(default)]
    cloths: Vec<String>,
    plans: Vec<Plan>,
    rooms: Vec<Room>,
}

/// A wall of a room, or its middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum At {
    /// The wall of the door to the street, and what is on that side upstairs.
    Front,
    /// The one across from it.
    Back,
    /// The one beside the stairs, or beside the way to them.
    Inner,
    /// The one across from that.
    Outer,
    /// In the middle of the room, or as near to it as there is room.
    Middle,
}

/// The colour of a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hue {
    /// One wood for all of a household.
    Wood,
    /// One cloth for all of a household.
    Cloth,
    /// This one, as `0xrrggbb`.
    Is(u32),
}

/// A thing of a home.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// What it is, by the words of `models/places/`.
    pub kind: String,
    /// How wide, how deep and how high it is, in metres.
    pub size: [f32; 3],
    /// Its colour.
    pub colour: Hue,
}

/// Something that belongs to a thing, such as a chair to its table.
#[derive(Debug, Clone, PartialEq)]
pub struct With {
    /// What.
    pub item: Item,
    /// How far from the middle of the thing it is, to the right and to the back.
    pub off: [f32; 2],
    /// Which way it looks: to the right, and to the back.
    pub faces: [f32; 2],
}

/// Where along a wall something may stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Along {
    /// At the first free spot from here to there, 0 to 1. Along the front and the back that is from the outer wall to the
    /// inner one, and along those from the front to the back.
    From([f32; 2]),
    /// From anywhere.
    Any,
}

/// Who or what a line of a room is about.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// One of these. Most lines have only one.
    Things(Vec<Item>),
    /// Somebody who is at home, before a thing of this kind, or in the middle.
    Person(Option<String>),
}

/// A line of a room.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Who or what.
    pub what: What,
    /// The walls where there may be room for it, the best first.
    pub at: Vec<At>,
    /// Does each of them get one?
    pub each: bool,
    /// Where along the wall.
    pub along: Along,
    /// How often it is there at all, from 0 to 1.
    pub chance: f32,
    /// How many there are.
    pub times: u8,
    /// Only in a home of so many square metres, or in a room this wide.
    pub from_area: f32,
    /// See [`Line::from_area`].
    pub from_wide: f32,
    /// Only without a thing of this kind.
    pub unless: Option<String>,
    /// How much room it needs with everything around it.
    pub room: Option<[f32; 2]>,
    /// What belongs to it.
    pub with: Vec<With>,
}

/// The homes of one town.
#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    /// Which plan it is.
    pub id: String,
    /// Are its walls white? Otherwise they are the colour of cream.
    pub white: bool,
    /// The woods and the cloths that a household chooses from.
    pub woods: Vec<u32>,
    /// See [`Home::woods`].
    pub cloths: Vec<u32>,
    /// What is behind the door of a home with one floor.
    pub only: Vec<Line>,
    /// Behind the door of any other.
    pub ground: Vec<Line>,
    /// In each room over that.
    pub over: Vec<Line>,
    /// Under the roof, from three floors on.
    pub top: Vec<Line>,
}

fn hex(word: &str) -> Option<u32> {
    (word.len() == 6).then(|| u32::from_str_radix(word, 16).ok())?
}

/// Any size that makes sense for furniture.
fn fine(size: [f32; 3]) -> bool {
    size.iter().all(|v| (0.01..=6.0).contains(v))
}

/// The words of a line, as the file has them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    kind: Option<String>,
    size: Option<[f32; 3]>,
    colour: Option<String>,
    one_of: Option<Vec<Words>>,
    #[serde(default)]
    person: bool,
    before: Option<String>,
    #[serde(default)]
    at: Vec<At>,
    #[serde(default)]
    each: bool,
    along: Option<Value>,
    chance: Option<f32>,
    times: Option<u8>,
    #[serde(default)]
    from_area: f32,
    #[serde(default)]
    from_wide: f32,
    unless: Option<String>,
    room: Option<[f32; 2]>,
    #[serde(default)]
    with: Vec<Words>,
    off: Option<[f32; 2]>,
    faces: Option<[f32; 2]>,
    #[serde(rename = "say")]
    _say: Option<String>,
    #[serde(rename = "basis")]
    _basis: Option<String>,
    #[serde(rename = "source")]
    _source: Option<String>,
}

impl Words {
    fn item(&self) -> Option<Item> {
        let colour = match self.colour.as_deref()? {
            "wood" => Hue::Wood,
            "cloth" => Hue::Cloth,
            word => Hue::Is(hex(word)?),
        };
        Some(Item {
            kind: self.kind.clone()?,
            size: self.size.filter(|s| fine(*s))?,
            colour,
        })
    }

    fn line(self) -> Option<Line> {
        let what = if self.person {
            What::Person(self.before.clone())
        } else if let Some(all) = &self.one_of {
            let items = all.iter().map(Words::item).collect::<Option<Vec<_>>>()?;
            What::Things((!items.is_empty()).then_some(items)?)
        } else {
            What::Things(vec![self.item()?])
        };
        if !self.person && self.at.is_empty() {
            return None;
        }
        let along = match &self.along {
            None => Along::From([0.0, 1.0]),
            Some(Value::String(any)) if any == "any" => Along::Any,
            Some(from) => Along::From(serde_json::from_value(from.clone()).ok()?),
        };
        let with = |w: &Words| {
            Some(With {
                item: w.item()?,
                off: w.off?,
                faces: w.faces.unwrap_or([0.0, -1.0]),
            })
        };
        Some(Line {
            what,
            each: self.each,
            along,
            chance: self.chance.unwrap_or(1.0),
            times: self.times.unwrap_or(1).min(12),
            from_area: self.from_area,
            from_wide: self.from_wide,
            room: self.room,
            with: self.with.iter().map(with).collect::<Option<_>>()?,
            unless: self.unless,
            at: self.at,
        })
    }
}

fn line(v: &Value) -> Option<Line> {
    serde_json::from_value::<Words>(v.clone()).ok()?.line()
}

impl Plan {
    /// Does this engine know every word of it?
    fn known(&self) -> bool {
        let more = ["say", "basis", "source"];
        ["white", "cream"].contains(&self.walls.as_str())
            && self.rest.keys().all(|k| more.contains(&k.as_str()))
    }
}

impl Homes {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Homes, Refused> {
        read_format(file, text, 1)
    }

    /// The homes of a town in these kingdoms (see [`crate::Houses::kingdoms`]). None when nothing is told about them.
    pub fn of(&self, town: &str, kingdoms: &[&str]) -> Option<Home> {
        let rank = |p: &&Plan| match (&p.place, &p.kingdom) {
            (Some(place), _) => (place == town).then_some(0),
            (None, Some(k)) => kingdoms.contains(&k.as_str()).then_some(1),
            (None, None) => Some(2),
        };
        let known = self.plans.iter().filter(|p| p.known());
        let plans = known.filter_map(|p| Some((rank(&p)?, p)));
        let (_, plan) = plans.min_by_key(|(rank, _)| *rank)?;
        let room = |id: &str| {
            let room = self.rooms.iter().find(|r| r.id == id)?;
            Some(room.things.iter().filter_map(line).collect())
        };
        let colours = |all: &[String], none: u32| {
            let all: Vec<u32> = all.iter().filter_map(|w| hex(w)).collect();
            if all.is_empty() { vec![none] } else { all }
        };
        Some(Home {
            id: plan.id.clone(),
            white: plan.walls == "white",
            woods: colours(&self.woods, 0x8a5a34),
            cloths: colours(&self.cloths, 0x8f2436),
            only: room(&plan.only)?,
            ground: room(&plan.ground)?,
            over: room(&plan.over)?,
            top: room(&plan.top)?,
        })
    }

    /// The plans and the lines of a room that this engine has no use for yet: `kitchen/3` is the fourth of the kitchen.
    pub fn unknown(&self) -> Vec<String> {
        let plans = self.plans.iter().filter(|p| !p.known());
        let plans = plans.map(|p| p.id.clone());
        let lines = self.rooms.iter().flat_map(|r| {
            let lines = r.things.iter().enumerate();
            let lines = lines.filter(|(_, v)| line(v).is_none());
            lines.map(|(n, _)| format!("{}/{n}", r.id))
        });
        plans.chain(lines).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_of_the_proposal_is_known() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../proposals/models/homes.json"
        );
        let all = Homes::read("homes.json", &std::fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(all.unknown(), Vec::<String>::new());
        assert!(all.of("sanbi", &["sanbi"]).unwrap().white);
        let home = all.of("forway", &[]).unwrap();
        assert!(!home.white && home.ground.len() > 5 && home.top[0].each);
        assert_eq!(home.over[0].at, [At::Outer, At::Back, At::Front]);
    }

    #[test]
    fn a_town_comes_before_its_kingdom_and_a_new_word_is_left_out() {
        let text = r#"{"format": 1, "rooms": [{"id": "r", "things": [
            {"kind": "bed", "size": [1, 2, 0.5], "colour": "cloth", "at": ["back"]},
            {"kind": "bed", "size": [1, 2, 0.5], "colour": "cloth", "at": ["ceiling"]},
            {"kind": "bed", "size": [1, 2, 0.5], "colour": "cloth", "at": ["back"], "smells": "good"},
            {"kind": "bed", "size": [1, 200, 0.5], "colour": "cloth", "at": ["back"]}
        ]}], "plans": [
            {"id": "all", "walls": "cream", "only": "r", "ground": "r", "over": "r", "top": "r"},
            {"id": "k", "kingdom": "k", "walls": "white", "only": "r", "ground": "r", "over": "r", "top": "r"},
            {"id": "t", "place": "t", "walls": "white", "only": "r", "ground": "r", "over": "r", "top": "r"},
            {"id": "new", "place": "t", "walls": "white", "only": "r", "ground": "r", "over": "r", "top": "r", "cellar": "r"}
        ]}"#;
        let all = Homes::read("homes.json", text).unwrap();
        assert_eq!(all.unknown(), ["new", "r/1", "r/2", "r/3"]);
        let id = |town, kingdoms: &[&str]| all.of(town, kingdoms).unwrap().id;
        assert_eq!(
            [id("t", &["k"]), id("u", &["k"]), id("u", &[])],
            ["t", "k", "all"]
        );
        assert_eq!(all.of("t", &[]).unwrap().ground.len(), 1);
        assert!(
            Homes::read(
                "homes.json",
                &text.replace("\"format\": 1", "\"format\": 2")
            )
            .is_err()
        );
    }
}
