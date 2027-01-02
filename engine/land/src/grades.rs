//! How high the roads lie: no wagon goes up a cliff.
//!
//! The ground under a road is as steep as the hills are. So every road is laid to a height that changes slowly, through
//! a cut where the land is higher and on a bank where it is lower. The Atlas has nothing about it: this is this engine's
//! own.

use crate::rivers::River;
use crate::ways::{Near, Way, gap};
use crate::{Land, Spot};
use atlas::{End, Scenery};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use town::Kind;

/// How much a road rises at the most, in metres for every metre.
pub(crate) const RISE: f64 = 0.13;
/// How much farther than the road itself its height reaches on each side, in metres: no less than a corner of a piece's
/// grid is wide, or its edges would lean.
const SHOULDER: f64 = 5.5;
/// How many metres a slope beside it is wide: some, and more for every metre that it is high, up to so many.
const SLOPE: [f64; 3] = [5.0, 1.1, 150.0];
/// How far from its middle a road changes the ground.
pub(crate) const REACH: f64 = 4.0 + SHOULDER + SLOPE[2];
/// How far from its middle a road can turn water into land. It is low there.
pub(crate) const HEAP: f64 = 20.0;
/// How near to each other two roads are one crossing, in metres.
const CROSSING: f64 = 11.0;

/// Where a road is heaped up in the water this many metres high, there is land.
const LAND: f64 = 0.6;
/// How far from the ground of a town a road is as high as that.
const OFF: f64 = 24.0;
/// How many spots of a road have one height in an outline.
const EVERY: usize = 2;

/// The heights that hold for a spot of a road, and what is next to it.
struct Roads {
    /// The first spot of every road among all of them.
    first: Vec<usize>,
    next: Vec<Vec<(usize, f64)>>,
}

impl Roads {
    fn new(ways: &[Way]) -> Roads {
        let mut roads = Roads {
            first: vec![],
            next: vec![],
        };
        // The spots of all roads by the square they are in, to find out where two cross.
        let mut squares: HashMap<[i32; 2], Vec<(usize, usize, Spot)>> = HashMap::new();
        let square = |at: Spot| at.map(|v| (v / 16.0).floor() as i32);
        for (n, way) in ways.iter().enumerate() {
            let first = roads.next.len();
            roads.first.push(first);
            roads.next.resize(first + way.line.len(), vec![]);
            for k in 0..way.line.len() {
                if k > 0 {
                    roads.join(first + k - 1, first + k, way.far[k] - way.far[k - 1]);
                }
                let [x, y] = square(way.line[k]);
                for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (x + i, y + j))) {
                    for (m, other, at) in squares.get(&[i, j]).into_iter().flatten() {
                        let far = gap(*at, way.line[k]);
                        if *m != n && far < CROSSING {
                            roads.join(*other, first + k, far.min(1.0));
                        }
                    }
                }
                let here = squares.entry([x, y]).or_default();
                here.push((n, first + k, way.line[k]));
            }
        }
        roads
    }

    fn join(&mut self, a: usize, b: usize, long: f64) {
        self.next[a].push((b, long));
        self.next[b].push((a, long));
    }

    /// The lowest height that every spot may have when each of these is no higher than it is, and none rises faster than a
    /// road may.
    fn lowest(&self, from: impl Iterator<Item = (usize, f64)>) -> Vec<f64> {
        let mut best = vec![f64::INFINITY; self.next.len()];
        // Whole centimetres can be put in order.
        let key = |high: f64| (high * 100.0) as i64;
        let mut open = BinaryHeap::new();
        for (n, high) in from {
            if high < best[n] {
                best[n] = high;
                open.push(Reverse((key(high), n)));
            }
        }
        while let Some(Reverse((high, n))) = open.pop() {
            if high > key(best[n]) {
                continue;
            }
            for (to, long) in &self.next[n] {
                let high = best[n] + long * RISE;
                if high + 0.01 < best[*to] {
                    best[*to] = high;
                    open.push(Reverse((key(high), *to)));
                }
            }
        }
        best
    }
}

/// What it takes a while to find out about the roads and the rivers. `inspect pack` does it once, and the walk reads it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Laid {
    /// The rivers that the map doesn't show.
    pub rivers: Vec<River>,
    /// The bridges of every road, in the order of [`Land::ways`]: from how far to how far.
    pub bridges: Vec<Vec<[f64; 2]>>,
    /// How high every road lies: its first height in decimetres, and by how many each following one differs, one for
    /// every so many spots.
    pub levels: Vec<Vec<i32>>,
}

impl Land {
    /// What was found out about the roads and the rivers.
    pub fn laid(&self, scenery: &Scenery) -> Laid {
        let of = |w: &Way| {
            let mut before = 0;
            let mut step = |v: f64| {
                let now = (v * 10.0).round() as i32;
                now - std::mem::replace(&mut before, now)
            };
            let last = w.levels.last().copied();
            let some = w.levels.iter().copied().step_by(EVERY);
            some.chain(last).map(&mut step).collect()
        };
        Laid {
            rivers: self.find_rivers(scenery),
            bridges: self.ways.iter().map(|w| w.bridges.clone()).collect(),
            levels: self.ways.iter().map(of).collect(),
        }
    }

