//! How high the ground is.
//!
//! The Atlas has a height every 50 pixels of its map (`weather/ground.json`), which is every 75 km there. Everything
//! smaller is this engine's own rule: how far each kind of ground rises, how rough it is, and that it rises from the
//! water. "Heights at about one to ten" (Deovandski, 2026-12-31, by his yes to that proposal), so a mountain of 6 km is
//! 600 metres high.

use crate::{SCALE, Spot};
use atlas::{Ground, Scenery, is_wet};
use town::{Dice, Kind};

/// Metres here for every kilometre of the Atlas.
const TALL: f64 = 100.0;
/// How many cells of the scenery it takes the land to rise from the water to its full height.
const SHORE: i64 = 5;
/// How wide a cell of the scenery is, in pixels of the map.
const CELL: f64 = 2.0;
/// How far apart the hills are, and how much of the whole each size of them makes up.
const HILLS: [(f64, f64); 3] = [(340.0, 0.62), (110.0, 0.29), (34.0, 0.09)];

pub(crate) struct Relief {
    ground: Ground,
    seed: i64,
}

/// How far each kind of ground lies over the water, and how high its hills are, in metres.
fn shape(kind: Kind) -> [f64; 2] {
    match kind {
        Kind::Water | Kind::HotWater | Kind::Reeds => [0.0, 0.0],
        Kind::Beach => [2.0, 1.0],
        Kind::Savanna => [10.0, 5.0],
        Kind::Forest | Kind::Redtree => [16.0, 9.0],
        Kind::Desert => [12.0, 9.0],
        Kind::Rock => [34.0, 20.0],
        Kind::Cliff => [40.0, 16.0],
        Kind::Mountain => [56.0, 30.0],
        Kind::Snow => [60.0, 28.0],
        _ => [11.0, 6.0],
    }
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Relief {
    pub fn new(ground: &Ground) -> Relief {
        Relief {
            ground: ground.clone(),
            seed: (Dice::new("land/hills").roll() * 1e6) as i64,
        }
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

    /// How far a cell is from the nearest one of the other sort, in cells: over nothing on dry land, and under it in the
    /// water.
    fn shore(scenery: &Scenery, (x, y): (i64, i64)) -> f64 {
        let wet = is_wet(scenery.cell(x, y));
        let mut best = (SHORE + 1) as f64;
        for r in 1..=SHORE {
            if r as f64 >= best {
                break;
            }
            for k in -r..=r {
                for (dx, dy) in [(k, -r), (k, r), (-r, k), (r, k)] {
                    if is_wet(scenery.cell(x + dx, y + dy)) != wet {
                        best = best.min((dx as f64).hypot(dy as f64));
                    }
                }
            }
        }
        if wet { -best } else { best }
    }

    /// What every kind around a cell makes of it.
    fn shape(scenery: &Scenery, (x, y): (i64, i64)) -> [f64; 2] {
        let mut sum = [0.0; 3];
        for dy in -1..=1 {
            for dx in -1..=1 {
                let letter = scenery.cell(x + dx, y + dy);
                if !is_wet(letter) {
                    let [high, rough] = shape(Kind::of_letter(letter));
                    let part = f64::from((2 - i32::from(dx != 0)) * (2 - i32::from(dy != 0)));
                    sum[0] += high * part;
                    sum[1] += rough * part;
                    sum[2] += part;
                }
            }
        }
        [0, 1].map(|n| sum[n] / f64::max(sum[2], 1.0))
    }

    /// What the height goes by in one cell of the scenery: how far the shore is, and how high and how rough it is.
    pub fn cell(scenery: &Scenery, cell: (i64, i64)) -> [f64; 3] {
        let [high, rough] = Relief::shape(scenery, cell);
        [Relief::shore(scenery, cell), high, rough]
    }

    /// The cells that every spot between two corners goes by: the first, and the last.
    pub fn cells(low: Spot, high: Spot) -> [(i64, i64); 2] {
        [Relief::four(low)[0].0, Relief::four(high)[3].0]
    }

    /// How high the ground is where no town is near: 0 in all water.
    pub fn at(&self, scenery: &Scenery, at: Spot) -> f64 {
        self.high(at, |cell| Relief::cell(scenery, cell))
    }

    /// The same for somebody who has worked out the cells already.
    pub fn high(&self, at: Spot, cell: impl Fn((i64, i64)) -> [f64; 3]) -> f64 {
        let mut all = [0.0; 3];
        for (c, part) in Relief::four(at) {
            let own = cell(c);
            for (sum, v) in all.iter_mut().zip(own) {
                *sum += v * part;
            }
        }
        let [shore, high, rough] = all;
        if shore <= 0.0 {
            return 0.0;
        }
        let up = ease(shore / SHORE as f64);
        let km = self.ground.km(at.map(|v| v / SCALE));
        let hills = HILLS.map(|(size, part)| self.hills(at, size) * part);
        // High mountains are rougher than low ones.
        let rough = rough * (1.0 + km * 0.6);
        up * (high + km * TALL + hills.iter().sum::<f64>() * rough).max(0.6)
    }
}
