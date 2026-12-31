//! The rooms whose walls the Atlas has told, as triangles: plaster with a skirting, floors of boards, tiles and slabs,
//! ceilings with fish on them, and the holes that its windows and its doors stand in.

use crate::mesh::{Mesh, Own};
use crate::textures::{Draw, TEXELS};
use crate::{Layer, Scene};
use atlas::Colour;
use std::f32::consts::{FRAC_PI_2, PI};
use town::{Coat, Face, Fit, Hole, Leaf, Made, Part, Print, Thing};

/// How many metres of a surface its texture covers.
fn covers(made: Made) -> f32 {
    match made {
        Made::Plaster => 3.0,
        Made::Planks | Made::Tiles | Made::Stone => 1.6,
    }
}

/// How far a picture lies before the surface that it is on, so that neither shines through the other.
const BEFORE: f32 = 0.006;
/// How many pieces the round top of a hole has.
const ROUND: usize = 12;
/// The light on a wall that looks to the north, the east, the south and the west.
const LIGHTS: [f32; 4] = [0.95, 0.88, 1.0, 0.84];

impl Mesh {
    /// One piece of a room's shell.
    pub(crate) fn face(&mut self, t: &Thing, f: &Face) {
        match f.part {
            Part::Floor => self.level(t, f, 0.03, 0.92),
            Part::Ceiling => self.level(t, f, t.high, 0.86),
            Part::Wall => self.told_wall(t, f, 0.0),
            Part::Rim => self.told_wall(t, f, t.high - 0.01),
        }
    }

    /// Four corners in one coat, with what is painted on it a little before them.
    fn coat(&mut self, q: [[f32; 3]; 4], at: [[f32; 2]; 4], coat: Coat, out: [f32; 3], shade: f32) {
        let layer = match coat.made {
            Made::Plaster => Layer::Plaster,
            Made::Planks => Layer::Planks,
            Made::Tiles => Layer::SmallTiles,
            Made::Stone => Layer::Slabs,
        };
        let part = 1.0 / covers(coat.made);
        let corner = |k: usize| (q[k], at[k].map(|v| v * part));
        self.painted(Colour(coat.colour), |mesh| {
            mesh.quad([0, 1, 2, 3].map(corner), layer, shade);
        });
        let Some((print, colour)) = coat.print else {
            return;
        };
        let (layer, part) = match print {
            Print::Flowers => (Layer::FlowerPrint, part),
            Print::Fish => (Layer::FishPrint, 1.0 / 2.4),
        };
        let corner = |k: usize| {
            let spot = [0, 1, 2].map(|i| q[k][i] + out[i] * BEFORE);
            (spot, at[k].map(|v| v * part))
        };
        self.painted(Colour(colour), |mesh| {
            mesh.quad([0, 1, 2, 3].map(corner), layer, shade);
        });
    }

