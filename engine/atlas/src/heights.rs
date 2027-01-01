//! How high the ground of Vraki is (`elevation/made/elevation.json` of the Atlas; its `elevation/README.md` says how to
//! read it).
//!
//! The Atlas has a height every 15 km, the edges where the ground breaks off, the surface of every lake, how high each
//! town lies, and how hilly each zone is. "Retains just enough info for all the different users of the data to build
//! from" (Deovandski, 2027-01-01): whatever is smaller than that is each reader's own.

use crate::weather::Zones;
use crate::{Point, Refused, refuse};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The heights of the whole map, in metres over the sea.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "Packed", into = "Packed")]
pub struct Heights {
    /// How far apart two spots of the grid are, in pixels of the map.
    step: f64,
    ground: Vec<Vec<i32>>,
    /// Which water is on a spot: a letter each.
    water: Vec<Vec<u8>>,
    lakes: Vec<f64>,
    cliffs: Vec<Vec<Point>>,
    /// Areas that a reader has raised to the top of a cliff: [`Heights::lift`].
    lifted: Vec<Vec<Point>>,
    places: BTreeMap<String, f64>,
    /// How many metres there are between a valley and a hilltop near a spot.
    hilly: Vec<Vec<i32>>,
    /// Which squares of the grid a cliff runs through or near.
    broken: Vec<Vec<bool>>,
    /// Which spots of the grid are on top of one.
    top: Vec<Vec<bool>>,
}

/// The ground around a spot near a cliff: below it, over it, and how far the spot is over its edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Break {
    /// How high the ground at its foot is, in metres.
    pub foot: f64,
    /// How high the ground on top is.
    pub top: f64,
    /// How far on top of it the spot is, in pixels of the map: less than nothing at its foot.
    pub over: f64,
}

/// What a spot of the grid says about water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wet {
    /// The sea, or a lake: its surface is this high everywhere.
    Level(f64),
    /// A river or a swamp, which is as high as the ground there.
    Stream(f64),
}

impl Wet {
    /// How high its surface is, in metres over the sea.
    pub fn high(self) -> f64 {
        match self {
            Wet::Level(v) | Wet::Stream(v) => v,
        }
    }
}

#[derive(Deserialize)]
struct File {
    format: u32,
    step: f64,
    ground: Vec<Vec<i32>>,
    water: Vec<String>,
    waters: Vec<Lake>,
    cliffs: Vec<Cliff>,
    places: Vec<Lies>,
    relief: Vec<Hilly>,
}

#[derive(Deserialize)]
struct Lake {
    level: f64,
}

#[derive(Deserialize)]
struct Cliff {
    rings: Vec<Vec<Point>>,
}

#[derive(Deserialize)]
struct Lies {
    id: String,
    height: f64,
}

#[derive(Deserialize)]
struct Hilly {
    zone: String,
    metres: i32,
}

/// The same for the website: each number of a row is how much it differs from the one before it, which takes half the
/// room.
#[derive(Clone, Serialize, Deserialize)]
struct Packed {
    step: f64,
    ground: Vec<Vec<i32>>,
    water: Vec<String>,
    lakes: Vec<f64>,
    cliffs: Vec<Vec<Point>>,
    places: BTreeMap<String, f64>,
    hilly: Vec<Vec<i32>>,
}

/// Each number less the one before it.
fn steps(row: &[i32]) -> Vec<i32> {
    let mut before = 0;
    let by = |v: &i32| v - std::mem::replace(&mut before, *v);
    row.iter().map(by).collect()
}

fn sums(row: &[i32]) -> Vec<i32> {
    let mut now = 0_i32;
    let add = |by: &i32| {
        now = now.saturating_add(*by);
        now
    };
    row.iter().map(add).collect()
}

