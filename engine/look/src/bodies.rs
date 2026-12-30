//! Somebody who walks, from a model of the Atlas.
//!
//! The Atlas says what a race or a guard looks like. This file only makes the model go: its legs and arms swing, and it is
//! as high as its owner. The parts of a limb have ids that begin alike: `leg-west`, `leg-west-boot` and so on, with
//! `leg-east`, `arm-west` and `arm-east`. West is the right hand of whoever looks out of the model. A model without such
//! parts slides along, and nothing else happens.

use crate::blocks::blocks;
use crate::mesh::paint_of;
use crate::{Layer, Mesh, Vertex};
use atlas::{Corner, Model};
use std::f32::consts::TAU;

/// The parts that swing: how their ids begin, how far, and in which half of a step.
const LIMBS: [(&str, f32, f32); 4] = [
    ("leg-west", 0.5, 0.0),
    ("leg-east", 0.5, 0.5),
    ("arm-west", 0.4, 0.5),
    ("arm-east", 0.4, 0.0),
];

/// Some corners that move together.
#[derive(Debug, Clone)]
struct Piece {
    corners: Vec<Corner>,
    /// How high it hangs, and where from front to back.
    from: [f32; 2],
    /// How far it swings, in radians, and when.
    swing: f32,
    when: f32,
}

/// A model that can walk.
#[derive(Debug, Clone)]
pub struct Body {
    whole: Vec<Piece>,
    /// The same in blocks, for whoever sees it from farther away.
    simple: Vec<Piece>,
    high: f32,
}

/// Where somebody is, and how they go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    /// East, up and south.
    pub at: [f32; 3],
    /// Which way they look, one metre long.
    pub way: [f32; 2],
    /// How tall they are, in metres.
    pub high: f32,
    /// How many times both feet have made a step.
    pub steps: f32,
    /// Do they go, or stand?
    pub goes: bool,
}

impl Body {
    /// How many blocks one piece has at most from farther away.
    const BLOCKS: usize = 3;

    /// Takes a model apart.
    pub fn of(model: &Model) -> Body {
        let limb = |id: &str| LIMBS.iter().position(|(begin, ..)| id.starts_with(begin));
        let ends = model.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([model.corners.len()]);
        let mut all: [Vec<Corner>; LIMBS.len() + 1] = Default::default();
        for ((id, from), to) in model.parts.iter().zip(ends) {
            all[limb(id).unwrap_or(LIMBS.len())].extend(&model.corners[*from..to]);
        }
        let whole: Vec<Piece> = all
            .into_iter()
            .enumerate()
            .filter(|(_, corners)| !corners.is_empty())
            .map(|(n, corners)| {
                let (_, swing, when) = LIMBS.get(n).copied().unwrap_or(("", 0.0, 0.0));
                let top = corners.iter().max_by(|a, b| a.at[1].total_cmp(&b.at[1]));
                let from = top.map_or([0.0; 2], |c| [c.at[1], c.at[2]]);
                Piece {
                    corners,
                    from,
                    swing,
                    when,
                }
            })
            .collect();
        let simple = whole.iter().map(|p| {
            let model = Model {
                corners: p.corners.clone(),
                ..Model::default()
            };
            Piece {
                corners: blocks(&model, Self::BLOCKS).corners,
                ..p.clone()
            }
        });
        Body {
            high: model.bounds()[1][1].max(0.01),
            simple: simple.collect(),
            whole,
        }
    }
}