    /// A floor or a ceiling. The boards go to the right, and go on from one piece to the next.
    fn level(&mut self, t: &Thing, f: &Face, y: f32, shade: f32) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let corners = f.corners.unwrap_or([[-w, -d], [w, -d], [w, d], [-w, d]]);
        let q = corners.map(|[u, v]| own.spot(u, y, v));
        let up = if y > 1.0 { -1.0 } else { 1.0 };
        self.coat(q, q.map(|p| [p[0], p[2]]), f.coat, [0.0, up, 0.0], shade);
    }

    /// A wall, from the right end of its front to the left, and what is in it.
    fn told_wall(&mut self, t: &Thing, f: &Face, low: f32) {
        let own = Own::of(t);
        let front = -t.d / 2.0;
        let half = t.w / 2.0;
        let turned = (t.turn / FRAC_PI_2).rem_euclid(4.0);
        let quarter = turned.round() as usize % 4;
        // A wall between two of them gets some of the light of both.
        let (one, part) = (turned.floor() as usize, turned.fract());
        let shade = LIGHTS[one % 4] * (1.0 - part) + LIGHTS[(one + 1) % 4] * part;
        let slanted = (turned - turned.round()).abs() > 0.01;
        let way = {
            let (a, b) = (own.at(0.0, 0.0), own.at(0.0, -1.0));
            [b[0] - a[0], 0.0, b[1] - a[1]]
        };
        // How far along the wall a spot is, so that its plaster goes on from piece to piece.
        let along = |p: [f32; 3]| {
            if slanted {
                p[0] * way[2] - p[2] * way[0]
            } else if quarter.is_multiple_of(2) {
                p[0]
            } else {
                p[2]
            }
        };
        let piece = |mesh: &mut Mesh, c: [[f32; 2]; 4]| {
            let q = c.map(|[u, y]| own.spot(u, y, front));
            mesh.coat(q, q.map(|p| [along(p), -p[1]]), f.coat, way, shade);
        };
        if let Some(hole) = f.hole {
            if hole.up > 0.0 {
                let (a, b) = ([-half, 0.0], [half, 0.0]);
                piece(self, [a, b, [half, hole.up], [-half, hole.up]]);
            }
            let top = arch(&hole, half);
            for s in top.windows(2) {
                piece(self, [s[0], s[1], [s[1][0], t.high], [s[0][0], t.high]]);
            }
            self.reveal(&own, front, half, &hole, f.coat, shade);
        } else {
            // A little over the ceiling, so that no light comes through between them.
            let top = if low > 0.0 {
                low + 0.01 + town::BETWEEN
            } else {
                t.high + 0.01
            };
            piece(self, [[-half, low], [half, low], [half, top], [-half, top]]);
        }
        // The skirting goes on under a window and stops at a door.
        let open = f.hole.is_some_and(|h| h.up <= 0.0);
        if let Some((high, colour)) = f.skirting.filter(|_| !open) {
            const THICK: f32 = 0.03;
            self.painted(Colour(colour), |mesh| {
                let up = [0.0, high];
                let m = [0.0, front - THICK / 2.0];
                mesh.oblong(&own, m, [half, THICK / 2.0], up, Layer::Grain, 3.0);
            });
        }
    }

    /// The sides of a hole, and what one sees behind it or steps on in it.
    fn reveal(&mut self, own: &Own, front: f32, half: f32, h: &Hole, coat: Coat, shade: f32) {
        let back = front + h.deep;
        let plain = Coat {
            print: None,
            ..coat
        };
        let mut around = vec![[-half, h.up]];
        around.extend(arch(h, half));
        around.push([half, h.up]);
        if h.up > 0.0 {
            around.push([-half, h.up]);
        }
        for s in around.windows(2) {
            let ([a, low], [b, high]) = (s[0], s[1]);
            let long = (b - a).hypot(high - low);
            if long < 0.001 {
                continue;
            }
            // What looks down is darker, and a sill is in the light.
            let flat = (b - a).abs() / long;
            let light = if low.max(high) <= h.up + 0.001 {
                1.0
            } else {
                shade * (0.9 - 0.18 * flat)
            };
            let q = [
                own.spot(a, low, front),
                own.spot(b, high, front),
                own.spot(b, high, back),
                own.spot(a, low, back),
            ];
            let at = [[0.0, 0.0], [long, 0.0], [long, h.deep], [0.0, h.deep]];
            self.coat(q, at, plain, [0.0; 3], light);
        }
        if let Some(sill) = h.sill {
            let corners = [[-half, front], [half, front], [half, back], [-half, back]];
            let q = corners.map(|[u, v]| own.spot(u, 0.03, v));
            self.coat(q, q.map(|p| [p[0], p[2]]), sill, [0.0, 1.0, 0.0], 0.86);
        }
        if h.sky {
            // Where the texture has no gleam on the glass: the model has its own bars.
            let up = [h.up, h.up + h.high];
            let (a, b) = (own.at(-half, back), own.at(half, back));
            let q = [(a, up[0]), (b, up[0]), (b, up[1]), (a, up[1])];
            let q = q.map(|(p, y)| ([p[0], y, p[1]], [0.1, 0.8]));
            self.quad(q, Layer::Outlook, 1.0);
        }
    }

    /// A model of the Atlas that stands or hangs in a room.
    pub(crate) fn fitting(&mut self, t: &Thing, model: &atlas::Model, up: f32, fit: Fit) {
        let from = self.corners.len();
        match fit {
            Fit::Whole => self.model(t, model),
            Fit::Frame => self.model(t, &model.without("leaf")),
            Fit::Window => self.model(t, &model.without("glass")),
        }
        self.corners[from..].iter_mut().for_each(|v| v.at[1] += up);
    }

    /// The doors of the room around the eye, as far open as they are now.
    pub fn doors(&mut self, scene: &Scene) {
        let Some((room, open)) = &scene.doors else {
            return;
        };
        for (leaf, open) in scene.town.rooms[*room].inner.leaves.iter().zip(open) {
            self.leaf(scene, leaf, *open);
        }
    }

    /// One that has turned this far around its edge.
    pub(crate) fn leaf(&mut self, scene: &Scene, l: &Leaf, open: f32) {
        let shape = &scene.town.models[usize::from(l.model)].shape;
        let edge = hinge(&shape.model);
        let (s, c) = open.sin_cos();
        let mut turned = atlas::Model {
            corners: shape.model.part("leaf").copied().collect(),
            ..atlas::Model::default()
        };
        // Whichever side its edge is on, a door that opens goes to the front first.
        let side = -edge.signum();
        for v in &mut turned.corners {
            let round = |[x, y, z]: [f32; 3]| [x * c + side * z * -s, y, side * x * s + z * c];
            let [x, y, z] = v.at;
            let [x, y, z] = round([x - edge, y, z]);
            v.at = [x + edge, y, z];
            v.way = round(v.way);
        }
        self.model(&l.door, &turned);
    }
}

