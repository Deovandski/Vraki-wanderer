//! Seats around a floor: Sundeath's Trial Center, where "people are judged" and "executed in front of everyone else", and
//! Forway's Lonida Stadium, "a privately owned stadium where some big events occur" (both the World Lore, City.md).
//!
//! The World Lore has no word on how large they are or how they look. The Atlas draws both round and made of pale stone.
//! The arches, the flags and the stage of the stadium are this engine's own, and so is how many people come.

use crate::folk::Build;
use crate::geometry::{V2, gap};
use crate::ground::Kind;
use crate::people::{LOOKS, Person, out};
use crate::raise::{Raising, Town};
use crate::sights::{Sight, beside};
use crate::thing::{SourceId, Stand, Thing};
use std::f32::consts::{PI, TAU};

/// How many rows there are.
pub const ROWS: u8 = 5;
/// How wide a stand is at its lowest row, as a part of how wide it is at its highest.
pub const NARROW: f32 = 0.53;
/// How many stands there would be without the way in.
const PARTS: u8 = 16;

/// Somebody who watches, or who is watched.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guest {
    /// Where they are, and how they look.
    pub person: Person,
    /// How high above the ground.
    pub up: f32,
    /// Do they sit?
    pub sits: bool,
}

/// How one is built.
pub(crate) struct Arena {
    /// How far its lowest and its highest row are from the middle. The first is [`NARROW`] of the second.
    rows: V2,
    high: f32,
    /// How many of the seats are taken by day.
    taken: f32,
    /// Is it a stadium, with arches around it and a stage?
    grand: bool,
}

pub(crate) const TRIAL_CENTER: Arena = Arena {
    rows: [18.0, 34.0],
    high: 7.5,
    taken: 0.3,
    grand: false,
};

pub(crate) const STADIUM: Arena = Arena {
    rows: [23.3, 44.0],
    high: 11.0,
    taken: 0.55,
    grand: true,
};

impl Raising<'_> {
    /// It says where its way in is, and where one stands to see the inside.
    pub(crate) fn arena(&mut self, what: &Arena, at: V2, source: SourceId) -> (V2, V2, V2) {
        let [near, far] = what.rows;
        let edge = far + if what.grand { 2.0 } else { 0.0 };
        let at = self.settle(at, edge);
        let turn = self.facing(at).0;
        let part = TAU / f32::from(PARTS);
        let round = |r: f32| -> Vec<V2> {
            let around = (0..PARTS).map(|k| (f32::from(k) * part).sin_cos());
            around
                .map(|(s, c)| [at[0] + s * r, at[1] + c * r])
                .collect()
        };
        self.lay_area(source, &round(near), Kind::Paving, &|k| !k.wet());
        let mut dice = self.dice("arena");
        let deep = far - near;
        // One part is left out: the way in, on the side of the street.
        for k in 1..PARTS {
            let a = turn + f32::from(k) * part;
            let m = beside(at, a, 0.0, -(near + far) / 2.0);
            let wide = 2.0 * far * (part / 2.0).tan();
            self.things.push(Thing {
                stand: Stand::Seats,
                x: m[0],
                z: m[1],
                w: wide,
                d: deep,
                turn: a + PI,
                high: what.high,
                source,
                lot: None,
            });
            for row in 0..ROWS {
                let on = f32::from(row) / f32::from(ROWS);
                let half = wide / 2.0 * (NARROW + (1.0 - NARROW) * on) - 0.6;
                let seats = (2.0 * half / 0.95) as u8;
                for n in 0..seats {
                    let u = (f32::from(n) + 0.5) * 0.95 - half + dice.between(-0.12, 0.12);
                    let look = (dice.roll() * f32::from(LOOKS)) as u8;
                    if dice.chance(what.taken) {
                        let from = near + deep * on + 1.3;
                        self.crowd.push(Guest {
                            person: Person {
                                at: beside(at, a, u, -from),
                                way: [-a.sin(), a.cos()],
                                look,
                                step: false,
                                stays: true,
                                build: Build::default(),
                            },
                            up: what.high * f32::from(row + 1) / f32::from(ROWS),
                            sits: true,
                        });
                    }
                }
            }
            if what.grand {
                let wall = [2.0 * edge * (part / 2.0).tan(), 1.6, what.high + 3.4];
                let m = beside(at, a, 0.0, -edge + 0.8);
                self.sight(Sight::Arcade, m, wall, a, source);
            }
        }
        // Whoever stays away longest sits anywhere, not all in one stand.
        for n in (1..self.crowd.len()).rev() {
            let other = (dice.roll() * (n + 1) as f32) as usize;
            self.crowd.swap(n, other.min(n));
        }
        if what.grand {
            self.stage(at, turn, source);
            for k in 0..PARTS {
                let a = turn + (f32::from(k) + 0.5) * part;
                let m = beside(at, a, 0.0, -edge / (part / 2.0).cos() + 0.8);
                let size = [0.3, 0.3, what.high + 10.0];
                self.sight(Sight::Flag { n: k % 4 }, m, size, a, source);
            }
        }
        let spot = |v: f32| beside(at, turn, 0.0, -v);
        // A way in from the street, that no house stands on.
        if let Some((street, ..)) = self.nearest_street(at) {
            let way = [spot(near), street];
            self.lay_line(source, &way, 3.4, Kind::Paving, &|k| {
                !k.wet() && k.country()
            });
        }
        (spot(edge + 4.0), spot(near + deep * 0.3), at)
    }

    /// A stage in the middle, with three people on it.
    fn stage(&mut self, at: V2, turn: f32, source: SourceId) {
        const SIZE: [f32; 3] = [11.0, 7.0, 1.1];
        let m = beside(at, turn, 0.0, 3.0);
        self.sight(Sight::Stage, m, SIZE, turn, source);
        for (n, (u, v)) in [(-2.6, 0.4), (0.0, -1.6), (2.8, 0.8)]
            .into_iter()
            .enumerate()
        {
            self.crowd.push(Guest {
                person: Person {
                    at: beside(m, turn, u, v),
                    way: [turn.sin(), -turn.cos()],
                    look: n as u8 * 2 % LOOKS,
                    step: n == 1,
                    stays: true,
                    build: Build::default(),
                },
                up: SIZE[2],
                sits: false,
            });
        }
    }
}

impl Town {
    /// Who is in the arena at an hour of the day, for whoever stands within `far` metres of them.
    pub fn crowd(&self, at: V2, far: f32, hour: f32) -> Vec<Guest> {
        let (from, room) = self.eyes(at);
        let there = (self.crowd.len() as f32 * out(hour)).round() as usize;
        // At night nobody comes.
        if room.is_some() || out(hour) < 0.2 {
            return vec![];
        }
        let near = |g: &&Guest| gap(g.person.at, from) < far;
        let last = self.crowd.iter().rev().take(there);
        let known = |g: &Guest| Guest {
            person: self.known(g.person),
            ..*g
        };
        last.filter(near).map(known).collect()
    }
}
