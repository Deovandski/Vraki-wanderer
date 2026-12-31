//! The homes: behind every door that has no name.
//!
//! "Go for all of it" (Deovandski, 2026-12-31), of a proposal in which the homes open after the named houses. A large city
//! has thousands of them, so none is made before somebody opens its door ([`Town::open_home`]). What is in one goes by the town,
//! the spot it stands on, how large it is and how many floors it has: it is the same on every visit, and nothing is stored.
//!
//! Which rooms there are, what stands in them and who is at home are facts, and [`atlas::Homes`] has them. Here is how a
//! home gets built from them: where its stairs are, how its bedrooms lie beside them, and what there is room for.

use crate::dice::Dice;
use crate::doors::{Door, DoorSide, Way};
use crate::furniture::{Kind, Look, Piece};
use crate::geometry::V2;
use crate::guests::STAIRS;
use crate::insides::{Storey, THIN, To, wall};
use crate::raise::{BODY, Town};
use crate::rooms::{Frame, LINE, WALL};
use crate::solid::Solid;
use crate::thing::{Finish, Source, SourceId, Stand, Thing};
use crate::told::BETWEEN;
use crate::wells::{Step, Well};
use atlas::homes::{Along, At, Hue, Item, Line, What, With};
use std::f32::consts::{PI, TAU};

/// How much higher every floor is than the one below it, and how high its rooms are.
const RISE: f32 = 3.0;
const HIGH: f32 = RISE - BETWEEN;
/// How wide the stairs are, how long at the most, and how much room there is before and behind them.
const WIDE: f32 = 0.95;
const LONG: f32 = STAIRS[1];
const ROOM: f32 = 0.85;
/// How many steps they have, and how thick each is.
pub const TREADS: u8 = 13;
const THICK: f32 = 0.12;
/// How high a railing is.
const RAIL: f32 = 0.95;
/// Half as wide as the doorway of a bedroom.
const DOORWAY: f32 = 0.45;

/// One floor of a home, for whoever paints it. The front of its thing is the side with the door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// What its walls are made of.
    pub finish: Finish,
    /// Where the piece of its front wall with the door begins and ends, from the middle, on the floor that has it.
    pub door: Option<[f32; 2]>,
    /// Which of its sides have a house right behind them, and so no windows: the front, the right, the back, the left.
    pub blind: [bool; 4],
    /// The hole in its ceiling and the one in its floor, from the left and the front to the right and the back.
    pub holes: [Option<[f32; 4]>; 2],
    /// How far its ceiling is from the floor over it.
    pub between: f32,
}

/// The stairs of a home: where they are on each of its floors.
#[derive(Clone, Copy)]
struct Stairs {
    /// From the left and the front to the right and the back.
    hole: [f32; 4],
    /// Are they at the wall on the right?
    right: bool,
}

impl Stairs {
    fn middle(&self) -> V2 {
        let [u0, v0, u1, v1] = self.hole;
        [(u0 + u1) / 2.0, (v0 + v1) / 2.0]
    }

    fn long(&self) -> f32 {
        self.hole[3] - self.hole[1]
    }
}

fn piece(kind: Kind, colour: u32) -> Stand {
    let [_, r, g, b] = colour.to_be_bytes();
    Stand::Piece(Piece {
        kind,
        colour: [r, g, b],
        look: Look::Plain,
        up: 0.0,
        over: kind == Kind::Rug,
    })
}

/// A household: what its things look like.
struct Taste {
    wood: u32,
    cloth: u32,
}

impl Storey {
    /// Puts a piece of furniture where there is room for it.
    fn has(&mut self, kind: Kind, colour: u32, m: V2, [w, d, high]: [f32; 3], to: To) -> bool {
        let half = to.reach(w, d);
        if !self.fits(m, half) {
            return false;
        }
        if kind != Kind::Rug {
            self.keep_free(m, half);
        }
        self.stand(piece(kind, colour), m, [w, d, high], to);
        true
    }

