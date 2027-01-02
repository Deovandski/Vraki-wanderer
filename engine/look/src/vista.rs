//! The land around a town, as triangles.
//!
//! Its ground isn't painted with textures like everything that stands on it, but with the pattern that a town's own
//! ground has (`Soft::ground` and `web/src/shaders/pattern.glsl`), so nobody sees where a town ends.

use crate::{Camera, Mesh, Scene};
use land::{Around, CORNERS, Distance, GRID, Land, PIECE, PIECES_TO, Piece, Seat, Tile, Wide};

/// A corner of the ground of a piece: east, up and south of the piece's north west corner, and the light on it.
pub type Corner = [f32; 4];

/// The address of a piece on the map.
pub type Key = (i32, i32);

/// A piece in sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch {
    /// Which one.
    pub key: Key,
    /// How many of its squares are painted as one, on each side: more of them, the farther away it is.
    pub step: u8,
    /// Where its north west corner is, in the metres of the town that one is at.
    pub at: [f32; 3],
}

/// The land around a town, as somebody near it sees it.
#[derive(Clone, Copy)]
pub struct Vista<'a> {
    /// The pieces that are there.
    pub around: &'a Around,
    /// The town that one is at. All metres of a picture are counted from it.
    pub seat: &'a Seat,
    /// The land farther away than any piece. Nothing for somebody who doesn't see that far.
    pub distance: Option<&'a Distance>,
    /// How much farther than usual a piece keeps all of its triangles, at least 1.
    pub finer: f32,
}

/// A wide tile in sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Afar {
    /// Which one.
    pub which: Wide,
    /// Where its north west corner is, in the metres of the town that one is at.
    pub at: [f32; 3],
}

/// What one sees of the world besides the town that one is at.
#[derive(Clone, Copy, Default)]
pub struct Beyond<'a> {
    /// The land. Nothing for a town inside a mountain.
    pub land: Option<Vista<'a>>,
    /// Another town, and where the middle of its metres is in the metres of this one: east, up and south.
    pub other: Option<(&'a Scene, [f32; 3])>,
}

impl Camera {
    /// The same eye, in the metres of something that begins at this spot.
    pub fn from(&self, at: [f32; 3]) -> Camera {
        Camera {
            eye: [0, 1, 2].map(|i| self.eye[i] - at[i]),
            ..*self
        }
    }
}

impl<'a> Beyond<'a> {
    /// What is around a town: the land, and another town that is there already.
    pub fn new(
        land: &'a Land,
        around: &'a Around,
        seat: &'a Seat,
        other: Option<&'a Scene>,
    ) -> Beyond<'a> {
        let other = other.and_then(|scene| {
            let there = land.seat(&scene.town.id)?;
            let off = seat.own(there.at);
            let up = there.level - seat.level;
            Some((scene, [off[0] as f32, up as f32, off[1] as f32]))
        });
        Beyond {
            land: Some(Vista {
                around,
                seat,
                distance: None,
                finer: 1.0,
            }),
            other,
        }
    }
}

impl Vista<'_> {
    /// The pieces that the eye could see, near ones first.
    pub fn in_sight(&self, camera: &Camera) -> Vec<Patch> {
        const HALF: f32 = PIECE as f32 / 2.0;
        let eye = [camera.eye[0], camera.eye[2]];
        let mut seen: Vec<(f32, Patch)> = (self.around.pieces())
            .filter_map(|p| {
                let own = self.seat.own(p.corner());
                let at = [own[0] as f32, -self.seat.level as f32, own[1] as f32];
                let middle = [at[0] + HALF, at[2] + HALF];
                let away = (middle[0] - eye[0]).hypot(middle[1] - eye[1]);
                let sees = away < Self::pieces_to(camera) + HALF * 1.5
                    && camera.sees(middle[0], middle[1], HALF * 1.5);
                let step = match away / self.finer {
                    _ if flat(p) => GRID as u8,
                    v if v < 380.0 => 1,
                    _ if p.stepped => 2,
                    v if v < 800.0 => 2,
                    v if v < 1600.0 => 4,
                    _ => 8,
                };
                let key = p.key;
                sees.then_some((away, Patch { key, step, at }))
            })
            .collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|s| s.1).collect()
    }

    /// How far away one sees pieces, and tiles beyond.
    fn pieces_to(camera: &Camera) -> f32 {
        camera.far.min(PIECES_TO as f32)
    }

    /// Is a piece among those that one sees here if one looks its way? Where it is, a tile leaves it its place.
    pub fn has_its_place(&self, key: Key, camera: &Camera) -> bool {
        const HALF: f32 = PIECE as f32 / 2.0;
        let own = self
            .seat
            .own([key.0, key.1].map(|n| (f64::from(n) + 0.5) * PIECE));
        let off = (own[0] as f32 - camera.eye[0]).hypot(own[1] as f32 - camera.eye[2]);
        off < Self::pieces_to(camera) + HALF * 1.5
    }

    /// The tiles that the eye could see, near ones first.
    pub fn afar(&self, camera: &Camera) -> Vec<Afar> {
        let mut seen: Vec<(f32, Afar)> = (self.distance.iter())
            .flat_map(|d| d.tiles())
            .filter_map(|t| {
                let half = t.wide as f32 * PIECE as f32 / 2.0;
                let own = self.seat.own(t.corner());
                let at = [own[0] as f32, -self.seat.level as f32, own[1] as f32];
                let middle = [at[0] + half, at[2] + half];
                let away = (middle[0] - camera.eye[0]).hypot(middle[1] - camera.eye[2]);
                let which = (t.wide, t.key);
                (camera.sees(middle[0], middle[1], half * 1.5))
                    .then_some((away, Afar { which, at }))
            })
            .collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|s| s.1).collect()
    }
}

