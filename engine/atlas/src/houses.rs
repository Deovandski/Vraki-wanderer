//! `models/houses.json`: how a town builds the houses that nobody has named, and how large they are.
//!
//! The Atlas asks its readers to leave out what they don't know, because new words may come at any time. So a fact about
//! something else, or with a word that isn't here, is left out, and [`Houses::unknown`] says which. A new `format` is refused.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One line of the file.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Fact {
    id: String,
    /// The town it is about, or else the kingdom.
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    kingdom: Option<String>,
    about: String,
    is: Value,
    #[serde(rename = "where", default)]
    side: Option<String>,
    #[serde(default)]
    of: Option<String>,
    /// Everything else in the line, to notice what this engine doesn't know.
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}

/// Towns and villages that build as one.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Kingdom {
    id: String,
    places: Vec<String>,
}

/// All of them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Houses {
    #[serde(default)]
    format: u32,
    #[serde(default)]
    kingdoms: Vec<Kingdom>,
    facts: Vec<Fact>,
    #[serde(default)]
    styles: Vec<Style>,
}

/// How the named buildings at some spots of a town are built, all of them alike.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Style {
    place: String,
    spots: Vec<String>,
    facts: Vec<Fact>,
}

/// What a [`Style`] says, as far as this engine knows its words. Nothing, or not, where it isn't told.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manner {
    /// The colour of its walls, as `0xrrggbb`.
    pub walls: Option<u32>,
    /// Of its corners, from the ground to the top.
    pub corners: Option<u32>,
    /// Of the band that runs round it at each floor.
    pub bands: Option<u32>,
    /// Does its upper part stand back from the lower one?
    pub steps: bool,
    /// Is its roof flat, with battlements around it?
    pub battlements: bool,
    /// The least and the most storeys, without the small one on top.
    pub storeys: Option<[u8; 2]>,
}

impl Manner {
    /// Takes what a fact says, and says whether it is one that this engine knows.
    fn take(&mut self, fact: &Fact) -> bool {
        let colour = || colours(&fact.is)?.first().copied();
        match (fact.about.as_str(), fact.is.as_str()) {
            // What they are called, and that nothing is round: every building of this engine has hard edges.
            ("style", Some("gothic")) | ("edges", Some("hard")) => {}
            ("shape", Some("steps")) => self.steps = true,
            ("top", Some("battlements")) => self.battlements = true,
            ("walls", None) => self.walls = colour(),
            ("corners", None) => self.corners = colour(),
            ("bands", None) => self.bands = colour(),
            ("storeys", None) => self.storeys = storeys(&fact.is),
            _ => return false,
        }
        match fact.about.as_str() {
            "walls" | "corners" | "bands" => colour().is_some(),
            "storeys" => self.storeys.is_some(),
            _ => true,
        }
    }
}

/// The least and the most storeys.
fn storeys(v: &Value) -> Option<[u8; 2]> {
    let [low, high]: [u8; 2] = serde_json::from_value(v.clone()).ok()?;
    // More than 12 would be a mistake in the file, and no house of Vraki.
    (low >= 1 && high >= low && high <= 12).then_some([low, high])
}

/// Where in a town something is true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    /// In all of it.
    All,
    /// Near this spot of its layout.
    Near(String),
    /// Far from it.
    Far(String),
}

/// How the houses of one town stand.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Habits {
    /// In line and all alike, or a bit out of line. Nothing when it isn't told.
    pub strict: Option<bool>,
    /// Where they stand wall to wall.
    pub glued: Vec<Where>,
    /// The least and the most storeys, with the ground floor counted, and where.
    pub storeys: Vec<(Where, [u8; 2])>,
    /// The least and the most metres of a house along its street. Nothing when it isn't told, as with the next two.
    pub wide: Option<[f32; 2]>,
    /// From its front to its back.
    pub deep: Option<[f32; 2]>,
    /// From one floor up to the next.
    pub storey: Option<[f32; 2]>,
    /// The colours of its walls, one for each house, as `0xrrggbb`. Empty when it isn't told, as with all of these.
    pub walls: Vec<u32>,
    /// Of its roofs.
    pub roofs: Vec<u32>,
    /// Of its doors.
    pub doors: Vec<u32>,
    /// Of the light in a house.
    pub light: Vec<u32>,
    /// Of the light in its streets.
    pub street_light: Vec<u32>,
}

/// What has a colour in a town.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Painted {
    Walls,
    Roofs,
    Doors,
    Light,
    StreetLight,
}

/// What has a size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Measure {
    Wide,
    Deep,
    Storey,
}

impl Measure {
    /// By its word, and the least and the most metres that make sense for a house.
    fn named(word: &str) -> Option<(Measure, [f32; 2])> {
        Some(match word {
            "wide" => (Measure::Wide, [2.5, 30.0]),
            "deep" => (Measure::Deep, [2.5, 30.0]),
            "storey" => (Measure::Storey, [2.0, 6.0]),
            _ => return None,
        })
    }
}

/// What a fact says, as far as this engine knows its words.
enum Said {
    Order(bool),
    Glued,
    Storeys([u8; 2]),
    Metres(Measure, [f32; 2]),
    Colours(Painted, Vec<u32>),
}

