//! Bentis: small, round, puffy birds, black and blue, that call like a bem-te-vi.
//!
//! Deovandski made them up on 2026-12-31: "Have it be a puffy black and blue bird like it looks nearly perfect round with
//! a small beak (it has weird shaped feathers like it's normal feathers inside but outside it has this wool like thing
//! coming out". So they call like the great kiskadee, and "when you hear the bem-te-vi call it's from an actual bird".
//!
//! Neither the World Lore nor the Atlas has them yet. **Every number here is this engine's guess,** until they do: how
//! large one is, where they live, how many there are, and when they are awake.
//!
//! None is stored, like everybody else in the streets: a family has some perches, and the time says on which one each of
//! its birds is, or between which two it flies.

use crate::animals::{Animal, Beast};
use crate::dice::Dice;
use crate::geometry::{V2, along, gap, nearest_on, walk};
use crate::raise::Town;
use crate::steps::pause;
use crate::thing::{Sprite, Stand};
use crate::watched::{Going, Moment};
use std::collections::HashMap;

/// From its feet to the top of its wool, and as wide, in metres: as long as a great kiskadee.
pub const SIZE: f32 = 0.24;
/// A family has a stretch of street this long to itself, and lives in this part of them.
const APART: f32 = 60.0;
const LIVES: f32 = 0.7;
/// How many there are in one, at most.
const MOST: u8 = 3;
/// When they are out, each up to an hour later and to bed an hour earlier.
const DAY: [f32; 2] = [5.5, 19.0];

/// How far from the middle of its stretch a family goes.
const REACH: f32 = 7.5;
/// How many perches it has on the ground, and how many up on something.
const LOW: usize = 5;
const HIGH: usize = 3;
/// It moves once in this many seconds, if at all, and goes to another perch after this many times.
const BEAT: f64 = 1.8;
const STAYS: i64 = 9;
/// How far from its place on the ground it hops.
const HOPS: f32 = 0.25;
/// Metres a second in the air, and wing beats.
const PACE: f32 = 6.5;
const FLAPS: f64 = 8.0;

/// Where one sits.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Perch {
    at: V2,
    /// How high, and how far from its middle each bird sits, so that no two sit in each other.
    high: f32,
    aside: f32,
}

/// Some that live beside each other.
#[derive(Debug, Clone)]
pub(crate) struct Family {
    at: V2,
    count: u8,
    perches: Vec<Perch>,
    dice: Dice,
}

impl Family {
    /// Where one of them wants to be in a beat.
    fn place(&self, n: u8, beat: i64) -> (V2, f32) {
        let own = i64::from(n);
        let from = self.dice.numbered([own, 0, 0]).between(0.0, STAYS as f32) as i64;
        let stay = (beat + from).div_euclid(STAYS);
        let p = *self.dice.numbered([own, 1, stay]).pick(&self.perches);
        let around = |a: f32, r: f32| {
            let (s, c) = (a * std::f32::consts::TAU).sin_cos();
            [c * r, s * r]
        };
        let [mut x, mut z] = around(f32::from(n) / f32::from(MOST), p.aside);
        if p.high == 0.0 {
            // Now and then it finds nothing, and stays where it hopped to last.
            let mut dice = self.dice.numbered([own, 2, beat]);
            let last = if dice.chance(0.4) { beat - 1 } else { beat };
            let mut dice = self.dice.numbered([own, 3, last]);
            let hop = around(dice.roll(), HOPS * dice.roll());
            (x, z) = (x + hop[0], z + hop[1]);
        }
        ([p.at[0] + x, p.at[1] + z], p.high)
    }