impl From<Heights> for Packed {
    fn from(h: Heights) -> Packed {
        let words = |row: &Vec<u8>| row.iter().map(|b| char::from(*b)).collect();
        Packed {
            step: h.step,
            ground: h.ground.iter().map(|r| steps(r)).collect(),
            water: h.water.iter().map(words).collect(),
            lakes: h.lakes,
            cliffs: h.cliffs,
            places: h.places,
            hilly: h.hilly.iter().map(|r| steps(r)).collect(),
        }
    }
}

impl From<Packed> for Heights {
    fn from(p: Packed) -> Heights {
        let mut heights = Heights {
            step: p.step,
            ground: p.ground.iter().map(|r| sums(r)).collect(),
            water: p.water.into_iter().map(String::into_bytes).collect(),
            lakes: p.lakes,
            cliffs: p.cliffs,
            places: p.places,
            hilly: p.hilly.iter().map(|r| sums(r)).collect(),
            lifted: vec![],
            broken: vec![],
            top: vec![],
        };
        heights.find_cliffs();
        heights
    }
}

/// How far inside of some rings a spot is: less than nothing outside of them.
fn inside_by(rings: &[Vec<Point>], at: Point) -> f64 {
    let mut inside = false;
    let mut far = f64::INFINITY;
    for ring in rings {
        for (n, a) in ring.iter().enumerate() {
            let b = ring[(n + 1) % ring.len()];
            if (a[1] > at[1]) != (b[1] > at[1])
                && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
            let d = [b[0] - a[0], b[1] - a[1]];
            let long = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
            let t = ((at[0] - a[0]) * d[0] + (at[1] - a[1]) * d[1]) / long;
            let t = t.clamp(0.0, 1.0);
            far = far.min((at[0] - a[0] - d[0] * t).hypot(at[1] - a[1] - d[1] * t));
        }
    }
    if inside { far } else { -far }
}

impl Heights {
    /// Reads `elevation/made/elevation.json`.
    pub fn read(file: &str, text: &str, zones: &Zones) -> Result<Heights, Refused> {
        let f: File = serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        if f.format != 1 {
            return refuse(format!(
                "{file}: its format is {}, and this engine reads 1",
                f.format
            ));
        }
        let wide = f.ground.first().map_or(0, Vec::len);
        let whole = f.step > 0.0
            && wide > 1
            && f.ground.len() > 1
            && f.water.len() == f.ground.len()
            && f.ground.iter().all(|r| r.len() == wide)
            && f.water.iter().all(|r| r.len() == wide);
        if !whole {
            return refuse(format!("{file}: its rows are not equally long"));
        }
        let lake = |b: u8| usize::from(b.wrapping_sub(b'1')) < f.waters.len();
        let all = f.water.iter().flat_map(|r| r.bytes());
        if let Some(b) = all.into_iter().find(|b| !b".sr".contains(b) && !lake(*b)) {
            return refuse(format!("{file}: no water is called '{}'", char::from(b)));
        }
        let metres = |at: Point| {
            let zone = zones.at(at);
            let found = f.relief.iter().find(|r| r.zone == zone);
            found.map_or(0, |r| r.metres)
        };
        let row = |j: usize| -> Vec<i32> {
            let at = |i: usize| metres([i, j].map(|n| n as f64 * f.step));
            (0..wide).map(at).collect()
        };
        let hilly = (0..f.ground.len()).map(row).collect();
        let mut heights = Heights {
            step: f.step,
            hilly,
            ground: f.ground,
            water: f.water.into_iter().map(String::into_bytes).collect(),
            lakes: f.waters.iter().map(|w| w.level).collect(),
            cliffs: f.cliffs.into_iter().flat_map(|c| c.rings).collect(),
            places: f.places.into_iter().map(|p| (p.id, p.height)).collect(),
            lifted: vec![],
            broken: vec![],
            top: vec![],
        };
        heights.find_cliffs();
        Ok(heights)
    }

