//! Stairs that one walks up step by step, and the hole in the floor over them.
//!
//! The Atlas has a model of the staircase, with a body for every step, and says where the floor over it is open (`holes` of
//! `models/places/<view>.json`). Every floor lies on the flat ground beside the town ([`crate::Room::away`]), so whoever
//! comes up through the hole goes on at the same spot of the next floor, and sees nothing of it: from both floors one
//! sees the other one through the hole, where it really is.

use crate::geometry::{V2, gap, inside, nearest_on};
use crate::solid::Solid;
use crate::{Room, Town};

/// How high a step one takes without thinking of it, in metres: two steps of a tower's stairs.
const STRIDE: f32 = 0.42;
/// From this high on one is on the stairs, and not beside something on the floor.
pub(crate) const OVER: f32 = 2.0 * STRIDE;
/// How much of somebody's width a step keeps away: a tread is 20 centimetres long, and the one after the next is too high.
const FOOT: f32 = 0.4;
/// The same for a railing, past which one turns one's shoulders: half a metre lies between the end of one and the wall of a
/// tower's landing.
const SHOULDER: f32 = 0.25;
/// How much room somebody needs over their feet.
const HEAD: f32 = 1.75;

/// Something with a bottom and a top: a step, or a railing.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    /// Its shape on the ground.
    pub solid: Solid,
    /// How high over the floor it begins and ends.
    pub up: [f32; 2],
    /// Is it too thin to stand on? A railing is.
    pub thin: bool,
}

/// A hole between two floors, as one of them has it.
#[derive(Debug, Clone)]
pub struct Well {
    /// Its corners on this floor.
    pub hole: Vec<V2>,
    /// The number of the other floor among [`Town::rooms`].
    pub other: usize,
    /// How far from here the same spot of the other floor is.
    pub shift: V2,
    /// How much higher the other floor is. Less than 0 for the one below.
    pub rise: f32,
}

impl Room {
    /// How high over its floor the feet of somebody are who comes to this spot from this high.
    fn step(&self, p: V2, from: f32) -> f32 {
        let under = self.steps.iter().filter(|s| !s.thin && s.solid.holds(p));
        let tops = under.map(|s| s.up[1]).filter(|top| *top <= from + STRIDE);
        let top = tops.fold(0.0, f32::max);
        // Nobody falls: between the last step and the floor over it is a hand's breadth of nothing.
        if top < from - 2.0 * STRIDE { from } else { top }
    }

    /// Where the steps that are too high for them push somebody this wide.
    pub(crate) fn push_off(&self, p: V2, from: f32, body: f32) -> Option<V2> {
        let high = |s: &&Step| s.up[1] > from + STRIDE && s.up[0] < from + HEAD;
        let in_the_way = self.steps.iter().filter(high);
        in_the_way.into_iter().find_map(|s| {
            // On a step one's shoulders are over the next ones, and past a railing one turns them: the stairs in a tower
            // leave 70 centimetres between two railings.
            s.solid
                .push_out(p, body * if s.thin { SHOULDER } else { FOOT })
        })
    }

    /// Is there a step under somebody at this spot, or right beside them, that they can stand on from this high?
    fn on_a_step(&self, p: V2, from: f32) -> bool {
        const BESIDE: f32 = 0.12;
        let steps = self.steps.iter().filter(|s| !s.thin);
        let mut low = steps.filter(|s| s.up[1] <= from + STRIDE && s.up[1] > from - 2.0 * STRIDE);
        low.any(|s| s.solid.push_out(p, BESIDE).is_some())
    }
}