/// The round top of a hole, from its left side to its right one.
fn arch(h: &Hole, half: f32) -> Vec<[f32; 2]> {
    let foot = h.up + h.high - h.arch;
    if h.arch <= 0.0 {
        return vec![[-half, foot], [half, foot]];
    }
    let spot = |k: usize| {
        let (s, c) = (k as f32 / ROUND as f32 * PI).sin_cos();
        [-c * half, foot + s * h.arch]
    };
    (0..=ROUND).map(spot).collect()
}

/// The edge that a door turns around: the one that its handle is far from.
fn hinge(door: &atlas::Model) -> f32 {
    let handle: Vec<f32> = door.part("leaf-ring").map(|c| c.at[0]).collect();
    let sum: f32 = handle.iter().sum();
    let most = door.part("leaf").map(|c| c.at[0].abs()).fold(0.0, f32::max);
    if sum > 0.0 { -most } else { most }
}

/// How far every door of a room is open, a moment later. One opens for whoever comes near, and shuts behind them.
pub(crate) fn swing(leaves: &[Leaf], open: &mut Vec<f32>, eye: [f32; 2], seconds: f32) {
    /// Whoever is nearer than this opens it, in metres.
    const NEAR: f32 = 1.9;
    /// How long it takes, in seconds, and how far it opens.
    const TAKES: f32 = 0.45;
    const MOST: f32 = 1.5;
    open.resize(leaves.len(), 0.0);
    for (l, open) in leaves.iter().zip(open) {
        let d = [eye[0] - l.door.x, eye[1] - l.door.z];
        let near = d[0].hypot(d[1]) < NEAR;
        let (s, c) = l.door.turn.sin_cos();
        // In front of the door this is more than 0. A door that swings both ways opens away from whoever comes.
        let front = d[0] * s - d[1] * c;
        let way = match (l.both, open.abs() > 0.02) {
            (true, true) => open.signum(),
            (true, false) if front > 0.0 => -1.0,
            _ => 1.0,
        };
        let to = if near { MOST * way } else { 0.0 };
        let step = MOST / TAKES * seconds;
        *open += (to - *open).clamp(-step, step);
    }
}