    /// The same at a wall, at the first spot along it that is free. `from` is the side that it stands at, and `along` goes
    /// from one end of that to the other, both from 0 to 1.
    fn at_the_wall(
        &mut self,
        kind: Kind,
        colour: u32,
        size: [f32; 3],
        side: To,
        [from, end]: [f32; 2],
        [u0, v0, u1, v1]: [f32; 4],
    ) -> Option<V2> {
        let to = side.back();
        let half = to.reach(size[0], size[1]);
        const GAP: f32 = 0.02;
        (0..=20u8).map(f32::from).find_map(|k| {
            let t = from + (end - from) * k / 20.0;
            let along = |a: f32, b: f32, half: f32| a + half + (b - a - 2.0 * half) * t;
            let m = match side {
                To::Front => [along(u0, u1, half[0]), v0 + half[1] + GAP],
                To::Back => [along(u0, u1, half[0]), v1 - half[1] - GAP],
                To::Left => [u0 + half[0] + GAP, along(v0, v1, half[1])],
                To::Right => [u1 - half[0] - GAP, along(v0, v1, half[1])],
            };
            self.has(kind, colour, m, size, to).then_some(m)
        })
    }

    /// The flight up from this floor: its steps, and the railing on its open side.
    fn climbs_by(&mut self, stairs: &Stairs) {
        let long = stairs.long();
        let m = stairs.middle();
        let stand = Stand::Steps {
            right: stairs.right,
        };
        self.stand(stand, m, [WIDE, long, RISE], To::Front);
        // One goes up from the front, and off at the back.
        self.keep_free(m, [WIDE / 2.0, long / 2.0 + ROOM]);
        let deep = long / f32::from(TREADS);
        for k in 0..TREADS {
            let top = RISE * f32::from(k + 1) / f32::from(TREADS);
            let v = stairs.hole[1] + (f32::from(k) + 0.5) * deep;
            self.step([m[0], v], [WIDE, deep], [top - THICK, top], false);
            self.rail(stairs, v, deep, [(top - 0.3).max(0.0), top + RAIL]);
        }
    }

    fn step(&mut self, m: V2, [w, d]: V2, up: [f32; 2], thin: bool) {
        let [x, z] = self.at(m);
        let solid = Solid::Box {
            at: [x, z],
            half: [w / 2.0, d / 2.0],
            turn: self.base.turn.sin_cos().into(),
        };
        self.steps.push(Step { solid, up, thin });
    }

    /// A piece of railing on the open side of the stairs.
    fn rail(&mut self, stairs: &Stairs, v: f32, long: f32, up: [f32; 2]) {
        let u = if stairs.right {
            stairs.hole[0]
        } else {
            stairs.hole[2]
        };
        self.step([u, v], [0.06, long], up, true);
    }

    /// The hole that one comes up through, with a railing around it. The next flight up stands over it, if there is one.
    fn comes_up_by(&mut self, stairs: &Stairs, top: bool) {
        let m = stairs.middle();
        self.keep_free(m, [WIDE / 2.0, stairs.long() / 2.0 + ROOM]);
        self.rail(stairs, m[1], stairs.long(), [0.0, RAIL]);
        if top {
            self.step([m[0], stairs.hole[1]], [WIDE, 0.06], [0.0, RAIL], true);
        }
        let stand = Stand::Railing {
            right: stairs.right,
            front: top,
        };
        self.stand(stand, m, [WIDE, stairs.long(), RAIL], To::Front);
    }
}

/// A room of a home while it is furnished.
struct Room<'a> {
    taste: &'a Taste,
    /// From the left and the front to the right and the back.
    walls: [f32; 4],
    /// Is its inner wall the one on the right?
    right: bool,
    /// How large the whole floor is, in square metres.
    area: f32,
    /// What stands in it: the kind of each thing, where it is, and which way it looks.
    has: Vec<(Kind, V2, To)>,
}

