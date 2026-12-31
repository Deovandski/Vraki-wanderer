//! What somebody rides on themselves: the Shared Wagon or the Shared Boat.

use crate::{Ears, Listening, tread};
use town::{Kind, V2};

/// A wagon or a boat with whoever listens on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ride {
    /// Where its middle is, east and south.
    pub at: V2,
    /// Which way it goes, one long.
    pub way: V2,
    /// How fast, in metres a second.
    pub pace: f32,
    /// Is it a boat?
    pub afloat: bool,
}

impl Ears {
    /// Its Egua and its wheels, or the water along its side.
    pub(crate) fn ride(&mut self, l: &mut Listening<'_>, ground: &impl Fn(V2) -> Kind) {
        /// How far an Egua gets from one hoof to the next, in metres, and how many hooves one tells apart in a second.
        const HOOF: f64 = 0.6;
        const MOST: f64 = 11.0;
        /// Which number it has among the wagons and the shores, so that it is none of the town's.
        const OWN: usize = 9;
        let Some(r) = l.who.rides else { return };
        let goes = (r.pace / 5.0).min(1.0);
        let [x, z] = r.at;
        for k in l.slots(3.0) {
            let mut dice = l.family.numbered([k, 0, 12]);
            if goes > 0.3 && dice.chance(0.35) {
                let when = k as f64 * 3.0 + f64::from(dice.roll()) * 2.0;
                l.once("wagon/creak", when, [x, 0.4, z], 0.8, &mut dice);
            }
        }
        if r.afloat {
            l.on("river", OWN, [x, 0.0, z], 0.3 + 0.5 * goes, false);
            return;
        }
        let front = [x + r.way[0] * 3.0, 0.0, z + r.way[1] * 3.0];
        let stone = l.now.snow <= 0.4 && matches!(tread(ground(r.at)), "stone" | "wood");
        l.on(
            "wagon",
            OWN,
            [x, 0.4, z],
            goes * if stone { 0.9 } else { 0.65 },
            false,
        );
        let rate = (f64::from(r.pace) / HOOF).min(MOST);
        let before = self.trot;
        self.trot += rate * (l.to - l.from).max(0.0);
        let mut hoof = before.floor() + 1.0;
        while rate > 0.5 && hoof <= self.trot {
            let mut dice = l.family.numbered([hoof as i64, 0, 13]);
            let much = [1.0, 0.62, 0.85, 0.55][hoof as usize % 4];
            let cue = if stone { "hoof/stone" } else { "hoof/earth" };
            l.once(cue, l.from + (hoof - before) / rate, front, much, &mut dice);
            hoof += 1.0;
        }
    }
}
