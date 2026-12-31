//! Inside the great buildings: the embassies, Forway's palace, Sanbi Castle with its towers, and Tolerideme's castle.
//!
//! The Atlas has their floors (`drafts/sides.json`): Sanbi Castle's from above, after Deovandski's own floor plans, with
//! every room and doorway, and the others cut open from the side, with what stands on each floor. This file turns both
//! into rooms one can walk in. How deep into the room something stands, and what each piece of furniture is, is this
//! engine's own, because a building that is cut open doesn't show it.
//!
//! The ground floor lies where its building stands. The floors above it lie far outside of the town, at the same ground
//! level, and the stairs are passages between them ([`Room::away`] says how far). A floor that the Atlas keeps for staff
//! stays shut.

use crate::castle::{DOORS, Scale};
use crate::chart::{self, Chart};
use crate::dice::Dice;
use crate::doors::{Door, DoorSide, Way};
use crate::folk::Build;
use crate::furniture;
use crate::geometry::{V2, inside};
use crate::passage::Passage;
use crate::people::{LOOKS, Person};
use crate::raise::{BODY, Mark, Raising};
use crate::rooms::{Room, WALL};
use crate::solid::{Solid, Solids};
use crate::thing::{Bay, Finish, Furniture, Source, SourceId, Stand, Thing};
use crate::told::{self, Face, Inner};
use crate::wells::{Step, Well};
use atlas::{Chamber, Floor, Side};
use std::f32::consts::TAU;

/// How wide a bay of a wall is.
const BAY: f32 = 3.0;
/// How thick a wall between two rooms is.
pub(crate) const THIN: f32 = 0.3;
/// Half as wide as a doorway between two rooms.
const OPENING: f32 = 0.95;
/// The walk around the upper half of a tower of Sanbi Castle: how high it is, as a part of the tower's height, and how
/// wide it and the drum inside of it are, as parts of the tower's width.
pub const TOWER_WALK: [f32; 3] = [0.62, 1.07, 0.68];
/// The same for the terrace of Forway's palace, on the roof of its lowest storeys.
pub const TERRACE: [f32; 3] = [0.14, 1.0, 0.58];
/// How much higher than that the stones of both lie, in metres.
pub const STONES: f32 = 0.3;
/// Where one climbs out to the walk around a tower, on its highest floor: beside the window at the head of the stairs, in the
/// units of the Atlas's plan. The Atlas draws the walk, and says nothing of how one gets there.
const BY_THE_WINDOW: [f64; 2] = [283.0, 42.0];
/// Seconds on one flight of stairs, in hours.
pub(crate) const CLIMB: f32 = 25.0 / 3600.0;

/// Which way something looks, on its floor: to the front, to the right, to the back or to the left.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum To {
    Front,
    Right,
    Back,
    Left,
}

impl To {
    pub fn way(self) -> V2 {
        match self {
            To::Front => [0.0, -1.0],
            To::Right => [1.0, 0.0],
            To::Back => [0.0, 1.0],
            To::Left => [-1.0, 0.0],
        }
    }

    pub fn back(self) -> To {
        match self {
            To::Front => To::Back,
            To::Back => To::Front,
            To::Right => To::Left,
            To::Left => To::Right,
        }
    }

    /// The one that is nearest to some way.
    pub fn nearest([u, v]: V2) -> To {
        match (u.abs() > v.abs(), u > 0.0, v > 0.0) {
            (true, true, _) => To::Right,
            (true, false, _) => To::Left,
            (false, _, true) => To::Back,
            (false, _, false) => To::Front,
        }
    }

    fn turn(self) -> f32 {
        self as u8 as f32 * TAU / 4.0
    }

    /// How far something this wide and deep reaches to the right and to the back.
    pub fn reach(self, w: f32, d: f32) -> V2 {
        match self {
            To::Front | To::Back => [w / 2.0, d / 2.0],
            To::Right | To::Left => [d / 2.0, w / 2.0],
        }
    }
}

/// The foot of a flight of stairs, or its head.
#[derive(Clone, Copy)]
pub(crate) struct Flight {
    /// The middle of the line one walks over, and the way over it.
    pub line: V2,
    pub into: V2,
    pub half: f32,
    /// Where one stands who comes from the other floor, and which way one looks.
    pub stand: (V2, f32),
}

/// One floor, while it is being furnished. Its own numbers go to the right and to the back from its middle, in metres.
pub(crate) struct Storey {
    /// How large it is inside, where it lies and how it is turned.
    pub base: Thing,
    round: bool,
    pub away: V2,
    pub finish: Finish,
    source: SourceId,
    things: Vec<Thing>,
    /// What is taken: middles, and half of the sizes.
    taken: Vec<(V2, V2)>,
    marks: Vec<(String, V2)>,
    people: Vec<Person>,
    up: Vec<Flight>,
    pub down: Vec<Flight>,
    chart: Option<Chart>,
    /// What the Atlas has told of its walls.
    pub inner: Inner,
    /// What one bumps into beside its things: the bodies of the Atlas's models.
    bodies: Vec<Solid>,
    /// The steps that one walks up, and the hole between this floor and another one.
    pub steps: Vec<Step>,
    pub wells: Vec<Well>,
    pub dice: Dice,
}

impl Storey {
    /// An empty floor with four corners, this far from where it really is.
    pub fn new(base: Thing, away: V2, finish: Finish, dice: Dice) -> Storey {
        Storey {
            base,
            round: false,
            away,
            finish,
            source: base.source,
            things: vec![],
            taken: vec![],
            marks: vec![],
            people: vec![],
            up: vec![],
            down: vec![],
            chart: None,
            inner: Inner::default(),
            bodies: vec![],
            steps: vec![],
            wells: vec![],
            dice,
        }
    }

    pub fn at(&self, [u, v]: V2) -> V2 {
        let [x, z] = self.way([u, v]);
        [self.base.x + x, self.base.z + z]
    }

    fn way(&self, [u, v]: V2) -> V2 {
        let (s, c) = self.base.turn.sin_cos();
        [u * c - v * s, u * s + v * c]
    }

    pub fn yaw(&self, way: V2) -> f32 {
        let [x, z] = self.way(way);
        x.atan2(-z)
    }

    /// Stands something up without asking whether there is room.
    pub fn stand(&mut self, stand: Stand, m: V2, size: [f32; 3], to: To) {
        self.stand_of(stand, m, size, to, self.source);
    }

    /// The same for something that has a line of its own in the Atlas.
    pub fn stand_of(
        &mut self,
        stand: Stand,
        m: V2,
        [w, d, high]: [f32; 3],
        to: To,
        source: SourceId,
    ) {
        let [x, z] = self.at(m);
        self.things.push(Thing {
            stand,
            x,
            z,
            w,
            d,
            turn: self.base.turn + to.turn(),
            high,
            source,
            lot: None,
        });
    }

    /// The same for something that looks any way.
    pub fn stand_to(&mut self, stand: Stand, m: V2, size: [f32; 3], looks: V2, source: SourceId) {
        self.stand_of(stand, m, size, To::Front, source);
        if let Some(t) = self.things.last_mut() {
            t.turn = self.base.turn + looks[0].atan2(-looks[1]);
        }
    }

    /// Takes something that already knows where it stands, with what one bumps into.
    pub fn lay(&mut self, t: Thing, bodies: &[Solid]) {
        self.things.push(t);
        self.bodies.extend(bodies);
    }

    /// Keeps what a piece of a room's shell looks like, and says its number.
    pub fn face(&mut self, face: Face) -> u16 {
        self.inner.faces.push(face);
        self.inner.faces.len() as u16 - 1
    }

