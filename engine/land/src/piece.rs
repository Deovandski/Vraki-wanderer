//! One square of the land.

use crate::relief::Relief;
use crate::site::Seat;
use crate::ways::{self, Way};
use crate::{Land, Spot};
use atlas::Scenery;
use town::{Dice, Kind, Thing, grows, tree};

/// How wide a piece is, in metres.
pub const PIECE: f64 = 256.0;
/// How many parts its heights divide it into on each side.
pub const GRID: usize = 32;
/// How many kinds of ground it has on each side.
pub const KINDS: usize = 128;
/// How far apart trees stand in a closed forest.
const TREES: usize = 30;

/// A square of the land: how high it is, what it is, and what grows on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// Which one: how many pieces east and south of the map's north west corner.
    pub key: (i32, i32),
    /// The heights of its corners, in metres over the sea, row by row: one more than [`GRID`] on each side.
    pub heights: Vec<f32>,
    /// One kind for each of [`KINDS`] by [`KINDS`] squares, row by row.
    pub kinds: Vec<Kind>,
    /// Its trees, counted from its own north west corner, and how high the ground is under each.
    pub things: Vec<(Thing, f32)>,
}

impl Piece {
    /// Its north west corner.
    pub fn corner(&self) -> Spot {
        corner(self.key)
    }

    /// How high the ground is, `x` and `z` metres from its corner. It is as flat between three corners as it is painted.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        let step = PIECE / GRID as f64;
        let most = GRID as f64 - 1e-9;
        let (a, b) = ((x / step).clamp(0.0, most), (z / step).clamp(0.0, most));
        let (i, j) = (a as usize, b as usize);
        let (u, v) = (a.fract(), b.fract());
        let at = |i: usize, j: usize| f64::from(self.heights[j * (GRID + 1) + i]);
        // The cut goes from the north east to the south west.
        if u + v <= 1.0 {
            at(i, j) + (at(i + 1, j) - at(i, j)) * u + (at(i, j + 1) - at(i, j)) * v
        } else {
            let far = at(i + 1, j + 1);
            far + (at(i, j + 1) - far) * (1.0 - u) + (at(i + 1, j) - far) * (1.0 - v)
        }
    }

    /// What one walks on there.
    pub fn kind(&self, x: f64, z: f64) -> Kind {
        let cell = |v: f64| ((v / PIECE * KINDS as f64).max(0.0) as usize).min(KINDS - 1);
        self.kinds[cell(z) * KINDS + cell(x)]
    }
}

pub(crate) fn corner((i, j): (i32, i32)) -> Spot {
    [f64::from(i) * PIECE, f64::from(j) * PIECE]
}

/// What is around one piece, so that no spot of it has to look at all of the land.
struct Around<'a> {
    seats: Vec<&'a Seat>,
    ways: Vec<&'a Way>,
    first: (i64, i64),
    across: i64,
    cells: Vec<[f64; 3]>,
}

impl Land {
    /// Raises one piece.
    pub fn piece(&self, scenery: &Scenery, key: (i32, i32)) -> Piece {
        let from = corner(key);
        let to = from.map(|v| v + PIECE);
        let middle = from.map(|v| v + PIECE / 2.0);
        const HALF: f64 = PIECE * 0.708;
        let [first, last] = Relief::cells(from, to);
        let across = last.0 - first.0 + 1;
        let cells = (first.1..=last.1)
            .flat_map(|y| (first.0..=last.0).map(move |x| (x, y)))
            .map(|c| Relief::cell(scenery, c))
            .collect();
        let near = Around {
            seats: self.about(middle, HALF).collect(),
            ways: self
                .ways
                .iter()
                .filter(|w| w.near(middle, HALF + 6.0))
                .collect(),
            first,
            across,
            cells,
        };
        let step = PIECE / GRID as f64;
        let mut heights = Vec::with_capacity((GRID + 1) * (GRID + 1));
        for j in 0..=GRID {
            for i in 0..=GRID {
                let at = [from[0] + i as f64 * step, from[1] + j as f64 * step];
                heights.push(self.raised(&near, at) as f32);
            }
        }
        let kinds = self.kinds(scenery, &near, from);
        let mut piece = Piece {
            key,
            heights,
            kinds,
            things: vec![],
        };
        piece.things = self.wood(&near, &piece);
        piece
    }