    /// One of them at a moment.
    fn bird(&self, n: u8, seconds: f64) -> Beast {
        let begin = self.dice.numbered([i64::from(n), 4, 0]).roll();
        let time = seconds / BEAT + f64::from(begin);
        let beat = time.floor() as i64;
        let gone = (time - time.floor()) as f32 * BEAT as f32;
        let (from, to) = (self.place(n, beat - 1), self.place(n, beat));
        let long = gap(from.0, to.0);
        let flies = long > 1.2 || from.1 != to.1;
        let takes = if flies {
            (long / PACE + 0.3).min(BEAT as f32 * 0.95)
        } else {
            0.26
        };
        let on = (gone / takes).min(1.0);
        let up = if flies {
            (0.22 * long).clamp(0.4, 2.0)
        } else {
            0.25 * long
        };
        // On something high it sits still, and looks elsewhere now and then.
        let mut looks = self.dice.numbered([i64::from(n), 5, beat.div_euclid(3)]);
        let (s, c) = (looks.roll() * std::f32::consts::TAU).sin_cos();
        let way = if long > 0.02 && (on < 1.0 || to.1 == 0.0) {
            [(to.0[0] - from.0[0]) / long, (to.0[1] - from.0[1]) / long]
        } else {
            [s, c]
        };
        let soft = if flies {
            on * on * (3.0 - 2.0 * on)
        } else {
            on
        };
        Beast {
            animal: Animal::Benti,
            at: along(from.0, to.0, soft),
            high: from.1 + (to.1 - from.1) * soft + up * 4.0 * on * (1.0 - on),
            way,
            step: (flies && on < 1.0).then(|| (seconds * FLAPS + f64::from(begin)).fract() as f32),
        }
    }
}

impl Town {
    /// Finds the perches of every family.
    pub(crate) async fn settle_bentis(&mut self) {
        // Nobody has seen one under a mountain.
        if self.cave {
            return;
        }
        let square = |p: V2| p.map(|v| (v / REACH).floor() as i32);
        let mut tops: HashMap<[i32; 2], Vec<Perch>> = HashMap::new();
        for t in &self.things {
            let (high, aside) = match t.stand {
                Stand::Sprite(
                    Sprite::RoundTree
                    | Sprite::Pine
                    | Sprite::Redtree
                    | Sprite::DryTree
                    | Sprite::DeadTree
                    | Sprite::SnowPine,
                ) if t.high < 9.0 => (0.96 * t.high, 0.3),
                Stand::Sprite(Sprite::Lamp) => (t.high, 0.18),
                Stand::Model(n) if self.models[usize::from(n)].row => {
                    (self.models[usize::from(n)].shape.model.bounds()[1][1], 0.18)
                }
                _ => continue,
            };
            let at = [t.x, t.z];
            tops.entry(square(at))
                .or_default()
                .push(Perch { at, high, aside });
        }
        pause().await;
        let dice = Dice::new(&format!("{}/bentis", self.id));
        // One family where every walk begins, and the others along the streets.
        let mut homes = vec![self.start.0];
        for path in &self.paths {
            let mut own = path.family.numbered([0, 0, 7]);
            let mut line = vec![];
            walk(&path.line, APART, |p, _, _| line.push(p));
            line.retain(|_| own.chance(LIVES));
            homes.extend(line);
        }
        let mut families: Vec<Family> = vec![];
        for (k, at) in homes.into_iter().enumerate() {
            if k % 16 == 0 {
                pause().await;
            }
            if families.iter().any(|f| gap(f.at, at) < 0.6 * APART) {
                continue;
            }
            let dice = dice.numbered([k as i64, 0, 0]);
            let perches = self.perches(at, &tops, square, dice.clone());
            if perches.len() > 1 {
                let count = 1 + (dice.numbered([1, 0, 0]).roll() * f32::from(MOST)) as u8;
                families.push(Family {
                    at,
                    count: count.min(MOST),
                    perches,
                    dice,
                });
            }
        }
        self.bentis = families;
    }