    /// Takes this engine's own lamps away.
    fn no_lamps(&mut self) {
        for t in &mut self.things {
            if let Stand::Slab { lamps, .. } = &mut t.stand {
                *lamps = false;
            }
        }
    }

    pub fn keep_free(&mut self, m: V2, half: V2) {
        self.taken.push((m, half));
    }

    /// Is there room for something here?
    pub fn fits(&self, m: V2, half: V2) -> bool {
        let (w, d) = (self.base.w / 2.0 + 0.01, self.base.d / 2.0 + 0.01);
        let within = if self.round {
            (m[0].abs() + half[0]).hypot(m[1].abs() + half[1]) < w
        } else {
            m[0].abs() + half[0] < w && m[1].abs() + half[1] < d
        };
        let meets = |(o, size): &(V2, V2)| {
            (o[0] - m[0]).abs() < size[0] + half[0] && (o[1] - m[1]).abs() < size[1] + half[1]
        };
        within && !self.taken.iter().any(meets)
    }

    /// Puts a piece of furniture where there is room for it, and says whether there was.
    pub fn put(&mut self, what: Furniture, m: V2, size: [f32; 3], to: To) -> bool {
        let half = to.reach(size[0], size[1]);
        if !self.fits(m, half) {
            return false;
        }
        if what != Furniture::Rug {
            self.taken.push((m, half));
        }
        self.stand(Stand::Furniture(what), m, size, to);
        true
    }

    pub fn person(&mut self, m: V2, to: To) {
        if !self.fits(m, [0.2, 0.2]) {
            return;
        }
        self.keep_free(m, [0.3, 0.3]);
        let person = Person {
            at: self.at(m),
            way: self.way(to.way()),
            look: (self.dice.roll() * f32::from(LOOKS)) as u8,
            step: false,
            stays: true,
            build: Build::default(),
        };
        self.people.push(person);
    }

    fn mark(&mut self, name: &str, m: V2) {
        let at = self.at(m);
        self.marks.push((name.into(), at));
    }

    /// A desk with somebody behind it, and shelves behind them when there is a wall.
    fn desk(&mut self, m: V2, to: To, long: f32, shelf: bool) -> bool {
        if !self.put(Furniture::Counter, m, [long, 0.7, 1.05], to) {
            return false;
        }
        let back = |far: f32| {
            let [u, v] = to.way();
            [m[0] - u * far, m[1] - v * far]
        };
        self.person(back(0.85), to);
        let half = to.reach(long, 0.9);
        self.keep_free(back(0.85), half);
        if shelf {
            self.put(Furniture::Shelf, back(1.6), [long, 0.4, 2.55], to);
        }
        true
    }

    /// Tables with stools in an oblong from one corner to the other, with some people at them.
    pub fn tables(&mut self, [u0, v0, u1, v1]: [f32; 4], most: usize, guests: f32) {
        const APART: f32 = 2.9;
        let across = ((u1 - u0) / APART).floor().max(1.0);
        let down = ((v1 - v0) / 2.4).floor().max(1.0);
        let mut count = 0;
        for j in 0..down as i32 {
            for i in 0..across as i32 {
                let m = [
                    u0 + (i as f32 + 0.5) / across * (u1 - u0),
                    v0 + (j as f32 + 0.5) / down * (v1 - v0),
                ];
                if count >= most || !self.fits(m, [1.6, 0.9]) {
                    continue;
                }
                self.put(Furniture::Table, m, [1.2, 0.9, 0.78], To::Front);
                count += 1;
                for side in [-0.85, 0.85] {
                    let stool = [m[0] + side, m[1]];
                    self.put(Furniture::Stool, stool, [0.38, 0.38, 0.46], To::Front);
                }
                if self.dice.chance(guests) {
                    self.person([m[0], m[1] + 0.8], To::Front);
                }
                self.keep_free(m, [1.5, 0.85]);
            }
        }
    }

    /// Shelves along a line, as many as fit.
    fn shelves(&mut self, from: V2, to: V2, looks: To) {
        const LONG: f32 = 1.8;
        let d = [to[0] - from[0], to[1] - from[1]];
        let far = d[0].hypot(d[1]).max(0.01);
        let mut along = LONG / 2.0;
        while along + LONG / 2.0 <= far {
            let m = [from[0] + d[0] / far * along, from[1] + d[1] / far * along];
            self.put(Furniture::Shelf, m, [LONG, 0.4, 2.55], looks);
            along += LONG + 0.1;
        }
    }

    /// The floor, the ceiling and the outer walls. `doors` are how far along the wall they are, to the right or to the
    /// back; each moves to the middle of its bay, and that is what comes back.
    fn shell(&mut self, doors: &[(To, f32)]) -> Vec<(To, V2)> {
        let (w, d, high) = (self.base.w, self.base.d, self.base.high);
        let finish = self.finish;
        let round = self.round;
        self.stand(
            Stand::Slab {
                finish,
                round,
                lamps: true,
            },
            [0.0; 2],
            [w, d, high],
            To::Front,
        );
        let mut found = vec![];
        if round {
            // One door, in the front, before the round wall.
            for (to, _) in doors {
                let m = [0.0, -d / 2.0 + 0.12];
                let door = Stand::Panel(finish, Bay::Door);
                self.stand(door, m, [2.4, 0.1, high], To::Back);
                self.keep_free([0.0, -d / 2.0 + 1.3], [0.9, 1.3]);
                found.push((*to, [0.0, -d / 2.0]));
            }
            return found;
        }
        for (side, long, out) in [
            (To::Front, w, d / 2.0),
            (To::Right, d, w / 2.0),
            (To::Back, w, d / 2.0),
            (To::Left, d, w / 2.0),
        ] {
            let mut bays = (long / BAY).round().max(1.0);
            // A door in the middle needs a bay in the middle.
            let central = doors.iter().any(|(to, at)| *to == side && at.abs() < 0.01);
            if central && bays % 2.0 == 0.0 {
                bays += 1.0;
            }
            let wide = long / bays;
            for k in 0..bays as i32 {
                let along = (k as f32 + 0.5) * wide - long / 2.0;
                let m = |far: f32| match side {
                    To::Front => [along, -far],
                    To::Back => [along, far],
                    To::Right => [far, along],
                    To::Left => [-far, along],
                };
                let here = |(to, at): &&(To, f32)| *to == side && (at - along).abs() <= wide / 2.0;
                let door = doors.iter().find(here).is_some();
                let bay = if door { Bay::Door } else { Bay::Window };
                // Its front looks into the room.
                let inward = side.back();
                let panel = Stand::Panel(finish, bay);
                self.stand(panel, m(out + 0.05), [wide, 0.1, high], inward);
                if door {
                    let half = inward.reach(1.8, 2.6);
                    self.keep_free(m(out - 1.3), half);
                    found.push((side, m(out)));
                }
            }
        }
        found
    }

    /// A flight of stairs, with its foot in front. `rises` when it goes up from here.
    pub fn flight(&mut self, m: V2, [w, d]: V2, to: To, rises: bool) {
        let finish = self.finish;
        let stairs = Stand::Flight { up: rises, finish };
        self.stand(stairs, m, [w, d, self.base.high], to);
        self.keep_free(m, to.reach(w, d));
        let front = |far: f32| {
            let [u, v] = to.way();
            [m[0] + u * (d / 2.0 + far), m[1] + v * (d / 2.0 + far)]
        };
        self.keep_free(front(0.9), to.reach(w, 1.8));
        let flight = Flight {
            line: self.at(front(-0.35)),
            into: self.way(to.way().map(|v| -v)),
            half: w / 2.0,
            stand: (self.at(front(1.1)), self.yaw(to.way())),
        };
        if rises {
            self.up.push(flight);
        } else {
            self.down.push(flight);
        }
    }