impl Town {
    /// Where one stands on a floor who has just come up the stairs to it, and which way one looks: on, away from them.
    pub(crate) fn head_of_the_stairs(&self, n: usize) -> Option<(V2, f32)> {
        /// How far from the hole.
        const ON: f32 = 0.8;
        let well = self.rooms[n].wells.iter().find(|w| w.rise < 0.0)?;
        let below = &self.rooms[well.other];
        let top = below.steps.iter().filter(|s| s.up[1] < -well.rise);
        let top = top.max_by(|a, b| a.up[1].total_cmp(&b.up[1]))?;
        let (at, _) = top.solid.reach();
        let at = [at[0] - well.shift[0], at[1] - well.shift[1]];
        let sides = well.hole.iter().zip(well.hole.iter().cycle().skip(1));
        let near = sides.filter_map(|(a, b)| nearest_on(&[*a, *b], at));
        // The top step can be as near to the side with the railing as to the way on.
        let mut near: Vec<(V2, f32, V2)> = near.collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.into_iter().find_map(|(edge, far, _)| {
            let way = [0, 1].map(|i| (edge[i] - at[i]) / far.max(0.01));
            let spot = |on: f32| [0, 1].map(|i| edge[i] + way[i] * on);
            let free = (0..=8u8).all(|k| {
                let p = spot(f32::from(k) * ON / 8.0);
                self.push_out(p, 0.3).is_none()
            });
            free.then(|| (spot(ON), way[0].atan2(-way[1])))
        })
    }

    /// How much higher a floor is than the lowest one that its stairs lead down to, in metres. All floors lie on the same
    /// flat ground, so where one stands doesn't say it.
    pub fn storey(&self, room: usize) -> f32 {
        let below = |n: usize| self.rooms[n].wells.iter().find(|w| w.rise < 0.0);
        let down = std::iter::successors(below(room), |w| below(w.other));
        down.fold(0.0, |high, w| high - w.rise)
    }

    /// How high over the ground of its place somebody's feet are, who comes to a spot from this high.
    pub fn step(&self, p: V2, from: f32) -> f32 {
        let room = self.room_at(p).map(|n| &self.rooms[n]);
        room.map_or(0.0, |r| r.step(p, from))
    }

    /// How high the feet of somebody are who is put down on a spot: on the ground, or on the stairs where those are.
    pub fn feet(&self, p: V2) -> f32 {
        let room = self.room_at(p).map(|n| &self.rooms[n]);
        let steps = room.into_iter().flat_map(|r| &r.steps);
        // Those that go down to the floor. Under the others one stands on the floor itself.
        let here = steps.filter(|s| !s.thin && s.up[0] < HEAD && s.solid.holds(p));
        here.map(|s| s.up[1]).fold(0.0, f32::max)
    }

    /// Where a walker this wide is pushed to whose feet are this high.
    pub fn push_out_at(&self, p: V2, up: f32, body: f32) -> Option<V2> {
        /// Every floor lies thousands of metres beside the town, where a coordinate has steps of half a millimetre. So who
        /// is pushed just out of a wall there can still be in it, and is pushed on and on, and never gets away: that held
        /// somebody at the head of a tower's stairs (issue 126). A hair farther they are out.
        const HAIR: f32 = 0.001;
        let Some(n) = self.room_at(p) else {
            return self.push_out_of_the_street(p, body);
        };
        let off = self.rooms[n].push_off(p, up, body);
        let to = off.or_else(|| self.push_out_of_a_room(n, p, up, body))?;
        let far = gap(to, p);
        (far > 0.0).then(|| [0, 1].map(|i| to[i] + (to[i] - p[i]) / far * HAIR))
    }

    /// Where a walker on the ground this wide is pushed to by what stands here, in the street or in a room.
    pub fn push_out(&self, p: V2, body: f32) -> Option<V2> {
        self.push_out_at(p, 0.0, body)
    }

    /// The other floor, for whoever has just come through the hole between two: where the same spot is there, and how
    /// high.
    pub fn climbs(&self, p: V2, up: f32) -> Option<(V2, f32)> {
        let room = &self.rooms[self.room_at(p)?];
        let through = |well: &&Well| {
            let within = inside(&well.hole, p);
            if well.rise > 0.0 {
                !within && up > well.rise - 2.0 * STRIDE
            } else {
                // The next flight up can lie right over the hole that the last one came through.
                within && up < 2.0 * STRIDE && !room.on_a_step(p, up)
            }
        };
        let well = room.wells.iter().find(through)?;
        let there = [p[0] + well.shift[0], p[1] + well.shift[1]];
        Some((there, (up - well.rise).max(0.0)))
    }
}
