//! Deltacross, a town on both sides of a delta and on the islands in between: its big boats, and its bar in the water.
//!
//! "Large buildings where eguas and their carriage enter a bigger boat pulled by several eguas": six of them, "all dressed
//! in uniform", for "15 full wagons", and "they go back and forth between" (the World Lore, City.md, which also has a
//! picture of such a boat). The Atlas marks the buildings. Which two belong together, and how big a boat is, is this
//! engine's: the two nearest to each other with water between them.
//!
//! Like the people, a boat is never stored: the time says where it is.

use crate::animals::part;
use crate::dice::Dice;
use crate::folk::Build;
use crate::geometry::{V2, along, gap};
use crate::ground::Kind;
use crate::passage::Passage;
use crate::people::{LOOKS, Person};
use crate::raise::{Mark, Raising, Town};
use crate::sights::Sight;
use crate::thing::{SourceId, Stand, Thing};

/// Half of a boat's width and of its length, in metres.
pub const BOAT: V2 = [5.6, 15.0];
/// How many wagons it has room for, in three rows.
pub const WAGONS: u8 = 15;
/// How far a dock reaches into the water, and how wide half of it is.
const DOCK: f32 = 7.0;
const HALF: f32 = 6.5;
/// The hall that the wagons wait in: half its width, its depth, and how far its middle is from the water.
const HALL: [f32; 3] = [8.0, 24.0, 18.0];
/// How fast a boat goes, in metres a second, and how long it lies at each dock, in seconds.
const PACE: f32 = 2.2;
const LIES: f32 = 24.0;

/// Where a boat goes: the middle of it at either dock.
#[derive(Debug, Clone)]
pub(crate) struct Route {
    a: V2,
    b: V2,
    family: Dice,
}

/// A big boat at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boat {
    /// Its middle.
    pub at: V2,
    /// Which way it goes, or will go next, one metre long.
    pub way: V2,
    /// How many wagons stand on it.
    pub wagons: u8,
    /// How far its Eguas are in their step, from 0 to 1. Nothing while it lies at a dock.
    pub step: Option<f32>,
}

