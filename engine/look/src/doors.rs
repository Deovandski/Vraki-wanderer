//! The doors of the houses: the hole in the wall, its frame, and what turns in it. The doors between the rooms of the
//! great buildings are models of the Atlas, in `told.rs`.

use crate::mesh::{Mesh, shade_of, walls};
use crate::scene::Moving;
use crate::{Camera, Layer, Scene};
use town::{Building, Door, Finish, Stand, Way};

/// A part of a texture: from the left, from the top, to the right, to the bottom, from 0 to 1.
type Part = [f32; 4];

/// Where the door is in the texture of a wall from outside, and in the one of a room's wall. What is around it is its
/// frame (`textures.rs`).
const OUTSIDE: Part = [10.0 / 32.0, 8.0 / 32.0, 22.0 / 32.0, 1.0];
const INSIDE: Part = [10.0 / 32.0, 9.0 / 32.0, 23.0 / 32.0, 1.0];
/// How thick a door is, and how much of each side of it is behind its frame, so that no light comes through.
const THICK: f32 = 0.06;
const BEHIND: f32 = 0.03;

impl Mesh {
    /// The bay of a wall that a door is in, from one of its ends to the other: everything of it but the door. `side` is
    /// the side of the door that this wall is on.
    pub(crate) fn around_a_door(
        &mut self,
        [a, b]: [[f32; 2]; 2],
        high: f32,
        (door, side): (&Door, usize),
        layer: Layer,
        shade: f32,
    ) {
        let [u0, v0, u1, _] = if side == 0 { OUTSIDE } else { INSIDE };
        let half = door.sides[side].half;
        let [ends, at] = [[a, b].map(|p| door.own(side, p)[0]), door.sides[side].at];
        let along = door.along();
        let spot = |u: f32| [0, 1].map(|i| at[i] + along[i] * u);
        let (left, right) = (spot(-half), spot(half));
        let mut piece = |from: [f32; 2], to: [f32; 2], up: [f32; 2], [u0, v0, u1, v1]: Part| {
            let q = [
                ([from[0], up[0], from[1]], [u0, v1]),
                ([to[0], up[0], to[1]], [u1, v1]),
                ([to[0], up[1], to[1]], [u1, v0]),
                ([from[0], up[1], from[1]], [u0, v0]),
            ];
            self.quad(q, layer, shade);
        };
        let top = door.high;
        if ends[0] < -half {
            piece(a, left, [0.0, high], [0.0, 0.0, u0, 1.0]);
        }
        if ends[1] > half {
            piece(right, b, [0.0, high], [u1, 0.0, 1.0, 1.0]);
        }
        piece(left, right, [top, high], [u0, 0.0, u1, v0]);
    }

    /// The frame of a door, as deep as the wall is, and its threshold.
    pub(crate) fn door_frame(&mut self, door: &Door) {
        let [front, back] = door.sides.map(|s| s.at);
        let (along, half) = (door.along(), door.sides[0].half);
        let spot = |m: [f32; 2], u: f32, y: f32| [m[0] + along[0] * u, y, m[1] + along[1] * u];
        let shade = shade_of(door.into);
        for (u, shade) in [(-half, shade * 0.75), (half, shade * 0.9)] {
            let q = [
                (spot(front, u, 0.0), [0.0, 3.0]),
                (spot(back, u, 0.0), [0.2, 3.0]),
                (spot(back, u, door.high), [0.2, 0.0]),
                (spot(front, u, door.high), [0.0, 0.0]),
            ];
            self.quad(q, Layer::Beam, shade);
        }
        for (y, shade) in [(0.03, 0.8), (door.high, 0.5)] {
            let q = [
                (spot(front, -half, y), [0.0, 0.0]),
                (spot(front, half, y), [1.0, 0.0]),
                (spot(back, half, y), [1.0, 0.2]),
                (spot(back, -half, y), [0.0, 0.2]),
            ];
            self.quad(q, Layer::Beam, shade);
        }
    }

    /// What turns in the frame, as far open as it is now. It hangs on the inside of the wall and opens into the room.
    fn house_door(&mut self, door: &Door, building: Building, finish: Finish) {
        let (along, into) = (door.along(), door.into);
        let (s, c) = door.open.sin_cos();
        let (m, half) = (door.sides[1].at, door.sides[1].half);
        // `u` goes from its hinges to its free edge, and `v` through it, from the side of the room to the street.
        let spot = |u: f32, v: f32, y: f32| {
            let (b, a) = (u * c + v * s - half, u * s - v * c - 0.01);
            let [x, z] = [0, 1].map(|i| m[i] + along[i] * b + into[i] * a);
            [x, y, z]
        };
        let (wide, top) = (2.0 * half + BEHIND, door.high + BEHIND);
        let turned = [along[0] * c + into[0] * s, along[1] * c + into[1] * s];
        let shade = shade_of(turned);
        let [_, _, shut] = walls(finish);
        for (v, layer, [u0, v0, u1, v1]) in [
            (THICK, Layer::Door(building.wall), OUTSIDE),
            (0.0, shut, INSIDE),
        ] {
            let q = [
                (spot(-BEHIND, v, 0.02), [u0, v1]),
                (spot(wide, v, 0.02), [u1, v1]),
                (spot(wide, v, top), [u1, v0]),
                (spot(-BEHIND, v, top), [u0, v0]),
            ];
            self.quad(q, layer, shade);
        }
        for u in [-BEHIND, wide] {
            let q = [
                (spot(u, 0.0, 0.02), [0.0, 3.0]),
                (spot(u, THICK, 0.02), [0.1, 3.0]),
                (spot(u, THICK, top), [0.1, 0.0]),
                (spot(u, 0.0, top), [0.0, 0.0]),
            ];
            self.quad(q, Layer::Beam, shade * 0.8);
        }
    }
}

impl Scene {
    /// Adds every door in sight, as far open as it is now.
    pub fn doors(&self, moving: &mut Moving, camera: &Camera) {
        let eye = [camera.eye[0], camera.eye[2]];
        let room = self.town.room_around(camera.eye);
        let outside = self.shows_the_street(camera);
        for d in &self.town.doors {
            let own = room == Some(d.room);
            let at = d.sides[1].at;
            match d.way {
                Way::Leaf(k) if own => {
                    let leaf = &self.town.rooms[d.room].inner.leaves[k];
                    moving.rooms.leaf(self, leaf, d.open);
                }
                Way::House if own || outside => {
                    let house = self.town.rooms[d.room].house();
                    let far = (at[0] - eye[0]).hypot(at[1] - eye[1]);
                    let half = d.sides[0].half;
                    let sees = far < camera.far
                        && (own || self.town.plan.in_reach(eye, at))
                        && camera.sees(at[0], at[1], 2.0 * half);
                    let Stand::Building(b) = house.stand else {
                        continue;
                    };
                    if sees {
                        let finish = self.finish(d.room);
                        // One that stands open is in the light of the room.
                        let mesh = if own || d.passable() {
                            &mut moving.rooms
                        } else {
                            &mut moving.street
                        };
                        mesh.house_door(d, b, finish);
                    }
                }
                _ => {}
            }
        }
    }

    /// What the walls of a house are like inside.
    fn finish(&self, room: usize) -> Finish {
        let mut things = self.town.rooms[room].things.iter();
        let shell = things.find_map(|t| match t.stand {
            Stand::Room { finish, .. } => Some(finish),
            Stand::Storey(f) => Some(f.finish),
            _ => None,
        });
        shell.unwrap_or(Finish::Cream)
    }
}