/// Does all of it lie at one height, like the sea?
fn flat(p: &Piece) -> bool {
    p.heights.iter().all(|h| *h == p.heights[0])
}

/// The ground of a piece, three corners to a triangle, with a border that hangs down, so that no gap shows beside a
/// piece with other steps.
pub fn relief(piece: &Piece, step: u8) -> Vec<Corner> {
    let step = usize::from(step).clamp(1, GRID);
    let deep = 3.0 * step as f32;
    let border = (step < GRID).then_some(deep);
    triangles(&piece.heights, GRID, step, PIECE as f32, border)
}

/// The ground of a tile, in the same way.
pub fn afar(tile: &Tile) -> Vec<Corner> {
    let wide = tile.wide as f32 * PIECE as f32;
    triangles(&tile.heights, CORNERS, 1, wide, Some(wide / 60.0))
}

/// The triangles of a square with so many parts on each side, `step` of them in one, and how deep its border hangs down.
fn triangles(
    heights: &[f32],
    grid: usize,
    step: usize,
    wide: f32,
    border: Option<f32>,
) -> Vec<Corner> {
    let n = grid / step;
    let long = wide / n as f32;
    let at = |i: usize, j: usize| {
        let high = heights[j * step * (grid + 1) + i * step];
        [i as f32 * long, high, j as f32 * long]
    };
    let mut corners = Vec::with_capacity(n * n * 6 + n * 24);
    let mut triangle = |p: [[f32; 3]; 3], light: f32| {
        corners.extend(p.map(|[x, y, z]| [x, y, z, light]));
    };
    for j in 0..n {
        for i in 0..n {
            let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
            // Both halves have one light: two would make a chessboard of every slope.
            let east = (b[1] - a[1] + d[1] - c[1]) / 2.0;
            let south = (c[1] - a[1] + d[1] - b[1]) / 2.0;
            let light = light([east, south], long);
            triangle([a, b, c], light);
            triangle([b, d, c], light);
        }
    }
    if let Some(deep) = border {
        for k in 0..n {
            for (a, b) in [
                (at(k, 0), at(k + 1, 0)),
                (at(k, n), at(k + 1, n)),
                (at(0, k), at(0, k + 1)),
                (at(n, k), at(n, k + 1)),
            ] {
                let [low, under] = [a, b].map(|[x, y, z]| [x, y - deep, z]);
                triangle([a, b, low], 0.85);
                triangle([b, under, low], 0.85);
            }
        }
    }
    corners
}

/// The light on a slope: `rise` is how much it goes up to the east and to the south, over `long` metres. Level ground is
/// as bright as a town's.
pub(crate) fn light(rise: [f32; 2], long: f32) -> f32 {
    let [x, z] = rise.map(|v| v / long);
    // From the north west, as the shading of a map has it.
    let bright = 1.0 + (x * 0.6 + z * 0.8) * 0.9;
    // In steps, as everything in a picture of so few pixels.
    ((bright.clamp(0.6, 1.25) * 24.0).round()) / 24.0
}

/// The trees of a piece and what people have built there, counted from its north west corner.
pub fn growth(piece: &Piece) -> Mesh {
    let mut mesh = Mesh::default();
    for (thing, high) in &piece.things {
        let from = mesh.corners.len();
        mesh.stand(thing);
        for v in &mut mesh.corners[from..] {
            v.at[1] += high;
        }
    }
    mesh.built(piece);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use town::Kind;

    fn slope() -> Piece {
        let heights = (0..(GRID + 1) * (GRID + 1)).map(|n| (n % (GRID + 1)) as f32);
        Piece {
            key: (0, 0),
            heights: heights.collect(),
            kinds: vec![Kind::Grass; land::KINDS * land::KINDS],
            things: vec![],
            built: vec![],
            rails: vec![],
            stepped: false,
        }
    }

    #[test]
    fn a_coarse_piece_is_as_high_as_a_fine_one() {
        for step in [1, 2, 4, 32] {
            for [x, y, z, _] in relief(&slope(), step) {
                let high = slope().height(x.into(), z.into()) as f32;
                assert!((y - high).abs() < 1e-3 || (y + 3.0 * f32::from(step) - high).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn level_ground_is_as_bright_as_a_town() {
        assert_eq!(light([0.0, 0.0], 8.0), 1.0);
        assert!(light([4.0, 0.0], 8.0) > 1.0);
        assert!(light([-4.0, 0.0], 8.0) < 1.0);
    }
}
