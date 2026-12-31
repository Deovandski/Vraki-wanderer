//! Doors that one opens by hand.
//!
//! "we allow people to travel between places and go open doors" (Deovandski, 2026-12-30). There is one kind of door in the
//! walk. It is shut until somebody next to it opens it, and it shuts again behind whoever goes away.
//!
//! The room of a named house lies right where the house stands, so its door is a real hole between the two: one walks
//! through it, and sees each side from the other. The front doors of the great buildings are opened in the same way, but
//! their walls have no hole yet, so whoever opens one stands on its other side at once.

use crate::geometry::V2;
use crate::raise::Town;
use crate::rooms::{Room, WALL};
use crate::solid::Solid;
use crate::thing::{SourceId, Thing};

/// How far a door opens, in radians.
pub const OPEN: f32 = 1.5;
/// How long it takes to open or to shut, in seconds.
const TAKES: f32 = 0.45;
/// From this part on it is open enough to walk through.
const ENOUGH: f32 = 0.6;
/// How near one has to be to open it, in metres.
const REACH: f32 = 2.6;
/// It shuts by itself when nobody is nearer than this.
const AWAY: f32 = 4.0;
/// How thick a door is that is in the way.
const THICK: f32 = 0.08;

/// What a door is between, and so how one gets through it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The street and the room of a house.
    House,
    /// Two rooms of one floor. It is the leaf with this number among those of the floor ([`crate::Inner::leaves`]).
    Leaf(usize),
    /// The street and the ground floor of a great building.
    Front,
}

/// A door as one of its sides has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorSide {
    /// The middle of its foot.
    pub at: V2,
    /// Half as wide as it is.
    pub half: f32,
    /// Where one stands who has come through to this side, and which way one looks then.
    pub stand: (V2, f32),
}

/// One door.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    /// What it is between.
    pub way: Way,
    /// The name of what is behind it, seen from the street. Empty for a door between two rooms.
    pub name: String,
    /// The number of the room that it belongs to, in [`Town::rooms`].
    pub room: usize,
    /// The street's side and the room's. Between two rooms they are at the same spot.
    pub sides: [DoorSide; 2],
    /// The way through it into the room, one metre long.
    pub into: V2,
    /// How high it is.
    pub high: f32,
    /// How far it is open now, in radians: below 0 when it opened to its back.
    pub open: f32,
    /// How far it should be open.
    pub(crate) to: f32,
    /// Where it comes from.
    pub source: SourceId,
}

impl Door {
    /// Is it open enough to walk through?
    pub fn passable(&self) -> bool {
        self.open.abs() > ENOUGH * OPEN
    }

    /// Is it open, or about to be?
    pub fn opens(&self) -> bool {
        self.to != 0.0
    }

    /// Along the wall it is in, to its free edge.
    pub fn along(&self) -> V2 {
        [self.into[1], -self.into[0]]
    }

    /// Where a spot is, seen from one side of it: how far along the wall from its middle, and how far on into the room.
    pub fn own(&self, side: usize, p: V2) -> V2 {
        let at = self.sides[side].at;
        let (d, along) = ([p[0] - at[0], p[1] - at[1]], self.along());
        [
            d[0] * along[0] + d[1] * along[1],
            d[0] * self.into[0] + d[1] * self.into[1],
        ]
    }

    /// How far somebody is from one side of it.
    pub(crate) fn away(&self, side: usize, p: V2) -> f32 {
        let at = self.sides[side].at;
        (at[0] - p[0]).hypot(at[1] - p[1])
    }

    /// Could somebody here open it from this side?
    pub(crate) fn reaches(&self, side: usize, p: V2) -> bool {
        self.away(side, p) < REACH
    }

    /// Is it before somebody who looks this way, or right next to them?
    pub(crate) fn before(&self, side: usize, p: V2, yaw: f32) -> bool {
        let (at, far) = (self.sides[side].at, self.away(side, p));
        let ahead = (at[0] - p[0]) * yaw.sin() - (at[1] - p[1]) * yaw.cos();
        far < 0.8 || ahead > far * 0.6
    }

