//! Rides on a Shared Wagon and a Shared Boat: where one gets on, where it goes from there, and where it is on the way.
//!
//! The Atlas has the roads and the lanes, that both take a day for a circle, and which of them have public travel at all.
//! One ride goes over both: at the shore one changes from the wagon to the boat. This engine's own is where exactly a
//! wagon waits.

use crate::ways::{Way, gap};
use crate::{Land, Spot};
use atlas::End;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use town::Kind;

/// Where a ride can begin: at a circle, or at the gate of a town.
#[derive(Debug, Clone, PartialEq)]
pub struct Station {
    /// The circle or the town.
    pub of: End,
    /// Which of the ways leaves the town there, and whether that is its last end. Nothing for a circle.
    gate: Option<(usize, bool)>,
}

/// How far before a gate a Shared Wagon waits.
const WAITS: f64 = 46.0;
/// How far from the beginning of its lane a boat lies.
const OUT: f64 = 6.0;

/// A piece of the way of a ride.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Leg {
    way: usize,
    /// Does it go from the end of that way to its beginning?
    back: bool,
    long: f64,
}

/// A ride to one place.
#[derive(Debug, Clone, PartialEq)]
pub struct Trip {
    /// The id of the place.
    pub to: String,
    /// How many days it takes: one for every circle on the way.
    pub days: u32,
    /// What a seat costs, in pearls.
    pub fare: u32,
    /// How long it is, in metres.
    pub long: f64,
    legs: Vec<Leg>,
}

impl Trip {
    /// How far on its way it already is for somebody who gets on the wagon that waits before the gate.
    pub fn begins(&self, from: &Station) -> f64 {
        if from.gate.is_some() {
            WAITS.min(self.long / 2.0)
        } else {
            0.0
        }
    }

    /// Where it is so many metres after it began, and which way it goes, one metre long. A corner takes it some metres.
    pub fn at(&self, land: &Land, far: f64) -> (Spot, Spot) {
        const TURN: f64 = 4.0;
        let far = far.clamp(0.0, self.long);
        let on = |far: f64| self.on(land, far.clamp(0.0, self.long));
        let [a, b] = [on(far - TURN), on(far + TURN)];
        let long = gap(a, b).max(1e-6);
        (on(far), [0, 1].map(|i| (b[i] - a[i]) / long))
    }

    /// How far a spot is from it, and how far along it that is.
    pub(crate) fn nearest(&self, land: &Land, at: Spot) -> (f64, f64) {
        let mut before = 0.0;
        let mut best = (f64::INFINITY, 0.0);
        for leg in &self.legs {
            let (off, far) = land.network(leg.way).nearest(at);
            if off < best.0 {
                best = (off, before + if leg.back { leg.long - far } else { far });
            }
            before += leg.long;
        }
        best
    }

    /// The whole of it from above, without the corners that nobody would see from so high: a spot at least this many
    /// metres from the last one, and every place where one road turns into the next.
    pub fn line(&self, land: &Land, apart: f64) -> Vec<Spot> {
        let mut all: Vec<Spot> = vec![];
        for leg in &self.legs {
            let line = &land.network(leg.way).line;
            let mut line = line.clone();
            if leg.back {
                line.reverse();
            }
            let most = line.len() - 1;
            for (n, at) in line.into_iter().enumerate() {
                if n == 0 || n == most || all.last().is_none_or(|b| gap(*b, at) >= apart) {
                    all.push(at);
                }
            }
        }
        all
    }

    /// How long each of its pieces is.
    pub(crate) fn lengths(&self) -> impl Iterator<Item = f64> {
        self.legs.iter().map(|l| l.long)
    }

    /// Half as wide as the road is there.
    pub(crate) fn half(&self, land: &Land, far: f64) -> f64 {
        self.leg(far)
            .map_or(0.0, |(leg, _)| land.network(leg.way).half)
    }

    /// The piece of it so many metres after it began, and how far along that is.
    fn leg(&self, far: f64) -> Option<(&Leg, f64)> {
        let mut far = far.clamp(0.0, self.long);
        for (n, leg) in self.legs.iter().enumerate() {
            if far <= leg.long || n + 1 == self.legs.len() {
                let far = far.min(leg.long);
                return Some((leg, if leg.back { leg.long - far } else { far }));
            }
            far -= leg.long;
        }
        None
    }

