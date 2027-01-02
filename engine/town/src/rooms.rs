//! Behind the doors: one room in every house that the Atlas names.
//!
//! A room lies right where its house stands and is as large as the house, so the map and the scale stay true. Its door is a
//! hole in the wall that one opens by hand (`doors.rs`): while it stands open, one sees the room from the street and the
//! street from the room.
//!
//! What is in a room goes by the name and the kind of the place: an inn has a hearth and tables, a hostel beds, a
//! workshop a bench. Inns and hostels have stairs up to their guests (`guests.rs`). The Atlas and the World Lore don't say, so all of it is this engine's own rule.

use crate::chart::Chart;
use crate::dice::Dice;
use crate::doors::{Door, DoorSide, Way};
use crate::folk::Build;
use crate::geometry::V2;
use crate::guests::{Below, STAIRS, upstairs};
use crate::insides::Flight;
use crate::people::{LOOKS, Person};
use crate::raise::{BODY, Mark, Raising, Town};
use crate::solid::{Solid, Solids};
use crate::thing::{Building, Finish, Furniture, SourceId, Stand, Thing};
use crate::told::Inner;
use crate::wells::{Step, Well};

/// How thick a house's walls are, and how high its ground floor is.
pub(crate) const WALL: f32 = 0.2;
pub(crate) const HIGH: f32 = 3.0;
/// How wide a bay of a wall is: the door fills one.
const BAY: f32 = 3.0;
/// How much of its bay a door is, across and up. The textures of the walls have the frame around it.
const HOLE: [f32; 2] = [12.0 / 32.0, 24.0 / 32.0];
/// How near to the wall one comes before a door, with room to spare.
pub(crate) const LINE: f32 = 0.75;
/// How wide a way to the door stays free.
const FREE: f32 = 0.9;

/// One room.
#[derive(Debug, Clone)]
pub struct Room {
    /// The id, the name and the kind of the place.
    pub id: String,
    /// Its name, or its kind when it has none.
    pub name: String,
    /// Its kind.
    pub kind: String,
    /// The room itself, and what stands in it.
    pub things: Vec<Thing>,
    /// Who is in it. Whoever keeps it comes first.
    pub people: Vec<Person>,
    /// What has a name in it, and where that is.
    pub marks: Vec<(String, V2)>,
    /// How far from where it really is it lies: the floors over the ground have their place beside the town.
    pub away: V2,
    /// How the Atlas's plan of it lies in it.
    pub chart: Option<Chart>,
    /// What it has when the Atlas has told its walls.
    pub inner: Inner,
    /// The steps in it that one walks up, with their railings.
    pub steps: Vec<Step>,
    /// The hole over them, or in this room's own floor.
    pub wells: Vec<Well>,
    /// How high over the street it is, when one looks out from it over the town (`lookouts.rs`).
    pub up: Option<f32>,
    /// Is it round, like a tower?
    pub round: bool,
    pub(crate) solids: Solids,
    /// The walls from outside.
    pub(crate) house: Thing,
    /// The whole house, when another one stands in a part of it and the room is only the rest.
    pub(crate) outside: Option<Thing>,
}

/// What a room is for.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    Inn,
    Hostel,
    Shop,
    Workshop,
    Lender,
    Hall,
}

/// Houses to sleep, eat or drink in whose names don't say so (the World Lore, City.md and "Places to Sleep").
const INNS: [&str; 7] = [
    "Broken Knuckle",
    "Miirin's cookery",
    "Sleepy Jona",
    "The Biggest Catch",
    "The Corkscrew & Shovel",
    "The Mountain Greeting",
    "The Wood People Picker",
];

