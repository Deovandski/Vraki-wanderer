//! How high the ground is.
//!
//! The Atlas has a height every 10 pixels of its map (`elevation/made/elevation.json`), which is every 15 km there. It
//! also has the surface of every water, the edges of its cliffs, and how hilly each zone is. Everything smaller is this
//! engine's own: the shape of a hill, and how the land rises from the water. Each spot that the Atlas gives a height
//! keeps it. "Heights at about one to ten" (Deovandski, 2026-12-31, by his yes to that proposal), so a mountain of 6 km
//! is 600 metres high.

use crate::{SCALE, Spot};
use atlas::{Heights, Scenery, Wet, is_wet};
use town::{Dice, Kind, TALL};

/// How many cells of the scenery it takes the land to rise from the water to its full height.
const SHORE: i64 = 5;
/// How many times as far a water counts that is at the other end of a cliff.
const PAST: f64 = 3.0;
/// How wide a cell of the scenery is, in pixels of the map.
const CELL: f64 = 2.0;
/// How far apart the hills are, and how much of the whole each size of them makes up.
const HILLS: [(f64, f64); 3] = [(340.0, 0.62), (110.0, 0.29), (34.0, 0.09)];
/// How high the land is over the water beside it at least, in metres.
const LEAST: f64 = 0.6;
/// How many metres a cliff is wide to each side of its edge, and how far that wanders.
const EDGE: [f64; 2] = [16.0, 12.0];

/// How high the land is where neither a road, a river nor a town changes it.
pub(crate) struct Relief {
    heights: Heights,
    seed: i64,
    /// What the hills would add at every spot of the Atlas's grid, so that it can be taken away again.
    own: Vec<Vec<f32>>,
}

/// What the height goes by in one cell of the scenery.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cell {
    /// How far the shore is, in cells: over nothing on dry land, and under it in the water.
    shore: f64,
    /// How hilly this kind of ground is.
    rough: f64,
    /// How high the water here or beside it stands, in metres, where there is any.
    water: Option<f64>,
}

/// How hilly a kind of ground is beside what its zone is. A beach is flat.
fn rough(kind: Kind) -> f64 {
    match kind {
        Kind::Beach => 0.2,
        _ => 1.0,
    }
}

/// A height that never comes lower than some other, and has no edge where it would.
fn above(high: f64, least: f64) -> f64 {
    const SOFT: f64 = 1.5;
    let over = high - least;
    if over >= SOFT {
        high
    } else {
        least + SOFT * ((over - SOFT) / SOFT).exp()
    }
}