    fn raised(&self, near: &Around, at: Spot) -> f64 {
        let natural = self.relief.high(at, |(x, y)| {
            near.cells[((y - near.first.1) * near.across + x - near.first.0) as usize]
        });
        let seat = nearest(&near.seats, at);
        seat.map_or(natural, |s| s.level_with(at, natural, &self.relief))
    }

    fn kinds(&self, scenery: &Scenery, near: &Around, from: Spot) -> Vec<Kind> {
        let cell = PIECE / KINDS as f64;
        let at = |i: usize, j: usize| [i, j].map(|n| (n as f64 + 0.5) * cell);
        let wild = |i: usize, j: usize| {
            let [x, z] = at(i, j);
            self.wild(scenery, &near.seats, [from[0] + x, from[1] + z])
        };
        // Most of the land is the same for many metres. Only a block whose corners differ is looked at spot by spot.
        const BLOCK: usize = 8;
        let across = KINDS / BLOCK + 1;
        let corners: Vec<Kind> = (0..across * across)
            .map(|n| wild(n % across * BLOCK, n / across * BLOCK))
            .collect();
        let mut kinds = Vec::with_capacity(KINDS * KINDS);
        for j in 0..KINDS {
            for i in 0..KINDS {
                let n = j / BLOCK * across + i / BLOCK;
                let k = corners[n];
                let four = [n + 1, n + across, n + across + 1];
                let same = four.iter().all(|m| corners[*m] == k);
                let k = if same { k } else { wild(i, j) };
                let [x, z] = at(i, j);
                let there = [from[0] + x, from[1] + z];
                kinds.push(self.paved(k, &near.ways, &near.seats, there));
            }
        }
        kinds
    }

    /// The trees of a piece, by the shares that the Atlas has for each kind of ground. Which spot has one is chance.
    fn wood(&self, near: &Around, piece: &Piece) -> Vec<(Thing, f32)> {
        let family = Dice::new("land/trees");
        let from = piece.corner();
        let apart = PIECE / TREES as f64;
        let mut all = vec![];
        for j in 0..TREES {
            for i in 0..TREES {
                let [a, b] = [(i, piece.key.0), (j, piece.key.1)]
                    .map(|(n, k)| n as i64 + i64::from(k) * TREES as i64);
                let mut dice = family.numbered([a, b, 0]);
                let x = (i as f64 + f64::from(dice.between(0.15, 0.85))) * apart;
                let z = (j as f64 + f64::from(dice.between(0.15, 0.85))) * apart;
                let Some((full, sprites)) = grows(piece.kind(x, z)) else {
                    continue;
                };
                let there = [from[0] + x, from[1] + z];
                // A wood has clearings, and a meadow has copses.
                let open = self.relief.hills(there, 150.0) as f32;
                let full = full * (1.0 + open * if full > 0.5 { 0.35 } else { 0.9 });
                if !dice.chance(full) {
                    continue;
                }
                // The town has its own trees, and none stands on a road.
                if nearest(&near.seats, there).is_some_and(|s| s.off(there) < 1.5) {
                    continue;
                }
                let way = ways::nearest(&near.ways, &self.edges, &near.seats, there);
                if way.is_some_and(|(far, way)| far < way.half + 2.5) {
                    continue;
                }
                let sprite = *dice.pick(sprites);
                let thing = tree(sprite, [x as f32, z as f32], &mut dice, 0);
                all.push((thing, piece.height(x, z) as f32));
            }
        }
        all
    }
}

pub(crate) fn nearest<'a>(seats: &[&'a Seat], at: Spot) -> Option<&'a Seat> {
    let all = seats.iter().map(|s| (*s, s.off(at)));
    let near = all.min_by(|a, b| a.1.total_cmp(&b.1))?;
    (near.1 < near.0.ring).then_some(near.0)
}