/// Lays a big crossing between every two of the crossing buildings that belong together. `part` is the piece of land that
/// a spot is on. Gives back which pieces have been joined.
pub(crate) fn lay(
    r: &mut Raising<'_>,
    spots: &mut [Mark],
    part: &impl Fn(&Raising<'_>, V2) -> Option<u32>,
) -> Vec<(u32, u32)> {
    let mut halls: Vec<(usize, u32)> = spots
        .iter()
        .enumerate()
        .filter(|(_, m)| m.id.contains("crossing-bd"))
        .filter_map(|(n, m)| Some((n, part(r, m.at)?)))
        .collect();
    let mut joined = vec![];
    // The two nearest first.
    while let Some((one, other)) = halls
        .iter()
        .flat_map(|a| halls.iter().map(move |b| (*a, *b)))
        .filter(|(a, b)| a.0 < b.0 && a.1 != b.1)
        .min_by(|x, y| {
            let far = |(a, b): &((usize, u32), (usize, u32))| gap(spots[a.0].at, spots[b.0].at);
            far(x).total_cmp(&far(y))
        })
    {
        halls.retain(|h| h.0 != one.0 && h.0 != other.0);
        if cross(r, spots, [one.0, other.0]).is_some() {
            joined.push((one.1, other.1));
        }
    }
    joined
}

/// The last dry spot on the way from one spot to another.
fn shore(r: &Raising<'_>, from: V2, to: V2) -> Option<V2> {
    let long = gap(from, to);
    let steps = long.ceil() as u16;
    let on = |n: u16| along(from, to, f32::from(n) / f32::from(steps));
    let wet = |p: V2| r.ground.at(p[0], p[1]).wet();
    // A pond on the way is no reason to stop: the water has to be wide enough for the boat.
    (1..steps)
        .find(|n| (0..20).all(|k| wet(on((n + k).min(steps)))))
        .map(|n| on(n - 1))
}

fn cross(r: &mut Raising<'_>, spots: &mut [Mark], pair: [usize; 2]) -> Option<()> {
    let [a, b] = pair.map(|n| spots[n].at);
    let shores = [shore(r, a, b)?, shore(r, b, a)?];
    let long = gap(shores[0], shores[1]);
    if long < 2.0 * (DOCK + BOAT[1]) + 10.0 {
        return None;
    }
    let out = [0, 1].map(|i| (shores[1][i] - shores[0][i]) / long);
    let ways = [out, out.map(|v| -v)];
    for n in 0..2 {
        let (at, way) = (shores[n], ways[n]);
        let source = spots[pair[n]].source;
        let ahead = |far: f32| [at[0] + way[0] * far, at[1] + way[1] * far];
        hall(r, at, way, source);
        let (there, back) = (shores[1 - n], ways[1 - n]);
        // One comes off the boat with the water behind, and the other hall ahead.
        let to = [there[0] - back[0] * 2.0, there[1] - back[1] * 2.0];
        r.passages.push(Passage {
            kind: "ferry",
            name: spots[pair[1 - n]].name.clone(),
            at: ahead(DOCK - 2.0),
            way,
            half: HALF,
            to: (to, (-back[0]).atan2(back[1])),
            hours: (long / PACE + LIES) / 3600.0,
            source,
        });
        let end = HALL[2] + HALL[1] / 2.0;
        spots[pair[n]].at = ahead(-end - 4.0);
        spots[pair[n]].begin = Some((ahead(-end - 14.0), at));
    }
    let end = (DOCK + BOAT[1]) / long;
    r.routes.push(Route {
        a: along(shores[0], shores[1], end),
        b: along(shores[1], shores[0], end),
        family: r.dice(&format!("{}/boat", spots[pair[0]].id)),
    });
    Some(())
}

/// A roof on posts that the wagons drive through, onto a dock.
fn hall(r: &mut Raising<'_>, at: V2, way: V2, source: SourceId) {
    let ahead = |far: f32| [at[0] + way[0] * far, at[1] + way[1] * far];
    let turn = way[0].atan2(-way[1]);
    let [half, deep, back] = HALL;
    let dry = |k: Kind| (!k.wet()).then_some(Kind::Floor);
    let yard = [ahead(-back - deep / 2.0 - 16.0), ahead(-2.0)];
    r.ground.line(&yard, half + 4.0, &dry);
    if let Some((street, ..)) = r.nearest_street(yard[0]) {
        let road = |k: Kind| (!k.wet()).then_some(Kind::Street);
        r.ground.line(&[yard[0], street], 3.0, &road);
    }
    let lane = [ahead(-back - deep / 2.0 - 14.0), ahead(0.0)];
    r.lay_line(source, &lane, 4.5, Kind::Street, &|k| !k.wet());
    let dock = [ahead(HALF - 4.0), ahead(DOCK - HALF)];
    r.lay_line(source, &dock, HALF, Kind::Planks, &|_| true);
    let middle = ahead(-back);
    let mut stand = |sight, [x, z]: V2, size: [f32; 3]| {
        r.things.push(Thing {
            stand: Stand::Sight(sight),
            x,
            z,
            w: size[0],
            d: size[1],
            turn,
            high: size[2],
            source,
            lot: None,
        });
    };
    stand(Sight::HallRoof, middle, [2.0 * half, deep, 9.0]);
    for side in [-1.0, 1.0] {
        let m = [
            middle[0] - way[1] * side * half,
            middle[1] + way[0] * side * half,
        ];
        stand(Sight::HallSide, m, [0.5, deep, 5.0]);
    }
    // No house stands in the yard.
    for k in 0..6u8 {
        r.kept.push((ahead(-8.0 * f32::from(k)), half + 4.0));
    }
}

/// Half as wide as the shallow water around the bar.
const BAR: f32 = 12.0;

impl Raising<'_> {
    /// Deltacross's Delta Bar: "there are no seats, and it is out in the open in the calm waters. Beer and food are served
    /// in covered stands." One wades there from the shore.
    pub(crate) fn delta_bar(&mut self, at: V2, source: SourceId) -> V2 {
        const STANDS: u8 = 3;
        let turns = (0..32u8).map(|n| (f32::from(n) / 32.0 * std::f32::consts::TAU).sin_cos());
        let turns: Vec<(f32, f32)> = turns.collect();
        let wet = |p: V2| self.ground.at(p[0], p[1]).wet();
        let calm = |p: &V2| {
            let edge = |far: f32| {
                let on = |(s, c): &(f32, f32)| wet([p[0] + s * far, p[1] + c * far]);
                turns.iter().step_by(4).all(on)
            };
            wet(*p) && edge(BAR * 0.5) && edge(BAR + 1.0)
        };
        let round = |m: V2, far: f32| {
            let around = turns.iter();
            around.map(move |(s, c)| [m[0] + s * far, m[1] + c * far])
        };
        let mut rings = (0..150u16).map(|n| f32::from(n) * 2.0);
        let Some(m) = rings.find_map(|far| round(at, far).find(calm)) else {
            return at;
        };
        let mut rings = (0..60u16).map(f32::from);
        let shore = rings
            .find_map(|far| round(m, far).find(|p| self.ground.at(p[0], p[1]).walkable()))
            .unwrap_or(at);
        let far = gap(m, shore).max(1.0);
        let way = [0, 1].map(|i| (shore[i] - m[i]) / far);
        let land = [shore[0] + way[0] * 6.0, shore[1] + way[1] * 6.0];
        self.lay_line(source, &[m, land], 4.0, Kind::Shallows, &Kind::wet);
        let spot = [m, [m[0] + 0.1, m[1]]];
        self.lay_line(source, &spot, BAR, Kind::Shallows, &Kind::wet);
        let mut dice = self.dice("delta-bar");
        for n in 0..STANDS {
            // Open towards the shore.
            let a = way[1].atan2(way[0]) + std::f32::consts::TAU * (f32::from(n) + 0.5) / 3.0;
            let (s, c) = a.sin_cos();
            let p = [m[0] + c * 6.0, m[1] + s * 6.0];
            self.things.push(Thing {
                stand: Stand::Sight(Sight::BarStand),
                x: p[0],
                z: p[1],
                w: 2.6,
                d: 2.6,
                turn: a,
                high: 2.9,
                source,
                lot: None,
            });
            for k in 0..5u8 {
                let b = a + f32::from(k) * 1.25 + dice.between(-0.25, 0.25);
                let far = dice.between(2.2, 3.0);
                let at = [p[0] + b.cos() * far, p[1] + b.sin() * far];
                self.bathers.push(Person {
                    at,
                    way: [-b.cos(), -b.sin()],
                    look: (dice.roll() * f32::from(LOOKS)) as u8,
                    step: false,
                    stays: true,
                    build: Build::default(),
                });
            }
        }
        [shore[0] + way[0] * 3.0, shore[1] + way[1] * 3.0]
    }
}