pub(crate) fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Relief {
    pub fn new(heights: &Heights) -> Relief {
        let mut relief = Relief {
            heights: heights.clone(),
            seed: (Dice::new("land/hills").roll() * 1e6) as i64,
            own: vec![],
        };
        let ([wide, high], step) = heights.grid();
        let at = |i: usize, j: usize| [i, j].map(|n| n as f64 * step * SCALE);
        relief.own = (0..high)
            .map(|j| (0..wide).map(|i| relief.rolls(at(i, j)) as f32).collect())
            .collect();
        relief
    }

    /// Chance at a corner of a grid, from 0 to 1. The same mix as `chance` in the look crate, with more bits of it.
    fn corner(&self, x: i64, y: i64) -> f64 {
        let mut h = (x.wrapping_mul(374_761_393) ^ self.seed)
            .wrapping_add(y.wrapping_mul(668_265_263)) as u32;
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        f64::from((h ^ (h >> 16)) & 0xffff) / 65_535.0
    }

    /// Soft hills between -1 and 1.
    pub fn hills(&self, at: Spot, size: f64) -> f64 {
        let [x, y] = at.map(|v| v / size);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (ease(x - i), ease(y - j));
        let (i, j) = (i as i64, j as i64);
        let top = self.corner(i, j) * (1.0 - u) + self.corner(i + 1, j) * u;
        let low = self.corner(i, j + 1) * (1.0 - u) + self.corner(i + 1, j + 1) * u;
        (top * (1.0 - v) + low * v) * 2.0 - 1.0
    }

    /// The four cells of the scenery around a spot, and how much each counts.
    fn four(at: Spot) -> [((i64, i64), f64); 4] {
        let [x, y] = at.map(|v| v / SCALE / CELL - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let (i, j) = (i as i64, j as i64);
        [
            ((i, j), (1.0 - u) * (1.0 - v)),
            ((i + 1, j), u * (1.0 - v)),
            ((i, j + 1), (1.0 - u) * v),
            ((i + 1, j + 1), u * v),
        ]
    }

    /// All sizes of hills together, between -1 and 1.
    fn rolls(&self, at: Spot) -> f64 {
        let all = HILLS.map(|(size, part)| self.hills(at, size) * part);
        all.iter().sum()
    }

    /// The same, but nothing at every spot that the Atlas gives a height.
    fn between(&self, at: Spot) -> f64 {
        let ([wide, high], step) = self.heights.grid();
        let on = [0, 1].map(|n| {
            let most = [wide, high][n] - 1;
            (at[n] / SCALE / step).clamp(0.0, most as f64 - 1e-6)
        });
        let [i, j] = on.map(|v| v as usize);
        let [u, v] = [on[0] - i as f64, on[1] - j as f64];
        let row = |j: usize| {
            let [a, b] = [i, i + 1].map(|i| f64::from(self.own[j][i]));
            a + (b - a) * u
        };
        let (a, b) = (row(j), row(j + 1));
        self.rolls(at) - (a + (b - a) * v)
    }

    /// The middle of a cell, in pixels of the map.
    fn middle((x, y): (i64, i64)) -> [f64; 2] {
        [x, y].map(|n| (n as f64 + 0.5) * CELL)
    }

    /// Is a cell on top of a cliff near it? Nothing where there is none.
    fn on_top(&self, cell: (i64, i64)) -> Option<bool> {
        let cliff = self.heights.cliff(Relief::middle(cell))?;
        Some(cliff.over > 0.0)
    }

    /// What the height goes by in one cell of the scenery.
    pub fn cell(&self, scenery: &Scenery, (x, y): (i64, i64)) -> Cell {
        let letter = scenery.cell(x, y);
        let wet = is_wet(letter);
        let top = self.on_top((x, y));
        let mut best = ((SHORE + 1) as f64, None);
        for r in 1..=SHORE {
            if r as f64 >= best.0 {
                break;
            }
            for k in -r..=r {
                for (dx, dy) in [(k, -r), (k, r), (-r, k), (r, k)] {
                    let there = (x + dx, y + dy);
                    if is_wet(scenery.cell(there.0, there.1)) == wet {
                        continue;
                    }
                    let mut far = (dx as f64).hypot(dy as f64);
                    if far < best.0 && top.is_some() && self.on_top(there) == top.map(|t| !t) {
                        far *= PAST;
                    }
                    if far < best.0 {
                        best = (far, Some(there));
                    }
                }
            }
        }
        let water = if wet { Some((x, y)) } else { best.1 };
        Cell {
            shore: if wet { -best.0 } else { best.0 },
            rough: if wet {
                0.0
            } else {
                rough(Kind::of_letter(letter))
            },
            water: water.map(|c| self.surface(c)),
        }
    }

    /// How high the water in a wet cell stands, in metres.
    fn surface(&self, cell: (i64, i64)) -> f64 {
        self.heights.water(Relief::middle(cell)).high() * TALL
    }

    /// How high the water at a spot stands, where the map has any.
    pub fn water(&self, scenery: &Scenery, at: Spot) -> Option<f64> {
        let [x, y] = at.map(|v| (v / SCALE / CELL).floor() as i64);
        is_wet(scenery.cell(x, y)).then(|| self.surface((x, y)))
    }

    /// The same, where it is the sea or a lake.
    pub fn lake(&self, scenery: &Scenery, at: Spot) -> Option<f64> {
        let [x, y] = at.map(|v| (v / SCALE / CELL).floor() as i64);
        let wet = is_wet(scenery.cell(x, y)).then(|| self.heights.water(Relief::middle((x, y))));
        match wet? {
            Wet::Level(high) => Some(high * TALL),
            Wet::Stream(_) => None,
        }
    }

    /// Raises the ground at the foot of a cliff to its top inside of an area, which is so high there, in metres.
    pub fn lift(&mut self, area: &[Spot], high: f64) {
        let area = area.iter().map(|p| p.map(|v| v / SCALE)).collect();
        self.heights.lift(area, high / TALL);
    }

    /// How high the Atlas has a town, in metres.
    pub fn place(&self, id: &str) -> Option<f64> {
        self.heights.place(id).map(|v| v * TALL)
    }

    /// The cells that every spot between two corners goes by: the first, and the last.
    pub fn cells(low: Spot, high: Spot) -> [(i64, i64); 2] {
        [Relief::four(low)[0].0, Relief::four(high)[3].0]
    }

    /// How high the ground is where no town is near. In water it is as high as that.
    pub fn at(&self, scenery: &Scenery, at: Spot) -> f64 {
        self.high(at, |cell| self.cell(scenery, cell))
    }

    /// The same for somebody who has worked out the cells already.
    pub fn high(&self, at: Spot, cell: impl Fn((i64, i64)) -> Cell) -> f64 {
        let (mut shore, mut rough, mut water, mut wet) = (0.0, 0.0, 0.0, 0.0);
        for (c, part) in Relief::four(at) {
            let own = cell(c);
            shore += own.shore * part;
            rough += own.rough * part;
            if let Some(high) = own.water {
                water += high * part;
                wet += part;
            }
        }
        let water = if wet > 0.0 { water / wet } else { 0.0 };
        if shore <= 0.0 {
            return water;
        }
        let on_map = at.map(|v| v / SCALE);
        let ground = match self.heights.cliff(on_map) {
            Some(c) => {
                let over = c.over * SCALE + self.hills(at, 70.0) * EDGE[1];
                c.foot + (c.top - c.foot) * ease(over / EDGE[0] / 2.0 + 0.5)
            }
            None => self.heights.smooth(on_map),
        };
        let hills = self.between(at) * self.heights.hilly(on_map) * rough;
        // All land is over the sea, and that at a shore over its water.
        let high = above((ground + hills) * TALL, LEAST);
        let up = ease(shore / SHORE as f64);
        let beside = above(high, water + LEAST);
        water + (beside + (high - beside) * up - water) * up
    }
}
