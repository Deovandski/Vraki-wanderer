//! One square of the land.

use crate::relief::{Cell, Relief};
use crate::site::Seat;
use crate::stops::{Board, Built, TRODDEN, trodden};
use crate::ways::{Near, gap};
use crate::{Land, Spot};
use crate::{grades, rivers};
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
/// How far apart the posts of a bridge's rails are, in metres.
const RAIL: f64 = 4.0;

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
    /// What stands beside the roads in it, counted and as high as the trees are, with the boards of a signpost.
    pub built: Vec<(Thing, f32, Vec<Board>)>,
    /// The rails of its bridges: two ends of each, east, up and south.
    pub rails: Vec<[[f32; 3]; 2]>,
    /// Do the steps of a mountain lie in it? Then it is painted finely from afar too, or its rock would come through them.
    pub stepped: bool,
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
    ways: Near<'a>,
    /// The same with those that only change how high the ground is.
    grades: Near<'a>,
    rivers: Near<'a>,
    built: Vec<&'a Built>,
    first: (i64, i64),
    across: i64,
    cells: &'a [Cell],
}

/// A piece that is raised a strip at a time, for whoever has little time in a frame: [`Land::go_on`]. One with a river or many
/// roads takes some milliseconds.
#[derive(Debug, Clone)]
pub(crate) struct Started {
    key: (i32, i32),
    cells: Vec<Cell>,
    heights: Vec<f32>,
    kinds: Vec<Kind>,
}

impl Around<'_> {
    /// What stands in a piece. A house is in the one that has its middle.
    fn standing(&self, piece: &Piece) -> Vec<(Thing, f32, Vec<Board>)> {
        let from = piece.corner();
        let own = |b: &Built| [0, 1].map(|i| b.at[i] - from[i]);
        let mut all = vec![];
        for b in &self.built {
            let at = own(b);
            if at.iter().any(|v| !(0.0..PIECE).contains(v)) {
                continue;
            }
            let high = piece.height(at[0], at[1]) as f32;
            let mut boards = b.boards.clone();
            for t in &b.things {
                let mut t = *t;
                t.x += at[0] as f32;
                t.z += at[1] as f32;
                all.push((t, high, std::mem::take(&mut boards)));
            }
        }
        all
    }

    /// The rails of the bridges in a piece, on both sides, but not where another road comes in.
    fn rails(&self, piece: &Piece) -> Vec<[[f32; 3]; 2]> {
        let from = piece.corner();
        let mut all = vec![];
        for way in self.ways.all() {
            let here = self.ways.along(way);
            for bridge in &way.bridges {
                let number = |far: f64| ((far - bridge[0]) / RAIL).max(0.0) as usize;
                let many = number(bridge[1]);
                for n in number(here[0])..many.min(number(here[1]) + 1) {
                    let far = [n, n + 1].map(|n| bridge[0] + n as f64 * RAIL);
                    for side in [-1.0, 1.0] {
                        let spot = |far: f64| {
                            let (at, along) = way.at(far);
                            let out = side * (way.half - 0.1);
                            [at[0] - along[1] * out, at[1] + along[0] * out]
                        };
                        let ends = far.map(spot);
                        let own = ends.map(|p| [0, 1].map(|i| p[i] - from[i]));
                        if own[0].iter().any(|v| !(0.0..PIECE).contains(v)) {
                            continue;
                        }
                        let other = ends.iter().any(|p| self.ways.crossed(way, *p, 0.5));
                        if other {
                            continue;
                        }
                        all.push(own.map(|[x, z]| [x as f32, piece.height(x, z) as f32, z as f32]));
                    }
                }
            }
        }
        all
    }
}

impl Land {
    /// Raises one piece.
    pub fn piece(&self, scenery: &Scenery, key: (i32, i32)) -> Piece {
        let mut started = self.start(scenery, key);
        loop {
            if let Some(piece) = self.go_on(scenery, &mut started) {
                return piece;
            }
        }
    }

    /// Begins to raise one.
    pub(crate) fn start(&self, scenery: &Scenery, key: (i32, i32)) -> Started {
        let from = corner(key);
        let [first, last] = Relief::cells(from, from.map(|v| v + PIECE));
        let cells = (first.1..=last.1)
            .flat_map(|y| (first.0..=last.0).map(move |x| (x, y)))
            .map(|c| self.relief.cell(scenery, c));
        Started {
            key,
            cells: cells.collect(),
            heights: Vec::with_capacity((GRID + 1) * (GRID + 1)),
            kinds: Vec::with_capacity(KINDS * KINDS),
        }
    }