impl Mesh {
    /// Adds somebody. Whoever is near enough to see more than blocks gets the whole model.
    pub fn body(&mut self, body: &Body, g: &Gait, near: bool) {
        let size = g.high / body.high;
        let pieces = if near { &body.whole } else { &body.simple };
        for p in pieces {
            let swing = if g.goes {
                p.swing * ((g.steps + p.when) * TAU).sin()
            } else {
                0.0
            };
            let (s, c) = swing.sin_cos();
            for t in p.corners.as_chunks::<3>().0 {
                for v in t {
                    // It swings around where it hangs, from the front to the back.
                    let [up, ahead] = [v.at[1] - p.from[0], v.at[2] - p.from[1]];
                    let x = v.at[0] * size;
                    let y = (p.from[0] + up * c + ahead * s) * size;
                    let z = (p.from[1] + ahead * c - up * s) * size;
                    let [a, b] = g.way;
                    // glTF has the front of a model at +z and its left side at +x.
                    let shade = 0.78 + 0.16 * v.way[1] + 0.06 * (v.way[2] * b - v.way[0] * a);
                    self.corners.push(Vertex {
                        at: [
                            g.at[0] + a * z + b * x,
                            g.at[1] + y,
                            g.at[2] + b * z - a * x,
                        ],
                        uv: [v.at[0] + v.at[2], v.at[1]].map(|k| k / 1.5),
                        side: 0.0,
                        layer: if v.glows { Layer::Glow } else { Layer::Grain }.index() as u8,
                        shade: if v.glows { 1.0 } else { shade.clamp(0.5, 1.0) },
                        paint: paint_of(v.colour),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box from here to there, as three of its walls.
    fn part(model: &mut Model, id: &str, low: [f32; 3], high: [f32; 3]) {
        model.parts.push((id.into(), model.corners.len()));
        let [x0, y0, z0] = low;
        let [x1, y1, z1] = high;
        for q in [
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
        ] {
            model.corners.extend([0, 1, 2, 0, 2, 3].map(|k| Corner {
                at: q[k],
                way: [0.0, 1.0, 0.0],
                colour: [200, 100, 50],
                glows: false,
            }));
        }
    }

    fn figure() -> Body {
        let mut m = Model::default();
        part(&mut m, "torso", [-0.2, 0.8, -0.1], [0.2, 1.4, 0.1]);
        part(&mut m, "head", [-0.1, 1.4, -0.1], [0.1, 1.7, 0.2]);
        part(&mut m, "leg-west", [-0.2, 0.2, -0.1], [0.0, 0.8, 0.1]);
        part(&mut m, "leg-west-boot", [-0.2, 0.0, -0.1], [0.0, 0.2, 0.2]);
        part(&mut m, "leg-east", [0.0, 0.0, -0.1], [0.2, 0.8, 0.1]);
        part(&mut m, "arm-west", [-0.3, 0.7, -0.1], [-0.2, 1.4, 0.1]);
        Body::of(&m)
    }

    const EAST: Gait = Gait {
        at: [10.0, 0.0, 20.0],
        way: [1.0, 0.0],
        high: 3.4,
        steps: 0.25,
        goes: true,
    };

    fn ends(mesh: &Mesh, k: usize) -> [f32; 2] {
        let all = mesh.corners.iter().map(|c| c.at[k]);
        [
            all.clone().fold(f32::MAX, f32::min),
            all.fold(f32::MIN, f32::max),
        ]
    }

    #[test]
    fn a_body_is_as_high_as_its_owner_and_looks_where_they_go() {
        for near in [true, false] {
            let mut mesh = Mesh::default();
            mesh.body(
                &figure(),
                &Gait {
                    goes: false,
                    ..EAST
                },
                near,
            );
            let [low, high] = ends(&mesh, 1);
            assert!(
                low.abs() < 1e-3 && (high - 3.4).abs() < 1e-3,
                "{low} {high}"
            );
            // The nose and the boots point east, and the right arm is in the south.
            let ([west, east], [north, south]) = (ends(&mesh, 0), ends(&mesh, 2));
            assert!(east - 10.0 > 10.0 - west, "{west} {east}");
            assert!(south - 20.0 > 20.0 - north, "{north} {south}");
        }
    }

    #[test]
    fn legs_swing_against_each_other_and_a_boot_with_its_leg() {
        let wide = |g: Gait| {
            let mut mesh = Mesh::default();
            mesh.body(&figure(), &g, true);
            let [a, b] = ends(&mesh, 0);
            (b - a, mesh.corners.len())
        };
        let still = wide(Gait {
            goes: false,
            ..EAST
        });
        let goes = wide(EAST);
        assert!(goes.0 > still.0 + 0.5, "{goes:?} {still:?}");
        assert_eq!(goes.1, still.1);
        assert_eq!(figure().whole.len(), 4, "the boot is a part of its leg");
    }

    #[test]
    fn from_farther_away_it_is_a_few_blocks() {
        let mut mesh = Mesh::default();
        mesh.body(&figure(), &EAST, false);
        assert!(
            mesh.triangles() <= 4 * 12 * Body::BLOCKS,
            "{}",
            mesh.triangles()
        );
    }
}
