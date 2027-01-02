//! What one bumps into.

use crate::geometry::V2;
use crate::thing::{Bay, Furniture, Sprite, Stand, Thing};
use crate::{Crop, Sight};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// How much wider the Tastyleaf Tree is at its foot than higher up its trunk.
pub const TREE_FOOT: f32 = 1.15;

/// The shape of a thing at the height of a walker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Solid {
    /// A box on the ground, turned.
    Box {
        /// Its middle.
        at: V2,
        /// Half its width and half its depth.
        half: V2,
        /// The sine and cosine of its turn.
        turn: V2,
    },
    /// A round trunk or tower.
    Round {
        /// Its middle.
        at: V2,
        /// How thick it is.
        r: f32,
    },
}

impl Solid {
    /// The solid part of a thing, or nothing when one walks through it.
    pub fn of(t: &Thing) -> Option<Solid> {
        let at = [t.x, t.z];
        let round = |r| Some(Solid::Round { at, r });
        let oblong = |w: f32, d: f32| {
            Some(Solid::Box {
                at,
                half: [w / 2.0, d / 2.0],
                turn: t.turn.sin_cos().into(),
            })
        };
        match t.stand {
            Stand::Building(b) if b.stilts => None,
            // The bodies that the Atlas gives it are in the way: `models::stand`.
            Stand::Model(_) => None,
            // One walks under the awning.
            Stand::Shop(_) => None,
            Stand::Stall(_) => oblong(t.w, t.d),
            Stand::Atrium | Stand::Room { .. } => None,
            Stand::CaveRoof | Stand::CaveSpike => None,
            // Its front is narrower than its back.
            Stand::Seats => oblong(t.w * 0.77, t.d),
            Stand::Slab { .. } | Stand::Flight { .. } => None,
            // The steps and the railings are their room's: `homes.rs`.
            Stand::Storey(_) | Stand::Steps { .. } | Stand::Railing { .. } => None,
            // The bodies of a fitting are its room's: `told::stand`.
            Stand::Face(_) | Stand::Fitting { .. } => None,
            // The low wall over it is in the way.
            Stand::Brink { .. } => None,
            Stand::Panel(_, Bay::Lintel) | Stand::Furniture(Furniture::Rug) => None,
            Stand::Piece(p) if !p.blocks() => None,
            Stand::Furniture(Furniture::Barrel) => round(t.w / 2.0),
            // One walks through the gate, between its two towers.
            Stand::Gatehouse | Stand::Arch => None,
            Stand::Building(_)
            | Stand::CastleHouse
            | Stand::Embassy
            | Stand::Palace
            | Stand::BrickCastle
            | Stand::Castle(_)
            | Stand::GrandHall
            | Stand::Crag { .. }
            | Stand::MountainDoor
            | Stand::GreatDoor
            | Stand::CaveWall
            | Stand::HallWall
            | Stand::Lift
            | Stand::Ferry
            | Stand::Furniture(_)
            | Stand::Piece(_)
            | Stand::Panel(..)
            | Stand::Wall(_)
            | Stand::Stairs { .. }
            | Stand::Rampart
            | Stand::Pyramid
            | Stand::SmartLadies
            | Stand::MillWheel
            | Stand::Chimney => oblong(t.w, t.d),
            Stand::Ruin => oblong(t.w, 0.6),
            Stand::Sight(
                Sight::HallRoof
                | Sight::TriangleRoof
                | Sight::LineEnd
                | Sight::Spray
                | Sight::Cloud
                | Sight::Cable { .. }
                | Sight::CliffEnd
                | Sight::Buttress
                | Sight::OpenGate
                | Sight::Flag { .. }
                | Sight::Spring
                | Sight::BathGate { .. }
                | Sight::Cog { .. }
                | Sight::CakeSign
                | Sight::ScalePlate
                | Sight::Carbey
                | Sight::FarmSign
                | Sight::CentralHut
                | Sight::Board { .. },
            ) => None,
            // One walks up to its trunk.
            Stand::Sight(Sight::Plant { crop }) => round(match crop {
                Crop::Gyut | Crop::Siguash => 0.7,
                Crop::Greenbread => 1.3,
            }),
            Stand::Sight(s) if s.is_round() => round(t.w / 2.0),
            Stand::Sight(_) => oblong(t.w, t.d),
            Stand::Lighthouse
            | Stand::Tower(_)
            | Stand::CastleTower
            | Stand::LiftShaft
            | Stand::GateTower
            | Stand::BrickTower
            | Stand::Hive
            | Stand::Nest
            | Stand::Fountain => round(t.w / 2.0),
            Stand::TastyleafTree | Stand::GreatTree => round(t.w / 2.0 * TREE_FOOT),
            Stand::Sprite(Sprite::Stall) => round(1.1),
            Stand::Sprite(Sprite::Lamp | Sprite::Torch) => round(0.15),
            Stand::Sprite(Sprite::Bush | Sprite::Flowers) => None,
            Stand::Sprite(Sprite::SoulTree) => round(0.8),
            Stand::Sprite(_) => round(0.35),
        }
    }

