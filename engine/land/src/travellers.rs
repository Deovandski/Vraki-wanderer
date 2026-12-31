//! Who else is on the road: the traders with their wagons and boats, and the guards on patrol.
//!
//! Which trader leaves where on which day is the Atlas's (`life/life.json`), with its own dice, so that the walk has the
//! same ones on the same days as its map. They cover a circle a day, leave at sunrise, and rest at every circle from
//! sunset on. That Forway's guards patrol the roads is the World Lore's (Kingdoms.md). How often a group is out, and how
//! far it goes, is this engine's own.

use crate::trips::Trip;
use crate::ways::Way;
use crate::{Land, Spot};
use atlas::{End, dice};
use serde::{Deserialize, Serialize};
use town::Kind;

/// How far before the middle of a circle somebody rests, in metres.
const CAMP: f64 = 34.0;
/// How far to the right of the middle of the road one goes, and how far beside the road one rests.
const RIGHT: f64 = 1.45;
const ASIDE: f64 = 3.4;
/// How many metres it takes to get off the road.
const OFF: f64 = 26.0;
/// How much of the way to the next circle a patrol goes before it turns around.
const ROUND: f64 = 0.3;

/// A way that somebody may be on, as an outline has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    /// Its name, which is what its dice are thrown with.
    pub name: String,
    /// Every place and circle on it.
    pub over: Vec<End>,
    /// The chance that somebody leaves on a day.
    pub chance: f64,
    /// How long after sunrise, in days: at the least, and at the most.
    pub leaves: [f64; 2],
    /// Is it a patrol, that goes out and comes back?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub patrol: bool,
}

/// A route on the land.
pub(crate) struct Laid {
    route: Route,
    trip: Trip,
    /// How far along it each of its nights is.
    camps: Vec<f64>,
}

/// Somebody who is under way: when they are how far. Between two moments they go on evenly, and rest where they are
/// equally far at both.
#[derive(Debug, Clone, PartialEq)]
pub struct Going {
    /// Which route, and on which day they left.
    pub key: (usize, i64),
    when: Vec<f64>,
    far: Vec<f64>,
}

/// Where somebody is at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// The spot, and which way they go, one metre long.
    pub at: Spot,
    /// See [`Seen::at`].
    pub way: Spot,
    /// How many metres they have gone.
    pub gone: f64,
    /// Do they rest?
    pub rests: bool,
    /// Are they on a boat?
    pub afloat: bool,
    /// A group of guards on foot, and no trader.
    pub patrol: bool,
    /// Have they arrived?
    pub there: bool,
}

impl Going {
    /// Has it begun by then, and is it not over?
    pub fn on_the_way(&self, now: f64) -> bool {
        now >= self.when[0] && now < self.when[self.when.len() - 1]
    }

