//! Who else is on the road: the traders with their wagons and boats, and the guards on patrol.
//!
//! Which trader leaves where on which day is the Atlas's (`life/life.json`), with its own dice, so that the walk has the
//! same ones on the same days as its map. They cover a circle a day, leave at sunrise, and rest at every circle from
//! sunset on. Which guards patrol where, how many go together and how rare that is, is the Atlas's too
//! (`models/made/folk.json`). How far they go before they turn around is this engine's own.

use crate::trips::Trip;
use crate::ways::Way;
use crate::{Land, Spot};
use atlas::{End, dice};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// How far before the middle of a circle somebody rests, in metres.
const CAMP: f64 = 34.0;
/// How far to the right of the middle of the road one goes, and how far beside the road one rests.
const RIGHT: f64 = 1.45;
const ASIDE: f64 = 3.4;
/// How many metres it takes to get off the road.
const OFF: f64 = 26.0;
/// How far behind the next one somebody rests who stops at the same spot, in metres.
const BEHIND: f64 = 13.0;
/// How long before they leave they stand before the gate and get ready, in days.
const WAITS: f64 = 0.08;
/// How many metres before it turns around a patrol begins to cross the road.
const TURNS: f64 = 12.0;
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
    /// Which kind of guard it is for a patrol, that goes out and comes back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol: Option<String>,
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
    /// How far along the way each of its nights is, and its end.
    stops: Vec<f64>,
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
    /// Do they get ready by then or are they on the road, and is it not over?
    pub fn on_the_way(&self, now: f64) -> bool {
        now >= self.when[0] - WAITS && now < self.when[self.when.len() - 1]
    }

    /// How far they are, and whether they rest.
    fn progress(&self, now: f64) -> (f64, bool) {
        let last = self.when.len() - 1;
        let n = self.when.partition_point(|w| *w <= now).clamp(1, last);
        let (a, b) = (self.when[n - 1], self.when[n]);
        let t = ((now - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
        let far = self.far[n - 1] + (self.far[n] - self.far[n - 1]) * t;
        let rests = self.far[n] == self.far[n - 1] || now >= self.when[last] || now < self.when[0];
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
            let nights = if route.patrol.is_some() { 0 } else { legs - 1 };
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
        // How many have stopped at a spot in one night. The next one rests behind them.
        let mut stopped: HashMap<([i64; 2], i64), u32> = HashMap::new();
        for (n, laid) in self.routes.iter().enumerate() {
            let days = laid.camps.len() as i64 + 1;
            // Whoever left a day earlier still counts, so that it is the same row on every day that one looks.
            for left in day - days - 1..=day {
                let mut roll = dice(&format!("{} {left}", laid.route.name));
                if roll() >= laid.route.chance {
                    continue;
                }
                let [least, most] = laid.route.leaves;
                let leaves = left as f64 + light[0] + least + roll() * (most - least);
                let mut stops = laid.camps.clone();
                stops.push(laid.trip.long);
                if !laid.route.patrol.is_some() {
                    for (night, stop) in (left..).zip(&mut stops) {
                        let spot = laid.trip.at(self, *stop).0.map(|v| v.round() as i64);
                        let row = stopped.entry((spot, night)).or_default();
                        *stop -= f64::from(*row) * BEHIND;
                        *row += 1;
                    }
                }
                let (when, far) = laid.times(leaves, left, light, &stops);
                all.push(Going {
                    key: (n, left),
                    when,
                    far,
                    stops,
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
        let back = laid.route.patrol.is_some() && far > long * ROUND;
        let along = if back { long * ROUND * 2.0 - far } else { far };
        let (at, way) = laid.trip.at(self, along);
        let way = if back { way.map(|v| -v) } else { way };
        let afloat = laid.trip.afloat(self, along);
        // Beside the road for the night, and at its end.
        let stops = going.stops.iter().map(|c| (c - far).abs());
        let near = stops.fold(f64::INFINITY, f64::min);
        let t = (1.0 - near / OFF).clamp(0.0, 1.0);
        let half = laid.trip.half(self, along);
        let side = match (afloat, laid.route.patrol.is_some()) {
            (true, _) => RIGHT,
            // On foot they keep to the edge, and leave the middle to the wagons.
            (_, true) => half - 0.7,
            // A trail has no room for two.
            _ => {
                let road = RIGHT.min(half - 1.0);
                road + (half + ASIDE - road) * t * t * (3.0 - 2.0 * t)
            }
        };
        // It goes to the other side of the road where it turns around, not all at once.
        let turns = match laid.route.patrol.is_some() {
            true => ((far - long * ROUND).abs() / TURNS).min(1.0),
            false => 1.0,
        };
        let side = side * turns;
        Seen {
            at: [at[0] - way[1] * side, at[1] + way[0] * side],
            way,
            gone: far,
            rests,
            afloat,
            patrol: laid.route.patrol.is_some(),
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
}

impl Laid {
    /// A trader leaves in the morning, reaches the next road circle as the sun goes down, and goes on when it is up again.
    /// After the last night comes the rest of the road, at the same pace.
    fn times(
        &self,
        leaves: f64,
        left: i64,
        [rise, set]: [f64; 2],
        stops: &[f64],
    ) -> (Vec<f64>, Vec<f64>) {
        let whole = self.trip.long;
        let left = left as f64;
        if self.route.patrol.is_some() {
            let round = whole * ROUND * 2.0;
            return (vec![leaves, left + set], vec![0.0, round]);
        }
        let (mut when, mut far) = (vec![leaves], vec![0.0]);
        let (end, camps) = stops.split_last().expect("every way has an end");
        for (n, camp) in camps.iter().enumerate() {
            let day = left + n as f64;
            when.extend([day + set, day + 1.0 + rise]);
            far.extend([*camp; 2]);
        }
        let last = far[far.len() - 1];
        let walked: f64 = when.as_chunks::<2>().0.iter().map(|[a, b]| b - a).sum();
        let begins = when[when.len() - 1];
        let dusk = left + self.camps.len() as f64 + set;
        let rest = (end - last) * walked / last.max(1.0);
        when.push((begins + rest).min(dusk).max(begins + 0.01));
        far.push(*end);
        (when, far)
    }
}
