//! `life/life.json`: who is on the road, who is in the streets, and how often.
//!
//! "Where everybody is comes from the date alone, so every game that follows these rules sees the same" trader "on the
//! same road on the same day." So this engine throws the Atlas's own dice.

use crate::{Refused, refuse};
use serde::{Deserialize, Serialize};

/// The rules for the traders.
#[derive(Debug, Clone, Deserialize)]
pub struct Trader {
    /// The chance that one leaves on a day, each way: on a main road, on any other one, and on those to Cruro.
    pub main: f64,
    /// See [`Trader::main`].
    pub other: f64,
    /// See [`Trader::main`].
    pub cruro: f64,
    /// How long after sunrise they leave, in days: at the least, and at the most.
    pub leaves: [f64; 2],
    /// Where none ever goes, or comes from.
    pub never_to: Vec<String>,
}

/// How many walk and drive through a town by day.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Crowd {
    /// The metres of a street for each person in it.
    pub person_every: f32,
    /// The metres of a wide street for each covered wagon.
    pub wagon_every: f32,
    /// The towns where some streets have more.
    #[serde(default)]
    busier: Vec<Busier>,
}

/// A town with streets that are busier than others.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Busier {
    place: String,
    /// Their ids in the layout of the town.
    ways: Vec<String>,
    /// How many times as many people and wagons they have.
    times: f32,
}

impl Crowd {
    /// How many times as many there are in a street of a town as elsewhere.
    pub fn times(&self, town: &str, way: &str) -> f32 {
        let of = self.busier.iter().filter(|b| b.place == town);
        let of = of.filter(|b| b.ways.iter().any(|w| w == way));
        of.map(|b| b.times).fold(1.0, f32::max)
    }

    /// Numbers that would fill a street or a town for good are a mistake in the file.
    fn fits(&self) -> bool {
        self.person_every >= 2.0
            && self.wagon_every >= 20.0
            && self.busier.iter().all(|b| (1.0..=8.0).contains(&b.times))
    }
}

/// The part of the file that this engine reads.
#[derive(Debug, Clone, Deserialize)]
pub struct Life {
    format: String,
    version: u32,
    /// The traders.
    pub trader: Trader,
    /// Who is in the streets.
    pub town: Crowd,
}

impl Life {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Life, Refused> {
        let life: Life = serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        if life.format != "vraki-life" || life.version != 1 {
            return refuse(format!(
                "{file} is {} {}, and this engine reads vraki-life 1",
                life.format, life.version
            ));
        }
        if !life.town.fits() {
            return refuse(format!("{file} has far too many people or wagons"));
        }
        Ok(life)
    }
}

/// The Atlas's dice (`dice` in its `src/atlas/pixel/canvas.ts`): the same word always throws the same numbers from 0 to 1.
pub fn dice(word: &str) -> impl FnMut() -> f64 + use<> {
    let mut a = 2_166_136_261_u32;
    for c in word.encode_utf16() {
        a = (a ^ u32::from(c)).wrapping_mul(16_777_619);
    }
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forways_main_roads_are_busier() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/life/life.json");
        let life = Life::read("life.json", &std::fs::read_to_string(file).unwrap()).unwrap();
        let town = &life.town;
        assert_eq!([town.person_every, town.wagon_every], [16.0, 130.0]);
        assert_eq!(town.times("forway", "street-3"), 2.0);
        assert_eq!(town.times("forway", "street-4"), 1.0);
        assert_eq!(town.times("sanbi", "street-3"), 1.0);
    }

    #[test]
    fn it_throws_the_same_as_the_atlas() {
        let mut roll = dice("trader 0 forway sanbi 379600");
        // What the Atlas's own function gives.
        for n in [0.668335450347513, 0.7076447277795523, 0.06385141331702471] {
            assert_eq!(roll(), n);
        }
    }
}