    pub fn done(self, id: String, name: String, kind: String) -> Room {
        let base = &self.base;
        Room {
            id,
            name,
            kind,
            solids: Solids::with(&self.things, &self.bodies),
            inner: self.inner,
            steps: self.steps,
            wells: self.wells,
            people: self.people,
            marks: self.marks,
            away: self.away,
            chart: self.chart,
            up: None,
            round: self.round,
            outside: None,
            house: Thing {
                w: base.w + 2.0 * WALL,
                d: base.d + 2.0 * WALL,
                ..self.base
            },
            things: self.things,
        }
    }
}

/// A door of a building from the street: the middle of it, and the way out of it.
type Doorway = (V2, V2);

/// What all the floors of one building have in common.
struct Building<'a> {
    spot: &'a Mark,
    /// The solid thing one sees from outside, with how large it is inside.
    base: Thing,
    round: bool,
    finish: Finish,
    /// Its doors: which wall, how far along it, and where that is outside.
    doors: Vec<(To, f32, Doorway)>,
    name: String,
    roof: Option<Roof>,
    /// How much higher every floor is than the one below it, where the Atlas has no measure of its own for that.
    storey: f32,
}

/// Where one steps out of a building high over the street, and looks over the town (`lookouts.rs` has more of them).
struct Roof {
    /// The number of the floor one gets there from, by a door in its front. The top floor has stairs instead.
    floor: Option<i32>,
    /// How high it is, how wide it is, and how wide the building is that goes on in the middle of it.
    up: f32,
    wide: f32,
    core: f32,
}

impl Roof {
    fn of(t: &Thing, [up, wide, core]: [f32; 3], floor: Option<i32>) -> Option<Roof> {
        Some(Roof {
            floor,
            up: t.high * up + STONES,
            wide: t.w * wide,
            core: t.w * core,
        })
    }

    /// The way out onto it from a floor, the way back, and the floor in the open itself. `window` is where one climbs
    /// out on a floor whose walls the Atlas has told.
    fn open(
        &self,
        r: &mut Raising<'_>,
        b: &Building<'_>,
        s: &Storey,
        away: V2,
        window: Option<V2>,
    ) -> Room {
        // A tower's front looks at the castle's roof, and its back over the town.
        let side = if b.round { To::Back } else { To::Front };
        let front = s.way(side.way());
        let at = |far: f32| {
            let [x, z] = front.map(|v| v * far);
            [b.base.x + away[0] + x, b.base.z + away[1] + z]
        };
        let back = front.map(|v| -v);
        let mut source = r.source_of(s.source);
        source.rule = Some("one may step out here and look over the town");
        let source = r.add_source(source);
        let flight = s.up.last().copied();
        let ([out, inn], hours, way) = if let Some(spot) = window {
            let on = |far: f32| {
                let back = s.way(To::Back.way());
                [0, 1].map(|i| spot[i] + back[i] * far)
            };
            // Whoever comes up the stairs passes there, so the line is where only those come who go up to the wall.
            let line = Flight {
                line: on(0.42),
                into: s.way(To::Front.way()),
                half: 0.2,
                stand: (on(1.3), s.yaw(To::Back.way())),
            };
            (["lookout", "lookout-down"], CLIMB, line)
        } else if let (None, Some(flight)) = (self.floor, flight) {
            (["lookout", "lookout-down"], CLIMB, flight)
        } else {
            let door = [0.0, -b.base.d / 2.0];
            let line = Flight {
                line: s.at([door[0], door[1] + 0.6]),
                into: front,
                half: 1.0,
                stand: (s.at([door[0], door[1] + 1.6]), s.yaw(To::Back.way())),
            };
            (["terrace", "terrace-in"], 0.0, line)
        };
        let edge = self.wide / 2.0 - WALL - BODY - 0.3;
        r.passages.push(Passage {
            kind: out,
            name: b.name.clone(),
            at: way.line,
            way: way.into,
            half: way.half,
            to: (at(edge), front[0].atan2(-front[1])),
            hours,
            source,
        });
        r.passages.push(Passage {
            kind: inn,
            name: b.name.clone(),
            at: at(self.core / 2.0 + BODY + 0.15),
            way: back,
            half: 0.8,
            to: way.stand,
            hours,
            source,
        });
        let round = b.round;
        let beside = |wide: f32| Thing {
            stand: if round {
                Stand::CastleTower
            } else {
                Stand::Palace
            },
            x: b.base.x + away[0],
            z: b.base.z + away[1],
            w: wide,
            d: wide,
            source,
            ..b.base
        };
        Room {
            id: format!("{}/{}/roof", b.spot.id, s.source),
            name: b.name.clone(),
            kind: "roof".into(),
            things: vec![],
            people: vec![],
            marks: vec![],
            away,
            up: Some(self.up),
            chart: None,
            inner: Inner::default(),
            steps: vec![],
            wells: vec![],
            round,
            solids: Solids::new(&[beside(self.core)]),
            outside: None,
            house: beside(self.wide),
        }
    }
}

