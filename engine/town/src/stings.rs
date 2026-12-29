//! The Sweet Stings of Sweetlake: bees as big as a person, their nests and the flowers they feed on.
//!
//! "Massive anthill-like constructs to store honey" and "big flowers that evolved alongside Sweet Sting" (the World
//! Lore, Beasts.md and Land.md). The Atlas says where the nests are, and how many stings and flowers its picture shows.
//! One in that picture stands for a few here, where one walks among them; how many, and how they fly, is this engine's.
//!
//! Like the people in the streets, a sting is never stored: its name and the time say where it is.

use crate::geometry::{V2, gap};
use crate::ground::Kind;
use crate::raise::{BODY, Raising, Town};
use crate::solid::Solids;
use crate::thing::{Source, Sprite, Stand, Thing};
use crate::{Dice, people};
use atlas::Origin;

/// How wide and how high a nest is, in metres: "taller than a house" (the Atlas's `landmarks.ts`).
pub(crate) const NEST: V2 = [9.0, 13.0];
/// How many flowers and stings one in the Atlas's picture stands for.
const FLOWERS: f32 = 6.0;
const STINGS: f32 = 3.0;
/// How far from its nest a flower grows, and how far a sting flies, in metres.
pub(crate) const GARDEN: f32 = 26.0;
const FLIGHT: [f32; 2] = [9.0, 38.0];
/// How fast a sting flies, in metres a second.
const PACE: f32 = 5.0;

/// The stings of one nest.
#[derive(Debug, Clone)]
pub(crate) struct Swarm {
    at: V2,
    count: u16,
    family: Dice,
}

/// A Sweet Sting in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sting {
    /// Where it is.
    pub at: V2,
    /// How high its feet are over the ground.
    pub high: f32,
    /// Which way it flies, one metre long.
    pub way: V2,
    /// Are its wings up?
    pub up: bool,
}

/// Every nest, the great hive included.
pub(crate) fn nests(r: &Raising<'_>) -> Vec<Thing> {
    let nest = |t: &&Thing| matches!(t.stand, Stand::Nest | Stand::Hive);
    r.things.iter().filter(nest).copied().collect()
}

/// How many of something each nest gets.
fn share(of: Option<u16>, each: f32, nests: usize) -> u16 {
    (f32::from(of.unwrap_or(0)) * each / nests.max(1) as f32).ceil() as u16
}

/// Lets the flowers grow around the nests. The woods keep away from them (`plants.rs`).
pub(crate) fn grow(r: &mut Raising<'_>) {
    const BLOOMS: [Sprite; 5] = [
        Sprite::PinkBloom,
        Sprite::VioletBloom,
        Sprite::WhiteBloom,
        Sprite::GoldBloom,
        Sprite::BlueBloom,
    ];
    let nests = nests(r);
    let each = share(r.look.flowers, FLOWERS, nests.len());
    if each == 0 {
        return;
    }
    let source = r.add_source(Source {
        part: None,
        item: "flowers".into(),
        label: "a flower of the Sweet Stings".into(),
        origin: Origin::default(),
        rule: Some("around every nest, by how many the Atlas's picture has"),
        file: Some("drafts/pixel.json"),
    });
    let family = r.dice("flowers");
    let solids = Solids::new(&r.things);
    let mut flowers: Vec<Thing> = vec![];
    for (n, nest) in nests.iter().enumerate() {
        let at = [nest.x, nest.z];
        r.ground.round(at, GARDEN + 4.0, &|k| {
            (k == Kind::Forest).then_some(Kind::Grass)
        });
        for i in 0..each {
            let mut dice = family.numbered([n as i64, i64::from(i), 0]);
            let bloom = *dice.pick(&BLOOMS);
            // A few throws, because a nest can stand right by the water.
            let found = (0..12).find_map(|_| {
                let near = nest.w / 2.0 + 1.5;
                let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
                let far = near + (GARDEN - near) * dice.roll().sqrt();
                let p = [at[0] + c * far, at[1] + s * far];
                let kind = r.ground.at(p[0], p[1]);
                let room = flowers.iter().all(|f| gap([f.x, f.z], p) > 1.6);
                let free = kind.country() && kind.walkable() && solids.clear(p, 2.0 * BODY);
                (room && free).then_some(p)
            });
            let Some([x, z]) = found else {
                continue;
            };
            let high = dice.between(1.6, 2.3);
            flowers.push(Thing {
                stand: Stand::Sprite(bloom),
                x,
                z,
                w: high,
                d: 0.0,
                turn: 0.0,
                high,
                source,
                lot: None,
            });
        }
    }
    r.things.append(&mut flowers);
}

