//! Who walks in the streets.
//!
//! Nobody is stored, and nobody takes a turn. Everybody has a name (their street and a number), the name decides where
//! they walk and how fast, and the time says how far they have come. So the same second always finds the same people in
//! the same places, and a town of thousands costs nothing until somebody stands near enough to see them.
//!
//! How many there are, and that they go up and down one street or around one square, is this engine's own rule.

use crate::dice::Dice;
use crate::folk::{Build, STRIDE};
use crate::geometry::{V2, gap, length};
use crate::raise::{BODY, Town};
use crate::routes::{Route, Street, share};
use crate::watched::{Going, Moment};
use std::sync::OnceLock;

/// A street, as the people in it need it.
#[derive(Debug, Clone)]
pub(crate) struct Path {
    pub line: Vec<V2>,
    pub half: f32,
    pub long: f32,
    /// How many metres of it there are for each of its people.
    pub apart: f32,
    /// And for each of its wagons.
    pub wagons: f32,
    pub family: Dice,
    /// How far to either side of its middle nobody walks, because something stands there.
    pub middle: f32,
    /// Do wagons use it?
    pub carts: bool,
    /// Where one walks here, on a few lines beside each other.
    pub(crate) walks: OnceLock<Vec<Vec<Route>>>,
    /// Where a group walks.
    pub(crate) marches: OnceLock<(Vec<Route>, bool)>,
    /// Where the wagons drive: up one side and down the other.
    pub(crate) drives: OnceLock<Vec<Route>>,
}

/// How many lines there are in a street for its people.
const LINES: u8 = 8;
/// So much more room than it takes one leaves to what one walks around.
const LEAVES: f32 = 0.2;

impl Path {
    /// Up and down a street.
    pub fn street(line: Vec<V2>, half: f32, family: Dice) -> Path {
        let long = length(&line);
        Path {
            line,
            half,
            long,
            apart: 16.0,
            wagons: 130.0,
            family,
            middle: 0.0,
            carts: false,
            walks: OnceLock::new(),
            marches: OnceLock::new(),
            drives: OnceLock::new(),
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
#[derive(Clone, Copy)]
pub(crate) struct Walker<'a> {
    pub at: V2,
    pub way: V2,
    /// How far they have come, in metres.
    pub gone: f32,
    /// A throw of the dice, for how they look.
    pub look: f32,
    /// They are out when a larger part of the town is than this.
    pub awake: f32,
    route: &'a Route,
}

impl<'a> Walker<'a> {
    /// Somebody who has walked so far on a line, up it and down again.
    pub fn on(route: &'a Route, gone: f64) -> Walker<'a> {
        let long = route.long();
        let gone = gone.rem_euclid(f64::from(2.0 * long)) as f32;
        let (on, back) = if gone < long {
            (gone, 1.0)
        } else {
            (2.0 * long - gone, -1.0)
        };
        let (at, way) = route.spot(on);
        Walker {
            at,
            way: way.map(|v| v * back),
            gone,
            look: 0.0,
            awake: 0.0,
            route,
        }
    }

    /// Whoever follows them on the same line, so many metres behind.
    pub fn behind(&self, metres: f32) -> Walker<'a> {
        let last = Walker::on(self.route, f64::from(self.gone - metres));
        Walker {
            look: self.look,
            awake: self.awake,
            ..last
        }
    }

    /// How far they are from where they turn round next, or from where they did.
    pub fn before_a_turn(&self) -> f32 {
        let long = self.route.long();
        let on = self.gone % long;
        on.min(long - on)
    }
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
}

impl Town {
    fn street<'a>(&'a self, p: &'a Path) -> Street<'a> {
        Street {
            line: &p.line,
            long: p.long,
            ground: &self.ground,
            solids: &self.solids,
        }
    }

    fn walks<'a>(&self, p: &'a Path) -> &'a [Vec<Route>] {
        p.walks.get_or_init(|| {
            let line = |n: u8| (f32::from(n) + 0.5) / f32::from(LINES) * 1.6 - 0.8;
            let wants: Vec<f32> = (0..LINES).map(|n| p.beside(line(n) * p.half)).collect();
            self.street(p).along(&wants, 0.95 * p.half, BODY + LEAVES)
        })
    }