/// Opens every great building of a town that the Atlas has the inside of.
pub(crate) fn open(r: &mut Raising<'_>, spots: &[Mark]) -> Vec<Room> {
    let mut out: Vec<Room> = vec![];
    let behind = |s: &Mark| r.sides.behind(&r.layout.id, &s.id).is_some();
    if !spots.iter().any(behind) {
        return out;
    }
    let solids = r.solids();
    for spot in spots {
        let Some(side) = r.sides.behind(&r.layout.id, &spot.id) else {
            continue;
        };
        let find = |stand: Stand| {
            let mut things = r.things.iter();
            things
                .find(|t| t.stand == stand && t.source == spot.source)
                .copied()
        };
        let own = |t: &Thing, u: f32, v: f32| {
            let (s, c) = t.turn.sin_cos();
            [t.x + u * c - v * s, t.z + u * s + v * c]
        };
        let doorway = |t: &Thing, to: To, along: f32| -> Doorway {
            let [u, v] = to.way();
            let out = if u == 0.0 { t.d / 2.0 } else { t.w / 2.0 };
            let m = own(t, u * out + v.abs() * along, v * out + u.abs() * along);
            let far = own(
                t,
                u * (out + 1.0) + v.abs() * along,
                v * (out + 1.0) + u.abs() * along,
            );
            (m, [far[0] - m[0], far[1] - m[1]])
        };
        let within = |t: &Thing, high: f32| Thing {
            w: t.w - 2.0 * WALL,
            d: t.d - 2.0 * WALL,
            high,
            ..*t
        };
        let all = [To::Front, To::Right, To::Back, To::Left];
        let name = spot.name.clone();
        let mut buildings: Vec<(Building<'_>, Side)> = vec![];
        if let Some(t) = find(Stand::Embassy) {
            let building = Building {
                spot,
                base: within(&t, 3.0),
                round: false,
                finish: Finish::Black,
                doors: vec![(To::Front, 0.0, doorway(&t, To::Front, 0.0))],
                name,
                roof: None,
                storey: 3.2,
            };
            buildings.push((building, side.clone()));
        } else if let Some(t) = find(Stand::Palace) {
            let building = Building {
                spot,
                base: within(&t, 3.4),
                round: false,
                finish: Finish::Black,
                doors: all.map(|to| (to, 0.0, doorway(&t, to, 0.0))).into(),
                name,
                // It lies over the third floor. What is higher up is for staff.
                roof: Roof::of(&t, TERRACE, Some(3)),
                storey: 3.6,
            };
            buildings.push((building, side.clone()));
        } else if let (Some(t), Some(tower)) = (find(Stand::BrickCastle), find(Stand::BrickTower)) {
            let building = Building {
                spot,
                base: within(&t, 3.4),
                round: false,
                finish: Finish::Brick,
                doors: vec![(To::Front, 0.0, doorway(&tower, To::Front, 0.0))],
                name,
                roof: None,
                storey: 3.6,
            };
            buildings.push((building, side.clone()));
        } else if let Some(t) = find(Stand::CastleHouse) {
            buildings = castle(r, spot, side, &t, &doorway, &within);
        }
        for (building, side) in buildings {
            let first = out.len();
            let rooms = raise(r, &solids, &building, &side, first);
            out.extend(rooms);
        }
    }
    out
}

/// Sanbi Castle: the house, and the three towers, through the doors that the plan of its grounds has.
fn castle<'a>(
    r: &Raising<'_>,
    spot: &'a Mark,
    grounds: &Side,
    house: &Thing,
    doorway: &dyn Fn(&Thing, To, f32) -> Doorway,
    within: &dyn Fn(&Thing, f32) -> Thing,
) -> Vec<(Building<'a>, Side)> {
    let mut doors = vec![];
    for to in [To::Front, To::Back] {
        for part in DOORS {
            let bays = (house.w / BAY).round();
            let along = (((part * bays).floor() + 0.5) / bays - 0.5) * house.w;
            doors.push((to, along, doorway(house, to, along)));
        }
    }
    let scale = Scale::of(r.sides);
    let mut out = vec![];
    let ways = r.sides.doors.iter().filter(|d| d.view == grounds.id);
    for door in ways {
        let Some(side) = r.sides.side(&door.to) else {
            continue;
        };
        if side.side == "floor" && out.is_empty() {
            let building = Building {
                spot,
                base: within(house, scale.storey - 0.2),
                round: false,
                finish: Finish::White,
                doors: doors.clone(),
                name: spot.name.clone(),
                roof: None,
                storey: scale.storey,
            };
            out.push((building, side.clone()));
        }
        if side.side == "tower" {
            // The towers stand in a row, as on the plan, where the house has its middle at 320.
            let x = house.x + (door.at.map_or(320.0, |a| a[0]) - 320.0) * scale.unit;
            let towers = r.things.iter().filter(|t| t.stand == Stand::CastleTower);
            let near = |t: &&Thing| (t.x - x).abs();
            let Some(t) = towers.min_by(|a, b| near(a).total_cmp(&near(b))) else {
                continue;
            };
            // As wide inside as its plan, where the Atlas says how large that is.
            let mut base = within(t, scale.storey - 0.4);
            if let Some(unit) = r.sides.metres_per_unit(&side.id) {
                let plan = r.sides.rooms.iter().filter(|c| c.view == side.id);
                let ends = plan
                    .flat_map(|c| &c.area)
                    .fold([f32::MAX, f32::MIN], |a, p| {
                        [a[0].min(p[0]), a[1].max(p[0])]
                    });
                if ends[1] > ends[0] {
                    (base.w, base.d) = ((ends[1] - ends[0]) * unit, (ends[1] - ends[0]) * unit);
                }
            }
            let building = Building {
                spot,
                base,
                round: true,
                finish: Finish::White,
                doors: vec![(To::Front, 0.0, doorway(t, To::Front, 0.0))],
                name: door.name.clone().unwrap_or_else(|| spot.name.clone()),
                roof: Roof::of(t, TOWER_WALK, None),
                storey: scale.storey,
            };
            out.push((building, side.clone()));
        }
    }
    out
}