    /// How far away a line of sight from somebody's eyes meets it.
    pub(crate) fn met_by(&self, side: usize, eye: [f32; 3], way: [f32; 3]) -> Option<f32> {
        /// A finger is wider than a door that is a few pixels wide.
        const EASY: f32 = 0.15;
        let on = way[0] * self.into[0] + way[2] * self.into[1];
        let far = -self.own(side, [eye[0], eye[2]])[1] / on;
        let [x, y, z] = [0, 1, 2].map(|i| eye[i] + way[i] * far);
        let aside = self.own(side, [x, z])[0].abs();
        let meets = far.is_finite()
            && far > 0.0
            && aside < self.sides[side].half + EASY
            && (-EASY..self.high + EASY).contains(&y);
        meets.then_some(far)
    }

    /// The side of it that whoever is in this room sees, or whoever is in the street.
    pub fn side_of(&self, room: Option<usize>) -> Option<usize> {
        match (room, self.way) {
            (None, Way::House | Way::Front) => Some(0),
            (Some(n), _) if n == self.room => Some(1),
            _ => None,
        }
    }

    /// Is a spot in the hole of the door, or so near to it that the wall beside it is in the way?
    fn frames(&self, p: V2, body: f32) -> bool {
        let [b, a] = self.own(0, p);
        b.abs() < self.sides[0].half && a > -body && a < WALL + body
    }

    /// Where its frame pushes somebody this wide in the hole of the door. The corners of the wall are as round as they are.
    fn narrow(&self, p: V2, body: f32) -> Option<V2> {
        let [b, a] = self.own(0, p);
        let before = (-a).max(a - WALL).max(0.0);
        let need = (body * body - before * before).max(0.0).sqrt();
        let most = (self.sides[0].half - need).max(0.0);
        let to = b.clamp(-most, most) * 0.9999;
        let along = self.along();
        (b.abs() > most + 1e-4).then(|| [0, 1].map(|i| p[i] + along[i] * (to - b)))
    }

    /// What is in the way while it is shut.
    fn solid(&self) -> Solid {
        Solid::Box {
            at: self.sides[1].at,
            half: [self.sides[1].half, THICK / 2.0],
            // Its own front looks out of the room.
            turn: [-self.into[0], self.into[1]],
        }
    }

    /// Would somebody at this spot be hit by it?
    fn blocked(&self, p: V2) -> bool {
        const BODY: f32 = 0.35;
        match self.way {
            Way::House => self.frames(p, BODY),
            _ => self.solid().push_out(p, BODY).is_some(),
        }
    }
}

/// The doors between the rooms of the great buildings.
pub(crate) fn between(rooms: &[Room]) -> Vec<Door> {
    let leaves = rooms.iter().enumerate().flat_map(|(n, room)| {
        let leaves = room.inner.leaves.iter().enumerate();
        leaves.map(move |(k, leaf)| (n, k, &leaf.door))
    });
    let hang = |(room, k, t): (usize, usize, &Thing)| {
        let (s, c) = t.turn.sin_cos();
        let side = DoorSide {
            at: [t.x, t.z],
            half: t.w / 2.0,
            stand: ([t.x, t.z], t.turn),
        };
        Door {
            way: Way::Leaf(k),
            name: String::new(),
            room,
            sides: [side; 2],
            into: [-s, c],
            high: t.high,
            open: 0.0,
            to: 0.0,
            source: t.source,
        }
    };
    leaves.map(hang).collect()
}

impl Town {
    /// The doors that somebody here could open, with the side of each that they are on.
    fn doors_near(&self, p: V2) -> impl Iterator<Item = (usize, usize)> {
        let room = self.room_at(p);
        self.doors.iter().enumerate().filter_map(move |(n, d)| {
            let side = d.side_of(room)?;
            d.reaches(side, p).then_some((n, side))
        })
    }

    /// The door before somebody who looks this way, or right next to them.
    pub fn door_before(&self, p: V2, yaw: f32) -> Option<usize> {
        let near = self.doors_near(p);
        let near = near.filter(|(n, side)| self.doors[*n].before(*side, p, yaw));
        let far = |(n, side): &(usize, usize)| self.doors[*n].away(*side, p);
        near.min_by(|a, b| far(a).total_cmp(&far(b))).map(|d| d.0)
    }

    /// The door within reach of somebody that a line of sight from their eyes meets.
    pub fn door_on(&self, p: V2, eye: [f32; 3], way: [f32; 3]) -> Option<usize> {
        let met = self.doors_near(p);
        let met = met.filter_map(|(n, side)| Some((n, self.doors[n].met_by(side, eye, way)?)));
        met.min_by(|a, b| a.1.total_cmp(&b.1)).map(|d| d.0)
    }