    /// Is a spot in it?
    pub fn holds(&self, p: V2) -> bool {
        match *self {
            Solid::Round { at, r } => (p[0] - at[0]).hypot(p[1] - at[1]) < r,
            Solid::Box {
                at,
                half,
                turn: [s, c],
            } => {
                let d = [p[0] - at[0], p[1] - at[1]];
                let own = [d[0] * c + d[1] * s, d[1] * c - d[0] * s];
                own[0].abs() <= half[0] && own[1].abs() <= half[1]
            }
        }
    }

    /// The same one, somewhere else.
    pub(crate) fn moved(self, by: V2) -> Solid {
        let to = |at: V2| [at[0] + by[0], at[1] + by[1]];
        match self {
            Solid::Round { at, r } => Solid::Round { at: to(at), r },
            Solid::Box { at, half, turn } => Solid::Box {
                at: to(at),
                half,
                turn,
            },
        }
    }

    /// Where a round walker has to stand to be clear of it: nothing when it is clear already.
    pub fn push_out(&self, p: V2, body: f32) -> Option<V2> {
        match *self {
            Solid::Round { at, r } => {
                let d = [p[0] - at[0], p[1] - at[1]];
                let (far, need) = (d[0].hypot(d[1]), r + body);
                if far >= need {
                    return None;
                }
                if far < 1e-5 {
                    return Some([at[0] + need, at[1]]);
                }
                Some([at[0] + d[0] / far * need, at[1] + d[1] / far * need])
            }
            Solid::Box {
                at,
                half,
                turn: [s, c],
            } => {
                let d = [p[0] - at[0], p[1] - at[1]];
                let own = [d[0] * c + d[1] * s, d[1] * c - d[0] * s];
                let near = [
                    own[0].clamp(-half[0], half[0]),
                    own[1].clamp(-half[1], half[1]),
                ];
                let off = [own[0] - near[0], own[1] - near[1]];
                let far = off[0].hypot(off[1]);
                if far >= body {
                    return None;
                }
                let out = if far > 1e-5 {
                    [near[0] + off[0] / far * body, near[1] + off[1] / far * body]
                } else {
                    // Inside it: out through the nearest side.
                    let (gx, gz) = (half[0] - own[0].abs(), half[1] - own[1].abs());
                    if gx < gz {
                        [(half[0] + body).copysign(own[0]), own[1]]
                    } else {
                        [own[0], (half[1] + body).copysign(own[1])]
                    }
                };
                Some([
                    at[0] + out[0] * c - out[1] * s,
                    at[1] + out[0] * s + out[1] * c,
                ])
            }
        }
    }

    pub(crate) fn reach(&self) -> (V2, f32) {
        match *self {
            Solid::Round { at, r } => (at, r),
            Solid::Box { at, half, .. } => (at, half[0].hypot(half[1])),
        }
    }
}

