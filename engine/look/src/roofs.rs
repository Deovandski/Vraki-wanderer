//! How high everything in a town is, for whoever flies over it.
//!
//! It goes by the triangles that are painted, so nothing that one sees can be flown through: no roof, no tree and no
//! model of the Atlas. Only the squares near the flyer are measured, when one first comes there.

use crate::{SQUARE, Scene, Square};
use std::collections::{HashMap, HashSet};

/// How wide a cell of the measure is, in metres. A square has a whole number of them.
const CELL: f32 = 2.0;
/// How many squares around the flyer are measured: the crown of the largest tree reaches no farther.
const AROUND: i32 = 2;

/// The heights of a town's things, as far as they were needed.
#[derive(Debug, Clone, Default)]
pub struct Roofs {
    cells: HashMap<(i32, i32), f32>,
    done: HashSet<Square>,
}

fn cell(v: f32) -> i32 {
    (v / CELL).floor() as i32
}

impl Roofs {
    /// Measures what is around a spot, where it isn't yet.
    pub fn measure(&mut self, scene: &Scene, [x, z]: [f32; 2]) {
        let (cx, cz) = ((x / SQUARE).floor() as i32, (z / SQUARE).floor() as i32);
        for j in cz - AROUND..=cz + AROUND {
            for i in cx - AROUND..=cx + AROUND {
                if self.done.insert((i, j)) {
                    self.add(&scene.mesh((i, j)).corners);
                    let row = scene.row((i, j)).unwrap_or_default();
                    self.add(&row.corners);
                }
            }
        }
        for (n, mesh) in scene.models() {
            // Its number stands for a square that no town has.
            if self.done.insert((i32::MIN, n)) {
                self.add(&mesh.corners);
            }
        }
    }

    fn add(&mut self, corners: &[crate::Vertex]) {
        // One flies through light.
        let halo = [crate::Layer::Halo, crate::Layer::HaloQuarter].map(|l| l.index() as u8);
        let solid = |t: &&[crate::Vertex; 3]| !halo.contains(&t[0].layer);
        for t in corners.as_chunks::<3>().0.iter().filter(solid) {
            let p = t.map(|v| v.at);
            let side = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
            let long = side(p[0], p[1]).max(side(p[1], p[2])).max(side(p[2], p[0]));
            // Close enough that no cell is left out.
            let n = (long / (CELL * 0.7)).ceil().max(1.0) as usize;
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    let at = |k: usize| p[0][k] + (p[1][k] - p[0][k]) * u + (p[2][k] - p[0][k]) * v;
                    let high = self.cells.entry((cell(at(0)), cell(at(2)))).or_insert(0.0);
                    *high = high.max(at(1));
                }
            }
        }
    }

    /// How high the highest thing within `r` metres of a spot is. 0 for the bare ground.
    pub fn top(&self, [x, z]: [f32; 2], r: f32) -> f32 {
        (cell(z - r)..=cell(z + r))
            .flat_map(|j| (cell(x - r)..=cell(x + r)).map(move |i| (i, j)))
            .filter_map(|c| self.cells.get(&c))
            .fold(0.0, |a, b| a.max(*b))
    }
}
