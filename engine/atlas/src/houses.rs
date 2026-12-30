//! `models/houses.json`: how a town builds the houses that nobody has named, and how tall they are.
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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Habits {
    /// In line and all alike, or a bit out of line. Nothing when it isn't told.
    pub strict: Option<bool>,
    /// Where they stand wall to wall.
    pub glued: Vec<Where>,
    /// The least and the most storeys, with the ground floor counted, and where.
    pub storeys: Vec<(Where, [u8; 2])>,
}

/// What a fact says, as far as this engine knows its words.
enum Said {
    Order(bool),
    Glued,
    Storeys([u8; 2]),
}

impl Fact {
    fn said(&self) -> Option<(Where, Said)> {
        if self.place.is_none() && self.kingdom.is_none() {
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
            ("storeys", None) => {
                let [low, high]: [u8; 2] = serde_json::from_value(self.is.clone()).ok()?;
                // More than 12 would be a mistake in the file, and no house of Vraki.
                if low < 1 || high < low || high > 12 {
                    return None;
                }
                Said::Storeys([low, high])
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

    /// The habits of a town. Nothing is told about most of them. What is told about the town itself comes before what is
    /// told about its kingdom.
    pub fn of(&self, town: &str) -> Habits {
        let kingdoms: Vec<&str> = self
            .kingdoms
            .iter()
            .filter(|k| k.places.iter().any(|p| p == town))
            .map(|k| k.id.as_str())
            .collect();
        let own = |f: &&Fact| f.place.as_deref() == Some(town);
        let shared = |f: &&Fact| f.kingdom.as_deref().is_some_and(|k| kingdoms.contains(&k));
        let told = |f: &&Fact| self.facts.iter().any(|o| own(&o) && o.about == f.about);
        let facts = self.facts.iter().filter(own);
        let facts = facts.chain(self.facts.iter().filter(shared).filter(|f| !told(f)));
        let mut habits = Habits::default();
        for fact in facts {
            match fact.said() {
                Some((_, Said::Order(strict))) => habits.strict = Some(strict),
                Some((place, Said::Glued)) => habits.glued.push(place),
                Some((place, Said::Storeys(range))) => habits.storeys.push((place, range)),
                None => {}
            }
        }
        habits
    }

    /// The ids of the facts that this engine has no use for yet.
    pub fn unknown(&self) -> Vec<&str> {
        let facts = self.facts.iter().filter(|f| f.said().is_none());
        facts.map(|f| f.id.as_str()).collect()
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
        assert_eq!(all.of("triangle"), Habits::default());
    }

    #[test]
    fn a_new_word_is_left_out_and_a_new_format_is_refused() {
        let text = r#"{"format": 1, "facts": [
            {"id": "a", "place": "sanbi", "about": "smell", "is": "fish"},
            {"id": "b", "place": "sanbi", "about": "order", "is": "round"},
            {"id": "c", "place": "sanbi", "about": "storeys", "is": [0, 90]},
            {"id": "d", "place": "sanbi", "about": "gap", "is": "none"}
        ]}"#;
        let all = Houses::read("houses.json", text).unwrap();
        assert_eq!(all.unknown(), ["a", "b", "c"]);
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
