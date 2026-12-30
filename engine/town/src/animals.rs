//! The animals of a town: the Eguas that pull its wagons, the Wingas in its air, and the Woolies of Gandew.
//!
//! What they look like and where they live is the World Lore's (Fauna.md). How many there are, and where each one goes,
//! is this engine's own rule. Like the people, none of them is stored: a name and the time say where it is.

use crate::dice::Dice;
use crate::geometry::{V2, gap};
use crate::people;
use crate::raise::{BODY, Town};

/// Which animal it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Animal {
    /// "The foundation of trading across the four Kingdoms". It pulls a covered wagon.
    Egua,
    /// A blue parrot that carries the mail. The ones of Tolerideme are pink, and bigger.
    Winga {
        /// Is it one of those?
        pink: bool,
    },
    /// "A hybrid between cow & sheep". The males are bigger, with longer horns.
    Wooly {
        /// Is it one of those?
        male: bool,
    },
    /// "Bruntos makes great companions!" Apes with a pale mane, a little smaller than people (Beasts.md).
    Brunto {
        /// Is it one of the males, which are bigger?
        male: bool,
    },
    /// "A seal-like mammal that lives in the far south most of the year" (Beasts.md, White Roundies).
    Roundie {
        /// Is it one of the males, which are bigger?
        male: bool,
        /// Is it in the water?
        swims: bool,
    },
    /// "Looks like a fox, but it is as rocky as a horned lizard. Very friendly with humans" (Fauna.md).
    Sayna {
        /// Is it one of the males, which have spots? The females have stripes.
        male: bool,
    },
}

/// An animal at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beast {
    /// Which one it is.
    pub animal: Animal,
    /// Where it is.
    pub at: V2,
    /// How high its feet are over the ground.
    pub high: f32,
    /// Which way it looks, one metre long.
    pub way: V2,
    /// How far it is in its step or its wing beat, from 0 to 1. Nothing for one that stands still.
    pub step: Option<f32>,
}

/// Woolies in a pasture, or Bruntos in their garden.
#[derive(Debug, Clone)]
pub(crate) struct Herd {
    pub animal: Animal,
    pub at: V2,
    /// How far from the middle they go.
    pub r: f32,
    pub count: u8,
    pub family: Dice,
}

/// How many metres of street there are for each wagon, and the least width of half a street that has any.
const APART: f32 = 130.0;
const WIDE: f32 = 2.2;
/// A wagon and its Egua, from the middle to either end, and how far from the end of a street it comes into sight.
const REACH: f32 = 3.0;
const CORNER: f32 = 6.0;
/// One Winga flies in every square of the sky this wide.
const SKY: f32 = 110.0;

/// The part of a round that is over: kept small, so that a long visit stays as smooth as a short one.
pub(crate) fn part(seconds: f64, every: f32, from: f32) -> f32 {
    (seconds / f64::from(every) + f64::from(from)).rem_euclid(1.0) as f32
}

impl Town {
    /// Every animal within `far` metres of whoever stands at a spot: `seconds` after the visit began, at an `hour` of the day.
    pub fn animals(&self, at: V2, far: f32, seconds: f64, hour: f32) -> Vec<Beast> {
        let (from, room) = self.eyes(at);
        if room.is_some() {
            return vec![];
        }
        let awake = people::out(hour);
        let mut found = self.wagons(from, far, seconds, awake);
        if !self.indoors(at) {
            self.wingas(&mut found, from, far, seconds, awake);
        }
        found.extend(self.companions(from, far, seconds, awake));
        for h in self.herds.iter().filter(|h| gap(h.at, from) < far + h.r) {
            // At night they lie down where they are; standing still has to do for that.
            found
                .extend((0..h.count).map(|n| graze(h, n, if awake > 0.5 { seconds } else { 0.0 })));
        }
        found
    }

