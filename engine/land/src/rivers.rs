//! The rivers that the boats go by and the map doesn't show.
//!
//! The Atlas has the lane of every boat, by hand "for a river that trees or a lighthouse hide", and says where a lane goes
//! over land after all ([`crate::Link::dry`]). Its picture of the ground is too coarse for such a river. So wherever a
//! lane is on dry ground here, there is one: that is the Atlas's. How wide it is and where its banks bend is this
//! engine's own.

use crate::ways::{Near, Way, gap};
use crate::{Land, Seat, Spot};
use atlas::Scenery;
use serde::{Deserialize, Serialize};
use town::Kind;

/// Half as wide as a river, in metres, and how far its banks wander.
const HALF: f64 = 9.0;
const WANDERS: f64 = 5.0;
/// How far apart the bends of its banks are.
const BENDS: f32 = 26.0;
/// How wide the sand beside it is.
const SAND: f64 = 2.5;
/// How many metres its valley is wide on each side: some, and more for every metre that the land is higher, up to so
/// many.
const VALLEY: [f64; 3] = [14.0, 1.6, 170.0];
/// How far from its middle a river changes anything.
pub(crate) const REACH: f64 = HALF + WANDERS + VALLEY[2];

/// A river that was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct River {
    /// Which of [`Land::lanes`] goes there.
    pub lane: usize,
    /// From how far to how far along that.
    pub ends: [f64; 2],
    /// Is its water hot? The rivers of a hot lake are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hot: bool,
}

impl Land {
    /// Finds the rivers.
    pub(crate) fn find_rivers(&self, scenery: &Scenery) -> Vec<River> {
        /// How far apart two looks at the ground are, how far a river goes on into other water, and how much water there is
        /// between two of them at least.
        const LOOK: f64 = 8.0;
        const INTO: f64 = 24.0;
        const APART: f64 = 90.0;
        let mut rivers = vec![];
        for (number, lane) in self.lanes.iter().enumerate() {
            let mut found: Vec<[f64; 2]> = vec![];
            let mut kind = Kind::Water;
            for n in 0..=(lane.long() / LOOK) as usize {
                let far = n as f64 * LOOK;
                if lane.dry.iter().any(|[a, b]| far > *a && far < *b) {
                    continue;
                }
                let (at, along) = lane.at(far);
                let seats: Vec<&Seat> = self.about(at, 0.0).collect();
                // A town has its own water.
                if seats.iter().any(|s| s.beside(at) <= 0.0) {
                    continue;
                }
                // A boat is some metres wide.
                let look = |side: f64| {
                    let at = [at[0] - along[1] * side, at[1] + along[0] * side];
                    self.plain(scenery, &seats, at)
                };
                let there = [-4.0, 0.0, 4.0].map(look);
                if there.iter().all(|k| k.wet()) {
                    kind = there[1];
                    continue;
                }
                match found.last_mut() {
                    Some(last) if far - last[1] < APART => last[1] = far,
                    _ => found.push([far, far]),
                }
            }
            let long = lane.long();
            let into = |[a, b]: [f64; 2]| [(a - INTO).max(0.0), (b + INTO).min(long)];
            // It doesn't flow on where there is a road.
            let ends = |[mut a, mut b]: [f64; 2]| {
                for [from, to] in &lane.dry {
                    if *from < b && *to > b {
                        b = *from;
                    }
                    if *from < a && *to > a {
                        a = *to;
                    }
                }
                [a, b]
            };
            let found = found.into_iter().map(into).map(ends);
            let found = found.map(|ends| ends.map(f64::round));
            rivers.extend(found.filter(|[a, b]| b - a > 1.0).map(|ends| River {
                lane: number,
                ends,
                hot: kind == Kind::HotWater,
            }));
        }
        rivers
    }