impl Room<'_> {
    fn colour(&self, hue: Hue) -> u32 {
        match hue {
            Hue::Wood => self.taste.wood,
            Hue::Cloth => self.taste.cloth,
            Hue::Is(colour) => colour,
        }
    }

    fn side(&self, at: At) -> Option<To> {
        Some(match (at, self.right) {
            (At::Front, _) => To::Front,
            (At::Back, _) => To::Back,
            (At::Inner, true) | (At::Outer, false) => To::Right,
            (At::Inner, false) | (At::Outer, true) => To::Left,
            (At::Middle, _) => return None,
        })
    }

    fn middle(&self) -> V2 {
        let [u0, v0, u1, v1] = self.walls;
        [(u0 + u1) / 2.0, (v0 + v1) / 2.0]
    }

    /// Puts everything into it that there is room for, by the lines of the Atlas.
    fn furnish(&mut self, s: &mut Storey, lines: &[Line]) {
        for line in lines {
            let unless = line.unless.as_deref().map(Kind::of);
            let [u0, _, u1, _] = self.walls;
            let large = self.area > line.from_area && u1 - u0 > line.from_wide;
            // A line that is always there asks no dice.
            if !large
                || unless.is_some_and(|k| self.has.iter().any(|(o, ..)| *o == k))
                || line.chance < 1.0 && !s.dice.chance(line.chance)
            {
                continue;
            }
            match &line.what {
                What::Person(before) => self.somebody(s, before.as_deref()),
                What::Things(all) if line.each => {
                    for at in &line.at {
                        for _ in 0..line.times {
                            self.place(s, line, all, &[*at]);
                        }
                    }
                }
                What::Things(all) => {
                    for _ in 0..line.times {
                        self.place(s, line, all, &line.at);
                    }
                }
            }
        }
    }

    fn place(&mut self, s: &mut Storey, line: &Line, all: &[Item], walls: &[At]) {
        let item = match all {
            [one] => one,
            _ => &all[(s.dice.roll() * all.len() as f32) as usize % all.len()],
        };
        let (kind, colour) = (Kind::of(&item.kind), self.colour(item.colour));
        let along = match line.along {
            Along::From(along) => along,
            Along::Any => [s.dice.roll(), 1.0],
        };
        for at in walls {
            let found = match self.side(*at) {
                Some(side) => {
                    let across = matches!(side, To::Front | To::Back);
                    // From the outer wall to the inner one.
                    let along = if across && !self.right {
                        along.map(|t| 1.0 - t)
                    } else {
                        along
                    };
                    let m = s.at_the_wall(kind, colour, item.size, side, along, self.walls);
                    m.map(|m| (m, side.back()))
                }
                None => self.in_the_middle(s, line, item).map(|m| (m, To::Front)),
            };
            if let Some((m, to)) = found {
                self.has.push((kind, m, to));
                return;
            }
        }
    }

    /// Where there is most room, near the middle, with everything that belongs to it.
    fn in_the_middle(&self, s: &mut Storey, line: &Line, item: &Item) -> Option<V2> {
        const SPOTS: [V2; 6] = [
            [0.0, 0.1],
            [-0.35, 0.0],
            [0.35, 0.0],
            [-0.3, -0.35],
            [0.3, -0.35],
            [0.0, -0.3],
        ];
        let [u0, v0, u1, v1] = self.walls;
        let m = self.middle();
        let half = line.room.unwrap_or([item.size[0], item.size[1]]);
        let half = half.map(|v| v / 2.0);
        // What lies flat is right in the middle, or nowhere.
        let spots = if line.room.is_some() {
            &SPOTS[..]
        } else {
            &[[0.0; 2]]
        };
        let mut spots = spots
            .iter()
            .map(|[a, b]| [m[0] + a * (u1 - u0) / 2.0, m[1] + b * (v1 - v0) / 2.0]);
        let m = spots.find(|m| s.fits(*m, half))?;
        // A rug first, and then what stands on it.
        let flat = |w: &&With| Kind::of(&w.item.kind) == Kind::Rug;
        let mut put = |item: &Item, off: V2, faces: V2| {
            let to = To::nearest(faces);
            let at = [m[0] + off[0], m[1] + off[1]];
            s.has(
                Kind::of(&item.kind),
                self.colour(item.colour),
                at,
                item.size,
                to,
            )
        };
        for w in line.with.iter().filter(flat) {
            put(&w.item, w.off, w.faces);
        }
        let stands = put(item, [0.0; 2], To::Front.way());
        for w in line.with.iter().filter(|w| !flat(w)) {
            put(&w.item, w.off, w.faces);
        }
        if !line.with.is_empty() {
            s.keep_free(m, half);
        }
        stands.then_some(m)
    }

    /// Somebody who is at home: before a thing, looking at it, or in the middle.
    fn somebody(&self, s: &mut Storey, before: Option<&str>) {
        let Some(before) = before.map(Kind::of) else {
            return s.person(self.middle(), To::Front);
        };
        let Some((_, m, to)) = self.has.iter().find(|(k, ..)| *k == before) else {
            return;
        };
        let [u, v] = to.way();
        s.person([m[0] + u * 0.95, m[1] + v * 0.95], to.back());
    }
}