impl Painted {
    fn named(word: &str) -> Option<Painted> {
        Some(match word {
            "walls" => Painted::Walls,
            "roofs" => Painted::Roofs,
            "doors" => Painted::Doors,
            "light" => Painted::Light,
            "street-light" => Painted::StreetLight,
            _ => return None,
        })
    }
}

/// A list of `rrggbb`.
fn colours(v: &Value) -> Option<Vec<u32>> {
    let words: Vec<&str> = v
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    let read = |w: &&str| (w.len() == 6).then(|| u32::from_str_radix(w, 16).ok())?;
    let all: Vec<u32> = words.iter().map(read).collect::<Option<_>>()?;
    (!all.is_empty()).then_some(all)
}

impl Fact {
    fn said(&self) -> Option<(Where, Said)> {
        // A word that isn't here yet could say where it is true, so nobody may take it for true everywhere.
        if self
            .rest
            .keys()
            .any(|k| !["say", "basis", "source"].contains(&k.as_str()))
        {
            return None;
        }
        let place = match (self.side.as_deref(), &self.of) {
            (None, None) => Where::All,
            (Some("near"), Some(of)) => Where::Near(of.clone()),
            (Some("far"), Some(of)) => Where::Far(of.clone()),
            _ => return None,
        };
        let said = match (self.about.as_str(), self.is.as_str()) {
            ("order", Some("strict")) => Said::Order(true),
            ("order", Some("loose")) => Said::Order(false),
            ("gap", Some("none")) => Said::Glued,
            ("storeys", None) => Said::Storeys(storeys(&self.is)?),
            (word, None) if place == Where::All && Measure::named(word).is_some() => {
                let (of, [least, most]) = Measure::named(word)?;
                let [low, high]: [f32; 2] = serde_json::from_value(self.is.clone()).ok()?;
                if low < least || high < low || high > most {
                    return None;
                }
                Said::Metres(of, [low, high])
            }
            (word, None) if place == Where::All => {
                Said::Colours(Painted::named(word)?, colours(&self.is)?)
            }
            _ => return None,
        };
        Some((place, said))
    }
}

impl Houses {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Houses, Refused> {
        read_format(file, text, 1)
    }

    /// The ids of the kingdoms that a town builds like.
    pub fn kingdoms(&self, town: &str) -> Vec<&str> {
        let has = self.kingdoms.iter();
        let has = has.filter(|k| k.places.iter().any(|p| p == town));
        has.map(|k| k.id.as_str()).collect()
    }

    /// The habits of a town. What is told about the town itself comes before what is told about its kingdom, and that before
    /// what is true everywhere.
    pub fn of(&self, town: &str) -> Habits {
        let kingdoms = self.kingdoms(town);
        let own = |f: &&Fact| f.place.as_deref() == Some(town);
        let shared = |f: &&Fact| f.kingdom.as_deref().is_some_and(|k| kingdoms.contains(&k));
        let everywhere = |f: &&Fact| f.place.is_none() && f.kingdom.is_none();
        let rank = |f: &Fact| {
            let ranks = [own(&f), shared(&f), everywhere(&f)];
            ranks.iter().position(|r| *r)
        };
        let first = |f: &&Fact| {
            rank(f).is_some_and(|r| {
                let same = self
                    .facts
                    .iter()
                    .filter(|o| o.about == f.about && o.said().is_some());
                same.filter_map(rank).all(|o| o >= r)
            })
        };
        let facts = self.facts.iter().filter(first);
        let mut habits = Habits::default();
        for fact in facts {
            match fact.said() {
                Some((_, Said::Order(strict))) => habits.strict = Some(strict),
                Some((place, Said::Glued)) => habits.glued.push(place),
                Some((place, Said::Storeys(range))) => habits.storeys.push((place, range)),
                Some((_, Said::Metres(of, range))) => {
                    let to = match of {
                        Measure::Wide => &mut habits.wide,
                        Measure::Deep => &mut habits.deep,
                        Measure::Storey => &mut habits.storey,
                    };
                    *to = Some(range);
                }
                Some((_, Said::Colours(of, list))) => {
                    let to = match of {
                        Painted::Walls => &mut habits.walls,
                        Painted::Roofs => &mut habits.roofs,
                        Painted::Doors => &mut habits.doors,
                        Painted::Light => &mut habits.light,
                        Painted::StreetLight => &mut habits.street_light,
                    };
                    to.extend(list);
                }
                None => {}
            }
        }
        habits
    }

    /// How the named building at a spot of a town is built. Nothing where the Atlas doesn't tell.
    pub fn manner(&self, town: &str, spot: &str) -> Option<Manner> {
        let mut all = self.styles.iter().filter(|s| s.place == town);
        let style = all.find(|s| s.spots.iter().any(|p| p == spot))?;
        let mut manner = Manner::default();
        for fact in &style.facts {
            manner.take(fact);
        }
        Some(manner)
    }