    /// Goes on with it: one strip of its heights, or after those one of its ground, and at last all that stands on it.
    pub(crate) fn go_on(&self, scenery: &Scenery, started: &mut Started) -> Option<Piece> {
        let key = started.key;
        let from = corner(key);
        let to = from.map(|v| v + PIECE);
        let middle = from.map(|v| v + PIECE / 2.0);
        const HALF: f64 = PIECE * 0.708;
        let [first, last] = Relief::cells(from, to);
        let across = last.0 - first.0 + 1;
        let near = Around {
            seats: self.about(middle, HALF).collect(),
            ways: Near::new(&self.ways, middle, HALF + 8.0),
            grades: Near::new(&self.ways, middle, HALF + grades::REACH),
            rivers: Near::new(&self.rivers, middle, HALF + rivers::REACH),
            built: self.built(middle, HALF + Built::REACH).collect(),
            first,
            across,
            cells: &started.cells,
        };
        let row = started.heights.len() / (GRID + 1);
        if row <= GRID {
            self.strip_of_heights(&near, from, row, &mut started.heights);
            return None;
        }
        let row = started.kinds.len() / KINDS;
        if row < KINDS {
            self.strip_of_kinds(scenery, &near, from, row, &mut started.kinds);
            return None;
        }
        let (heights, mut kinds) = (
            std::mem::take(&mut started.heights),
            std::mem::take(&mut started.kinds),
        );
        bare(&mut kinds, &heights);
        let mut piece = Piece {
            key,
            heights,
            kinds,
            things: vec![],
            built: vec![],
            rails: vec![],
            stepped: near.seats.iter().any(|s| s.has_a_step_near(middle, HALF)),
        };
        piece.things = self.wood(&near, &piece);
        piece.built = near.standing(&piece);
        piece.rails = near.rails(&piece);
        Some(piece)
    }

    /// The heights of its corners from a row on, as far as one strip goes.
    fn strip_of_heights(&self, near: &Around, from: Spot, row: usize, heights: &mut Vec<f32>) {
        let step = PIECE / GRID as f64;
        // Most of it has no road and no river near.
        const BLOCK: usize = 8;
        let across = GRID / BLOCK + 1;
        let half = BLOCK as f64 * step / 2.0;
        let strip = row / BLOCK;
        let cuts: Vec<[Near; 2]> = (0..across)
            .map(|n| {
                let mid = [n, strip].map(|k| (k * 2 + 1) as f64 * half);
                let mid = [from[0] + mid[0], from[1] + mid[1]];
                let reach = |far: f64| far + half * 1.42;
                [
                    near.grades.within(mid, reach(grades::REACH)),
                    near.rivers.within(mid, reach(rivers::REACH)),
                ]
            })
            .collect();
        for j in row..(row + BLOCK).min(GRID + 1) {
            for i in 0..=GRID {
                let at = [from[0] + i as f64 * step, from[1] + j as f64 * step];
                let cuts = &cuts[i / BLOCK];
                heights.push(self.raised(near, cuts, at) as f32);
            }
        }
    }

    fn raised(&self, near: &Around, [grades, rivers]: &[Near; 2], at: Spot) -> f64 {
        let high = self.levelled(self.unbuilt(near, rivers, at), grades, at);
        near.built.iter().fold(high, |high, b| b.levels(at, high))
    }

    /// How high it would be without any road.
    fn unbuilt(&self, near: &Around, rivers: &Near, at: Spot) -> f64 {
        let natural = self.relief.high(at, |(x, y)| {
            near.cells[((y - near.first.1) * near.across + x - near.first.0) as usize]
        });
        let seat = nearest(&near.seats, at);
        let high = seat.map_or(natural.all, |s| s.level_with(at, natural, &self.relief));
        self.valley(high, rivers, at)
    }