    /// Lays the roads as an outline says. Says whether that has every one of them.
    pub(crate) fn lay_as(&mut self, laid: &Laid) -> bool {
        let levels = &laid.levels;
        let fits = |w: &Way, l: &Vec<i32>| l.len() == w.line.len().div_ceil(EVERY) + 1;
        let whole = [levels.len(), laid.bridges.len()] == [self.ways.len(); 2]
            && self.ways.iter().zip(levels).all(|(w, l)| fits(w, l));
        if !whole {
            return false;
        }
        for (way, bridges) in self.ways.iter_mut().zip(&laid.bridges) {
            way.bridges.clone_from(bridges);
        }
        for (way, steps) in self.ways.iter_mut().zip(levels) {
            let mut now = 0;
            let known: Vec<f64> = (steps.iter())
                .map(|by| {
                    now += by;
                    f64::from(now) / 10.0
                })
                .collect();
            let last = way.line.len() - 1;
            let on = |k: usize| {
                let n = k / EVERY;
                let to = ((n + 1) * EVERY).min(last);
                let long = (to - n * EVERY).max(1) as f64;
                let t = (k - n * EVERY) as f64 / long;
                known[n] + (known[n + 1] - known[n]) * t
            };
            way.levels = (0..=last).map(on).collect();
        }
        true
    }

    /// Finds out how high every road lies, all along it.
    pub(crate) fn grade(&mut self, scenery: &Scenery) {
        let roads = Roads::new(&self.ways);
        let mut natural = vec![0.0; roads.next.len()];
        let mut fixed = vec![];
        for (way, first) in self.ways.iter().zip(&roads.first) {
            let last = way.line.len() - 1;
            let bridges = self.over_water(scenery, way);
            for (k, at) in way.line.iter().enumerate() {
                let bridge = bridges[k].is_some();
                let gate =
                    |n: usize| matches!(&way.ends[n], End::Place(id) if self.seat(id).is_some());
                let n = first + k;
                // A bridge is as high as its water, and a town is as high as it is.
                natural[n] = bridges[k].unwrap_or_else(|| self.unpaved(scenery, *at));
                let near = || self.about(*at, 0.0).any(|s| s.beside(*at) < OFF);
                if bridge || k == 0 && gate(0) || k == last && gate(1) || near() {
                    fixed.push((n, natural[n]));
                }
            }
        }
        let all = || natural.iter().copied().enumerate();
        let down = |found: Vec<f64>| found.into_iter().map(|v| -v);
        // As much cut away as heaped up.
        let over = roads.lowest(all());
        let under = down(roads.lowest(all().map(|(n, v)| (n, -v))));
        let most = roads.lowest(fixed.iter().copied());
        let least = down(roads.lowest(fixed.iter().map(|(n, v)| (*n, -v))));
        let high = over.iter().zip(under).map(|(a, b)| (a + b) / 2.0);
        let high = high.zip(most.iter().zip(least));
        let high: Vec<f64> = high
            .map(|(v, (most, least))| v.max(least).min(*most))
            .collect();
        for (way, first) in self.ways.iter_mut().zip(&roads.first) {
            way.levels = high[*first..first + way.line.len()].to_vec();
        }
    }

    /// How high the water under every spot of a road stands: nothing where it isn't on a bridge.
    fn over_water(&self, scenery: &Scenery, way: &Way) -> Vec<Option<f64>> {
        let mut all = vec![None; way.line.len()];
        for b in &way.bridges {
            let on = |k: &usize| way.far[*k] > b[0] && way.far[*k] < b[1];
            let spots: Vec<usize> = (0..way.line.len()).filter(on).collect();
            // Its ends lie on the shore, which is higher.
            let high = |k: &usize| (*k, self.unpaved(scenery, way.line[*k]));
            let found: Vec<(usize, f64)> = spots.iter().map(high).collect();
            let wet = |(k, _): &&(usize, f64)| {
                let about: Vec<_> = self.about(way.line[*k], 0.0).collect();
                let rivers = Near::new(&self.rivers, way.line[*k], HEAP);
                let plain = self.plain(scenery, &about, way.line[*k]);
                self.watered(plain, &rivers, way.line[*k]).wet()
            };
            let water: Vec<&(usize, f64)> = found.iter().filter(wet).collect();
            let least = found.iter().map(|f| f.1).fold(f64::INFINITY, f64::min);
            for k in spots {
                let near = water.iter().min_by_key(|w| w.0.abs_diff(k));
                all[k] = Some(near.map_or(least, |w| w.1));
            }
        }
        all
    }

    /// What a road that is heaped up beside the water makes of that, where the water is so high.
    pub(crate) fn heaped(&self, kind: Kind, ways: &Near, at: Spot, high: impl Fn() -> f64) -> Kind {
        if !kind.wet() || ways.is_empty() {
            return kind;
        }
        let water = high();
        if self.levelled(water, ways, at) > water + LAND {
            Kind::Beach
        } else {
            kind
        }
    }

    /// How high the ground is with the roads in it.
    pub(crate) fn levelled(&self, high: f64, ways: &Near, at: Spot) -> f64 {
        let (mut free, mut sum, mut parts) = (1.0_f64, 0.0, 0.0);
        for (way, off, far) in ways.each(at) {
            let road = way.height(far);
            let off = (off - way.half - SHOULDER).max(0.0);
            let wide = (SLOPE[0] + SLOPE[1] * (high - road).abs()).min(SLOPE[2]);
            let t = off / wide;
            if t >= 1.0 {
                continue;
            }
            free = free.min(t);
            // The nearer one counts, and they turn into each other between two.
            let part = (1.0 - t) / (off + 0.2).powi(2);
            sum += road * part;
            parts += part;
        }
        if parts <= 0.0 {
            return high;
        }
        let road = sum / parts;
        // The ground of a town stays as it is.
        let gate = self.about(at, 0.0).map(|s| (s.beside(at) - 2.0) / OFF);
        let part = gate.fold(1.0, f64::min).clamp(0.0, 1.0);
        high + (road - high) * part * (1.0 - free * free * (3.0 - 2.0 * free))
    }
}
