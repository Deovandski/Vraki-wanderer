//! The hills inside a town, and the high ground over Waterfall's cliff. Everything in a [`crate::Scene`] is made as if its ground were level, and lifted afterwards,
//! corner by corner, by how high the ground is there ([`town::Town::rise`]).

use crate::Mesh;
use crate::vista::{Corner, light};
use town::{HILL_STEP, Town};

impl Mesh {
    /// Puts everything as high as the ground under it is.
    pub fn on_hills(&mut self, town: &Town) {
        if town.is_level() {
            return;
        }
        for v in &mut self.corners {
            v.at[1] += town.rise([v.at[0], v.at[2]]);
        }
    }
}

/// The ground of a town's hills, three corners to a triangle, in the metres of the town. It lies over its level ground and
/// has the same pattern.
pub(crate) fn ground(town: &Town) -> Vec<Corner> {
    let mut corners = vec![];
    for hill in &town.hills {
        for j in 0..hill.squares {
            for i in 0..hill.squares {
                let all = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
                let [a, b, c, d] = all.map(|(i, j)| hill.corner(i, j));
                if [a, b, c, d].iter().all(|p| p[1] <= 0.0) {
                    continue;
                }
                let east = (b[1] - a[1] + d[1] - c[1]) / 2.0;
                let south = (c[1] - a[1] + d[1] - b[1]) / 2.0;
                let shade = light([east, south], HILL_STEP);
                corners.extend([a, b, c, b, d, c].map(|[x, y, z]| [x, y, z, shade]));
            }
        }
    }
    for (spots, high) in town.cliff.iter().flat_map(|c| c.tops()) {
        let [a, b, c, d] = spots.map(|[x, z]| [x, high, z, light([0.0; 2], 1.0)]);
        corners.extend([a, b, d, b, c, d]);
    }
    corners
}
