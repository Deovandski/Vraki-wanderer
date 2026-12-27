//! A town cut into squares, so that only what is near the eye is ever drawn.

use crate::{Camera, Mesh};
use std::collections::BTreeMap;
use town::Town;

/// How wide a square is, in metres.
pub const SQUARE: f32 = 64.0;

/// The address of a square: how many squares east and south of the town's middle.
pub type Square = (i32, i32);

/// A town, ready to be painted.
#[derive(Debug, Clone)]
pub struct Scene {
    /// The town itself.
    pub town: Town,
    squares: BTreeMap<Square, Vec<u32>>,
}

impl Scene {
    /// Sorts a town's things into squares.
    pub fn new(town: Town) -> Scene {
        let mut squares: BTreeMap<Square, Vec<u32>> = BTreeMap::new();
        for (n, t) in town.things.iter().enumerate() {
            let at = ((t.x / SQUARE).floor() as i32, (t.z / SQUARE).floor() as i32);
            squares.entry(at).or_default().push(n as u32);
        }
        Scene { town, squares }
    }

    /// The squares with something in them that the eye could see, near ones first.
    pub fn in_sight(&self, camera: &Camera) -> Vec<Square> {
        // A little more than half a square's diagonal: a house stands over its square's border.
        const REACH: f32 = SQUARE * 0.71 + 30.0;
        let reach = ((camera.far + REACH) / SQUARE).ceil() as i32;
        let (cx, cz) = (
            (camera.eye[0] / SQUARE).floor() as i32,
            (camera.eye[2] / SQUARE).floor() as i32,
        );
        let mut seen: Vec<(i32, Square)> = (cz - reach..=cz + reach)
            .flat_map(|j| (cx - reach..=cx + reach).map(move |i| (i, j)))
            .filter(|s| self.squares.contains_key(s))
            .filter(|(i, j)| {
                let middle = |n: i32| (n as f32 + 0.5) * SQUARE;
                let here = [camera.eye[0], camera.eye[2]];
                // No square has things from two parts of a town in it, so its first one speaks for all.
                let first = self.squares[&(*i, *j)][0];
                let t = &self.town.things[first as usize];
                self.town.plan.in_reach(here, [t.x, t.z])
                    && camera.sees(middle(*i), middle(*j), REACH)
            })
            .map(|s| ((s.0 - cx).pow(2) + (s.1 - cz).pow(2), s))
            .collect();
        seen.sort_unstable();
        seen.into_iter().map(|s| s.1).collect()
    }

    /// The triangles of one square.
    pub fn mesh(&self, square: Square) -> Mesh {
        let mut mesh = Mesh::default();
        for n in self.squares.get(&square).into_iter().flatten() {
            mesh.stand(&self.town.things[*n as usize]);
        }
        mesh
    }

    /// How many squares have something in them.
    pub fn squares(&self) -> usize {
        self.squares.len()
    }
}