/// Nearly white, for what brings its own colour, and pictures that one paints over it.
pub(crate) fn textures(on: &mut Draw<'_>) {
    const LONG: i32 = TEXELS as i32;
    on(Layer::Plaster, &|p| {
        p.each(|x, y| {
            Some(match crate::chance(x, y) % 23 {
                0 => 0xf8f8f9,
                1 => 0xfbfbfc,
                _ => 0xffffff,
            })
        });
    });
    // Boards of 20 centimetres, each as long as the texture, with their ends in turn.
    on(Layer::Planks, &|p| {
        p.each(|x, y| {
            let board = y / 4;
            let end = (board * 13 + 5) % LONG;
            Some(if x == end {
                0xa8a8a8
            } else if y % 4 == 3 {
                0xbcbcbc
            } else {
                let tone = crate::chance(board, i32::from(x > end)) % 4;
                let grain = crate::chance(x / 5, y).is_multiple_of(7);
                match (tone, grain) {
                    (0, false) => 0xeeeeee,
                    (1, false) => 0xffffff,
                    (2, false) => 0xe4e4e4,
                    (_, false) => 0xf6f6f6,
                    (_, true) => 0xd8d8d8,
                }
            })
        });
    });
    on(Layer::SmallTiles, &|p| {
        p.each(|x, y| {
            Some(if x % 8 == 7 || y % 8 == 7 {
                0xb0b0b0
            } else if (x / 8 * 3 + y / 8 * 5) % 4 == 0 {
                0xeeeeee
            } else {
                0xffffff
            })
        });
    });
    on(Layer::Slabs, &|p| {
        p.each(|x, y| {
            let row = y / 8;
            let along = x + row % 2 * 8;
            Some(if y % 8 == 7 || along % 16 == 15 {
                0xcccccc
            } else {
                match crate::chance(along / 16 % 2, row) % 3 {
                    0 => 0xf2f2f2,
                    1 => 0xfafafa,
                    _ => 0xffffff,
                }
            })
        });
    });
    // A flower on every tile.
    on(Layer::FlowerPrint, &|p| {
        for (i, j) in (0..16).map(|k| (k % 4 * 8, k / 4 * 8)) {
            for (x, y) in [
                (3, 1),
                (1, 3),
                (5, 3),
                (3, 5),
                (2, 2),
                (4, 4),
                (2, 4),
                (4, 2),
            ] {
                p.block(i + x, j + y, i + x, j + y, 0xffffff);
            }
        }
    });
    on(Layer::FishPrint, &|p| {
        const FISH: [&str; 7] = [
            "....#####....",
            "#..#######...",
            "##########.#.",
            ".############",
            "############.",
            "#..#######...",
            "....#####....",
        ];
        for (x0, y0, left) in [(1, 4, true), (17, 20, false)] {
            for (y, row) in FISH.iter().enumerate() {
                for (x, c) in row.chars().enumerate().filter(|(_, c)| *c == '#') {
                    let _ = c;
                    let x = if left { x as i32 } else { 12 - x as i32 };
                    p.block(x0 + x, y0 + y as i32, x0 + x, y0 + y as i32, 0xffffff);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door(both: bool) -> Leaf {
        Leaf {
            door: Thing {
                stand: town::Stand::Face(0),
                x: 0.0,
                z: 0.0,
                w: 1.1,
                d: 0.1,
                turn: 0.0,
                high: 2.2,
                source: 0,
                lot: None,
            },
            model: 0,
            both,
        }
    }

    #[test]
    fn a_door_opens_for_whoever_comes_and_shuts_behind_them() {
        let (leaves, mut open) = ([door(false)], vec![]);
        swing(&leaves, &mut open, [0.0, 5.0], 1.0);
        assert_eq!(open, [0.0], "nobody is there");
        swing(&leaves, &mut open, [0.0, 1.2], 0.1);
        assert!(open[0] > 0.1 && open[0] < 1.0, "it takes a moment");
        swing(&leaves, &mut open, [0.0, -1.2], 1.0);
        assert_eq!(open, [1.5]);
        swing(&leaves, &mut open, [0.0, -4.0], 1.0);
        assert_eq!(open, [0.0]);
    }

    #[test]
    fn a_swinging_door_opens_away_from_whoever_comes() {
        // It looks to the north, so its front is there.
        for (from, way) in [(-1.0, -1.5), (1.0, 1.5)] {
            let mut open = vec![];
            swing(&[door(true)], &mut open, [0.0, from], 1.0);
            assert_eq!(open, [way], "from {from}");
            swing(&[door(true)], &mut open, [0.0, -from], 1.0);
            assert_eq!(open, [way], "it stays open while one walks through");
        }
    }
}
