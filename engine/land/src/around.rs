//! The pieces around somebody, raised as they come near and forgotten behind them.

use crate::piece::{PIECE, Started, corner};
use crate::{Land, Piece, Spot};
use atlas::Scenery;
use std::collections::BTreeMap;

/// The pieces that are there.
#[derive(Debug, Clone, Default)]
pub struct Around {
    pieces: BTreeMap<(i32, i32), Piece>,
    /// The one that is on its way.
    started: Option<Started>,
}

/// Which piece a spot is in.
fn key(at: Spot) -> (i32, i32) {
    let [i, j] = at.map(|v| (v / PIECE).floor() as i32);
    (i, j)
}

impl Around {
    /// Raises up to so many of the pieces that are missing within `far` metres, the nearest first, and forgets those far
    /// behind. Says how many are still missing.
    pub fn keep(
        &mut self,
        land: &Land,
        scenery: &Scenery,
        at: Spot,
        far: f64,
        most: usize,
    ) -> usize {
        let missing = self.missing(at, far);
        for k in missing.iter().take(most) {
            self.pieces.insert(*k, land.piece(scenery, *k));
        }
        missing.len().saturating_sub(most)
    }

    /// Goes on raising the nearest of those that are missing, by one strip, and forgets those far behind. Says whether it
    /// did anything.
    pub fn go_on(&mut self, land: &Land, scenery: &Scenery, at: Spot, far: f64) -> bool {
        let Some(started) = &mut self.started else {
            let next = self.missing(at, far).first().copied();
            self.started = next.map(|k| land.start(scenery, k));
            return self.started.is_some();
        };
        if let Some(piece) = land.go_on(scenery, started) {
            self.pieces.insert(piece.key, piece);
            self.started = None;
        }
        true
    }

    /// Forgets those far behind, and says which ones are missing, the nearest first.
    fn missing(&mut self, at: Spot, far: f64) -> Vec<(i32, i32)> {
        let away = |k: (i32, i32)| {
            let from = corner(k);
            let out = [0, 1].map(|i| (from[i] - at[i]).max(at[i] - from[i] - PIECE).max(0.0));
            out[0].hypot(out[1])
        };
        // Whoever turns around at the border of a piece doesn't raise it again and again.
        self.pieces.retain(|k, _| away(*k) < far + PIECE);
        let (i, j) = key(at);
        let n = (far / PIECE).ceil() as i32;
        let mut missing: Vec<(f64, (i32, i32))> = (j - n..=j + n)
            .flat_map(|j| (i - n..=i + n).map(move |i| (i, j)))
            .filter(|k| !self.pieces.contains_key(k))
            .map(|k| (away(k), k))
            .filter(|m| m.0 < far)
            .collect();
        missing.sort_by(|a, b| a.0.total_cmp(&b.0));
        missing.into_iter().map(|m| m.1).collect()
    }

    /// The piece that a spot is in, if it is there.
    pub fn at(&self, at: Spot) -> Option<&Piece> {
        self.pieces.get(&key(at))
    }

    /// One of them.
    pub fn piece(&self, key: (i32, i32)) -> Option<&Piece> {
        self.pieces.get(&key)
    }

    /// All of them, by their number.
    pub fn pieces(&self) -> impl Iterator<Item = &Piece> {
        self.pieces.values()
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    /// Is there none?
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }
}