/// What is behind the door. Without a floor over it, people sleep here too.
fn downstairs(s: &mut Storey, taste: &Taste, door: f32, stairs: Option<&Stairs>, lines: &[Line]) {
    let d = s.base.d / 2.0;
    // Whoever comes in needs room to stand.
    s.keep_free([door, -d + 0.8], [0.75, 0.8]);
    if let Some(stairs) = stairs {
        // And so does the way from there to the foot of the stairs.
        let [foot, _] = stairs.middle();
        let m = [(door + foot) / 2.0, -d + ROOM / 2.0];
        s.keep_free(m, [(door - foot).abs() / 2.0, ROOM / 2.0]);
    }
    let right = match stairs {
        Some(stairs) => stairs.right,
        None => s.dice.chance(0.5),
    };
    whole(s, taste, right).furnish(s, lines);
}

/// All of a floor as one room.
fn whole<'a>(s: &Storey, taste: &'a Taste, right: bool) -> Room<'a> {
    let (w, d) = (s.base.w / 2.0, s.base.d / 2.0);
    Room {
        taste,
        walls: [-w, -d, w, d],
        right,
        area: 4.0 * w * d,
        has: vec![],
    }
}

/// The bedrooms, one or two behind each other, beside the way from the stairs.
fn bedrooms(s: &mut Storey, taste: &Taste, stairs: &Stairs, lines: &[Line]) {
    let (w, d) = (s.base.w / 2.0, s.base.d / 2.0);
    // From the stairs to the wall of the rooms.
    let hall = WIDE + 1.0;
    let hand = if stairs.right { 1.0 } else { -1.0 };
    let line = hand * (w - hall);
    let two = d > 2.7;
    let rooms: Vec<[f32; 2]> = if two {
        vec![[-d, 0.0], [0.0, d]]
    } else {
        vec![[-d, d]]
    };
    let doors: Vec<f32> = rooms.iter().map(|[a, b]| (a + b) / 2.0).collect();
    wall(s, true, [line, THIN], [-d, d], &doors, DOORWAY);
    let far = -hand * w;
    if two {
        let ends = if far < line { [far, line] } else { [line, far] };
        wall(s, false, [0.0, THIN], ends, &[], DOORWAY);
    }
    for ([a, b], door) in rooms.into_iter().zip(doors) {
        let (edge, near) = (THIN / 2.0, line - hand * THIN / 2.0);
        let v = [
            if a > -d { a + edge } else { a },
            if b < d { b - edge } else { b },
        ];
        s.keep_free([line - hand * 0.45, door], [0.45, DOORWAY]);
        let mut room = whole(s, taste, stairs.right);
        room.walls = [far.min(near), v[0], far.max(near), v[1]];
        room.furnish(s, lines);
    }
}

impl Town {
    /// Is this a home whose door opens? Not one on posts, whose door is high over the ground, and none whose door is
    /// blocked. What the Atlas names has a room already, or no side with room for a door.
    pub fn home_at(&self, t: &Thing) -> bool {
        self.door_of_a_home(t).is_some()
    }

    /// The house of a home as one sees it from its door, and the part of it that is its own.
    fn door_of_a_home(&self, t: &Thing) -> Option<(Frame, Within)> {
        let Stand::Building(b) = t.stand else {
            return None;
        };
        // Nothing is told about the homes here.
        self.homes.as_ref()?;
        let named = self.spots.iter().any(|s| s.source == t.source);
        if b.stilts || named || self.rooms.iter().any(|r| r.house() == t) {
            return None;
        }
        let frame = Frame::of(t, b.door);
        let free = [-0.1 - LINE, -LINE - 1.0].iter().all(|a| {
            let p = frame.at(frame.door, *a);
            self.solids.clear(p, BODY) && self.ground.at(p[0], p[1]).walkable()
        });
        free.then_some(())?;
        let own = self.within(t, &frame)?;
        Some((frame, own))
    }