    /// Raises whatever lies at the foot of a cliff inside of an area to its top, where the ground is so many metres high.
    /// No lake changes.
    pub fn lift(&mut self, area: Vec<Point>, high: f64) {
        let ring = std::slice::from_ref(&area);
        for j in 0..self.ground.len() {
            for i in 0..self.ground[j].len() {
                let at = [i, j].map(|n| n as f64 * self.step);
                let low = !self.top[j][i] && !matches!(self.wet(i, j), Some(Wet::Level(_)));
                if low && inside_by(ring, at) > 0.0 {
                    self.ground[j][i] = high.round() as i32;
                }
            }
        }
        self.lifted.push(area);
        self.find_cliffs();
    }

    /// The same for somebody who never dives: every spot in the sea or in a lake is as high as its surface, and not as
    /// its floor.
    pub fn without_floors(mut self) -> Heights {
        for j in 0..self.ground.len() {
            for i in 0..self.ground[j].len() {
                if let Some(Wet::Level(v)) = self.wet(i, j) {
                    self.ground[j][i] = v.round() as i32;
                }
            }
        }
        self
    }

    /// Marks the spots of the grid on top of a cliff, and the squares that are less than one square away from its edge.
    fn find_cliffs(&mut self) {
        let (wide, high) = (self.ground.first().map_or(0, Vec::len), self.ground.len());
        self.broken = vec![vec![false; wide]; high];
        let top = |i: usize, j: usize| self.over([i, j].map(|n| n as f64 * self.step)) > 0.0;
        self.top = (0..high)
            .map(|j| (0..wide).map(|i| top(i, j)).collect())
            .collect();
        let step = self.step;
        for ring in self.cliffs.iter().chain(&self.lifted) {
            for (n, a) in ring.iter().enumerate() {
                let b = ring[(n + 1) % ring.len()];
                let many = ((a[0] - b[0]).hypot(a[1] - b[1]) / step * 2.0).ceil() as usize;
                for k in 0..=many {
                    let t = k as f64 / many.max(1) as f64;
                    let at = [0, 1].map(|i| ((a[i] + (b[i] - a[i]) * t) / step) as i64);
                    for (dx, dy) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
                        let (i, j) = (at[0] + dx, at[1] + dy);
                        let row = usize::try_from(j).ok().and_then(|j| self.broken.get_mut(j));
                        let cell = row.zip(usize::try_from(i).ok());
                        if let Some(cell) = cell.and_then(|(row, i)| row.get_mut(i)) {
                            *cell = true;
                        }
                    }
                }
            }
        }
    }

    /// How far on top of a cliff a spot is, in pixels of the map: less than nothing at its foot, and nowhere near one a
    /// lot.
    fn over(&self, at: Point) -> f64 {
        let lifted = self.lifted.iter().map(std::slice::from_ref);
        let lifted = lifted.map(|ring| inside_by(ring, at));
        lifted.fold(inside_by(&self.cliffs, at), f64::max)
    }

    /// The square of the grid that a spot is in, and where in it.
    fn square(&self, at: Point) -> ([usize; 2], Point) {
        let most = [self.ground[0].len() - 2, self.ground.len() - 2];
        let on = [0, 1].map(|n| (at[n] / self.step).clamp(0.0, (most[n] + 1) as f64));
        let cell = [0, 1].map(|n| (on[n] as usize).min(most[n]));
        (cell, [0, 1].map(|n| on[n] - cell[n] as f64))
    }

    /// The four spots of the grid around one, and how much each counts.
    fn four(&self, at: Point) -> [([usize; 2], f64); 4] {
        let ([i, j], [u, v]) = self.square(at);
        [
            ([i, j], (1.0 - u) * (1.0 - v)),
            ([i + 1, j], u * (1.0 - v)),
            ([i, j + 1], (1.0 - u) * v),
            ([i + 1, j + 1], u * v),
        ]
    }

    fn on_top(&self, [i, j]: [usize; 2]) -> bool {
        self.top[j][i]
    }

    /// The ground on one side of a cliff, from those spots of the grid that are there as well.
    fn side(&self, at: Point, top: bool) -> f64 {
        let (mut sum, mut all) = (0.0, 0.0);
        for (spot, part) in self.four(at) {
            if self.on_top(spot) == top {
                let part = part + 1e-6;
                sum += part * f64::from(self.ground[spot[1]][spot[0]]);
                all += part;
            }
        }
        if all > 0.0 {
            return sum / all;
        }
        // All four are on the other side: the nearest one that isn't.
        let ([i, j], _) = self.square(at);
        let around = |n: usize, most: usize| n.saturating_sub(3)..=(n + 4).min(most);
        let spots = around(j, self.ground.len() - 1)
            .flat_map(|j| around(i, self.ground[0].len() - 1).map(move |i| [i, j]));
        let far = |s: &[usize; 2]| {
            (s[0] as f64 * self.step - at[0]).hypot(s[1] as f64 * self.step - at[1])
        };
        let near = spots.filter(|s| self.on_top(*s) == top);
        let near = near.min_by(|a, b| far(a).total_cmp(&far(b)));
        near.map_or(0.0, |[i, j]| f64::from(self.ground[j][i]))
    }

    /// The two sides of a cliff that is less than a square of the grid away.
    pub fn cliff(&self, at: Point) -> Option<Break> {
        let ([i, j], _) = self.square(at);
        self.broken[j][i].then(|| Break {
            foot: self.side(at, false),
            top: self.side(at, true),
            over: self.over(at),
        })
    }

    /// How high the ground is at a spot of the map, where no cliff is near.
    pub fn smooth(&self, at: Point) -> f64 {
        let on = |([i, j], part): ([usize; 2], f64)| part * f64::from(self.ground[j][i]);
        self.four(at).into_iter().map(on).sum()
    }

    /// How high the ground is at a spot of the map, in metres over the sea.
    pub fn at(&self, at: Point) -> f64 {
        match self.cliff(at) {
            Some(c) if c.over > 0.0 => c.top,
            Some(c) => c.foot,
            None => self.smooth(at),
        }
    }

    /// How many metres there are between a valley and a hilltop near a spot.
    pub fn hilly(&self, at: Point) -> f64 {
        let on = |([i, j], part): ([usize; 2], f64)| part * f64::from(self.hilly[j][i]);
        self.four(at).into_iter().map(on).sum()
    }

    /// How high a town lies, by its id.
    pub fn place(&self, id: &str) -> Option<f64> {
        self.places.get(id).copied()
    }

    /// What a spot of the grid says about water.
    fn wet(&self, i: usize, j: usize) -> Option<Wet> {
        match *self.water.get(j)?.get(i)? {
            b'.' => None,
            b's' => Some(Wet::Level(0.0)),
            b'r' => Some(Wet::Stream(f64::from(self.ground[j][i]))),
            n => Some(Wet::Level(*self.lakes.get(usize::from(n - b'1'))?)),
        }
    }

    /// What water there is at a spot that is known to be wet: that of the nearest spot of the grid, or else of one beside
    /// it. Where neither has any, it is a stream.
    pub fn water(&self, at: Point) -> Wet {
        let top = self.cliff(at).map(|c| c.over > 0.0);
        let [x, y] = at.map(|v| (v / self.step).round() as i64);
        let beside = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
        let found = beside.into_iter().find_map(|(dx, dy)| {
            let i = usize::try_from(x + dx).ok()?;
            let j = usize::try_from(y + dy).ok()?;
            match self.wet(i, j)? {
                Wet::Stream(_) => None,
                level => top
                    .is_none_or(|top| self.on_top([i, j]) == top)
                    .then_some(level),
            }
        });
        found.unwrap_or_else(|| Wet::Stream(self.at(at).max(0.0)))
    }

    /// How many spots the grid has, to the east and to the south, and how far apart they are in pixels of the map.
    pub fn grid(&self) -> ([usize; 2], f64) {
        ([self.ground[0].len(), self.ground.len()], self.step)
    }
}