impl Use {
    /// What a place is for, or `None` when it is no house at all, like a geyser.
    fn of(name: &str, kind: &str) -> Option<Use> {
        let words = format!("{name} {kind}").to_lowercase();
        let words: Vec<&str> = words.split(|c: char| !c.is_alphanumeric()).collect();
        let has = |list: &[&str]| list.iter().any(|w| words.contains(w));
        Some(
            if has(&["geyser", "ground", "rock"]) && !has(&["tavern", "hostel"]) {
                return None;
            } else if has(&["hostel", "hut", "camp"]) {
                Use::Hostel
            } else if INNS.contains(&name)
                || has(&["inn", "hotel", "tavern", "bar", "resort", "lodge", "rest"])
                || has(&["restaurant", "bathtub", "cookery"])
            {
                Use::Inn
            } else if has(&["workshop", "factory", "mill", "mills", "scientist"])
                || has(&["blacksmithing", "extractor", "extraction", "processing"])
            {
                Use::Workshop
            } else if has(&["lender", "bank"]) {
                Use::Lender
            } else if has(&[
                "shop", "market", "trader", "store", "fishery", "bakery", "stall",
            ]) {
                Use::Shop
            } else {
                Use::Hall
            },
        )
    }
}

/// A room as one sees it from its door: `b` along the wall with the door and `a` into the room, in metres.
pub(crate) struct Frame {
    /// The middle of the wall with the door.
    pub front: V2,
    /// Into the room, and along its front wall.
    pub into: V2,
    pub along: V2,
    /// Half as wide as the room is, and how deep it is.
    pub half: f32,
    pub deep: f32,
    /// Where the door is along the front wall.
    pub door: f32,
    /// How wide the bay is that it is in.
    pub bay: f32,
}

impl Frame {
    /// The frame of a house, by the side and the bay its door is in (`Mesh::building` in the look crate).
    pub fn of(house: &Thing, side: u8) -> Frame {
        let (s, c) = house.turn.sin_cos();
        let own = |u: f32, v: f32| [house.x + u * c - v * s, house.z + u * s + v * c];
        let way = |u: f32, v: f32| [u * c - v * s, u * s + v * c];
        let (w, d) = (house.w / 2.0, house.d / 2.0);
        let (front, into, along, half, deep) = match side % 4 {
            0 => (own(0.0, -d), way(0.0, 1.0), way(1.0, 0.0), w, d),
            1 => (own(w, 0.0), way(-1.0, 0.0), way(0.0, 1.0), d, w),
            2 => (own(0.0, d), way(0.0, -1.0), way(-1.0, 0.0), w, d),
            _ => (own(-w, 0.0), way(1.0, 0.0), way(0.0, -1.0), d, w),
        };
        let bays = (2.0 * half / BAY).round().max(1.0);
        let door = ((bays / 2.0).floor() + 0.5) / bays * 2.0 * half - half;
        Frame {
            front,
            into,
            along,
            half,
            deep: 2.0 * deep,
            door,
            bay: 2.0 * half / bays,
        }
    }

    pub fn at(&self, b: f32, a: f32) -> V2 {
        [0, 1].map(|i| self.front[i] + self.along[i] * b + self.into[i] * a)
    }

    /// Which way one looks who looks into the room, clockwise from north.
    pub fn yaw(&self) -> f32 {
        self.into[0].atan2(-self.into[1])
    }

    /// Half as wide as its door is, and how high every one is.
    pub fn hole(&self) -> f32 {
        self.bay * HOLE[0] / 2.0
    }

    pub fn high() -> f32 {
        BAY * HOLE[1]
    }
}

/// Puts the furniture in, each piece where there is room for it.
struct Furnishing<'a> {
    frame: &'a Frame,
    source: SourceId,
    things: Vec<Thing>,
    /// What is taken already: the middle of a piece and half its size, along the wall and into the room.
    taken: Vec<(V2, V2)>,
}

/// Which way the front of a piece looks.
#[derive(Clone, Copy)]
enum Faces {
    Door,
    /// The wall at the end of `b`, or the one at its start.
    Right,
    Left,
}