    /// Lets the rivers flow.
    pub(crate) fn flow(&self, scenery: &Scenery, rivers: &[River]) -> Vec<Way> {
        let way = |r: &River| {
            let lane = self.lanes.get(r.lane)?;
            let to = if r.ends[1] + 1.0 > lane.long() {
                lane.long()
            } else {
                r.ends[1]
            };
            let kind = if r.hot { Kind::HotWater } else { Kind::Water };
            let mut river = lane.piece(r.ends[0], to, kind);
            river.levels = self.falls(scenery, &river);
            Some(river)
        };
        rivers.iter().filter_map(way).collect()
    }

    /// How high a river stands at each of its spots: as high as the water that the map has there, and between two of
    /// those it falls evenly.
    fn falls(&self, scenery: &Scenery, river: &Way) -> Vec<f64> {
        const BESIDE: f64 = 40.0;
        let last = river.line.len() - 1;
        let known = |k: usize| {
            let at = river.line[k];
            let about: Vec<&Seat> = self.about(at, 0.0).collect();
            // Right beside a town it is as high as the town's own water.
            if let Some(town) = about.iter().find(|s| s.beside(at) <= BESIDE) {
                return Some((river.far[k], town.high(at)));
            }
            let known = self.relief.water(scenery, at).is_some();
            (known || k == 0 || k == last).then(|| (river.far[k], self.unpaved(scenery, at)))
        };
        let known: Vec<(f64, f64)> = (0..=last).filter_map(known).collect();
        let on = |far: &f64| {
            let n = known.partition_point(|k| k.0 <= *far);
            let n = n.clamp(1, known.len() - 1);
            let (a, b) = (known[n - 1], known[n]);
            let t = (far - a.0) / (b.0 - a.0).max(1e-9);
            a.1 + (b.1 - a.1) * t.clamp(0.0, 1.0)
        };
        river.far.iter().map(on).collect()
    }

    /// The roads where a lane goes over land.
    pub(crate) fn ashore(&self) -> Vec<Way> {
        let of = |l: &Way| -> Vec<Way> {
            (l.dry.iter())
                .map(|[a, b]| l.piece(*a, *b, Kind::Street))
                .collect()
        };
        self.lanes.iter().flat_map(of).collect()
    }

    /// How far a spot is from the bank of the nearest river, less than nothing in it, what is in that, and how high it
    /// stands there.
    fn bank(&self, rivers: &Near, at: Spot) -> Option<(f64, Kind, f64)> {
        let (off, far, river) = rivers.nearest(at)?;
        let bend = self.edges.at(at[0] as f32 + 70.0, at[1] as f32, BENDS)[0];
        let off = off - HALF - (f64::from(bend) - 0.5) * WANDERS;
        Some((off, river.kind, river.height(far)))
    }

    /// What a river makes of the ground at a spot.
    pub(crate) fn watered(&self, kind: Kind, rivers: &Near, at: Spot) -> Kind {
        match self.bank(rivers, at) {
            Some((far, water, _)) if far < 0.0 && !kind.wet() => water,
            Some((far, _, _)) if far < SAND && !kind.wet() => Kind::Beach,
            _ => kind,
        }
    }

    /// How high the ground is with the valley of a river in it.
    pub(crate) fn valley(&self, high: f64, rivers: &Near, at: Spot) -> f64 {
        let Some((far, _, water)) = self.bank(rivers, at) else {
            return high;
        };
        let wide = (VALLEY[0] + VALLEY[1] * (high - water).abs()).min(VALLEY[2]);
        let t = ((far - 1.0) / wide).clamp(0.0, 1.0);
        water + (high - water) * t * t * (3.0 - 2.0 * t)
    }
}

impl Way {
    /// A piece of it, as a way of its own.
    fn piece(&self, from: f64, to: f64, kind: Kind) -> Way {
        let mut line = vec![self.at(from).0];
        let between = self.line.iter().zip(&self.far);
        line.extend(
            between
                .filter(|(_, f)| **f > from && **f < to)
                .map(|(p, _)| *p),
        );
        line.push(self.at(to).0);
        line.dedup_by(|a, b| gap(*a, *b) < 0.5);
        self.cut(line, kind, [from <= 0.0, to >= self.long()])
    }
}