    /// Is it a boat there, or a wagon?
    pub fn afloat(&self, land: &Land, far: f64) -> bool {
        self.leg(far).is_some_and(|(leg, far)| {
            let way = land.network(leg.way);
            way.kind == Kind::Water && !way.dry.iter().any(|[a, b]| far > *a && far < *b)
        })
    }

    fn on(&self, land: &Land, far: f64) -> Spot {
        let leg = self.leg(far);
        leg.map_or([0.0; 2], |(leg, far)| land.network(leg.way).at(far).0)
    }
}

impl Land {
    /// A trip over some ways, each with whether it goes back on it.
    pub(crate) fn trip_over(&self, ways: &[(usize, bool)]) -> Trip {
        let leg = |(way, back): &(usize, bool)| Leg {
            way: *way,
            back: *back,
            long: self.network(*way).long(),
        };
        let legs: Vec<Leg> = ways.iter().map(leg).collect();
        Trip {
            to: String::new(),
            days: 0,
            fare: 0,
            long: legs.iter().map(|l| l.long).sum(),
            legs,
        }
    }

    /// The roads, and after them the lanes.
    fn network(&self, n: usize) -> &Way {
        let roads = self.ways.len();
        if n < roads {
            &self.ways[n]
        } else {
            &self.lanes[n - roads]
        }
    }

    /// What a seat costs on a leg: something for every circle that one gets to.
    fn fare(&self, leg: &Leg) -> u32 {
        let way = self.network(leg.way);
        match way.ends[usize::from(!leg.back)] {
            End::Circle(_) => way.fare.unwrap_or(0),
            End::Place(_) => 0,
        }
    }

    /// Those that have public travel.
    fn shared(&self) -> impl Iterator<Item = (usize, &Way)> {
        let all = self.ways.iter().chain(&self.lanes).enumerate();
        all.filter(|(_, w)| w.fare.is_some())
    }

    /// Where a ride begins for somebody who leaves a town by the gate or the dock that is the nearest to a spot of the
    /// land, so many metres from there at most.
    pub fn station_at(&self, town: &str, at: Spot, most: f64) -> Option<Station> {
        let of = End::Place(town.to_string());
        let all = self.leaving(&of).into_iter().map(|(n, last)| {
            let way = self.network(n);
            let gate = way.line[if last { way.line.len() - 1 } else { 0 }];
            (gap(gate, at), (n, last))
        });
        let near = all.min_by(|a, b| a.0.total_cmp(&b.0))?;
        (near.0 < most).then_some(Station {
            of,
            gate: Some(near.1),
        })
    }

    /// Every spot where a Shared Boat lies, which way it looks, and which station that is.
    pub(crate) fn moor(&self) -> Vec<(Station, Spot, Spot)> {
        let mut all: Vec<(Station, Spot, Spot)> = vec![];
        for (n, way) in self
            .lanes
            .iter()
            .enumerate()
            .filter(|(_, w)| w.fare.is_some())
        {
            for last in [false, true] {
                let of = way.ends[usize::from(last)].clone();
                if !matches!(&of, End::Place(id) if self.seat(id).is_some()) {
                    continue;
                }
                // Half of it lies on each side of where the ride begins, and those of two lanes beside each other.
                let far = OUT.min(way.long() / 2.0);
                let (at, along) = way.at(if last { way.long() - far } else { far });
                let along = if last { along.map(|v| -v) } else { along };
                let beside = all.iter().filter(|(_, o, _)| gap(*o, at) < 14.0).count() as f64;
                let side = 5.0 + 6.0 * beside;
                let at = [at[0] - along[1] * side, at[1] + along[0] * side];
                let gate = Some((self.ways.len() + n, last));
                all.push((Station { of, gate }, at, along));
            }
        }
        all.retain(|(from, ..)| !self.soonest(from, 1).is_empty());
        all
    }

    /// The Shared Boats that lie at the docks near a spot, and which way they look.
    pub fn moored(&self, at: Spot, reach: f64) -> impl Iterator<Item = &(Station, Spot, Spot)> {
        self.moored
            .iter()
            .filter(move |(_, o, _)| gap(*o, at) < reach)
    }