impl Furnishing<'_> {
    /// One piece: its middle, its width and depth, its height. Says whether it fits.
    fn put(&mut self, what: Furniture, [b, a]: V2, [w, d, high]: [f32; 3], faces: Faces) -> bool {
        let half = match faces {
            Faces::Door => [w / 2.0, d / 2.0],
            Faces::Right | Faces::Left => [d / 2.0, w / 2.0],
        };
        let f = self.frame;
        let inside = b.abs() + half[0] <= f.half - WALL + 0.01
            && a - half[1] >= WALL - 0.01
            && a + half[1] <= f.deep - WALL + 0.01;
        let meets = |(m, size): &(V2, V2)| {
            (m[0] - b).abs() < size[0] + half[0] && (m[1] - a).abs() < size[1] + half[1]
        };
        // Whoever comes in needs room to stand.
        let way = ([f.door, 1.2], [FREE, 1.4]);
        if !inside || meets(&way) || self.taken.iter().any(meets) {
            return false;
        }
        self.taken.push(([b, a], half));
        let front = match faces {
            Faces::Door => f.into.map(|v| -v),
            Faces::Right => f.along,
            Faces::Left => f.along.map(|v| -v),
        };
        let [x, z] = f.at(b, a);
        self.things.push(Thing {
            stand: Stand::Furniture(what),
            x,
            z,
            w,
            d,
            turn: front[0].atan2(-front[1]),
            high,
            source: self.source,
            lot: None,
        });
        true
    }

    /// Stairs up in a corner at the back, with their foot toward the door, when there is room for them.
    fn stairs(&mut self, right: bool, finish: Finish) -> Option<Flight> {
        let f = self.frame;
        let [w, d] = STAIRS;
        let b = (f.half - WALL - w / 2.0) * if right { 1.0 } else { -1.0 };
        let a = f.deep - WALL - d / 2.0;
        // Before them one needs room to stand.
        let foot = a - d / 2.0;
        let free = ([b, foot - 0.9], [w / 2.0, 0.9]);
        let stairs = ([b, a], [w / 2.0, d / 2.0]);
        let meets = |(m, half): &(V2, V2)| {
            let near = |i: usize, o: &(V2, V2)| (o.0[i] - m[i]).abs() < o.1[i] + half[i];
            self.taken.iter().any(|o| near(0, o) && near(1, o))
        };
        if foot < 3.0 || meets(&free) || meets(&stairs) {
            return None;
        }
        self.taken.extend([free, stairs]);
        let front = f.into.map(|v| -v);
        let turn = front[0].atan2(-front[1]);
        let [x, z] = f.at(b, a);
        self.things.push(Thing {
            stand: Stand::Flight { up: true, finish },
            x,
            z,
            w,
            d,
            turn,
            high: HIGH,
            source: self.source,
            lot: None,
        });
        Some(Flight {
            line: f.at(b, foot + 0.35),
            into: f.into,
            half: w / 2.0,
            stand: (f.at(b, foot - 1.1), turn),
        })
    }

    /// Keeps a spot free, so that one can walk there.
    fn keep_free(&mut self, m: V2, half: V2) {
        self.taken.push((m, half));
    }

    /// A row of the same piece along one side wall, as far as it fits.
    fn along_wall(&mut self, what: Furniture, right: bool, size: [f32; 3], apart: f32) {
        let f = self.frame;
        let (side, faces) = if right {
            (1.0, Faces::Left)
        } else {
            (-1.0, Faces::Right)
        };
        let b = side * (f.half - WALL - size[1] / 2.0);
        let mut a = WALL + size[0] / 2.0 + 0.1;
        while a + size[0] / 2.0 < f.deep - WALL {
            self.put(what, [b, a], size, faces);
            a += size[0] + apart;
        }
    }

    /// Tables with stools, wherever there is room for them.
    fn tables(&mut self, most: usize) {
        let f = self.frame;
        const APART: f32 = 2.7;
        let across = (2.0 * f.half / APART).floor() as i32;
        let down = (f.deep / APART).floor() as i32;
        let mut count = 0;
        for j in 0..down {
            for i in 0..across {
                let b = (i as f32 + 0.5) / across as f32 * 2.0 * f.half - f.half;
                let a = (j as f32 + 0.6) / down as f32 * f.deep;
                // With a way around it.
                let free = |t: &Furnishing<'_>| {
                    let near = |(m, s): &(V2, V2)| {
                        (m[0] - b).abs() < s[0] + 1.25 && (m[1] - a).abs() < s[1] + 0.95
                    };
                    !t.taken.iter().any(near)
                };
                if count >= most
                    || !free(self)
                    || !self.put(Furniture::Table, [b, a], [1.2, 0.9, 0.78], Faces::Door)
                {
                    continue;
                }
                count += 1;
                for side in [-0.85, 0.85] {
                    let size = [0.38, 0.38, 0.46];
                    self.put(Furniture::Stool, [b + side, a], size, Faces::Door);
                }
            }
        }
    }
}