    /// Close to a castle "the houses are glued to each other", and some stand in a part of the next one. Both have their
    /// rooms in what is left of them. None where that is too little for a room behind the door.
    fn within(&self, t: &Thing, f: &Frame) -> Option<Within> {
        /// How narrow and how shallow a home can be, from outside.
        const LEAST: f32 = 3.4;
        /// How much of the wall stays on either side of the door, and how far one house may reach into another unseen.
        const BESIDE: f32 = 0.35;
        const TOUCH: f32 = 0.05;
        /// Anything narrower than this is no house.
        const SMALL: f32 = 0.8;
        let mut own = Within([-f.half, 0.0, f.half, f.deep]);
        let me = Solid::of(t);
        let far = f.half.hypot(f.deep);
        let middle = f.at(0.0, f.deep / 2.0);
        let mut known: Vec<Solid> = vec![];
        for s in self.solids.near(middle, far) {
            let Solid::Box { at, half, turn } = *s else {
                continue;
            };
            if half[0].min(half[1]) < SMALL || Some(*s) == me || known.contains(s) {
                continue;
            }
            known.push(*s);
            // Where their edges run through this house, and which of its corners they hold.
            let [sin, cos] = turn;
            let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
                let (u, v) = (a * half[0], b * half[1]);
                f.own([at[0] + u * cos - v * sin, at[1] + u * sin + v * cos])
            });
            let mut met: Vec<V2> = vec![];
            for (k, a) in corners.iter().enumerate() {
                let b = corners[(k + 1) % 4];
                let on = |i: u8| [0, 1].map(|n| a[n] + (b[n] - a[n]) * f32::from(i) / 40.0);
                met.extend((0..40).map(on).filter(|p| own.holds(*p, TOUCH)));
            }
            let mine = own.corners().into_iter();
            met.extend(mine.filter(|p| s.holds(f.at(p[0], p[1]))));
            if met.is_empty() {
                continue;
            }
            let least = |i: usize| met.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min);
            let most = |i: usize| met.iter().map(|p| p[i]).fold(f32::NEG_INFINITY, f32::max);
            let [u0, v0, u1, v1] = own.0;
            let door = f.hole() + BESIDE + WALL;
            let ways = [
                Within([most(0), v0, u1, v1]),
                Within([u0, v0, least(0), v1]),
                Within([u0, v0, u1, least(1)]),
            ];
            let good = ways.into_iter().filter(|w| {
                let [u0, v0, u1, v1] = w.0;
                u0 <= f.door - door && u1 >= f.door + door && u1 - u0 > LEAST && v1 - v0 > LEAST
            });
            own = good.max_by(|a, b| a.area().total_cmp(&b.area()))?;
        }
        let [u0, v0, u1, v1] = own.0;
        (u1 - u0 > LEAST && v1 - v0 > LEAST).then_some(own)
    }

    /// The doors of the homes around a spot that nobody has opened yet, each with the number of its house.
    fn unopened(&self, p: V2) -> impl Iterator<Item = (usize, Door)> {
        /// A house is at most this large, from its middle to its door.
        const LARGE: f32 = 16.0;
        let near = move |t: &Thing| {
            (t.x - p[0]).abs() < LARGE
                && (t.z - p[1]).abs() < LARGE
                && matches!(t.stand, Stand::Building(_))
        };
        let outside = self.room_at(p).is_none();
        let all = self.things.iter().enumerate();
        let all = all.filter(move |(_, t)| outside && near(t));
        all.filter_map(|(n, t)| {
            let (frame, _) = self.door_of_a_home(t)?;
            Some((n, frame.home_door(self.rooms.len(), t.source)))
        })
    }

    /// The home whose door is before somebody who looks this way, or where a line of sight from their eyes meets one:
    /// the number of its house among [`Town::things`].
    pub fn home_before(
        &self,
        p: V2,
        yaw: f32,
        sight: Option<([f32; 3], [f32; 3])>,
    ) -> Option<usize> {
        let far = |d: &Door| d.away(0, p);
        let near = self.unopened(p).filter(|(_, d)| match sight {
            Some((eye, way)) => d.reaches(0, p) && d.met_by(0, eye, way).is_some(),
            None => d.reaches(0, p) && d.before(0, p, yaw),
        });
        near.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))
            .map(|(n, _)| n)
    }

    /// Makes the rooms of a home, and hangs its door. Says which door that is.
    pub fn open_home(&mut self, n: usize) -> Option<usize> {
        let house = *self.things.get(n)?;
        let Stand::Building(b) = house.stand else {
            return None;
        };
        let (frame, own) = self.door_of_a_home(&house)?;
        // The spot it stands on, to a tenth of a metre, is as good as a name.
        let name = [house.x, house.z].map(|v| (v * 10.0).round() as i64);
        let id = format!("{}/home/{}/{}", self.id, name[0], name[1]);
        let mut dice = Dice::new(&id);
        let source = self.sources.len() as SourceId;
        self.sources.push(Source {
            rule: Some("a home, furnished by the Atlas's plan for its town, or by the one that is proposed"),
            ..self.source(house.source).clone()
        });
        let home = self.homes.clone()?;
        let finish = if home.white {
            Finish::White
        } else {
            Finish::Cream
        };
        let mut one = |of: &[u32]| of[(dice.roll() * of.len() as f32) as usize % of.len()];
        let taste = Taste {
            wood: one(&home.woods),
            cloth: one(&home.cloths),
        };
        let [u0, v0, u1, v1] = own.0;
        let [x, z] = frame.at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        // The door is as far to the right as this, seen from the middle of the room.
        let door = frame.door - (u0 + u1) / 2.0;
        let base = Thing {
            x,
            z,
            w: u1 - u0 - 2.0 * WALL,
            d: v1 - v0 - 2.0 * WALL,
            turn: house.turn + f32::from(b.door % 4) * TAU / 4.0,
            high: HIGH,
            source,
            ..house
        };
        let blind = self.blind(&base);
        let stairs = (b.floors > 1).then(|| stairs_of(&base, door, &mut dice));
        let stairs = stairs.flatten();
        let floors = if stairs.is_some() { b.floors } else { 1 };
        let first = self.rooms.len();
        // Far to the west of the town, where no other floor lies.
        let far = self.ground.w as f32 * self.ground.cell + 600.0;
        for k in 0..floors {
            let at = first + usize::from(k);
            let there = if k == 0 {
                [x, z]
            } else {
                [-far - 40.0 * (at / 200) as f32, (at % 200) as f32 * 40.0]
            };
            let base = Thing {
                x: there[0],
                z: there[1],
                ..base
            };
            let away = [there[0] - x, there[1] - z];
            let mut s = Storey::new(base, away, finish, Dice::new(&format!("{id}/{k}")));
            let [up, down] = [k + 1 < floors, k > 0];
            let hole = |is: bool| stairs.filter(|_| is).map(|s| s.hole);
            let floor = Floor {
                finish,
                door: (k == 0).then(|| {
                    let half = frame.bay / 2.0;
                    [
                        (door - half).max(-base.w / 2.0),
                        (door + half).min(base.w / 2.0),
                    ]
                }),
                blind,
                holes: [hole(up), hole(down)],
                between: BETWEEN,
            };
            s.stand(
                Stand::Storey(floor),
                [0.0; 2],
                [base.w, base.d, HIGH],
                To::Front,
            );
            if let Some(stairs) = &stairs {
                if up {
                    s.climbs_by(stairs);
                }
                if down {
                    s.comes_up_by(stairs, !up);
                }
            }
            match (&stairs, k) {
                (_, 0) => {
                    let lines = if floors == 1 {
                        &home.only
                    } else {
                        &home.ground
                    };
                    downstairs(&mut s, &taste, door, stairs.as_ref(), lines);
                }
                (Some(stairs), k) if k + 1 == floors && k > 1 => {
                    whole(&s, &taste, stairs.right).furnish(&mut s, &home.top);
                }
                (Some(stairs), _) => bedrooms(&mut s, &taste, stairs, &home.over),
                (None, _) => {}
            }
            let corners = |s: &Storey, h: [f32; 4]| -> Vec<V2> {
                let [u0, v0, u1, v1] = h;
                [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
                    .map(|m| s.at(m))
                    .to_vec()
            };
            s.away = away;
            if let Some(stairs) = &stairs {
                let lies = |at: usize, k: u8| {
                    if k == 0 {
                        [x, z]
                    } else {
                        [-far - 40.0 * (at / 200) as f32, (at % 200) as f32 * 40.0]
                    }
                };
                if up {
                    let other = lies(at + 1, k + 1);
                    let well = Well {
                        hole: corners(&s, stairs.hole),
                        other: at + 1,
                        shift: [other[0] - there[0], other[1] - there[1]],
                        rise: RISE,
                    };
                    s.wells.push(well);
                }
                if down {
                    let other = lies(at - 1, k - 1);
                    let well = Well {
                        hole: corners(&s, stairs.hole),
                        other: at - 1,
                        shift: [other[0] - there[0], other[1] - there[1]],
                        rise: -RISE,
                    };
                    s.wells.push(well);
                }
            }
            let mut room = s.done(format!("{id}/{k}"), String::new(), "home".into());
            for p in &mut room.people {
                p.build = self.folk.build(&mut dice);
            }
            if k == 0 {
                // The walls from outside, as the street has them.
                room.outside = Some(house);
            }
            self.rooms.push(room);
        }
        self.doors.push(frame.home_door(first, source));
        Some(self.doors.len() - 1)
    }

    /// Which sides of a home have another house right behind them.
    fn blind(&self, base: &Thing) -> [bool; 4] {
        let (s, c) = base.turn.sin_cos();
        let (w, d) = (base.w / 2.0 + WALL, base.d / 2.0 + WALL);
        const CLOSE: f32 = 0.9;
        let behind = |u: f32, v: f32| {
            let p = [base.x + u * c - v * s, base.z + u * s + v * c];
            let large = |s: &&Solid| matches!(s, Solid::Box { half, .. } if half[0] > 1.0);
            self.solids.near(p, 0.1).filter(large).any(|s| s.holds(p))
        };
        [
            false,
            behind(w + CLOSE, 0.0),
            behind(0.0, d + CLOSE),
            behind(-w - CLOSE, 0.0),
        ]
    }
}