    /// The lines in a street that a group walks on, with this much room to either side of them, and whether two have room
    /// beside each other there: in the middle, between the wagons that come and those that go, or beside the lamps.
    pub(crate) fn marches<'a>(&self, p: &'a Path, wide: f32) -> (&'a [Route], bool) {
        let (routes, two) = p.marches.get_or_init(|| {
            let want = if p.middle > 0.0 {
                p.middle + BODY + 2.0 * wide
            } else {
                0.0
            };
            let line = |body: f32| {
                let mut all = self.street(p).along(&[want], 0.95 * p.half, body);
                all.pop().unwrap_or_default()
            };
            let two = line(BODY + wide);
            if two.is_empty() {
                (line(BODY + LEAVES), false)
            } else {
                (two, true)
            }
        });
        (routes, *two)
    }

    /// Where the wagons of a street drive: on the right side, in the middle of what is free there, and back on the other.
    pub(crate) fn drives<'a>(&self, p: &'a Path, ends: f32) -> &'a [Route] {
        p.drives.get_or_init(|| {
            let want = if p.middle > 0.0 {
                (p.middle + p.half) / 2.0
            } else {
                p.half * 0.45
            };
            let within = [(want - 0.5).max(0.8), (p.half * 0.8).max(want)];
            self.street(p)
                .round(want, within, 2.0 * BODY + LEAVES, ends)
        })
    }

    /// Everybody's lines in a street.
    pub(crate) fn work_out(&self, p: &Path) {
        self.walks(p);
        self.marches(p, crate::guards::BESIDE / 2.0);
        if p.carts {
            self.drives(p, crate::animals::CORNER);
        }
    }

    /// One of those who go up and down a street, with dice of their own.
    pub(crate) fn walker<'a>(&self, p: &'a Path, dice: Dice, seconds: f64) -> Option<Walker<'a>> {
        let mut dice = dice;
        let awake = dice.roll();
        let pace = dice.between(0.9, 1.5);
        let line = (dice.roll() * f32::from(LINES)) as usize;
        let look = dice.roll();
        let (route, begin) = share(&self.walks(p)[line], dice.roll())?;
        // As many begin on the way up as on the way down.
        let begin = if dice.chance(0.5) { begin } else { 2.0 - begin };
        let gone = f64::from(begin * route.long()) + seconds * f64::from(pace);
        Some(Walker {
            look,
            awake,
            ..Walker::on(route, gone)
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
        self.people_now(
            at,
            far,
            Moment {
                seconds,
                hour,
                watched: None,
            },
        )
    }

    /// The same for somebody who watches them.
    pub fn people_now(&self, at: V2, far: f32, now: Moment<'_>) -> Vec<Person> {
        let (from, room) = self.eyes(at);
        if let Some(room) = room {
            let people = self.rooms[room].people.iter().map(|p| self.known(*p));
            let people = people.chain(self.rooms[room].inner.posts.iter().map(|p| p.1));
            let named = self.acquaintances(Some(room), from, far, now);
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
        let awake = out(now.hour);
        for (k, p) in self.paths.iter().enumerate() {
            if !near(&p.line, from, far) {
                continue;
            }
            for n in 0..p.count(p.apart) {
                let Some(w) = self.walker(p, p.family.numbered([n, PERSON, 0]), now.seconds) else {
                    continue;
                };
                let key = (Going::Person, k as i64, n);
                if gap(w.at, from) < far && now.shows(key, w.awake < awake, w.at) {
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
        let many = (self.visitors.len() as f32 * awake).round() as usize;
        let visitors = self.visitors.iter().enumerate().map(|(n, p)| (n < many, p));
        let regulars = self.regulars.iter().map(|r| (r.there(now.hour), &r.who));
        let staying = visitors.chain(regulars).enumerate();
        let staying = staying.filter(|(n, (due, p))| {
            gap(p.at, from) < far && now.shows((Going::Regular, *n as i64, 0), *due, p.at)
        });
        found.extend(staying.map(|(_, (_, p))| self.known(*p)));
        found.extend(self.guards(from, far, now));
        found.extend(self.acquaintances(None, from, far, now));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_people_are_out_by_day_and_few_at_night() {
        assert!(out(12.0) > 0.99);
        assert!(out(2.0) < 0.1);
        assert!(out(6.5) > out(5.5));
    }
}