/// The houses that would have a room if one of their sides were free.
pub(crate) fn doorless(town: &Town) -> impl Iterator<Item = &Mark> {
    town.spots.iter().filter(|spot| {
        let house = town.things.iter().find(|t| t.source == spot.source);
        let shut = house.is_some_and(|house| {
            let own = matches!(house.stand, Stand::Building(b) if !b.stilts);
            own && house.lot.is_none() && Use::of(&spot.name, &spot.kind).is_some()
        });
        let same = |r: &Room| r.id == spot.id || Some(r.house.source) == house.map(|t| t.source);
        shut && !town.rooms.iter().any(same)
    })
}

/// Gives every named house its room and its door. The spots say which houses those are.
pub(crate) fn open(r: &mut Raising<'_>, spots: &[Mark]) -> Vec<Room> {
    let mut rooms: Vec<Room> = vec![];
    let mut above: Vec<Room> = vec![];
    let solids = r.solids();
    for spot in spots {
        let Some(what) = Use::of(&spot.name, &spot.kind) else {
            continue;
        };
        let Some(n) = r.things.iter().position(|t| t.source == spot.source) else {
            continue;
        };
        let house = r.things[n];
        let Stand::Building(b) = house.stand else {
            continue;
        };
        if b.stilts || house.lot.is_some() || rooms.iter().any(|o| o.house == house) {
            continue;
        }
        // A door doesn't open onto the wall of another house or into the water. Then it is on another side.
        let free = |side: u8| {
            let frame = Frame::of(&house, side);
            [-0.1 - LINE, -LINE - 1.0, -LINE - 1.8].iter().all(|a| {
                let p = frame.at(frame.door, *a);
                solids.clear(p, BODY) && r.ground.at(p[0], p[1]).walkable()
            })
        };
        let Some(door) = (0..4).map(|k| (b.door + k) % 4).find(|side| free(*side)) else {
            continue;
        };
        let b = Building { door, ..b };
        let stand = Stand::Building(b);
        r.things[n].stand = stand;
        let house = Thing { stand, ..house };
        let frame = Frame::of(&house, door);
        let mut dice = r.dice(&format!("{}/room", spot.id));
        let mut source = r.source_of(spot.source);
        source.rule =
            Some("the room behind the door, furnished by the kind and the name of the place");
        let source = r.add_source(source);
        // "Most building interiors are white because lime is cheap to acquire" (the World Lore on Sanbi, Kingdoms.md).
        let finish = if r.layout.id == "sanbi" {
            Finish::White
        } else {
            Finish::Cream
        };
        let (things, keeper, stairs) =
            furnish(&frame, &house, (finish, door), what, source, &mut dice);
        let before = |a: f32| frame.at(frame.door, a);
        let yaw = frame.yaw();
        let side = |deep: f32, stand: f32, yaw: f32| DoorSide {
            at: before(deep),
            half: frame.hole(),
            stand: (before(stand), yaw),
        };
        r.doors.push(Door {
            way: Way::House,
            name: spot.name.clone(),
            room: rooms.len(),
            sides: [
                side(0.0, -LINE - 1.0, yaw + std::f32::consts::PI),
                side(WALL, LINE + 0.9, yaw),
            ],
            into: frame.into,
            high: Frame::high(),
            open: 0.0,
            to: 0.0,
            source,
        });
        rooms.push(Room {
            id: spot.id.clone(),
            name: spot.name.clone(),
            kind: spot.kind.clone(),
            solids: Solids::new(&things),
            things,
            people: vec![keeper],
            marks: vec![],
            away: [0.0; 2],
            chart: None,
            inner: Inner::default(),
            steps: vec![],
            wells: vec![],
            up: None,
            round: false,
            house,
            outside: None,
        });
        if let Some((foot, right)) = stairs {
            let below = Below {
                spot,
                house,
                door,
                finish,
                foot,
                right,
                hostel: what == Use::Hostel,
            };
            above.push(upstairs(r, &below, above.len()));
        }
    }
    rooms.extend(above);
    rooms
}