    fn wagons(&self, from: V2, far: f32, seconds: f64, awake: f32) -> Vec<Beast> {
        let mut found = vec![];
        for p in self.paths.iter().filter(|p| p.carts && p.half >= WIDE) {
            let open = p.long - 2.0 * CORNER;
            if open < 4.0 * REACH || !people::near(&p.line, from, far) {
                continue;
            }
            // All of a street go at one pace, and as far apart as they can, so that none drives into another.
            let mut street = p.family.numbered([0, 1, 0]);
            let count = (street.roll() + p.long / APART) as u16;
            let (pace, begin) = (street.between(1.3, 1.9), street.roll());
            for n in 0..count {
                if !p.family.numbered([i64::from(n), 1, 1]).chance(awake) {
                    continue;
                }
                // Up the street, out of sight, and down again.
                let from_start = begin + f32::from(n) / f32::from(count);
                let gone = part(seconds, 2.0 * p.long / pace, from_start) * 2.0 * p.long;
                let (on, back) = if gone < p.long {
                    (gone, 1.0)
                } else {
                    (2.0 * p.long - gone, -1.0)
                };
                if !(CORNER..p.long - CORNER).contains(&on) {
                    continue;
                }
                let ends = [on + back * REACH, on - back * REACH].map(|v| people::spot(&p.line, v));
                let [Some((a, _)), Some((b, _))] = ends else {
                    continue;
                };
                let long = gap(a, b).max(0.1);
                let way = [(a[0] - b[0]) / long, (a[1] - b[1]) / long];
                // On the right side of the street, and in the middle of what is free there.
                let beside = if p.middle > 0.0 {
                    (p.middle + p.half) / 2.0
                } else {
                    p.half * 0.45
                };
                let right = [-way[1], way[0]].map(|v| v * beside);
                let place = |m: V2| [m[0] + right[0], m[1] + right[1]];
                let m = place([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
                let clear = [m, place(a), place(b)].iter().all(|q| {
                    self.ground.at(q[0], q[1]).walkable() && self.solids.clear(*q, 2.0 * BODY)
                });
                if clear && gap(m, from) < far {
                    found.push(Beast {
                        animal: Animal::Egua,
                        at: m,
                        high: 0.0,
                        way,
                        step: Some((gone / 1.8).fract()),
                    });
                }
            }
        }
        found
    }

    fn wingas(&self, found: &mut Vec<Beast>, from: V2, far: f32, seconds: f64, awake: f32) {
        let family = Dice::new(&format!("{}/wingas", self.id));
        let animal = Animal::Winga {
            pink: self.id == "tolerideme",
        };
        // "Larger population on Wingarest" (Fauna.md).
        let count = if self.id == "wingarest" { 5 } else { 1 };
        let cell = |v: f32| (v / SKY).floor() as i64;
        for i in cell(from[0] - far)..=cell(from[0] + far) {
            for j in cell(from[1] - far)..=cell(from[1] + far) {
                for n in 0..count {
                    let mut dice = family.numbered([i, j, n]);
                    if !dice.chance(awake) {
                        continue;
                    }
                    let m = [i, j].map(|k| (k as f32 + dice.roll()) * SKY);
                    let b = soar(animal, m, &mut dice, seconds);
                    if gap(b.at, from) < far {
                        found.push(b);
                    }
                }
            }
        }
    }
}

/// In wide rounds over the roofs.
fn soar(animal: Animal, m: V2, dice: &mut Dice, seconds: f64) -> Beast {
    const PACE: f32 = 8.0;
    let r = dice.between(18.0, 45.0);
    let side = if dice.chance(0.5) { 1.0 } else { -1.0 };
    let (low, begin, dip) = (dice.between(9.0, 16.0), dice.roll(), dice.roll());
    let turn = std::f32::consts::TAU;
    let (s, c) = (part(seconds, turn * r / PACE, begin) * turn).sin_cos();
    Beast {
        animal,
        at: [m[0] + c * r, m[1] + s * r * side],
        high: low + 1.5 * (part(seconds, 11.0, dip) * turn).sin(),
        way: [-s, c * side],
        step: Some(part(seconds, 0.5, dip)),
    }
}

/// A few steps to fresh grass every now and then, and long stops between them.
fn graze(h: &Herd, n: u8, seconds: f64) -> Beast {
    /// How far from its own spot one goes.
    const ROAM: f32 = 1.7;
    /// The part of the time that it walks.
    const WALKS: f32 = 0.22;
    let own = h.family.numbered([i64::from(n), 0, 0]);
    let mut dice = own.clone();
    let every = dice.between(14.0, 24.0);
    let time = seconds / f64::from(every) + f64::from(dice.roll());
    let (stop, gone) = (time.floor(), time.fract() as f32);
    // Each has a place of its own, so that no two walk into each other.
    let around = f32::from(n) * 2.399_963;
    let far = (h.r - ROAM) * ((f32::from(n) + 0.5) / f32::from(h.count)).sqrt();
    let home = [h.at[0] + around.cos() * far, h.at[1] + around.sin() * far];
    let spot = |k: i64| {
        let mut dice = h.family.numbered([i64::from(n), 1, k]);
        let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
        let r = ROAM * dice.between(0.3, 1.0);
        [home[0] + c * r, home[1] + s * r]
    };
    let (a, b) = (spot(stop as i64), spot(stop as i64 + 1));
    let on = (gone / WALKS).min(1.0);
    let long = gap(a, b).max(1e-3);
    Beast {
        animal: match h.animal {
            Animal::Wooly { .. } => Animal::Wooly {
                male: n.is_multiple_of(5),
            },
            Animal::Brunto { .. } => Animal::Brunto {
                male: n.is_multiple_of(2),
            },
            other => other,
        },
        at: crate::geometry::along(a, b, on),
        high: 0.0,
        way: [(b[0] - a[0]) / long, (b[1] - a[1]) / long],
        step: (on < 1.0).then_some((on * long / 1.2).fract()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn woolies_stay_in_their_pasture_and_out_of_each_other() {
        let herd = Herd {
            animal: Animal::Wooly { male: true },
            at: [100.0, -50.0],
            r: 15.0,
            count: 14,
            family: Dice::new("herd"),
        };
        for t in 0..300 {
            let t = 5_000.0 + f64::from(t) * 0.7;
            let all: Vec<Beast> = (0..14).map(|n| graze(&herd, n, t)).collect();
            for (n, a) in all.iter().enumerate() {
                assert!(gap(a.at, herd.at) <= herd.r + 0.01);
                assert!(gap(a.at, graze(&herd, n as u8, t + 0.05).at) < 0.2);
                for b in &all[..n] {
                    assert!(gap(a.at, b.at) > 1.5, "{a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn a_winga_flies_smoothly_and_over_the_roofs() {
        for n in 0..30 {
            let at = |t: f64| {
                let mut dice = Dice::new("winga").numbered([n, 0, 0]);
                soar(Animal::Winga { pink: false }, [0.0; 2], &mut dice, t)
            };
            for k in 0..100 {
                let t = 9_000.0 + f64::from(k) * 0.6;
                assert!(gap(at(t).at, at(t + 0.05).at) < 0.6);
                assert!(at(t).high > 7.0);
            }
        }
    }
}