pub(crate) fn swarms(r: &Raising<'_>) -> Vec<Swarm> {
    let nests = nests(r);
    let each = share(r.look.swarm, STINGS, nests.len());
    let swarm = |(n, t): (usize, &Thing)| Swarm {
        at: [t.x, t.z],
        // "The biggest known Hive" (the World Lore, City.md).
        count: each * if t.stand == Stand::Hive { 3 } else { 1 },
        family: r.dice(&format!("stings/{n}")),
    };
    nests.iter().enumerate().map(swarm).collect()
}

impl Town {
    /// Every Sweet Sting within `far` metres of whoever stands at a spot: `seconds` after the visit began, at an `hour` of the day.
    pub fn stings(&self, at: V2, far: f32, seconds: f64, hour: f32) -> Vec<Sting> {
        let (from, room) = self.eyes(at);
        if room.is_some() {
            return vec![];
        }
        let awake = people::out(hour);
        let near = |s: &&Swarm| gap(s.at, from) < far + FLIGHT[1] * 1.3;
        let mut found = vec![];
        for s in self.swarms.iter().filter(near) {
            for n in 0..s.count {
                let mut dice = s.family.numbered([i64::from(n), 0, 0]);
                if !dice.chance(awake) {
                    continue;
                }
                let sting = fly(s.at, &mut dice, seconds);
                if gap(sting.at, from) < far {
                    found.push(sting);
                }
            }
        }
        found
    }
}

/// Round and round its nest, nearer and farther, higher and lower.
fn fly(nest: V2, dice: &mut Dice, seconds: f64) -> Sting {
    let round = dice.between(FLIGHT[0], FLIGHT[1]);
    let side = if dice.chance(0.5) { 1.0 } else { -1.0 };
    let (begin, dip, low) = (dice.roll(), dice.roll(), dice.between(1.2, 5.0));
    let beat = dice.roll();
    // Turns of the circle, kept small so that a long visit stays as smooth as a short one.
    let turns = |every: f32, from: f32| {
        let gone = seconds / f64::from(every) + f64::from(from);
        gone.fract() as f32 * std::f32::consts::TAU
    };
    let lap = std::f32::consts::TAU * round / PACE;
    let (s, c) = turns(lap, begin).sin_cos();
    let wave = turns(7.0, dip).sin();
    let r = round * (1.0 + 0.12 * wave);
    Sting {
        at: [nest[0] + c * r, nest[1] + s * r * side],
        high: low + 0.9 * (1.0 + turns(4.3, dip).sin()),
        way: [-s, c * side],
        up: turns(0.24, beat) < std::f32::consts::PI,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sting_flies_smoothly_and_near_its_nest() {
        for n in 0..40 {
            let at = |seconds: f64| {
                let mut dice = Dice::new("sting").numbered([n, 0, 0]);
                fly([10.0, 20.0], &mut dice, seconds)
            };
            for k in 0..200 {
                let t = 9_000.0 + f64::from(k) * 0.4;
                let (a, b) = (at(t), at(t + 0.05));
                assert!(gap(a.at, b.at) < 0.8, "{a:?} {b:?}");
                assert!((a.high - b.high).abs() < 0.2);
                assert!(a.high > 1.0 && gap(a.at, [10.0, 20.0]) < FLIGHT[1] * 1.13);
            }
        }
    }
}