/// Where the stairs of a home are: at the wall that is farther from its door. None where there is no room for them.
fn stairs_of(base: &Thing, door: f32, dice: &mut Dice) -> Option<Stairs> {
    let (w, d) = (base.w / 2.0, base.d / 2.0);
    let long = (base.d - 2.0 * ROOM).min(LONG);
    let right = if door.abs() < 0.3 {
        dice.chance(0.5)
    } else {
        door < 0.0
    };
    let (u0, u1) = if right { (w - WIDE, w) } else { (-w, WIDE - w) };
    // The door swings past their foot.
    let clear = if right { u0 - door } else { door - u1 };
    let hole = [u0, d - ROOM - long, u1, d - ROOM];
    (long > 2.2 && base.w > WIDE + 2.4 && clear > 0.45).then_some(Stairs { hole, right })
}

/// The part of a house that is its own: from its left end to its right along the wall with the door, and from there to the
/// back, as [`Frame::at`] has it.
#[derive(Debug, Clone, Copy)]
struct Within([f32; 4]);

impl Within {
    fn holds(&self, [b, a]: V2, more: f32) -> bool {
        let [u0, v0, u1, v1] = self.0;
        b > u0 + more && b < u1 - more && a > v0 + more && a < v1 - more
    }

    fn corners(&self) -> [V2; 4] {
        let [u0, v0, u1, v1] = self.0;
        // A hair inside, so that a house that only touches it doesn't count.
        let (a, b, c, d) = (u0 + 0.05, v0 + 0.05, u1 - 0.05, v1 - 0.05);
        [[a, b], [c, b], [c, d], [a, d]]
    }

    fn area(&self) -> f32 {
        let [u0, v0, u1, v1] = self.0;
        (u1 - u0) * (v1 - v0)
    }
}

impl Frame {
    /// The opposite of [`Frame::at`].
    fn own(&self, p: V2) -> V2 {
        let d = [p[0] - self.front[0], p[1] - self.front[1]];
        [
            d[0] * self.along[0] + d[1] * self.along[1],
            d[0] * self.into[0] + d[1] * self.into[1],
        ]
    }

    /// The door of a home, between the street and the room with this number.
    fn home_door(&self, room: usize, source: SourceId) -> Door {
        let yaw = self.yaw();
        let side = |deep: f32, stand: f32, yaw: f32| DoorSide {
            at: self.at(self.door, deep),
            half: self.hole(),
            stand: (self.at(self.door, stand), yaw),
        };
        Door {
            way: Way::House,
            name: String::new(),
            room,
            sides: [
                side(0.0, -LINE - 1.0, yaw + PI),
                side(WALL, LINE + 0.9, yaw),
            ],
            into: self.into,
            high: Frame::high(),
            open: 0.0,
            to: 0.0,
            source,
        }
    }
}
