//! `shops/shops.json`: the kinds of shop in Vraki, and what each looks like. Where one stands is in the layout of its town,
//! as a spot whose `kind` is the shop's id.

use crate::{Refused, read_format};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;

/// A colour, red, green and blue. The file has it as `rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colour(pub [u8; 3]);

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Colour, D::Error> {
        let text = String::deserialize(d)?;
        let number = u32::from_str_radix(&text, 16)
            .ok()
            .filter(|_| text.len() == 6);
        let [_, r, g, b] = number
            .ok_or_else(|| D::Error::custom(format!("{text} is no colour")))?
            .to_be_bytes();
        Ok(Colour([r, g, b]))
    }
}

impl Serialize for Colour {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let [r, g, b] = self.0;
        s.serialize_str(&format!("{r:02x}{g:02x}{b:02x}"))
    }
}

/// What a shop looks like from the street, the same in every town.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Front {
    /// The two colours of the stripes over its door.
    pub awning: [Colour; 2],
    /// The colour of the board beside the door.
    pub board: Colour,
    /// What each letter of the sign is painted in.
    pub ink: HashMap<char, Colour>,
    /// The picture on the board, a row to a line. A letter without a colour is an empty dot.
    pub sign: Vec<String>,
    /// Does it have a chimney that smokes?
    #[serde(default)]
    pub chimney: bool,
}

impl Front {
    /// The dots of the sign that are painted: how far right and down each is, and its colour. And how many dots there are
    /// across and down.
    pub fn dots(&self) -> (Vec<([usize; 2], Colour)>, [usize; 2]) {
        let wide = self.sign.iter().map(|row| row.chars().count()).max();
        let dots = self.sign.iter().enumerate().flat_map(|(y, row)| {
            let painted = move |(x, c)| Some(([x, y], *self.ink.get(&c)?));
            row.chars().enumerate().filter_map(painted)
        });
        (dots.collect(), [wide.unwrap_or(0), self.sign.len()])
    }
}

/// One kind of shop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shop {
    /// Its id, which is the `kind` of a spot where one stands.
    pub id: String,
    /// Its name in English.
    pub name: String,
    /// What it looks like. A market has none: it is an open square.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<Front>,
    /// The towns with no room for one. There it sells at the market.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub at_market: Vec<String>,
}

/// All of them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Shops {
    #[serde(default)]
    format: u32,
    /// The kinds, in the file's order.
    pub types: Vec<Shop>,
}

impl Shops {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Shops, Refused> {
        read_format(file, text, 1)
    }

    /// The shops that sell at the market of a town, in the file's order.
    pub fn at_market<'a>(&'a self, town: &'a str) -> impl Iterator<Item = &'a Shop> {
        self.types
            .iter()
            .filter(move |t| t.at_market.iter().any(|at| at == town))
    }

    /// The shop that a spot of this kind is, if it is one.
    pub fn of(&self, kind: &str) -> Option<&Shop> {
        self.types.iter().find(|t| t.id == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_atlas_says_what_a_shop_looks_like() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/shops/shops.json");
        let all = Shops::read("shops.json", &std::fs::read_to_string(file).unwrap()).unwrap();
        let smith = all.of("blacksmith").expect("a blacksmith");
        let front = smith.front.as_ref().expect("it has a front");
        assert!(front.chimney);
        for shop in &all.types {
            let Some(front) = &shop.front else { continue };
            let (dots, [wide, high]) = front.dots();
            assert!(!dots.is_empty(), "{} has an empty sign", shop.id);
            assert!(wide <= 8 && high <= 8, "{}: {wide} by {high}", shop.id);
        }
        assert!(all.of("market").expect("a market").front.is_none());
        assert!(all.of("landmark").is_none());
    }

    #[test]
    fn a_wrong_colour_is_refused() {
        let text = r#"{"format": 1, "types": [{"id": "a", "name": "A",
            "front": {"awning": ["red", "ffffff"], "board": "ffffff", "ink": {}, "sign": []}}]}"#;
        assert!(Shops::read("shops.json", text).is_err());
    }
}