    /// How far they are, and whether they rest.
    fn progress(&self, now: f64) -> (f64, bool) {
        let last = self.when.len() - 1;
        let n = self.when.partition_point(|w| *w <= now).clamp(1, last);
        let (a, b) = (self.when[n - 1], self.when[n]);
        let t = ((now - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
        let far = self.far[n - 1] + (self.far[n] - self.far[n - 1]) * t;
        let rests = self.far[n] == self.far[n - 1] || now >= self.when[last];
        (far, rests)
    }
}

impl Land {
    /// Finds the routes on the land. One that leaves the map isn't there.
    pub(crate) fn routes(&self, routes: Vec<Route>) -> Vec<Laid> {
        let lay = |route: Route| {
            let trip = self.over(&route.over)?;
            // It rests before each circle, on the road that it comes by.
            let mut far = 0.0;
            let legs = route.over.len() - 1;
            let nights = if route.patrol { 0 } else { legs - 1 };
            let camp = |long: f64| {
                far += long;
                far - CAMP.min(long / 2.0)
            };
            let camps: Vec<f64> = trip.lengths().take(nights).map(camp).collect();
            Some(Laid { route, trip, camps })
        };
        routes.into_iter().filter_map(lay).collect()
    }

    /// Everybody who left so that they can be under way on this day. `light` is when the sun comes up and when it goes
    /// down, in days after midnight.
    pub fn going(&self, day: i64, light: [f64; 2]) -> Vec<Going> {
        let mut all = vec![];
        for (n, laid) in self.routes.iter().enumerate() {
            let days = laid.camps.len() as i64 + 1;
            for left in day - days..=day {
                let mut roll = dice(&format!("{} {left}", laid.route.name));
                if roll() >= laid.route.chance {
                    continue;
                }
                let [least, most] = laid.route.leaves;
                let leaves = left as f64 + light[0] + least + roll() * (most - least);
                let (when, far) = laid.times(leaves, left, light);
                all.push(Going {
                    key: (n, left),
                    when,
                    far,
                });
            }
        }
        all
    }

    /// Where one of them is at a moment.
    pub fn seen(&self, going: &Going, now: f64) -> Seen {
        let laid = &self.routes[going.key.0];
        let (far, rests) = going.progress(now);
        let long = laid.trip.long;
        let back = laid.route.patrol && far > long * ROUND;
        let along = if back { long * ROUND * 2.0 - far } else { far };
        let (at, way) = laid.trip.at(self, along);
        let way = if back { way.map(|v| -v) } else { way };
        let afloat = laid.trip.afloat(self, along);
        // Beside the road for the night, and at its end.
        let camps = laid.camps.iter().copied().chain([long]);
        let near = camps.map(|c| (c - far).abs()).fold(f64::INFINITY, f64::min);
        let near = if laid.route.patrol {
            far.min(OFF)
        } else {
            near
        };
        let t = (1.0 - near / OFF).clamp(0.0, 1.0);
        let half = laid.trip.half(self, along);
        let side = match (afloat, laid.route.patrol) {
            (true, _) => RIGHT * 2.0,
            // A trail has no room for two.
            _ => {
                let road = RIGHT.min(half - 1.0);
                road + (half + ASIDE - road) * t * t * (3.0 - 2.0 * t)
            }
        };
        Seen {
            at: [at[0] - way[1] * side, at[1] + way[0] * side],
            way,
            gone: far,
            rests,
            afloat,
            patrol: laid.route.patrol,
            there: now >= going.when[going.when.len() - 1],
        }
    }

    /// The way over all of these.
    fn over(&self, over: &[End]) -> Option<Trip> {
        let find = |two: &[End]| {
            let fits = |(n, w): (usize, &Way)| {
                let back = w.ends[0] == two[1] && w.ends[1] == two[0];
                (back || w.ends == *two).then_some((n, back))
            };
            self.ways
                .iter()
                .chain(&self.lanes)
                .enumerate()
                .find_map(fits)
        };
        let legs: Option<Vec<(usize, bool)>> = over.windows(2).map(find).collect();
        legs.map(|l| self.trip_over(&l))
    }

    /// The routes, by [`Going::key`].
    pub fn route(&self, going: &Going) -> &Route {
        &self.routes[going.key.0].route
    }

    /// Is there a road from one end to the other, and is it dry?
    pub fn road_between(&self, two: &[End; 2]) -> bool {
        let fits = |w: &Way| w.ends == *two && matches!(w.kind, Kind::Street | Kind::Lane);
        self.ways.iter().any(fits)
    }
}

impl Laid {
    /// A trader leaves in the morning, reaches the next road circle as the sun goes down, and goes on when it is up again.
    /// After the last night comes the rest of the road, at the same pace.
    fn times(&self, leaves: f64, left: i64, [rise, set]: [f64; 2]) -> (Vec<f64>, Vec<f64>) {
        let whole = self.trip.long;
        let left = left as f64;
        if self.route.patrol {
            let round = whole * ROUND * 2.0;
            return (vec![leaves, left + set], vec![0.0, round]);
        }
        let (mut when, mut far) = (vec![leaves], vec![0.0]);
        for (n, camp) in self.camps.iter().enumerate() {
            let day = left + n as f64;
            when.extend([day + set, day + 1.0 + rise]);
            far.extend([*camp; 2]);
        }
        let last = far[far.len() - 1];
        let walked: f64 = when.as_chunks::<2>().0.iter().map(|[a, b]| b - a).sum();
        let begins = when[when.len() - 1];
        let dusk = left + self.camps.len() as f64 + set;
        let rest = (whole - last) * walked / last.max(1.0);
        when.push((begins + rest).min(dusk).max(begins + 0.01));
        far.push(whole);
        (when, far)
    }
}