/// Furnishes a room. Says what is in it, who keeps it, and where its stairs begin and whether they are on the right.
fn furnish(
    f: &Frame,
    house: &Thing,
    (finish, door): (Finish, u8),
    what: Use,
    source: SourceId,
    dice: &mut Dice,
) -> (Vec<Thing>, Person, Option<(Flight, bool)>) {
    let shell = Thing {
        stand: Stand::Room { finish, door },
        w: house.w - 2.0 * WALL,
        d: house.d - 2.0 * WALL,
        high: HIGH,
        source,
        ..*house
    };
    let mut t = Furnishing {
        frame: f,
        source,
        things: vec![shell],
        taken: vec![],
    };
    // The counter is at the back, a little to one side, with somebody behind it and shelves behind them.
    let long = (f.half * if what == Use::Lender { 1.3 } else { 0.9 }).clamp(1.6, 6.0);
    let side = if dice.chance(0.5) { 1.0 } else { -1.0 };
    let b = side * (f.half - WALL - long / 2.0 - 0.9).max(0.0) * 0.6;
    let back = f.deep - WALL;
    let counter = [b, back - 1.65];
    t.put(Furniture::Counter, counter, [long, 0.6, 1.05], Faces::Door);
    t.put(
        Furniture::Shelf,
        [b, back - 0.2],
        [long, 0.4, 2.55],
        Faces::Door,
    );
    let keeper = Person {
        at: f.at(b, back - 0.9),
        way: f.into.map(|v| -v),
        look: (dice.roll() * f32::from(LOOKS)) as u8,
        step: false,
        stays: true,
        build: Build::default(),
    };
    t.keep_free([b, back - 0.9], [long / 2.0 + 0.9, 0.45]);
    let hearth = [2.0, 0.7, HIGH];
    let right = side < 0.0;
    let place = |right: bool, d: f32| {
        if right {
            f.half - WALL - d / 2.0
        } else {
            d / 2.0 + WALL - f.half
        }
    };
    let faces = |right: bool| if right { Faces::Left } else { Faces::Right };
    let sleeps = matches!(what, Use::Inn | Use::Hostel);
    let floors = match house.stand {
        Stand::Building(b) => b.floors,
        _ => 1,
    };
    let stairs = if sleeps && floors > 1 {
        let foot = [right, !right].map(|right| (t.stairs(right, finish), right));
        foot.into_iter()
            .find_map(|(foot, right)| Some((foot?, right)))
    } else {
        None
    };
    match what {
        Use::Inn => {
            // The stairs are in the corner behind the hearth.
            let deep = if stairs.is_some() { 0.36 } else { 0.5 };
            t.put(
                Furniture::Hearth,
                [place(right, 0.7), f.deep * deep],
                hearth,
                faces(right),
            );
            t.tables(12);
        }
        Use::Hostel => {
            t.along_wall(Furniture::Bed, right, [2.0, 1.0, 0.55], 0.5);
            t.put(
                Furniture::Hearth,
                [place(!right, 0.7), f.deep * 0.45],
                hearth,
                faces(!right),
            );
            t.tables(2);
        }
        Use::Shop => {
            t.along_wall(Furniture::Shelf, true, [1.8, 0.4, 2.55], 0.2);
            t.along_wall(Furniture::Barrel, false, [0.7, 0.7, 0.95], 0.1);
            t.tables(1);
        }
        Use::Workshop => {
            t.put(
                Furniture::Hearth,
                [place(right, 0.7), f.deep * 0.5],
                hearth,
                faces(right),
            );
            t.along_wall(Furniture::Barrel, !right, [0.7, 0.7, 0.95], 0.5);
            let bench = [2.2f32.min(f.half), 0.9, 0.9];
            let benches = (f.half / 3.4).floor().max(1.0);
            for k in 0..benches as i32 {
                let b = ((k as f32 + 0.5) / benches * 2.0 - 1.0) * f.half;
                t.put(Furniture::Counter, [b, f.deep * 0.48], bench, Faces::Door);
            }
        }
        Use::Lender => {
            t.along_wall(Furniture::Shelf, right, [1.8, 0.4, 2.55], 0.4);
            t.tables(1);
        }
        Use::Hall => {
            t.along_wall(Furniture::Shelf, right, [1.8, 0.4, 2.55], 1.4);
            t.tables(8);
        }
    }
    (t.things, keeper, stairs)
}

