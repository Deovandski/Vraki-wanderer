//! `life/life.json`: who is on the road, and how often.
//!
//! "Where everybody is comes from the date alone, so every game that follows these rules sees the same" trader "on the
//! same road on the same day." So this engine throws the Atlas's own dice.

use crate::{Refused, refuse};
use serde::Deserialize;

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

/// The part of the file that this engine reads.
#[derive(Debug, Clone, Deserialize)]
pub struct Life {
    format: String,
    version: u32,
    /// The traders.
    pub trader: Trader,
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
    fn it_throws_the_same_as_the_atlas() {
        let mut roll = dice("trader 0 forway sanbi 379600");
        // What the Atlas's own function gives.
        for n in [0.668335450347513, 0.7076447277795523, 0.06385141331702471] {
            assert_eq!(roll(), n);
        }
    }
}