impl Town {
    /// Every big boat within `far` metres of whoever stands at a spot, `seconds` after the visit began.
    pub fn boats(&self, at: V2, far: f32, seconds: f64) -> Vec<Boat> {
        let (from, room) = self.eyes(at);
        if room.is_some() {
            return vec![];
        }
        let boats = self.routes.iter().map(|r| r.boat(seconds));
        boats.filter(|b| gap(b.at, from) < far).collect()
    }

    /// Whoever stands in the water at an hour of the day. The Delta Bar is "only opened during the summer" (the World Lore,
    /// City.md), while the pool of Flatland's resort is open all year. What season it is, only the caller knows.
    pub fn bathers(&self, at: V2, far: f32, hour: f32, summer: bool) -> Vec<Person> {
        let (from, room) = self.eyes(at);
        let open = summer || self.bathes_all_year;
        if room.is_none() && open && (9.0..23.0).contains(&hour) {
            let near = |p: &&Person| gap(p.at, from) < far;
            {
                let near = self.bathers.iter().filter(near);
                near.map(|p| self.known(*p)).collect()
            }
        } else {
            vec![]
        }
    }
}

impl Route {
    fn boat(&self, seconds: f64) -> Boat {
        let long = gap(self.a, self.b);
        let over = long / PACE;
        let every = 2.0 * (over + LIES);
        let mut dice = self.family.clone();
        let begin = dice.roll();
        let now = part(seconds, every, begin) * every;
        let trip = (seconds / f64::from(every) + f64::from(begin)).floor() as i64;
        // Lies at `a`, goes to `b`, lies there, and comes back.
        let (back, on) = if now < every / 2.0 {
            (0, now)
        } else {
            (1, now - every / 2.0)
        };
        let t = ((on - LIES) / over).clamp(0.0, 1.0);
        // It starts and stops slowly.
        let t = t * t * (3.0 - 2.0 * t);
        let (from, to) = if back == 0 {
            (self.a, self.b)
        } else {
            (self.b, self.a)
        };
        let way = [0, 1].map(|i| (to[i] - from[i]) / long.max(0.1));
        let mut load = self.family.numbered([trip, back, 0]);
        Boat {
            at: along(from, to, t),
            way,
            wagons: (load.between(0.5, 1.0) * f32::from(WAGONS)).round() as u8,
            step: (on > LIES).then(|| (t * long / 1.8).fract()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boat_goes_over_and_comes_back_without_a_jump() {
        let route = Route {
            a: [0.0, 0.0],
            b: [90.0, 40.0],
            family: Dice::new("boat"),
        };
        let mut ends = [false; 2];
        for n in 0..4000 {
            let t = 7_000.0 + f64::from(n) * 0.1;
            let (now, next) = (route.boat(t), route.boat(t + 0.1));
            assert!(gap(now.at, next.at) < 0.5, "{now:?} {next:?}");
            assert!((7..=WAGONS).contains(&now.wagons));
            ends[0] |= gap(now.at, route.a) < 0.01;
            ends[1] |= gap(now.at, route.b) < 0.01;
        }
        assert_eq!(ends, [true; 2]);
    }
}