impl Room {
    /// Is a spot within the walls of its house?
    pub fn holds(&self, p: V2) -> bool {
        let t = &self.house;
        let (s, c) = t.turn.sin_cos();
        let d = [p[0] - t.x, p[1] - t.z];
        let own = [d[0] * c + d[1] * s, d[1] * c - d[0] * s];
        if self.round {
            return own[0].hypot(own[1]) < t.w / 2.0;
        }
        own[0].abs() < t.w / 2.0 && own[1].abs() < t.d / 2.0
    }

    /// Its floor inside of the walls: where it is, how large, and how high its ceiling.
    pub fn floor(&self) -> Thing {
        Thing {
            w: self.house.w - 2.0 * WALL,
            d: self.house.d - 2.0 * WALL,
            ..self.house
        }
    }

    /// Where somebody has to stand who would be in its walls or its furniture. Whoever is up on the stairs passes over what
    /// stands under them.
    pub(crate) fn push_out(&self, p: V2, up: f32, body: f32) -> Option<V2> {
        let t = &self.house;
        let (s, c) = t.turn.sin_cos();
        let d = [p[0] - t.x, p[1] - t.z];
        let own = [d[0] * c + d[1] * s, d[1] * c - d[0] * s];
        let most = [t.w, t.d].map(|v| v / 2.0 - WALL - body);
        let near = if self.round {
            let part = (most[0] / own[0].hypot(own[1]).max(1e-3)).min(1.0);
            own.map(|v| v * part)
        } else {
            [0, 1].map(|i| own[i].clamp(-most[i], most[i]))
        };
        if near != own {
            // A hair farther in, so that it doesn't happen again at once.
            let near = near.map(|v| v * 0.9999);
            return Some([
                t.x + near[0] * c - near[1] * s,
                t.z + near[0] * s + near[1] * c,
            ]);
        }
        self.push_out_of_things(p, up, body)
    }

    /// The same for its furniture alone. It isn't in the way of whoever is up on the stairs.
    pub(crate) fn push_out_of_things(&self, p: V2, up: f32, body: f32) -> Option<V2> {
        if up > crate::wells::OVER {
            return None;
        }
        let near = self.solids.near(p, body);
        near.into_iter().find_map(|s: &Solid| s.push_out(p, body))
    }

