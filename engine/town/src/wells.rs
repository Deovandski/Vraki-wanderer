//! Stairs that one walks up step by step, and the hole in the floor over them.
//!
//! The Atlas has a model of the staircase, with a body for every step, and says where the floor over it is open (`holes` of
//! `models/places/<view>.json`). Every floor lies on the flat ground beside the town ([`crate::Room::away`]), so whoever
//! comes up through the hole goes on at the same spot of the next floor, and sees nothing of it: from both floors one
//! sees the other one through the hole, where it really is.

use crate::geometry::{V2, inside, nearest_on};
use crate::solid::Solid;
use crate::{Room, Town};

/// How high a step one takes without thinking of it, in metres.
const STRIDE: f32 = 0.35;
/// How much room somebody needs over their feet.
const HEAD: f32 = 1.75;

/// Something with a bottom and a top: a step, or a railing.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    /// Its shape on the ground.
    pub solid: Solid,
    /// How high over the floor it begins and ends.
    pub up: [f32; 2],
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
        let under = self.steps.iter().filter(|s| s.solid.holds(p));
        let tops = under.map(|s| s.up[1]).filter(|top| *top <= from + STRIDE);
        let top = tops.fold(0.0, f32::max);
        // Nobody falls: between the last step and the floor over it is a hand's breadth of nothing.
        if top < from - 2.0 * STRIDE { from } else { top }
    }

    /// Where the steps that are too high for them push somebody this wide.
    pub(crate) fn push_off(&self, p: V2, from: f32, body: f32) -> Option<V2> {
        let high = |s: &&Step| s.up[1] > from + STRIDE && s.up[0] < from + HEAD;
        let in_the_way = self.steps.iter().filter(high);
        in_the_way
            .into_iter()
            .find_map(|s| s.solid.push_out(p, body))
    }
}

impl Town {
    /// Where one stands on a floor who has just come up the stairs to it, and which way one looks: on, away from them.
    pub(crate) fn head_of_the_stairs(&self, n: usize) -> Option<(V2, f32)> {
        /// How far from the hole.
        const ON: f32 = 0.8;
        let well = self.rooms[n].well.as_ref().filter(|w| w.rise < 0.0)?;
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
        let here = steps.filter(|s| s.up[0] < HEAD && s.solid.holds(p));
        here.map(|s| s.up[1]).fold(0.0, f32::max)
    }

    /// Where a walker this wide is pushed to whose feet are this high.
    pub fn push_out_at(&self, p: V2, up: f32, body: f32) -> Option<V2> {
        match self.room_at(p) {
            Some(n) => {
                let room = &self.rooms[n];
                let off = room.push_off(p, up, body);
                off.or_else(|| room.push_out(p, body))
            }
            None => self.solids.near(p, body).find_map(|s| s.push_out(p, body)),
        }
    }

    /// Where a walker on the ground this wide is pushed to by what stands here, in the street or in a room.
    pub fn push_out(&self, p: V2, body: f32) -> Option<V2> {
        self.push_out_at(p, 0.0, body)
    }

    /// The other floor, for whoever has just come through the hole between two: where the same spot is there, and how
    /// high.
    pub fn climbs(&self, p: V2, up: f32) -> Option<(V2, f32)> {
        let well = self.rooms[self.room_at(p)?].well.as_ref()?;
        let within = inside(&well.hole, p);
        let through = if well.rise > 0.0 {
            !within && up > well.rise - 2.0 * STRIDE
        } else {
            within
        };
        let there = [p[0] + well.shift[0], p[1] + well.shift[1]];
        through.then_some((there, (up - well.rise).max(0.0)))
    }
}