    /// Somebody at this spot opens a door, or shuts it. For a front door this says where they stand then, on its other
    /// side.
    pub fn use_door(&mut self, n: usize, who: V2) -> Option<(V2, f32)> {
        let side = self.doors.get(n)?.side_of(self.room_at(who))?;
        let both = match self.doors[n].way {
            Way::Front => return Some(self.doors[n].sides[1 - side].stand),
            Way::Leaf(k) => self.rooms[self.doors[n].room].inner.leaves[k].both,
            Way::House => false,
        };
        let door = &mut self.doors[n];
        if door.opens() {
            // Nobody shuts it on themselves.
            if !door.blocked(who) {
                door.to = 0.0;
            }
        } else {
            // One that swings both ways opens away from whoever comes. This is less than 0 before its front.
            let behind = door.own(1, who)[1] > 0.0;
            door.to = if both && !behind { -OPEN } else { OPEN };
        }
        None
    }

    /// Lets some seconds go by for every door. One shuts by itself once nobody is near it any more.
    pub fn swing(&mut self, who: V2, seconds: f32) {
        for d in &mut self.doors {
            let near = d
                .sides
                .iter()
                .any(|s| (s.at[0] - who[0]).hypot(s.at[1] - who[1]) < AWAY);
            if !near {
                d.to = 0.0;
            }
            let step = OPEN / TAKES * seconds;
            d.open += (d.to - d.open).clamp(-step, step);
        }
    }

    /// Opens every door at once and leaves it so, for whoever checks the ways through a town.
    pub fn open_all(&mut self) {
        for d in self.doors.iter_mut().filter(|d| d.way != Way::Front) {
            (d.open, d.to) = (OPEN, OPEN);
        }
    }

    /// Would somebody here stand right before a door from the street, or right behind it?
    pub(crate) fn at_a_door(&self, p: V2) -> bool {
        const BEFORE: f32 = 0.75;
        const ASIDE: f32 = 0.25;
        let room = self.room_at(p);
        let own = |d: &&Door| !matches!(d.way, Way::Leaf(_));
        self.doors.iter().filter(own).any(|d| {
            d.side_of(room).is_some_and(|side| {
                let [b, a] = d.own(side, p);
                b.abs() < d.sides[side].half + ASIDE && a.abs() < BEFORE
            })
        })
    }

    /// The door of a house that stands open around somebody.
    fn around(&self, p: V2, body: f32) -> Option<&Door> {
        let house = |d: &&Door| d.way == Way::House && d.passable();
        self.doors.iter().filter(house).find(|d| d.frames(p, body))
    }

    /// Where a walker is pushed to in the street, by whatever stands there but an open door.
    pub(crate) fn push_out_of_the_street(&self, p: V2, body: f32) -> Option<V2> {
        let door = self.around(p, body);
        let house = door.and_then(|d| Solid::of(self.rooms[d.room].house()));
        let near = self.solids.near(p, body).filter(|s| Some(**s) != house);
        door.and_then(|d| d.narrow(p, body))
            .or_else(|| near.into_iter().find_map(|s| s.push_out(p, body)))
            .or_else(|| {
                let far = body + 1.0;
                let trees = self.wild_trees(p.map(|v| v - far), p.map(|v| v + far));
                let mut trees = trees.iter().filter_map(Solid::of);
                trees.find_map(|s| s.push_out(p, body))
            })
    }

    /// The same in a room, whose doors are in the way while they are shut.
    pub(crate) fn push_out_of_a_room(&self, n: usize, p: V2, up: f32, body: f32) -> Option<V2> {
        let room: &Room = &self.rooms[n];
        if let Some(door) = self.around(p, body).filter(|d| d.room == n) {
            return door
                .narrow(p, body)
                .or_else(|| room.push_out_of_things(p, up, body));
        }
        let shut = |d: &&Door| d.room == n && matches!(d.way, Way::Leaf(_)) && !d.passable();
        let shut = self.doors.iter().filter(shut);
        room.push_out(p, up, body)
            .or_else(|| shut.into_iter().find_map(|d| d.solid().push_out(p, body)))
    }
}
