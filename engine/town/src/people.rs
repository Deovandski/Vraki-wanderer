//! Who walks in the streets.
//!
//! Nobody is stored, and nobody takes a turn. Everybody has a name (their street and a number), the name decides where
//! they walk and how fast, and the time says how far they have come. So the same second always finds the same people in
//! the same places, and a town of thousands costs nothing until somebody stands near enough to see them.
//!
//! How many there are, and that they go up and down one street or around one square, is this engine's own rule.

use crate::dice::Dice;
use crate::folk::{Build, STRIDE};
use crate::geometry::{V2, along, gap, length};
use crate::raise::{BODY, Town};

/// A street, as the people in it need it.
#[derive(Debug, Clone)]
pub(crate) struct Path {
    pub line: Vec<V2>,
    pub half: f32,
    pub long: f32,
    /// How many metres of it there are for each of its people.
    pub apart: f32,
    pub family: Dice,
    /// How far to either side of its middle nobody walks, because something stands there.
    pub middle: f32,
    /// Do wagons use it?
    pub carts: bool,
}

impl Path {
    /// Up and down a street.
    pub fn street(line: Vec<V2>, half: f32, family: Dice) -> Path {
        let long = length(&line);
        Path {
            line,
            half,
            long,
            apart: 16.0,
            family,
            middle: 0.0,
            carts: false,
        }
    }

    /// Around something people gather at: a fountain, or the stalls of a market.
    pub fn around(m: V2, r: f32, family: Dice) -> Path {
        const CORNERS: u8 = 16;
        let line = (0..=CORNERS)
            .map(|n| (f32::from(n) / f32::from(CORNERS) * std::f32::consts::TAU).sin_cos())
            .map(|(s, c)| [m[0] + c * r, m[1] + s * r])
            .collect();
        Path {
            apart: 6.0,
            ..Path::street(line, r * 0.35, family)
        }
    }
}

/// The dice that the people throw, and those of the animals that go about alone.
pub(crate) const PERSON: i64 = 0;
pub(crate) const ALONE: i64 = 4;

/// Whoever goes up and down a street, at one moment.
pub(crate) struct Walker {
    pub at: V2,
    pub way: V2,
    /// How far they are to one side of the middle of the street.
    pub side: f32,
    /// How far they have come, in metres.
    pub gone: f32,
    /// A throw of the dice, for how they look.
    pub look: f32,
}

impl Path {
    /// How far to one side of the middle somebody goes who would go there if nothing stood in the way.
    fn beside(&self, side: f32) -> f32 {
        if self.middle == 0.0 {
            return side;
        }
        let least = self.middle + BODY + 0.1;
        // Spread over what is left, so that they don't all walk right beside it.
        let part = (side / self.half).abs() / 0.8;
        let most = (0.85 * self.half).max(least);
        (least + (most - least) * part).copysign(side)
    }

    /// How many there are of those of whom one has this much of the street.
    pub fn count(&self, apart: f32) -> i64 {
        (self.long / apart) as i64
    }

    /// One of them, unless they are at home: `awake` is the part of them that is out.
    pub fn walker(&self, n: i64, dice: i64, seconds: f64, awake: f32) -> Option<Walker> {
        self.goes(&self.family, n, dice, seconds, awake)
    }

    /// The same for somebody with dice of their own.
    pub fn goes(
        &self,
        family: &Dice,
        n: i64,
        dice: i64,
        seconds: f64,
        awake: f32,
    ) -> Option<Walker> {
        let mut dice = family.numbered([n, dice, 0]);
        if !dice.chance(awake) {
            return None;
        }
        let pace = dice.between(0.9, 1.5);
        let side = self.beside(dice.between(-0.8, 0.8) * self.half);
        let look = dice.roll();
        // Up the street and down again, from a place of their own.
        let gone = f64::from(dice.roll() * 2.0 * self.long) + seconds * f64::from(pace);
        let gone = (gone % f64::from(2.0 * self.long)) as f32;
        let (on, back) = if gone < self.long {
            (gone, 1.0)
        } else {
            (2.0 * self.long - gone, -1.0)
        };
        let (m, way) = spot(&self.line, on)?;
        // Everybody keeps to one side, and changes it where they turn round.
        let way = way.map(|v| v * back);
        Some(Walker {
            at: [m[0] - way[1] * side, m[1] + way[0] * side],
            way,
            side,
            gone,
            look,
        })
    }
}

/// Somebody in the street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Person {
    /// Where they are.
    pub at: V2,
    /// Which way they walk, one metre long.
    pub way: V2,
    /// Which of the looks they have: a coat, hair and skin that belong together.
    pub look: u8,
    /// Which foot is in front.
    pub step: bool,
    /// Do they stay where they are, like an innkeeper?
    pub stays: bool,
    /// How tall they are, and what race.
    pub build: Build,
}