/// A floor of the Atlas: cut open, or from above.
enum Level<'a> {
    Cut(&'a Floor, [f32; 2]),
    Plan(&'a Side),
}

/// Raises all the floors of one building that one may go to, and joins them.
fn raise(
    r: &mut Raising<'_>,
    solids: &Solids,
    b: &Building<'_>,
    side: &Side,
    first: usize,
) -> Vec<Room> {
    let sides = r.sides;
    let mut levels: Vec<Level<'_>> = vec![];
    let mut floors: Vec<&Floor> = sides.floors.iter().filter(|f| f.view == side.id).collect();
    if floors.is_empty() {
        // From the first floor up its stairs, one plan after the other.
        let mut next = Some(side);
        while let Some(at) = next {
            levels.push(Level::Plan(at));
            let up = |d: &&atlas::Door| d.view == at.id && d.id == "up";
            next = sides.doors.iter().find(up).and_then(|d| sides.side(&d.to));
        }
    } else {
        floors.sort_by_key(|f| f.n);
        let open = |f: &&Floor| {
            f.n >= 1 && !matches!(f.access.as_deref(), Some("staff" | "closed" | "danger"))
        };
        let wide = floors.iter().find(|f| f.n == 1).map_or([0.0, 1.0], |f| f.x);
        levels.extend(floors.into_iter().filter(open).map(|f| Level::Cut(f, wide)));
    }
    let count = levels.len();
    let plans: Vec<&str> = levels
        .iter()
        .filter_map(|l| match l {
            Level::Plan(s) => Some(s.id.as_str()),
            Level::Cut(..) => None,
        })
        .collect();
    let outlines = sides.rooms.iter();
    let outlines = outlines.filter(|c| plans.contains(&c.view.as_str()));
    let outlines: Vec<&Vec<V2>> = outlines.map(|c| &c.area).collect();
    let far = r.ground.w as f32 * r.ground.cell + 400.0;
    let mut storeys: Vec<(Storey, String)> = vec![];
    let mut roofs = vec![];
    for (n, level) in levels.iter().enumerate() {
        let (name, line, words, view) = match level {
            Level::Cut(f, _) => (f.name.clone(), f.line, &f.source, &f.view),
            Level::Plan(s) => {
                let name = s.name.clone().unwrap_or_else(|| b.name.clone());
                (name, s.line, &s.source, &s.id)
            }
        };
        let source = r.add_source(Source {
            part: None,
            item: view.clone(),
            label: format!("{name} ({})", b.name),
            origin: atlas::Origin {
                line,
                basis: String::new(),
                source: words.clone(),
            },
            rule: Some("what stands in it, and how deep in the room"),
            file: Some("drafts/sides.json".into()),
        });
        // The ground floor lies in its building, the others beside the town.
        let away = if n == 0 {
            [0.0; 2]
        } else {
            // In rows of eight, and not in one line: 50 kilometres from the middle of the town a number has steps of 4
            // millimetres, and a painting shines through its own frame.
            const APART: f32 = 500.0;
            let (row, place) = ((first + n) / 8, (first + n) % 8);
            [far + row as f32 * APART, (place as f32 - 4.0) * APART]
        };
        let base = Thing {
            x: b.base.x + away[0],
            z: b.base.z + away[1],
            source,
            ..b.base
        };
        let dice = r.dice(&format!("{}/{view}/{n}", b.spot.id));
        let mut storey = Storey {
            round: b.round,
            ..Storey::new(base, away, b.finish, dice)
        };
        let last = n + 1 == count;
        let roof = b.roof.as_ref().filter(|roof| match (roof.floor, level) {
            (None, _) => last,
            (Some(k), Level::Cut(f, _)) => i64::from(k) == i64::from(f.n),
            _ => false,
        });
        let doors: Vec<(To, f32)> = match (n, roof) {
            (0, _) => b.doors.iter().map(|(to, along, _)| (*to, *along)).collect(),
            (_, Some(Roof { floor: Some(_), .. })) => vec![(To::Front, 0.0)],
            _ => vec![],
        };
        let country = r.country;
        let told = match level {
            Level::Plan(s) => country.things.get(&s.id).filter(|t| told::has(Some(t))),
            Level::Cut(..) => None,
        };
        let lookout = roof.is_some_and(|roof| roof.floor.is_none()) && b.round;
        let told_things = told;
        let mut found = match told {
            // Its walls come with its plan.
            Some(_) => vec![],
            None => storey.shell(&doors),
        };
        let (up, down) = (!last || roof.is_some(), n > 0);
        match level {
            Level::Cut(f, wide) => {
                storey.chart = Some(chart::of_cut(&base, f, *wide));
                cut(&mut storey, sides, f, *wide, up, down);
            }
            Level::Plan(s) => {
                let rooms: Vec<&Chamber> = sides.rooms.iter().filter(|c| c.view == s.id).collect();
                let areas = rooms.iter().map(|c| (c.id.clone(), c.area.clone()));
                storey.chart = chart::of_plan(&s.id, &base, areas.collect(), &outlines);
                if let (Some(told), Some(chart)) = (told, storey.chart.clone()) {
                    found = told::shell(r, &mut storey, told, &chart, &rooms, &name);
                }
                let things = country.things.get(&s.id);
                let told = things.map_or(&[][..], |t| &t.told);
                // Where the Atlas has stairs of its own, this engine's stay away.
                let stairs = |view: &str| {
                    let all = country.things.get(view).map_or(&[][..], |t| &t.things);
                    all.iter().any(|t| t.climbs && t.model.is_some())
                };
                let own = |view: Option<&str>| view.is_none_or(|v| !stairs(v));
                let up = up && own(Some(&s.id)) && !(lookout && told_things.is_some());
                let under = told_things.and_then(|t| t.holes.first());
                let down = down && own(under.map(|g| g.below.view.as_str()));
                plan(&mut storey, sides, s, up, down, told);
                let all = furniture::on(things, &s.id);
                for p in &all {
                    let chart = storey.chart.as_ref();
                    if let Some(mut t) = chart.and_then(|c| furniture::piece(r, p, &all, c, &name))
                        && !told::stand(r, &mut storey, p, &t, &s.id)
                    {
                        told::hang(r, &mut t, p, &s.id);
                        storey.things.push(t);
                    }
                }
            }
        }
        if let Some(roof) = roof {
            // Beside the town, on the other side than the floors.
            let away = [-(far + (first + n) as f32 * 60.0), 0.0];
            let way = told_things.filter(|_| lookout).and(storey.chart.as_ref());
            let way = way.map(|c| c.spot(BY_THE_WINDOW));
            roofs.push(roof.open(r, b, &storey, away, way));
        }
        // Only the ground floor has doors to the street.
        for (to, m) in found.into_iter().filter(|_| n == 0) {
            let outside = b.doors.iter().filter(|d| d.0 == to);
            let near = |d: &&(To, f32, Doorway)| (d.1 - along_of(to, m)).abs();
            let Some((_, _, door)) = outside.min_by(|a, b| near(a).total_cmp(&near(b))) else {
                continue;
            };
            join_street(r, solids, &storey, to, m, *door, (&b.name, first));
        }
        storeys.push((storey, name));
    }
    for n in 1..storeys.len() {
        if let (Level::Plan(under), Level::Plan(over)) = (&levels[n - 1], &levels[n])
            && told::above(r, &under.id).is_some_and(|(view, _)| view == over.id)
        {
            let rise = sides.storey(&under.id).unwrap_or(b.storey);
            let (low, high) = storeys.split_at_mut(n);
            join(&mut low[n - 1].0, &mut high[0].0, r, first + n, rise);
        }
        let (low, high) = (&storeys[n - 1], &storeys[n]);
        for (from, to, kind, name) in [
            (&low.0.up, &high.0.down, "stairs-up", &high.1),
            (&high.0.down, &low.0.up, "stairs-down", &low.1),
        ] {
            for (k, flight) in from.iter().enumerate() {
                let Some(there) = to.get(k).or(to.first()) else {
                    continue;
                };
                let source = if kind == "stairs-up" {
                    low.0.source
                } else {
                    high.0.source
                };
                r.passages.push(Passage {
                    kind,
                    name: name.clone(),
                    at: flight.line,
                    way: flight.into,
                    half: flight.half,
                    to: there.stand,
                    hours: CLIMB,
                    source,
                });
            }
        }
    }
    let rooms = storeys.into_iter().enumerate().map(|(n, (storey, name))| {
        let id = match &levels[n] {
            Level::Cut(f, _) => format!("{}/{}", b.spot.id, f.n),
            Level::Plan(s) => format!("{}/{}", b.spot.id, s.id),
        };
        storey.done(id, name, "inside".into())
    });
    rooms.chain(roofs).collect()
}

/// Joins two floors where the upper one has a hole, over stairs that one walks up. `n` is the upper one's number.
fn join(low: &mut Storey, high: &mut Storey, r: &Raising<'_>, n: usize, rise: f32) {
    let (Some(chart), Some(above)) = (&low.chart, &high.chart) else {
        return;
    };
    let Some((_, gap)) = told::above(r, &chart.view) else {
        return;
    };
    let hole = |c: &Chart| -> Vec<V2> {
        let corners = gap.area.iter();
        corners.map(|p| c.spot(p.map(f64::from))).collect()
    };
    let shift = [0, 1].map(|i| high.away[i] - low.away[i]);
    let back = shift.map(|v| -v);
    let (under, over) = (hole(chart), hole(above));
    // The railing around the hole belongs to the stairs, and stands on the floor over them.
    let railing = low.steps.iter().filter(|s| s.up[0] > rise - 0.05);
    // It is as high there as it is, and somebody on the next flight up goes past it.
    let railing = railing.map(|s| Step {
        solid: s.solid.moved(shift),
        up: s.up.map(|v| v - rise),
        thin: true,
    });
    high.steps.extend(railing.collect::<Vec<_>>());
    low.wells.push(Well {
        hole: under,
        other: n,
        shift,
        rise,
    });
    high.wells.push(Well {
        hole: over,
        other: n - 1,
        shift: back,
        rise: -rise,
    });
}

fn along_of(to: To, m: V2) -> f32 {
    match to {
        To::Front | To::Back => m[0],
        To::Right | To::Left => m[1],
    }
}

/// The front door, from the street and from inside.
fn join_street(
    r: &mut Raising<'_>,
    solids: &Solids,
    s: &Storey,
    to: To,
    m: V2,
    (door, out): Doorway,
    (name, room): (&str, usize),
) {
    let step = |far: f32| [door[0] + out[0] * far, door[1] + out[1] * far];
    // Where one stands outside: past whatever the walls have in front of them.
    let free = |far: f32| {
        let p = step(far);
        solids.clear(p, BODY) && r.ground.at(p[0], p[1]).walkable()
    };
    let Some(line) = (3..12).map(|k| k as f32 * 0.25).find(|f| free(*f)) else {
        return;
    };
    if !free(line + 1.2) {
        return;
    }
    let inward = to.way().map(|v| -v);
    let inner = |far: f32| s.at([m[0] + inward[0] * far, m[1] + inward[1] * far]);
    // As far in as nothing stands in the way.
    let furniture = Solids::with(&s.things, &s.bodies);
    let free = |far: &f32| furniture.clear(inner(*far), BODY);
    let stand = [1.6, 1.4, 1.2, 1.0].into_iter().find(free).unwrap_or(1.6);
    // Outside, what the walls have in front of them is a part of the way to it.
    let street = DoorSide {
        at: step((line - BODY).max(0.0)),
        half: match s.finish {
            Finish::Black => 2.1,
            Finish::Brick => 1.8,
            _ => 1.3,
        },
        stand: (step(line + 1.2), out[0].atan2(-out[1])),
    };
    let within = DoorSide {
        at: inner(0.0),
        half: 1.0,
        stand: (inner(stand), s.yaw(inward)),
    };
    r.doors.push(Door {
        way: Way::Front,
        name: name.into(),
        room,
        sides: [street, within],
        into: out.map(|v| -v),
        high: 3.0,
        open: 0.0,
        to: 0.0,
        source: s.source,
    });
}

/// A floor of a building that is cut open: the Atlas says what stands on it and how far to the right.
fn cut(s: &mut Storey, sides: &atlas::Sides, floor: &Floor, wide: [f32; 2], up: bool, down: bool) {
    let (w, d, high) = (s.base.w, s.base.d, s.base.high);
    let (back, right) = (d / 2.0, w / 2.0);
    let middle = (wide[0] + wide[1]) / 2.0;
    let place = |x: f32| (x - middle) / (wide[1] - wide[0]) * w;
    let wall = |s: &mut Storey, m: V2, long: f32, to: To| {
        let panel = Stand::Panel(s.finish, Bay::Plain);
        s.stand(panel, m, [long, THIN, high], to);
        s.keep_free(m, to.reach(long, THIN));
    };
    if s.finish == Finish::Black {
        // The stairs are "right in the middle", "like a spiral shape, but with hard corners" (the World Lore, City.md).
        const HALF: f32 = 2.2;
        for u in [-HALF, 0.0, HALF] {
            wall(s, [u, 0.0], 2.0 * HALF, To::Right);
        }
        wall(s, [0.0, HALF], 2.0 * HALF, To::Front);
        // Pillars in a hall as wide as the palace's.
        if w > 26.0 {
            for (i, j) in (0..16).map(|k| (k % 4, k / 4)) {
                let m = [i, j].map(|n| (n as f32 - 1.5) * w / 4.0);
                let pillar = Stand::Panel(s.finish, Bay::Plain);
                s.stand(pillar, m, [1.1, 1.1, high], To::Front);
                s.keep_free(m, [0.6, 0.6]);
            }
            s.put(
                Furniture::Rug,
                [0.0, -back * 0.55],
                [3.0, back * 0.7, 0.02],
                To::Front,
            );
        }
        for (u, there, rises) in [(-HALF / 2.0, up, true), (HALF / 2.0, down, false)] {
            if there {
                let size = [HALF - THIN, 2.0 * HALF - THIN];
                s.flight([u, 0.0], size, To::Front, rises);
            } else {
                wall(s, [u, -HALF + THIN / 2.0], HALF, To::Front);
            }
        }
    } else {
        // On the left, one flight beside the other.
        for (v, there, rises) in [(back - 1.1, up, true), (-back + 1.1, down, false)] {
            if there {
                s.flight([-right + 2.6, v], [2.0, 5.0], To::Right, rises);
            }
        }
    }
    let dots = sides.points.iter().filter(|p| p.view == floor.view);
    let dots = dots.filter(|p| (p.at[1] - floor.y).abs() < 2.0 && p.kind == "landmark");
    for dot in dots {
        let u = place(dot.at[0]);
        let name = dot.name.as_deref().unwrap_or(&dot.id);
        let side = if u < 0.0 { To::Right } else { To::Left };
        let wall_side = if u < 0.0 { -right } else { right };
        let near_wall = u.abs() > right * 0.55;
        // A desk stands at the wall on its side of the floor when it is near one, and else at the back.
        let desk = |s: &mut Storey, long: f32| {
            let m = if near_wall {
                [wall_side - wall_side.signum() * 2.0, back * 0.25]
            } else {
                [u, back - 2.0]
            };
            let to = if near_wall { side } else { To::Front };
            s.desk(m, to, long, true);
            m
        };
        let m = match dot.id.as_str() {
            "quest-boards" | "treaty" => {
                let (what, long) = if dot.id == "treaty" {
                    (Furniture::Blackboard, 4.2)
                } else {
                    (Furniture::Quests, 3.0)
                };
                let m = [u, back - 0.08];
                s.put(what, m, [long, 0.12, 2.5], To::Front);
                s.keep_free([u, back - 0.8], [long / 2.0, 0.7]);
                s.person([u - 0.6, back - 1.8], To::Back);
                [u, back - 1.2]
            }
            "lounge" => {
                let [u0, u1] = [2.6, right - 0.4];
                s.tables([u0, -back + 0.6, u1, back - 3.0], 16, 0.6);
                [u, -back * 0.3]
            }
            "library" => {
                for k in 0..3 {
                    let v = back - 1.0 - k as f32 * 2.0;
                    let long = right * 0.42;
                    s.shelves([u - long / 2.0, v], [u + long / 2.0, v], To::Front);
                }
                [u, back - 2.0]
            }
            "contract-room" => {
                let table = [u, back * 0.35];
                s.put(Furniture::Rug, table, [4.6, 3.6, 0.02], To::Front);
                s.tables([u - 1.5, table[1] - 1.2, u + 1.5, table[1] + 1.2], 1, 1.0);
                s.put(
                    Furniture::Blackboard,
                    [u, back - 0.08],
                    [3.0, 0.12, 2.5],
                    To::Front,
                );
                table
            }
            "administration" | "offices" => {
                for v in [-0.55, 0.0, 0.55] {
                    let m = [wall_side - wall_side.signum() * 2.0, back * v];
                    s.desk(m, side, 1.8, true);
                }
                [wall_side - wall_side.signum() * 3.0, 0.0]
            }
            "winga-mail" => {
                s.shelves([-right + 0.4, back - 0.25], [-2.4, back - 0.25], To::Front);
                let m = [u, back - 2.2];
                s.desk(m, To::Front, 3.2, false);
                for k in 0..5 {
                    let v = -back + 1.0 + k as f32 * 1.4;
                    let crate_at = [-right + 0.6, v];
                    s.put(Furniture::Crate, crate_at, [0.8, 0.8, 0.8], To::Right);
                }
                m
            }
            "fireplace" => {
                let m = [u, back - 0.4];
                s.put(Furniture::Hearth, m, [3.0, 0.8, high], To::Front);
                s.put(Furniture::Rug, [u, back - 2.4], [3.6, 2.6, 0.02], To::Front);
                s.keep_free([u, back - 1.6], [1.5, 0.8]);
                [u, back - 1.8]
            }
            "bar" => {
                let m = [u, back - 2.0];
                s.desk(m, To::Front, 6.4, true);
                for k in 0..5 {
                    let stool = [u - 2.4 + k as f32 * 1.2, back - 2.8];
                    s.put(Furniture::Stool, stool, [0.38, 0.38, 0.7], To::Front);
                }
                s.tables([4.0, -back + 1.0, right - 0.6, back - 4.0], 8, 0.6);
                m
            }
            "feast-table" => {
                long_table(s, [u, 0.0], (right * 0.8).min(14.0), To::Front);
                [u, -1.6]
            }
            "toilets" => {
                for k in 0..4 {
                    let m = [u - 2.4 + k as f32 * 1.6, back - 0.4];
                    s.put(Furniture::Stool, m, [0.6, 0.6, 0.5], To::Front);
                }
                wall(s, [u, back - 2.2], 4.8, To::Front);
                [u, back - 2.8]
            }
            "courtroom" => {
                s.put(
                    Furniture::Blackboard,
                    [u, back - 0.08],
                    [4.0, 0.12, 2.5],
                    To::Front,
                );
                s.desk([u - 2.2, back - 2.2], To::Front, 3.4, false);
                s.desk([u + 2.2, back - 2.2], To::Front, 3.4, false);
                for k in 0..3 {
                    for side in [-2.0, 2.0] {
                        let bench = [u + side, 0.6 - k as f32 * 1.6];
                        s.put(Furniture::Stool, bench, [3.0, 0.5, 0.46], To::Back);
                    }
                }
                [u, back - 3.4]
            }
            "scientist" => {
                let m = [u, back - 2.0];
                s.desk(m, To::Front, 3.0, true);
                s.shelves([u - 3.0, -back + 0.3], [u + 3.0, -back + 0.3], To::Back);
                m
            }
            "farm-king" | "alcohol-king" => {
                let m = [u, back - 1.4];
                s.put(Furniture::Rug, [u, back - 2.2], [5.0, 4.0, 0.02], To::Front);
                s.put(Furniture::Bed, m, [2.2, 2.0, 0.6], To::Right);
                s.person([u + 1.8, back - 2.6], To::Front);
                for k in 0..4 {
                    let barrel = [u - 1.6 + k as f32 * 1.0, -back + 0.6];
                    s.put(Furniture::Barrel, barrel, [0.8, 0.8, 1.0], To::Front);
                }
                [u, back - 2.8]
            }
            _ => desk(s, 2.8),
        };
        s.mark(name, m);
    }
    // Whoever keeps the door.
    if floor.n == 1 {
        for u in [-2.0, 2.0] {
            s.person([u, -back + 0.6], To::Back);
        }
    }
}

/// One long table with a stool every metre on both sides, along the wall that `to` looks at.
fn long_table(s: &mut Storey, m: V2, long: f32, to: To) {
    let [au, av] = to.reach(1.0, 0.0).map(|v| v * 2.0);
    let half = to.reach(long + 1.2, 4.0);
    s.put(Furniture::Rug, m, [long + 1.6, 4.6, 0.02], to);
    s.put(Furniture::Table, m, [long, 1.4, 0.78], to);
    let count = (long / 1.1).floor() as i32;
    for k in 0..count {
        let along = (k as f32 + 0.5) / count as f32 * long - long / 2.0;
        for side in [-1.0, 1.0] {
            let stool = [m[0] + au * along + av * side, m[1] + av * along + au * side];
            s.put(Furniture::Stool, stool, [0.4, 0.4, 0.46], to);
        }
    }
    for (side, looks) in [(-1.0, 0), (1.0, 1)] {
        let far = (long / 2.0 + 1.1) * side;
        let looks = [To::Right, To::Left, To::Back, To::Front][looks + 2 * usize::from(av > 0.5)];
        s.person([m[0] + au * far, m[1] + av * far], looks);
    }
    s.keep_free(m, half);
}

/// A floor from above: its rooms with their outlines, and where one opens into the next.
fn plan(s: &mut Storey, sides: &atlas::Sides, side: &Side, up: bool, down: bool, told: &[String]) {
    let rooms: Vec<&Chamber> = sides.rooms.iter().filter(|c| c.view == side.id).collect();
    let corners = || rooms.iter().flat_map(|c| c.area.iter().copied());
    let low = corners().fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
    let high = corners().fold([f32::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
    let (w, d) = (s.base.w, s.base.d);
    let scale = [w / (high[0] - low[0]), d / (high[1] - low[1])];
    let middle = [0, 1].map(|i| (low[i] + high[i]) / 2.0);
    let (middle, scale) = s.chart.as_ref().map_or((middle, scale), |c| {
        (c.middle[0], [0, 1].map(|i| c.unit[i].unwrap_or(scale[i])))
    });
    let place = |p: V2| [0, 1].map(|i| (p[i] - middle[i]) * scale[i]);
    let ways: Vec<V2> = sides
        .joins
        .iter()
        .filter(|j| j.view == side.id)
        .map(|j| place(j.at))
        .collect();
    // Where the Atlas has told the walls, they stand already.
    if s.inner.faces.is_empty() {
        partitions(s, &rooms, &place, &ways);
    }
    for m in &ways {
        s.keep_free(*m, [1.3, 1.3]);
    }
    if s.round {
        // Against the wall behind, as on the plan of the South Tower's third floor.
        for (side, there, rises) in [
            (1.0, down, false),
            (if down { -1.0 } else { 1.0 }, up, true),
        ] {
            if there {
                s.flight([side * w * 0.27, -d * 0.2], [1.5, 3.2], To::Back, rises);
            }
        }
    } else {
        // One flight on each side of the atrium, around its open middle.
        for u in [-1.0, 1.0] {
            if up || down {
                let m = [u * w * 0.12, -d * 0.02];
                s.flight(m, [2.6, 8.0], To::Front, up);
            }
        }
    }
    // The lamps of a floor hang where the Atlas has them, once it has told every room.
    if rooms.iter().all(|c| told.contains(&c.id)) {
        s.no_lamps();
    }
    for c in &rooms {
        let area: Vec<V2> = c.area.iter().map(|p| place(*p)).collect();
        let min = area
            .iter()
            .fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        let max = area
            .iter()
            .fold([f32::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
        let m = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
        // What the Atlas has told stands where it says. A room that it hasn't gets furniture by its kind.
        if !told.contains(&c.id) {
            furnish(s, &c.kind, [min[0], min[1], max[0], max[1]], &|p| {
                inside(&area, p)
            });
        } else if c.kind == "hall" && !s.round {
            // Who lives in a tower is at home there, and its landings are small.
            visitors(s, [min[0], min[1], max[0], max[1]]);
        }
        s.mark(&c.name, m);
    }
}

/// The walls between the rooms: every edge of an outline that isn't an outer wall, once, with its doorways left open.
fn partitions(s: &mut Storey, rooms: &[&Chamber], place: &dyn Fn(V2) -> V2, ways: &[V2]) {
    let (w, d) = (s.base.w / 2.0, s.base.d / 2.0);
    // Whether it goes to the back, its two sides across that, and from where to where.
    let mut walls: Vec<(bool, V2, f32, f32)> = vec![];
    for c in rooms {
        for (k, p) in c.area.iter().enumerate() {
            let q = c.area[(k + 1) % c.area.len()];
            let (p, q) = (place(*p), place(q));
            let deep = (p[0] - q[0]).abs() < 0.05;
            if !deep && (p[1] - q[1]).abs() > 0.05 {
                continue; // a piece of the round wall
            }
            let (across, most) = if deep { (p[0], w) } else { (p[1], d) };
            if across.abs() > most - 0.6 {
                continue;
            }
            let (from, to) = if deep { (p[1], q[1]) } else { (p[0], q[0]) };
            let (from, to) = (from.min(to), from.max(to));
            // The room on the other side draws the wall's other side, and what is between them is how thick it is.
            let same = |o: &&mut (bool, V2, f32, f32)| {
                o.0 == deep
                    && (o.1[0] - across).abs().max((o.1[1] - across).abs()) < 1.8
                    && o.2 <= to + 0.5
                    && o.3 >= from - 0.5
            };
            if let Some(o) = walls.iter_mut().find(same) {
                o.1 = [o.1[0].min(across), o.1[1].max(across)];
                (o.2, o.3) = (o.2.min(from), o.3.max(to));
            } else {
                walls.push((deep, [across; 2], from, to));
            }
        }
    }
    for (deep, [near, far], from, to) in walls {
        let across = (near + far) / 2.0;
        let thick = (far - near).max(THIN);
        let gaps = ways
            .iter()
            .map(|m| if deep { (m[0], m[1]) } else { (m[1], m[0]) })
            .filter(|(a, b)| (a - across).abs() < 1.8 && *b > from && *b < to)
            .map(|(_, b)| b);
        let mut gaps: Vec<f32> = gaps.collect();
        gaps.sort_by(f32::total_cmp);
        let ends = [from - THIN / 2.0, to + THIN / 2.0];
        wall(s, deep, [across, thick], ends, &gaps, OPENING);
    }
}

/// One wall between two rooms, to the back or across that: where it lies and how thick it is, with doorways this wide on either side of their middles.
pub(crate) fn wall(
    s: &mut Storey,
    deep: bool,
    [across, thick]: V2,
    [from, end]: [f32; 2],
    gaps: &[f32],
    opening: f32,
) {
    let finish = s.finish;
    let high = s.base.high;
    let place = |along: f32| {
        if deep {
            [across, along]
        } else {
            [along, across]
        }
    };
    let way = if deep { To::Right } else { To::Front };
    let mut at = from;
    for (stop, next) in gaps
        .iter()
        .map(|g| (g - opening, g + opening))
        .chain([(end, end)])
    {
        if stop - at > 0.05 {
            let m = place((at + stop) / 2.0);
            let panel = Stand::Panel(finish, Bay::Plain);
            s.stand(panel, m, [stop - at, thick, high], way);
            s.keep_free(m, way.reach(stop - at, thick));
        }
        at = next;
    }
    // Over a doorway the wall goes on.
    for g in gaps {
        let lintel = Stand::Panel(finish, Bay::Lintel);
        s.stand(lintel, place(*g), [2.0 * opening, thick, high], way);
    }
}

/// What stands in a room, by its kind.
fn furnish(s: &mut Storey, kind: &str, [u0, v0, u1, v1]: [f32; 4], holds: &dyn Fn(V2) -> bool) {
    let m = [(u0 + u1) / 2.0, (v0 + v1) / 2.0];
    let (w, d) = (u1 - u0, v1 - v0);
    let outer = u1 > s.base.w / 2.0 - 0.5;
    let high = s.base.high;
    match kind {
        "kitchen" => {
            s.put(
                Furniture::Hearth,
                [u1 - 0.45, m[1]],
                [2.4, 0.8, high],
                To::Left,
            );
            s.shelves([u0 + 1.0, v0 + 0.25], [m[0], v0 + 0.25], To::Back);
            s.desk([m[0], m[1] - 0.6], To::Left, 3.2, false);
            s.put(
                Furniture::Counter,
                [m[0] - 3.0, v1 - 0.7],
                [4.0, 0.8, 1.0],
                To::Front,
            );
            s.put(
                Furniture::Barrel,
                [u1 - 0.7, v0 + 0.7],
                [0.8, 0.8, 1.0],
                To::Left,
            );
        }
        "parlor" => {
            // "It has a bar with an alcohol cabinet behind it" (the World Lore, Kingdoms.md).
            // In a small parlor it stands on the other side, where the way in from the garden stays free.
            let small = w < 16.0;
            let bar = if small { u0 + 3.2 } else { u1 - 5.0 };
            s.desk([bar, v1 - 2.0], To::Front, 4.4, true);
            for k in 0..4 {
                let stool = [bar - 1.5 + k as f32, v1 - 2.8];
                s.put(Furniture::Stool, stool, [0.38, 0.38, 0.7], To::Front);
            }
            if outer {
                s.put(
                    Furniture::Hearth,
                    [u1 - 0.45, v0 + 2.6],
                    [2.4, 0.8, high],
                    To::Left,
                );
            }
            let (rug, size) = if small {
                ([u1 - 4.2, v0 + 2.4], [5.0, 2.8, 0.02])
            } else {
                ([m[0] - 2.0, m[1]], [5.6, 4.0, 0.02])
            };
            s.put(Furniture::Rug, rug, size, To::Front);
            if small {
                s.tables([u0 + 5.2, v0 + 0.4, u1 - 1.2, v1 - 2.6], 4, 0.8);
            } else {
                s.tables([u0 + 1.4, v0 + 1.2, u1 - 3.6, v1 - 3.2], 4, 0.6);
            }
        }
        "storage" => {
            s.shelves([u0 + 0.6, v0 + 0.25], [u1 - 0.6, v0 + 0.25], To::Back);
            for _ in 0..90 {
                let p = [
                    s.dice.between(u0 + 0.6, u1 - 0.6),
                    s.dice.between(v0 + 1.8, v1 - 0.6),
                ];
                // Along the walls, with the middle left free.
                let edge = (p[0] - u0).min(u1 - p[0]).min(v1 - p[1]);
                if !holds(p) || edge > 2.2 {
                    continue;
                }
                let barrel = s.dice.chance(0.4);
                let what = if barrel {
                    Furniture::Barrel
                } else {
                    Furniture::Crate
                };
                s.put(what, p, [0.85, 0.85, 0.9], To::Front);
            }
        }
        "bathroom" => {
            s.put(Furniture::Tub, [u0 + 1.3, m[1]], [2.0, 1.1, 0.6], To::Right);
        }
        "dining" => {
            long_table(s, m, d * 0.62, To::Right);
            s.shelves([u0 + 0.25, v0 + 2.0], [u0 + 0.25, v1 - 2.0], To::Right);
        }
        "office" => {
            s.put(Furniture::Rug, m, [6.0, 4.4, 0.02], To::Front);
            s.desk([u1 - 3.4, m[1]], To::Left, 2.6, false);
            s.shelves([m[0] - 2.0, v0 + 0.3], [u1 - 3.0, v0 + 0.3], To::Back);
            for v in [-1.0, 1.0] {
                let stool = [u1 - 5.2, m[1] + v];
                s.put(Furniture::Stool, stool, [0.5, 0.5, 0.5], To::Right);
            }
        }
        "lab" => {
            // In a narrow tower the stairs to its walk take the right side.
            let (u, long) = if w < 10.0 { (-0.5, 2.2) } else { (0.0, 3.0) };
            s.desk([u, 0.6], To::Front, long, false);
            for (u, to) in [(u0 + 1.4, To::Right), (u1 - 1.4, To::Left)] {
                s.put(Furniture::Shelf, [u, m[1]], [2.4, 0.4, 2.55], to);
            }
            s.put(
                Furniture::Shelf,
                [0.0, v1 - 0.9],
                [3.2, 0.4, 2.55],
                To::Front,
            );
        }
        "bedroom" => {
            s.put(Furniture::Rug, m, [w * 0.6, d * 0.5, 0.02], To::Front);
            s.put(Furniture::Bed, [m[0], v1 - 1.9], [2.1, 1.6, 0.6], To::Right);
        }
        _ if s.round => {
            s.put(Furniture::Rug, m, [w * 0.45, d * 0.35, 0.02], To::Front);
            // Where there is room: on the left, or else in the first free corner.
            let corners = [[0.25, 0.3], [0.25, 0.7], [0.75, 0.7], [0.75, 0.3]];
            let mut spots = corners.map(|[u, v]| [u0 + u * w, v0 + v * d]).to_vec();
            spots.insert(0, [m[0] - 1.2, m[1]]);
            if let Some(spot) = spots.into_iter().find(|p| s.fits(*p, [0.2, 0.2])) {
                s.person(spot, To::Front);
            }
            s.tables([u0 + 1.6, v0 + 3.0, u1 - 1.6, v1 - 1.6], 3, 0.6);
            s.put(
                Furniture::Shelf,
                [0.0, v1 - 0.9],
                [3.0, 0.4, 2.55],
                To::Front,
            );
        }
        _ => {
            // The atrium: a carpet in the middle, between the stairs.
            s.put(
                Furniture::Rug,
                m,
                [(w * 0.3).min(9.0), d * 0.4, 0.02],
                To::Front,
            );
            visitors(s, [u0, v0, u1, v1]);
        }
    }
}

/// Two people in a hall, one at each side.
fn visitors(s: &mut Storey, [u0, v0, u1, v1]: [f32; 4]) {
    for (u, to) in [(u0 + 1.2, To::Right), (u1 - 1.2, To::Left)] {
        s.person([u, v0 + if v1 - v0 < 20.0 { 1.4 } else { 2.0 }], to);
    }
}