    fn perches(
        &self,
        home: V2,
        tops: &HashMap<[i32; 2], Vec<Perch>>,
        square: impl Fn(V2) -> [i32; 2],
        mut dice: Dice,
    ) -> Vec<Perch> {
        // From one to every other the air is free, but for what they sit on.
        let free = |a: &Perch, b: &Perch| {
            let long = gap(a.at, b.at);
            (0..=(long / 0.4) as usize)
                .map(|k| k as f32 * 0.4)
                .filter(|g| (a.high == 0.0 || *g > 0.9) && (b.high == 0.0 || long - g > 0.9))
                .all(|g| {
                    self.solids
                        .clear(along(a.at, b.at, g / long.max(0.1)), SIZE)
                })
        };
        let mut all: Vec<Perch> = vec![];
        let [i, j] = square(home);
        let mut near: Vec<Perch> = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |z| [i + x, j + z]))
            .filter_map(|s| tops.get(&s))
            .flatten()
            .filter(|p| gap(p.at, home) < REACH)
            .copied()
            .collect();
        near.sort_by(|a, b| gap(a.at, home).total_cmp(&gap(b.at, home)));
        for p in near {
            if all.len() < HIGH && all.iter().all(|q| free(q, &p)) {
                all.push(p);
            }
        }
        let high = all.len();
        // On the ground they keep out of everybody's way, beside the street.
        let streets: Vec<_> = self
            .paths
            .iter()
            .filter(|p| crate::people::near(&p.line, home, 2.0 * REACH))
            .collect();
        for _ in 0..40 {
            let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
            let r = dice.between(2.0, REACH);
            let p = Perch {
                at: [home[0] + c * r, home[1] + s * r],
                high: 0.0,
                aside: 0.6,
            };
            let beside = |s: &&crate::people::Path| {
                nearest_on(&s.line, p.at).is_none_or(|n| n.1 > 0.9 * s.half)
            };
            if all.len() < high + LOW
                && self.ground.at(p.at[0], p.at[1]).walkable()
                && self.solids.clear(p.at, 0.6 + HOPS + SIZE / 2.0)
                && streets.iter().all(beside)
                && all.iter().all(|q| gap(q.at, p.at) > 1.7 && free(q, &p))
            {
                all.push(p);
            }
        }
        all
    }

    /// Those that one could see from here.
    pub(crate) fn flock(&self, from: V2, far: f32, now: Moment<'_>) -> Vec<Beast> {
        let mut found = vec![];
        for (k, f) in self.bentis.iter().enumerate() {
            if gap(f.at, from) > far + REACH {
                continue;
            }
            for n in 0..f.count {
                let mut own = f.dice.numbered([i64::from(n), 6, 0]);
                let day = [DAY[0] + own.roll(), DAY[1] - own.roll()];
                let due = (day[0]..day[1]).contains(&now.hour);
                let b = f.bird(n, now.seconds);
                let key = (Going::Benti, k as i64, i64::from(n));
                if gap(b.at, from) < far && now.shows(key, due, b.at) {
                    found.push(b);
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family() -> Family {
        let perch = |x: f32, z: f32, high: f32, aside: f32| Perch {
            at: [x, z],
            high,
            aside,
        };
        Family {
            at: [0.0; 2],
            count: 3,
            perches: vec![
                perch(5.0, 0.0, 0.0, 0.6),
                perch(-4.0, 3.0, 0.0, 0.6),
                perch(0.0, -6.0, 2.9, 0.18),
                perch(1.0, 7.0, 5.0, 0.3),
            ],
            dice: Dice::new("benti"),
        }
    }

    #[test]
    fn a_benti_never_jumps_and_comes_back_to_the_ground() {
        const FRAME: f64 = 0.02;
        let f = family();
        let (mut flew, mut sat) = (0, 0);
        for n in 0..3 {
            for k in 0..20_000 {
                let t = 4_000.0 + f64::from(k) * FRAME;
                let (a, b) = (f.bird(n, t), f.bird(n, t + FRAME));
                assert!(gap(a.at, b.at) < 0.35, "{a:?} {b:?}");
                assert!((a.high - b.high).abs() < 0.25, "{a:?} {b:?}");
                assert!(a.high >= 0.0);
                match a.step {
                    Some(_) => flew += 1,
                    None => sat += 1,
                }
            }
        }
        assert!(flew > 2_000 && sat > 10 * flew, "{flew} {sat}");
    }

    #[test]
    fn no_two_sit_in_each_other() {
        let f = family();
        for k in 0..6_000 {
            let t = f64::from(k) * 0.21;
            let all: Vec<Beast> = (0..3).map(|n| f.bird(n, t)).collect();
            for (n, a) in all.iter().enumerate() {
                for b in all[..n]
                    .iter()
                    .filter(|b| b.step.is_none() && a.step.is_none())
                {
                    let far = gap(a.at, b.at).hypot(a.high - b.high);
                    assert!(far > 0.9 * SIZE, "{a:?} {b:?}");
                }
            }
        }
    }
}