impl Person {
    /// Which foot is in front after so many metres.
    pub(crate) fn foot(gone: f32) -> bool {
        (gone / STRIDE) as i64 % 2 == 0
    }
}

/// How many looks there are.
pub const LOOKS: u8 = 6;
/// The dice for what somebody looks like, and those of somebody who stands.
const FOLK: i64 = 6;
/// Nobody indoors is taller than this: the rooms of this engine are 2.9 metres high.
const INDOORS: f32 = 2.75;

/// How many of a town's people are out at an hour of the day, from 0 to 1: few at night, most by day.
pub(crate) fn out(hour: f32) -> f32 {
    let up = ((hour - 5.0) / 3.0).clamp(0.0, 1.0);
    let down = ((22.5 - hour) / 4.0).clamp(0.0, 1.0);
    0.06 + 0.94 * up.min(down)
}

impl Town {
    /// Everybody within `far` metres of whoever stands at a spot: `seconds` after the visit began, at an `hour` of the day.
    pub fn people(&self, at: V2, far: f32, seconds: f64, hour: f32) -> Vec<Person> {
        let (from, room) = self.eyes(at);
        if let Some(room) = room {
            let people = self.rooms[room].people.iter().map(|p| self.known(*p));
            let people = people.chain(self.rooms[room].inner.posts.iter().map(|p| p.1));
            let named = self.acquaintances(Some(room), from, far, seconds, hour);
            return people
                .chain(named)
                .map(|mut p| {
                    p.build.high = p.build.high.min(INDOORS);
                    p.build.lift = p.build.lift.min(INDOORS - p.build.high);
                    p
                })
                .collect();
        }
        let mut found = vec![];
        let awake = out(hour);
        for p in &self.paths {
            if !near(&p.line, from, far) {
                continue;
            }
            let all = (0..p.count(p.apart))
                .filter_map(|n| Some((n, p.walker(n, PERSON, seconds, awake)?)));
            for (n, w) in all {
                if gap(w.at, from) < far
                    && self.ground.at(w.at[0], w.at[1]).walkable()
                    && self.solids.clear(w.at, BODY)
                {
                    found.push(Person {
                        at: w.at,
                        way: w.way,
                        look: (w.look * f32::from(LOOKS)) as u8,
                        step: Person::foot(w.gone),
                        stays: false,
                        build: self
                            .folk
                            .build(&mut p.family.numbered([n, FOLK, 0]))
                            .gone(w.gone),
                    });
                }
            }
        }
        let there = (self.visitors.len() as f32 * awake).round() as usize;
        let visitors = self.visitors.iter().take(there);
        let visitors = visitors.filter(|p| gap(p.at, from) < far);
        found.extend(visitors.map(|p| self.known(*p)));
        let regulars = self.regulars.iter().filter(|r| r.there(hour));
        let regulars = regulars.map(|r| r.who).filter(|p| gap(p.at, from) < far);
        found.extend(regulars.map(|p| self.known(p)));
        found.extend(self.guards(from, far, seconds, hour));
        found.extend(self.acquaintances(None, from, far, seconds, hour));
        found
    }

    /// Somebody who stands somewhere, as who they are: the same person at every visit.
    pub(crate) fn known(&self, p: Person) -> Person {
        let [x, z] = p.at.map(|v| (v * 10.0).round() as i64);
        let build = self.folk.build(&mut self.names.numbered([x, z, FOLK]));
        Person { build, ..p }
    }
}

/// Does any of a line come this near?
pub(crate) fn near(line: &[V2], p: V2, far: f32) -> bool {
    line.windows(2).any(|s| {
        [0, 1].iter().all(|i| {
            let (low, high) = (s[0][*i].min(s[1][*i]), s[0][*i].max(s[1][*i]));
            p[*i] > low - far && p[*i] < high + far
        })
    })
}

/// Where one is this far along a line, and which way it goes there.
pub(crate) fn spot(line: &[V2], on: f32) -> Option<(V2, V2)> {
    let mut done = 0.0;
    for s in line.windows(2) {
        let long = gap(s[0], s[1]);
        if long > 1e-4 && on <= done + long {
            let way = [(s[1][0] - s[0][0]) / long, (s[1][1] - s[0][1]) / long];
            return Some((along(s[0], s[1], (on - done) / long), way));
        }
        done += long;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_people_are_out_by_day_and_few_at_night() {
        assert!(out(12.0) > 0.99);
        assert!(out(2.0) < 0.1);
        assert!(out(6.5) > out(5.5));
    }

    #[test]
    fn one_goes_along_every_part_of_a_line() {
        let line = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]];
        assert_eq!(spot(&line, 4.0), Some(([4.0, 0.0], [1.0, 0.0])));
        assert_eq!(spot(&line, 12.0), Some(([10.0, 2.0], [0.0, 1.0])));
        assert_eq!(spot(&line, 16.0), None);
    }
}
