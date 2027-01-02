//! The land so far away that one sees neither its roads nor its trees: in wide tiles, each with as many corners as a
//! [`Piece`](crate::Piece) has, so that a mountain ten kilometres away takes no more than a meadow nearby.

use crate::piece::{PIECE, nearest};
use crate::relief::Cell;
use crate::{Land, Seat, Spot};
use atlas::Scenery;
use std::cell::RefCell;
use std::collections::BTreeMap;
use town::Kind;

/// How many tiles of one size a tile of the next has on each side. The smallest are of so many [`PIECE`]s.
pub const PARTS: i32 = 4;
/// How many parts its heights divide a tile into on each side.
pub const CORNERS: usize = 32;
/// How many kinds of ground it has on each side.
pub const GROUND: usize = 64;

/// How wide the tiles are, in pieces: the nearer ones, and those beyond.
const SIZES: [i32; 2] = [PARTS, PARTS * PARTS];
/// How far away the wide ones take over, in metres.
const WIDE_FROM: f64 = 5000.0;
/// As far as this one sees pieces, with their roads and trees. A tree is smaller than a dot long before.
pub const PIECES_TO: f64 = 2520.0;

/// The address of a tile: how many pieces wide it is, and which one of that size.
pub type Wide = (i32, (i32, i32));

/// A wide square of the land, far away.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// How many pieces wide it is.
    pub wide: i32,
    /// Which one of that size: how many of them east and south of the map's north west corner.
    pub key: (i32, i32),
    /// The heights of its corners, in metres over the sea, row by row.
    pub heights: Vec<f32>,
    /// One kind for each of its squares, row by row.
    pub kinds: Vec<Kind>,
}

impl Tile {
    /// Its north west corner.
    pub fn corner(&self) -> Spot {
        let wide = f64::from(self.wide) * PIECE;
        [f64::from(self.key.0) * wide, f64::from(self.key.1) * wide]
    }
}

/// A tile of which some rows are there. All of a wide one at once would hold up the picture.
#[derive(Debug, Clone)]
struct Growing {
    tile: Tile,
    /// The cells of the relief that it has met so far.
    cells: RefCell<BTreeMap<(i64, i64), Cell>>,
}

impl Growing {
    fn new(wide: i32, key: (i32, i32)) -> Growing {
        Growing {
            tile: Tile {
                wide,
                key,
                heights: Vec::with_capacity((CORNERS + 1) * (CORNERS + 1)),
                kinds: Vec::with_capacity(GROUND * GROUND),
            },
            cells: RefCell::default(),
        }
    }

    /// Raises one more row: of its heights first, and then two of its ground. Says whether all of them are there.
    fn grow(&mut self, land: &Land, scenery: &Scenery) -> bool {
        let long = f64::from(self.tile.wide) * PIECE;
        let from = self.tile.corner();
        let middle = from.map(|v| v + long / 2.0);
        let seats: Vec<&Seat> = land.about(middle, long * 0.708).collect();
        let row = self.tile.heights.len() / (CORNERS + 1);
        if row <= CORNERS {
            let step = long / CORNERS as f64;
            for i in 0..=CORNERS {
                let at = [from[0] + i as f64 * step, from[1] + row as f64 * step];
                let natural = land.relief.high(at, |c| {
                    *(self.cells.borrow_mut().entry(c))
                        .or_insert_with(|| land.relief.cell(scenery, c))
                });
                let seat = nearest(&seats, at);
                let high = seat.map_or(natural.all, |s| s.level_with(at, natural, &land.relief));
                self.tile.heights.push(high as f32);
            }
            return false;
        }
        let cell = long / GROUND as f64;
        let first = self.tile.kinds.len();
        for n in first..(first + GROUND * 2).min(GROUND * GROUND) {
            let [x, z] = [n % GROUND, n / GROUND].map(|v| (v as f64 + 0.5) * cell);
            let kind = land.plain(scenery, &seats, [from[0] + x, from[1] + z]);
            self.tile.kinds.push(kind);
        }
        self.tile.kinds.len() == GROUND * GROUND
    }
}

/// The tiles around somebody.
#[derive(Debug, Clone, Default)]
pub struct Distance {
    tiles: BTreeMap<Wide, Tile>,
    growing: Option<Growing>,
}

impl Distance {
    /// Goes on raising the tiles that somebody needs who sees this far, by one row, and forgets those far behind. Nobody
    /// needs one who sees no farther than [`PIECES_TO`]. Says whether something is left to do.
    pub fn keep(&mut self, land: &Land, scenery: &Scenery, at: Spot, far: f64) -> bool {
        if far <= PIECES_TO {
            *self = Distance::default();
            return false;
        }
        if let Some(growing) = &mut self.growing {
            if growing.grow(land, scenery)
                && let Some(Growing { tile, .. }) = self.growing.take()
            {
                self.tiles.insert((tile.wide, tile.key), tile);
            }
            return true;
        }
        let reach = |wide: i32| {
            if wide == SIZES[0] {
                far.min(WIDE_FROM)
            } else {
                far
            }
        };
        let away = |(wide, key): Wide| {
            let long = f64::from(wide) * PIECE;
            let from = [f64::from(key.0) * long, f64::from(key.1) * long];
            let out = [0, 1].map(|i| (from[i] - at[i]).max(at[i] - from[i] - long).max(0.0));
            out[0].hypot(out[1])
        };
        (self.tiles).retain(|k, _| away(*k) < reach(k.0) + f64::from(k.0) * PIECE / 2.0);
        let mut next: Option<((u8, f64), Wide)> = None;
        for wide in SIZES {
            let long = f64::from(wide) * PIECE;
            let [i, j] = at.map(|v| (v / long).floor() as i32);
            let n = (reach(wide) / long).ceil() as i32;
            for key in (j - n..=j + n).flat_map(|j| (i - n..=i + n).map(move |i| (i, j))) {
                let off = away((wide, key));
                if off >= reach(wide) || self.tiles.contains_key(&(wide, key)) {
                    continue;
                }
                // What is near, so that nothing coarse lies there, then the coarse ones, which give the land an end, and
                // then the rest.
                let turn = match (wide == SIZES[0], off < 700.0) {
                    (true, true) => 0,
                    (false, _) => 1,
                    (true, false) => 2,
                };
                if next.is_none_or(|n| (turn, off) < n.0) {
                    next = Some(((turn, off), (wide, key)));
                }
            }
        }
        self.growing = next.map(|(_, (wide, key))| Growing::new(wide, key));
        self.growing.is_some()
    }

    /// One of them.
    pub fn tile(&self, which: Wide) -> Option<&Tile> {
        self.tiles.get(&which)
    }

    /// All of them.
    pub fn tiles(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.values()
    }
}

/// The parts of a tile, each with its number from the north west, row by row: the tiles of the next smaller size, or the
/// pieces themselves, which are one piece wide.
pub fn parts((wide, key): Wide) -> impl Iterator<Item = (u32, Wide)> {
    (0..PARTS * PARTS).map(move |n| {
        let part = (key.0 * PARTS + n % PARTS, key.1 * PARTS + n / PARTS);
        (n as u32, (wide / PARTS, part))
    })
}