    /// Its ground from a row on, as far as one strip goes.
    fn strip_of_kinds(
        &self,
        scenery: &Scenery,
        near: &Around,
        from: Spot,
        row: usize,
        kinds: &mut Vec<Kind>,
    ) {
        let cell = PIECE / KINDS as f64;
        let at = |i: usize, j: usize| [i, j].map(|n| (n as f64 + 0.5) * cell);
        let wild = |i: usize, j: usize| {
            let [x, z] = at(i, j);
            self.plain(scenery, &near.seats, [from[0] + x, from[1] + z])
        };
        // Most of the land is the same for many metres. Only a block whose corners differ is looked at spot by spot.
        const BLOCK: usize = 8;
        let across = KINDS / BLOCK + 1;
        let strip = row / BLOCK;
        let corners: Vec<Kind> = (0..across * 2)
            .map(|n| wild(n % across * BLOCK, (strip + n / across) * BLOCK))
            .collect();
        // The same for what is built: most blocks have no road.
        let blocks = KINDS / BLOCK;
        let (ways, near_rivers) = (&near.ways, &near.rivers);
        let built: Vec<(Near, [Near; 2], Vec<&Built>)> = (0..blocks)
            .map(|n| {
                let half = BLOCK as f64 / 2.0;
                let mid = [n, strip].map(|k| (k * BLOCK) as f64 + half);
                let mid = [from[0] + mid[0] * cell, from[1] + mid[1] * cell];
                // To its corners, and half of the widest road with its verge.
                let reach = half * cell * 1.42 + 5.0;
                let built = near.built.iter();
                let built = built.filter(|b| gap(b.at, mid) < reach + TRODDEN);
                let rivers = near_rivers.within(mid, reach + 20.0);
                let grades = near.grades.within(mid, reach + grades::HEAP);
                (
                    ways.within(mid, reach),
                    [rivers, grades],
                    built.copied().collect(),
                )
            })
            .collect();
        for j in row..row + BLOCK {
            for i in 0..KINDS {
                let n = i / BLOCK;
                let k = corners[n];
                let four = [n + 1, n + across, n + across + 1];
                let same = four.iter().all(|m| corners[*m] == k);
                let k = if same { k } else { wild(i, j) };
                let [x, z] = at(i, j);
                let there = [from[0] + x, from[1] + z];
                let (ways, [rivers, grades], built) = &built[i / BLOCK];
                let k = self.watered(k, rivers, there);
                let k = self.heaped(k, grades, there, || self.unbuilt(near, rivers, there));
                let k = built.iter().fold(k, |k, b| trodden(b, there, k));
                kinds.push(self.paved(k, ways, there).0);
            }
        }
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
                let way = near.ways.nearest(there);
                if way.is_some_and(|(off, _, way)| off < way.half + 2.5) {
                    continue;
                }
                if near.built.iter().any(|b| gap(b.at, there) < b.room()) {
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

/// Nothing grows on a slope that is too steep, and nobody climbs it: it is bare rock. A river falls down there. Snow
/// holds on steeper ones: the rock is brown, and "the \"snow\" area has an intrusion from a \"brow\" area which should not
/// happen" (Deovandski, 2027-01-01).
fn bare(kinds: &mut [Kind], heights: &[f32]) {
    /// How many metres it rises in one.
    const STEEP: f64 = 1.3;
    const SNOW: f64 = 2.0;
    let across = GRID + 1;
    // How steep it is at every corner of the grid, as far as this piece knows.
    let slope = |n: usize| {
        let (i, j) = (n % across, n / across);
        let rise = |a: usize, b: usize, apart: usize| {
            f64::from(heights[b] - heights[a]) / apart as f64 * GRID as f64 / PIECE
        };
        let round = |k: usize| (k.saturating_sub(1), (k + 1).min(GRID));
        let ((w, e), (u, d)) = (round(i), round(j));
        rise(j * across + w, j * across + e, e - w).hypot(rise(
            u * across + i,
            d * across + i,
            d - u,
        ))
    };
    let slopes: Vec<f64> = (0..across * across).map(slope).collect();
    if slopes.iter().all(|s| *s < STEEP) {
        return;
    }
    for (n, k) in kinds.iter_mut().enumerate() {
        let on = [n % KINDS, n / KINDS].map(|v| (v as f64 + 0.5) * GRID as f64 / KINDS as f64);
        let [i, j] = on.map(|v| v as usize);
        let [u, v] = [on[0] - i as f64, on[1] - j as f64];
        let row = |j: usize| {
            let (a, b) = (slopes[j * across + i], slopes[j * across + i + 1]);
            a + (b - a) * u
        };
        let steep = row(j) + (row(j + 1) - row(j)) * v;
        let most = if *k == Kind::Snow { SNOW } else { STEEP };
        if steep > most && k.country() && !k.wet() {
            *k = Kind::Cliff;
        }
    }
}

pub(crate) fn nearest<'a>(seats: &[&'a Seat], at: Spot) -> Option<&'a Seat> {
    let all = seats.iter().map(|s| (*s, s.beside(at)));
    let near = all.min_by(|a, b| a.1.total_cmp(&b.1))?;
    (near.1 < near.0.ring).then_some(near.0)
}