/// How wide a square of the index is.
const SQUARE: f32 = 16.0;

/// Every solid of a town, found by where it is.
#[derive(Debug, Clone, Default)]
pub struct Solids {
    list: Vec<Solid>,
    /// Which one is in a square, and where the next one of the same square is in this list, or [`LAST`].
    links: Vec<(u32, u32)>,
    /// The first and the last of a square among those. A list for each square would be thousands of little ones, and a
    /// city is gone through several times while it is raised.
    squares: HashMap<(i32, i32), (u32, u32), BuildHasherDefault<Spread>>,
}

/// Nothing comes after it.
const LAST: u32 = u32::MAX;

/// Spreads the numbers of a square. Nobody picks them to do harm, so it can be a quick one.
#[derive(Debug, Clone, Default)]
struct Spread(u64);

impl Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_i32(i32::from(*b)));
    }

    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n as u32)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Solids {
    pub(crate) fn new(things: &[Thing]) -> Solids {
        Solids::with(things, &[])
    }

    /// Of things, and of bodies that aren't a thing's own.
    pub(crate) fn with(things: &[Thing], bodies: &[Solid]) -> Solids {
        let mut s = Solids::default();
        s.list.reserve(things.len() + bodies.len());
        s.links.reserve(2 * things.len());
        s.squares.reserve(things.len() / 2);
        for solid in things
            .iter()
            .filter_map(Solid::of)
            .chain(bodies.iter().copied())
        {
            let n = s.list.len() as u32;
            let (at, r) = solid.reach();
            let square = |v: f32| (v / SQUARE).floor() as i32;
            for j in square(at[1] - r)..=square(at[1] + r) {
                for i in square(at[0] - r)..=square(at[0] + r) {
                    let link = s.links.len() as u32;
                    s.links.push((n, LAST));
                    let (_, last) = s.squares.entry((i, j)).or_insert((link, link));
                    if *last != link {
                        s.links[*last as usize].1 = link;
                        *last = link;
                    }
                }
            }
            s.list.push(solid);
        }
        s
    }

    /// The solids a walker near this spot could touch. The same one can come twice.
    pub fn near(&self, p: V2, body: f32) -> impl Iterator<Item = &Solid> {
        let square = |v: f32| (v / SQUARE).floor() as i32;
        (square(p[1] - body)..=square(p[1] + body)).flat_map(move |j| {
            (square(p[0] - body)..=square(p[0] + body)).flat_map(move |i| {
                let first = self.squares.get(&(i, j)).map(|s| s.0);
                let links = std::iter::successors(first, |at| {
                    Some(self.links[*at as usize].1).filter(|next| *next != LAST)
                });
                links.map(|at| &self.list[self.links[at as usize].0 as usize])
            })
        })
    }

    /// Is there room to stand here?
    pub fn clear(&self, p: V2, body: f32) -> bool {
        self.near(p, body).all(|s| s.push_out(p, body).is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walker_is_pushed_out_of_a_turned_box() {
        let b = Solid::Box {
            at: [10.0, 10.0],
            half: [4.0, 2.0],
            turn: 0.6f32.sin_cos().into(),
        };
        for n in 0..200 {
            let a = n as f32 * 0.17;
            let p = [
                10.0 + a.cos() * (n % 7) as f32,
                10.0 + a.sin() * (n % 7) as f32,
            ];
            if let Some(q) = b.push_out(p, 0.4) {
                assert!(b.push_out(q, 0.399).is_none(), "{p:?} -> {q:?}");
            }
        }
    }

    #[test]
    fn a_trunk_is_round() {
        let t = Solid::Round {
            at: [0.0, 0.0],
            r: 0.35,
        };
        assert!(t.push_out([1.0, 0.0], 0.4).is_none());
        let q = t.push_out([0.5, 0.0], 0.4).unwrap();
        assert!((q[0] - 0.75).abs() < 1e-5);
    }
}