    /// The ids of the facts that this engine has no use for yet.
    pub fn unknown(&self) -> Vec<&str> {
        let facts = self.facts.iter().filter(|f| f.said().is_none());
        let styles = self.styles.iter().flat_map(|s| &s.facts);
        let styles = styles.filter(|f| !Manner::default().take(f));
        facts.chain(styles).map(|f| f.id.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_atlas_says_how_two_towns_build() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../atlas/models/houses.json"
        );
        let all = Houses::read("houses.json", &std::fs::read_to_string(file).unwrap()).unwrap();
        let castle = || "sanbi-sanbi-castle".to_string();
        let sanbi = all.of("sanbi");
        assert_eq!(sanbi.strict, Some(false));
        assert_eq!(sanbi.glued, [Where::Near(castle())]);
        assert!(sanbi.storeys.contains(&(Where::Near(castle()), [3, 3])));
        let tolerideme = all.of("tolerideme");
        assert_eq!(tolerideme.strict, Some(true));
        assert_eq!(tolerideme.storeys, [(Where::All, [5, 5])]);
        assert_eq!(sanbi.wide, Some([5.0, 10.0]));
        assert_eq!(
            [tolerideme.wide, tolerideme.deep, tolerideme.storey],
            [[7.0; 2], [9.0; 2], [3.0; 2]].map(Some)
        );
        assert_eq!(all.of("tobame").wide, Some([5.0, 6.0]), "smaller houses");
        // Most towns only have what is true everywhere: white light.
        let triangle = all.of("triangle");
        assert_eq!([&triangle.light, &triangle.street_light], [&[0xf4fbff]; 2]);
        assert_eq!(
            (
                triangle.strict,
                triangle.storeys.len(),
                triangle.walls.len()
            ),
            (None, 0, 0)
        );
        assert_eq!(all.of("gandew").street_light, [0xf2a65e], "fire");
        assert_eq!(all.of("gandew").light, [0xf4fbff], "but not in a house");
        // A village has what is said of Sanbi's villages, and of the whole kingdom.
        let village = all.of("fostwater");
        assert_eq!(
            (&village.walls[..], &village.roofs[..]),
            (&[0xe8e8e8][..], &[0x3a77b8][..])
        );
        assert_eq!(
            (village.storeys, village.strict),
            (vec![(Where::All, [1, 2])], None)
        );
        assert_eq!(
            all.of("tobame").storeys,
            [(Where::All, [1, 2])],
            "not the five of the city"
        );
    }

    #[test]
    fn forways_schools_are_black_with_red_corners() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../atlas/models/houses.json"
        );
        let all = Houses::read("houses.json", &std::fs::read_to_string(file).unwrap()).unwrap();
        let school = all.manner("forway", "forway-cooking-school").unwrap();
        let told = Manner {
            walls: Some(0x32323c),
            corners: Some(0xa01c28),
            bands: Some(0x4a4a58),
            steps: true,
            battlements: true,
            storeys: Some([2, 2]),
        };
        assert_eq!(school, told);
        assert_eq!(all.manner("forway", "forway-palace"), None);
        assert!(all.unknown().iter().all(|id| !id.starts_with("forway")));
    }

    #[test]
    fn a_new_word_is_left_out_and_a_new_format_is_refused() {
        let text = r#"{"format": 1, "facts": [
            {"id": "a", "place": "sanbi", "about": "smell", "is": "fish"},
            {"id": "b", "place": "sanbi", "about": "order", "is": "round"},
            {"id": "c", "place": "sanbi", "about": "storeys", "is": [0, 90]},
            {"id": "d", "place": "sanbi", "about": "gap", "is": "none"},
            {"id": "e", "place": "sanbi", "about": "roofs", "is": ["e07b39", "blue"]},
            {"id": "f", "place": "sanbi", "about": "wide", "is": [0.5, 700]}
        ]}"#;
        let all = Houses::read("houses.json", text).unwrap();
        assert_eq!(all.unknown(), ["a", "b", "c", "e", "f"]);
        assert_eq!(all.of("sanbi").glued, [Where::All]);
        let new = text.replace("\"format\": 1", "\"format\": 2");
        assert!(Houses::read("houses.json", &new).is_err());
    }
    #[test]
    fn a_town_comes_before_its_kingdom() {
        let text = r#"{"format": 1,
            "kingdoms": [{"id": "k", "places": ["city", "village"]}],
            "facts": [
                {"id": "a", "kingdom": "k", "about": "order", "is": "strict"},
                {"id": "b", "kingdom": "k", "about": "storeys", "is": [5, 5]},
                {"id": "c", "place": "village", "about": "storeys", "is": [1, 1]},
                {"id": "d", "region": "r", "about": "gap", "is": "none"}
            ]}"#;
        let all = Houses::read("houses.json", text).unwrap();
        let storeys = |town: &str| all.of(town).storeys;
        assert_eq!(storeys("city"), [(Where::All, [5, 5])]);
        assert_eq!(storeys("village"), [(Where::All, [1, 1])]);
        assert_eq!(all.of("village").strict, Some(true));
        assert_eq!(all.of("sanbi"), Habits::default());
        assert_eq!(all.unknown(), ["d"], "a region is a new word");
    }
}