    /// The house or the tower that it is in, as it stands in the street.
    pub fn house(&self) -> &Thing {
        self.outside.as_ref().unwrap_or(&self.house)
    }
}

impl Town {
    /// Where one stands who has just come in to a named house, and which way one looks.
    pub fn enter(&self, id: &str) -> Option<(V2, f32)> {
        let room = self.rooms.iter().position(|r| r.id == id)?;
        let doors = self.doors.iter().filter(|d| !matches!(d.way, Way::Leaf(_)));
        let doors = doors.map(|d| d.sides[1].stand);
        let ways = doors.chain(self.passages.iter().map(|p| p.to));
        let through = ways.into_iter().find(|to| self.room_at(to.0) == Some(room));
        through.or_else(|| self.head_of_the_stairs(room))
    }

    /// The number of the room a spot is in. The floors over the ground lie beside the town, where the land around it is
    /// too: for somebody who is out there, there are none ([`Town::out`]).
    pub fn room_at(&self, p: V2) -> Option<usize> {
        if self.out && self.ground.index(p[0], p[1]).is_none() {
            return None;
        }
        self.rooms.iter().position(|r| r.holds(p))
    }

    /// Where somebody really is: a floor over the ground lies beside the town, and its building doesn't.
    pub fn really_at(&self, p: [f64; 2]) -> [f64; 2] {
        let away = self
            .room_at(p.map(|v| v as f32))
            .map_or([0.0; 2], |n| self.rooms[n].away);
        [0, 1].map(|i| p[i] - f64::from(away[i]))
    }

    /// Can one stand on the ground here? What stands on it doesn't count.
    pub fn holds(&self, p: V2) -> bool {
        self.room_at(p).is_some() || self.ground.at(p[0], p[1]).walkable()
    }

    /// Is there open sky over this spot, up to the edge of the land?
    pub fn open_sky(&self, p: V2) -> bool {
        let g = &self.ground;
        // Nobody sees beyond the edge from here, so one doesn't fly quite as far.
        const EDGE: f32 = 6.0;
        let within = |v: f32, from: f32, cells: usize| {
            v > from + EDGE && v < from + cells as f32 * g.cell - EDGE
        };
        within(p[0], g.x0, g.w) && within(p[1], g.z0, g.h) && self.under_the_sky(p)
    }

    /// The same for somebody who can go on over the edge.
    pub fn under_the_sky(&self, p: V2) -> bool {
        let g = &self.ground;
        g.at(p[0], p[1]) != crate::Kind::Air
            && !(self.cave && !self.before_the_mountain(p))
            && !self.in_a_hall(p)
    }

    /// Is this spot in one of the halls inside a mountain with steps? They lie in its middle, and whoever is out on the
    /// mountain is over them.
    fn in_a_hall(&self, p: V2) -> bool {
        !self.out && self.plan.indoors(p)
    }

    /// Could somebody at one spot see the other at all? Not into the mountain, nor out of it or from one of its halls into
    /// another.
    pub fn in_reach(&self, from: V2, to: V2) -> bool {
        let hall = |p: V2| {
            self.plan
                .on_steps()
                .then(|| crate::halls::hall_at(p))
                .flatten()
        };
        let here = hall(from).filter(|_| !self.out);
        here == hall(to)
    }

    /// Is there neither sky nor weather here?
    pub fn indoors(&self, p: V2) -> bool {
        let room = self.room_at(p).map(|n| &self.rooms[n]);
        self.under_the_mountain(p) || room.is_some_and(|r| r.up.is_none())
    }

    /// Does this spot lie inside a mountain, also when a house stands around it?
    pub fn under_the_mountain(&self, p: V2) -> bool {
        (self.cave && !self.before_the_mountain(p)) || self.in_a_hall(p)
    }
}