    /// Every spot where a Shared Wagon may wait: beside the road, the way the road goes there, and which station it is.
    pub(crate) fn stations(&self) -> Vec<(Station, Spot, Spot)> {
        /// How far from the middle of a circle it waits.
        const BY: f64 = 20.0;
        /// How far beside the road.
        const SIDE: f64 = 2.0;
        let mut all = vec![];
        let mut stand = |station: Station, way: &Way, last: bool, far: f64| {
            let far = far.min(way.long() / 2.0);
            let (at, along) = way.at(if last { way.long() - far } else { far });
            // It looks away from where it stands, on the right of its road.
            let along = if last { along.map(|v| -v) } else { along };
            let at = [
                at[0] - along[1] * (way.half + SIDE),
                at[1] + along[0] * (way.half + SIDE),
            ];
            all.push((station, at, along));
        };
        let roads = self.ways.len();
        for (n, way) in self.shared().filter(|(n, _)| *n < roads) {
            for last in [false, true] {
                let of = way.ends[usize::from(last)].clone();
                if matches!(&of, End::Place(id) if self.seat(id).is_some()) {
                    let gate = Some((n, last));
                    stand(Station { of, gate }, way, last, WAITS);
                }
            }
        }
        for c in &self.circles {
            let of = End::Circle(c.id);
            let way = self.ways.iter().filter(|w| w.fare.is_some());
            let way = way.flat_map(|w| [(w, false), (w, true)]);
            let mut way = way.filter(|(w, last)| w.ends[usize::from(*last)] == of);
            if let Some((way, last)) = way.next() {
                stand(Station { of, gate: None }, way, last, BY);
            }
        }
        // One road goes to a land that the map doesn't have.
        all.retain(|(from, ..)| !self.soonest(from, 1).is_empty());
        all
    }

    /// Every place that one can ride to from a station, the nearest first. It ends in a town: whoever wants to go farther
    /// takes the next one there.
    pub fn trips(&self, from: &Station) -> Vec<Trip> {
        self.soonest(from, usize::MAX)
    }

    /// The nearest so many of [`Land::trips`].
    pub(crate) fn soonest(&self, from: &Station, most: usize) -> Vec<Trip> {
        // By days, and then by metres.
        type Found = (u32, u64, usize);
        let mut seen: Vec<End> = vec![from.of.clone()];
        let mut open: BinaryHeap<Reverse<Found>> = BinaryHeap::new();
        let mut ways: Vec<(End, Vec<Leg>)> = vec![];
        let go = |ways: &mut Vec<(End, Vec<Leg>)>,
                  open: &mut BinaryHeap<Reverse<Found>>,
                  (n, last): (usize, bool),
                  legs: &[Leg],
                  (days, long): (u32, u64)| {
            let way = self.network(n);
            let to = way.ends[usize::from(!last)].clone();
            let days = days + u32::from(matches!(to, End::Circle(_)));
            let leg = Leg {
                way: n,
                back: last,
                long: way.long(),
            };
            let legs = legs.iter().copied().chain([leg]).collect();
            ways.push((to, legs));
            open.push(Reverse((days, long + way.long() as u64, ways.len() - 1)));
        };
        match from.gate {
            Some(way) => go(&mut ways, &mut open, way, &[], (0, 0)),
            None => {
                for way in self.leaving(&from.of) {
                    go(&mut ways, &mut open, way, &[], (0, 0));
                }
            }
        }
        let mut found = vec![];
        while found.len() < most
            && let Some(Reverse((days, long, n))) = open.pop()
        {
            let (to, legs) = ways[n].clone();
            if seen.contains(&to) {
                continue;
            }
            seen.push(to.clone());
            match &to {
                End::Circle(_) => {
                    for way in self.leaving(&to) {
                        go(&mut ways, &mut open, way, &legs, (days, long));
                    }
                }
                End::Place(id) => found.push(Trip {
                    to: id.clone(),
                    days,
                    fare: legs.iter().map(|l| self.fare(l)).sum(),
                    long: legs.iter().map(|l| l.long).sum(),
                    legs,
                }),
            }
        }
        found
    }

    /// The roads that leave an end, and whether they do so by their last one.
    fn leaving(&self, end: &End) -> Vec<(usize, bool)> {
        self.shared()
            .flat_map(|(n, w)| [(n, false, &w.ends[0]), (n, true, &w.ends[1])])
            .filter(|(.., e)| *e == end)
            .map(|(n, last, _)| (n, last))
            .collect()
    }
}
