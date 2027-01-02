//! Hills inside a town. Everywhere else its ground is level, but for Waterfall with its cliff (`falls.rs`).
//!
//! "I think you're close but we could put each one in a different hill" (Deovandski, 2026-12-31, about Flatland's two
//! bathhouses). Everything in a town is built on level ground, and [`Town::rise`] says how much higher each spot of it
//! really is: whoever paints, walks, flies or looks adds that. A house stands on the level top, so none of them leans.
//!
//! How high the two are and how far they go is this engine's own, all of it in [`BATHS`], until the Atlas has heights.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::raise::{Raising, Town};
use crate::sights::beside;
use crate::thing::SourceId;
use std::f32::consts::TAU;

/// How wide the squares of a hill are, in metres. The ground is as flat between three of their corners as it is painted.
pub const STEP: f32 = 2.0;
/// In how many directions a hill is measured.
const WAYS: usize = 72;

/// A hill with a level top: how high the ground is at every corner of a grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Hill {
    /// Its middle.
    pub at: V2,
    /// How high its top is, in metres.
    pub high: f32,
    /// How far its foot is from its middle, where that is the farthest.
    pub reach: f32,
    /// How many squares it has on each side.
    pub squares: usize,
    /// Row by row from the north west, one more than it has squares on each side.
    heights: Vec<f32>,
}

impl Hill {
    /// One with its level top and its foot this far from its middle, going round clockwise from the north.
    fn new(at: V2, high: f32, rims: &[[f32; 2]]) -> Hill {
        let reach = rims.iter().map(|r| r[1]).fold(0.0, f32::max);
        let half = (reach / STEP).ceil();
        let squares = 2 * half as usize;
        let rise = |x: f32, z: f32| {
            let on = x.atan2(-z).rem_euclid(TAU) / TAU * rims.len() as f32;
            let n = on as usize % rims.len();
            let (one, next) = (rims[n], rims[(n + 1) % rims.len()]);
            let [top, foot] = [0, 1].map(|i| one[i] + (next[i] - one[i]) * on.fract());
            let part = ((foot - x.hypot(z)) / (foot - top)).clamp(0.0, 1.0);
            high * part * part * (3.0 - 2.0 * part)
        };
        let off = |n: usize| (n as f32 - half) * STEP;
        let heights = (0..=squares).flat_map(|j| (0..=squares).map(move |i| (i, j)));
        Hill {
            at,
            high,
            reach,
            squares,
            heights: heights.map(|(i, j)| rise(off(i), off(j))).collect(),
        }
    }

    /// A corner of its grid: east, up and south.
    pub fn corner(&self, i: usize, j: usize) -> [f32; 3] {
        let off = |n: usize| (n as f32 - self.squares as f32 / 2.0) * STEP;
        let high = self.heights[j * (self.squares + 1) + i];
        [self.at[0] + off(i), high, self.at[1] + off(j)]
    }

    /// How much higher the ground is here than around the hill.
    pub fn rise(&self, p: V2) -> f32 {
        let [x0, _, z0] = self.corner(0, 0);
        let (a, b) = ((p[0] - x0) / STEP, (p[1] - z0) / STEP);
        let most = self.squares as f32;
        if !(a >= 0.0 && b >= 0.0 && a < most && b < most) {
            return 0.0;
        }
        let (i, j, u, v) = (a as usize, b as usize, a.fract(), b.fract());
        let at = |i: usize, j: usize| self.heights[j * (self.squares + 1) + i];
        // The cut goes from the north east to the south west, as in the land around the town.
        if u + v <= 1.0 {
            at(i, j) + (at(i + 1, j) - at(i, j)) * u + (at(i, j + 1) - at(i, j)) * v
        } else {
            let far = at(i + 1, j + 1);
            far + (at(i, j + 1) - far) * (1.0 - u) + (at(i + 1, j) - far) * (1.0 - v)
        }
    }
}

/// What a hill is like, in metres.
pub(crate) struct Slopes {
    pub high: f32,
    /// How far its slopes go.
    pub wide: f32,
    /// How far its level top goes on around what stands on it.
    pub edge: f32,
    /// How steep it may be where there is no room for that, as beside a lake: at least this far.
    pub least: f32,
}

/// The hills of the bathhouses: steep enough to be hills, and a guest still walks up to the gate.
pub(crate) const BATHS: Slopes = Slopes {
    high: 6.0,
    wide: 22.0,
    edge: 3.0,
    least: 4.0,
};
/// How far from its foot the next house stands.
const CLEAR: f32 = 6.0;
/// How far from the water its foot stays.
const SHORE: f32 = 2.5;

impl Raising<'_> {
    /// Raises the ground around a spot, before anything is laid on it, for something this far to both sides, to its front
    /// and to its back. Water stays as low as it is. No house may stand on the slopes from then on.
    pub(crate) fn hill(
        &mut self,
        at: V2,
        turn: f32,
        [half, front, back]: [f32; 3],
        slopes: &Slopes,
        source: SourceId,
    ) {
        let foot = |n: usize, top: f32| {
            let way = n as f32 / WAYS as f32 * TAU;
            // A little to both sides too, so that no water lies between two ways.
            let wet = [-0.06, -0.03, 0.0, 0.03, 0.06].map(|off| {
                let (s, c) = (way + off).sin_cos();
                let spots = (0..(slopes.wide * 2.0) as u8).map(|k| top + f32::from(k) * 0.5);
                let mut wet = spots.filter(|r| {
                    let p = [at[0] + s * r, at[1] - c * r];
                    self.ground.at(p[0], p[1]).wet()
                });
                wet.next().unwrap_or(f32::MAX)
            });
            let wet = wet.into_iter().fold(f32::MAX, f32::min);
            (wet - SHORE).min(top + slopes.wide).max(top + slopes.least)
        };
        let rims: Vec<[f32; 2]> = (0..WAYS)
            .map(|n| {
                let (s, c) = (n as f32 / WAYS as f32 * TAU - turn).sin_cos();
                let side = half / s.abs().max(1e-6);
                let end = if c > 0.0 { front } else { back };
                let top = side.min(end / c.abs().max(1e-6)) + slopes.edge;
                [top, foot(n, top)]
            })
            .collect();
        let hill = Hill::new(at, slopes.high, &rims);
        let round: Vec<V2> = (0..WAYS)
            .map(|n| beside(at, n as f32 / WAYS as f32 * TAU, 0.0, -rims[n][1]))
            .collect();
        // The map has bare rock here and there, and nobody walks up that.
        self.lay_area(source, &round, Kind::Grass, &|k| k.country() && !k.wet());
        // No water goes uphill: where a corner of the top comes too near to it, its bank goes a step into the water.
        for n in 0..self.ground.kinds.len() {
            if self.ground.kinds[n].wet() && hill.rise(self.ground.spot(n)) > 0.0 {
                self.ground.kinds[n] = Kind::Grass;
            }
        }
        self.kept.push((at, hill.reach + CLEAR));
        self.hills.push(hill);
    }
}

impl Town {
    /// How much higher the ground is at a spot than the level ground of the town, in metres.
    pub fn rise(&self, p: V2) -> f32 {
        let hills = self.hills.iter().map(|h| h.rise(p));
        let cliff = self.cliff.iter().map(|c| c.rise(p));
        let steps = self.plan.terraces.iter().map(|t| t.rise(p));
        hills.chain(cliff).chain(steps).fold(0.0, f32::max)
    }

    /// Is all of its ground equally high?
    pub fn is_level(&self) -> bool {
        self.hills.is_empty() && self.cliff.is_none() && !self.plan.on_steps()
    }
}
