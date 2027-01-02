//! A town cut into squares, so that only what is near the eye is ever drawn.

use crate::blocks::{self, FEW_SLICES, SLICES};
use crate::{Air, Bodies, Body, Camera, Mesh};
use std::collections::BTreeMap;
use std::sync::Arc;
use town::{Door, Shape, Stand, Thing, Town, V2, Way, Well};

/// How wide a square is, in metres.
pub const SQUARE: f32 = 64.0;

/// The address of a square: how many squares east and south of the town's middle.
pub type Square = (i32, i32);

/// The first half of the address of a room, and the second is its number: [`PARTS`] times, with the
/// part of the floor that the eye is in, all of that twice, and one more in the night. No square lies there.
const ROOM: i32 = i32::MIN;
/// How many parts of a floor a room's number leaves space for.
const PARTS: i32 = 64;

/// The first half of the address of a model of the Atlas, and the second is the number of its thing: four times, and one
/// more for the light model, two for its blocks, or three for the whole model without the light around it. No square lies there either.
const MODEL: i32 = i32::MIN + 1;
const LIGHT: i32 = 1;
const BLOCKS: i32 = 2;
const CLOSE: i32 = 3;

/// The first half of the address of whatever stands in rows in one square, all of it in blocks, and the second is its place
/// in the list of them: twice, and one more for as few blocks as can be.
const ROWS: i32 = i32::MIN + 2;

/// The first half of the address of the floor that one sees through a hole in this one, or in its ceiling. The second is
/// the number of the room that one is in, [`SHAFT`] times, with which of the floors over and under it that is, all of that
/// twice, and one more in the night.
const WELL: i32 = i32::MIN + 3;
/// How many other floors one sees at most.
const SHAFT: usize = 4;

/// From this far on one sees the light model of something in a row, and from here on its blocks, in metres.
const ROW_LIGHT_FROM: f32 = 6.0;
/// Closer than this the light around a lamp is only large squares before one's eyes.
const HALO_FROM: f32 = 3.5;
const ROW_BLOCKS_FROM: f32 = 15.0;
/// From here on a row has as few blocks as can be.
const ROW_FEW_FROM: f32 = 110.0;

/// From this far on, in metres, one sees the light model of a thing that has one.
const LIGHT_FROM: f32 = 60.0;

/// Where the lamps of a town are, and how high that is on its hills: the middle of whatever glows in a model, and the lamps
/// beside the doors of its houses.
fn glowing(town: &Town) -> Vec<[f32; 3]> {
    let middles: Vec<Option<[f32; 3]>> = (town.models.iter())
        .map(|m| crate::mesh::middle_of_its_light(m.shape.light()))
        .collect();
    (town.things.iter())
        .filter_map(|t| match t.stand {
            Stand::Model(n) => middles[usize::from(n)].map(|[x, y, z]| {
                let [east, south] = town::turned(t, [x, z]);
                [east, y, south]
            }),
            Stand::Building(b) if b.lamp => Some(crate::mesh::light_of_a_door(t, b)),
            _ => None,
        })
        .map(|[x, y, z]| [x, y + town.rise([x, z]), z])
        .collect()
}

fn square_of(t: &Thing) -> Square {
    let cell = |v: f32| (v / SQUARE).floor() as i32;
    (cell(t.x), cell(t.z))
}

/// A town, ready to be painted.
#[derive(Debug, Clone)]
pub struct Scene {
    /// The town itself.
    pub town: Town,
    /// Is it night outside? One sees that through the windows of a room.
    pub dark: bool,
    /// How much farther than usual one sees the models themselves: [`crate::Quality`].
    pub detail: f32,
    /// What is loaded of the town's [`Town::outfits`], in the same order.
    pub bodies: Vec<Option<Arc<Body>>>,
    squares: BTreeMap<Square, Vec<u32>>,
    /// The things that the Atlas has a model of. Each is on its own, for it is painted in one way or another.
    models: Vec<u32>,
    /// What stands in rows, like the lamps of Sanbi, sorted into squares. There are thousands of them, so those far away are
    /// painted square by square.
    rows: Vec<(Square, Vec<u32>)>,
    /// What stands in rows in a few blocks, by the number of its model.
    blocks: BTreeMap<u16, [atlas::Model; 2]>,
    /// The things that something rises from.
    rising: Vec<Thing>,
    /// The houses with a door that opens, by the number of the house's thing, and the number of the door.
    houses: BTreeMap<u32, usize>,
    /// The ground of its hills.
    hills: Vec<crate::Corner>,
    /// Where its models glow once lamps are lit: [`Scene::lamps`].
    pub(crate) glowing: Vec<[f32; 3]>,
}

/// What moves in a picture, on both sides of the doors: each has its own light.
#[derive(Debug, Clone, Default)]
pub struct Moving {
    /// In the street.
    pub street: Mesh,
    /// In the rooms.
    pub rooms: Mesh,
}

/// What an eye could see.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    /// The squares of the street, near ones first. Nothing for somebody in a room whose door is shut, who doesn't see the
    /// sky either.
    pub street: Option<Vec<Square>>,
    /// The rooms: the one around the eye, and those behind doors that stand open.
    pub rooms: Vec<Square>,
}

impl Scene {
    /// Dresses its people in what is loaded. Those whose models came earlier stay as they are.
    pub fn meet(&mut self, known: &Bodies) {
        self.bodies.resize(self.town.outfits.len(), None);
        for (outfit, body) in self.town.outfits.iter().zip(&mut self.bodies) {
            if body.is_none() {
                *body = known.dress(outfit).map(Arc::new);
            }
        }
    }

    /// Makes the rooms of a home whose door somebody opens, by the number of its house among the town's things. Says which
    /// door that is, and which square of the street has its house: it has a hole in its wall now, so whoever keeps the
    /// triangles of that has to make them anew.
    pub fn open_home(&mut self, house: usize) -> Option<(usize, Square)> {
        let door = self.town.open_home(house)?;
        self.houses.insert(house as u32, door);
        Some((door, square_of(&self.town.things[house])))
    }

    /// Sorts a town's things into squares.
    pub fn new(town: Town) -> Scene {
        let mut squares: BTreeMap<Square, Vec<u32>> = BTreeMap::new();
        let mut models = vec![];
        let mut rows: BTreeMap<Square, Vec<u32>> = BTreeMap::new();
        let mut few_blocks = BTreeMap::new();
        for (n, t) in town.things.iter().enumerate() {
            if let Stand::Model(m) = t.stand {
                let model = &town.models[usize::from(m)];
                if model.row {
                    let few =
                        || [SLICES, FEW_SLICES].map(|n| blocks::blocks(model.shape.light(), n));
                    few_blocks.entry(m).or_insert_with(few);
                    rows.entry(square_of(t)).or_default().push(n as u32);
                } else {
                    models.push(n as u32);
                }
                continue;
            }
            let at = square_of(t);
            squares.entry(at).or_default().push(n as u32);
        }
        // Far from a city's streets there are only trees, and those grow when somebody comes near.
        let mut last = None;
        for [x, z] in town.wilds() {
            let cell = |v: f32| (v / SQUARE).floor() as i32;
            let at = (cell(x), cell(z));
            if last.replace(at) != Some(at) {
                squares.entry(at).or_default();
            }
        }
        let moves = |t: &&Thing| matches!(t.stand, Stand::Sight(s) if s.moves());
        let doors = town.doors.iter().enumerate();
        let houses = doors
            .filter(|(_, d)| d.way == Way::House)
            .filter_map(|(n, d)| {
                let house = town.rooms[d.room].house();
                Some((town.things.iter().position(|t| t == house)? as u32, n))
            });
        Scene {
            houses: houses.collect(),
            hills: crate::hills::ground(&town),
            glowing: glowing(&town),
            rising: town.things.iter().filter(moves).copied().collect(),
            town,
            dark: false,
            detail: 1.0,
            bodies: vec![],
            squares,
            models,
            rows: rows.into_iter().collect(),
            blocks: few_blocks,
        }
    }

    /// What the eye could see. From a room one sees the street only through its open door, and from the street a room only
    /// through that too.
    pub fn in_sight(&self, camera: &Camera) -> Seen {
        let own = self.town.room_around(camera.eye);
        let street = self.shows_the_street(camera);
        let mut rooms = own.map_or(vec![], |n| self.around(n, camera));
        if street {
            let open = self.open_doors(camera).map(|d| d.room);
            let open = open.filter(|n| Some(*n) != own);
            rooms.extend(open.map(|n| (ROOM, n as i32 * PARTS * 2 + i32::from(self.dark))));
        }
        Seen {
            street: street.then(|| self.street(camera)),
            rooms,
        }
    }

    /// Does one see the street from here: from the street itself, or from a room whose door to it isn't shut?
    pub fn shows_the_street(&self, camera: &Camera) -> bool {
        let room = self.town.room_around(camera.eye);
        room.is_none_or(|n| self.open_doors(camera).any(|d| d.room == n))
    }

    /// The doors of houses that aren't shut and aren't far away.
    pub(crate) fn open_doors(&self, camera: &Camera) -> impl Iterator<Item = &Door> {
        const FAR: f32 = 80.0;
        let [x, _, z] = camera.eye;
        let doors = self.houses.values().map(|n| &self.town.doors[*n]);
        doors.filter(move |d| {
            let at = d.sides[0].at;
            d.open != 0.0 && (at[0] - x).hypot(at[1] - z) < FAR
        })
    }

    /// Where one would stand on the other side of the open doors in sight: in the street, for an eye in a room, and in each
    /// of the rooms. The eye's own side is left out.
    pub fn beyond_the_doors(&self, camera: &Camera) -> (Option<V2>, Vec<V2>) {
        if !self.shows_the_street(camera) {
            return (None, vec![]);
        }
        let own = self.town.room_around(camera.eye);
        let out = self.open_doors(camera).find(|d| Some(d.room) == own);
        let others = self.open_doors(camera).filter(|d| Some(d.room) != own);
        (
            out.map(|d| d.sides[0].stand.0),
            others.map(|d| d.sides[1].stand.0).collect(),
        )
    }

    /// The room around the eye, and the floor that one sees from it through a hole.
    fn around(&self, room: usize, camera: &Camera) -> Vec<Square> {
        // One part of a floor has its models with all of their corners: the one that the eye is in.
        let inside = &self.town.rooms[room];
        let part = inside.chamber_at([camera.eye[0], camera.eye[2]]);
        let part = part.map_or(0, |n| (n as i32 + 1).min(PARTS - 1));
        let square = (room as i32 * PARTS + part) * 2 + i32::from(self.dark);
        let mut seen = vec![(ROOM, square)];
        for k in 0..self.shaft(room).len() {
            let floor = (room * SHAFT + k) as i32;
            seen.push((WELL, floor * 2 + i32::from(self.dark)));
        }
        seen
    }

    /// The squares of the street with something this near a spot, wherever the eye looks.
    pub(crate) fn around_a_spot(&self, at: V2, reach: f32) -> Vec<Square> {
        let near = |p: V2, more: f32| {
            (p[0] - at[0]).hypot(p[1] - at[1]) < reach + more && self.town.in_reach(at, p)
        };
        let middle = |(i, j): Square| [i, j].map(|n| (n as f32 + 0.5) * SQUARE);
        let [low, high] = [-1.0, 1.0].map(|s| {
            let edge = at.map(|v| ((v + s * (reach + SQUARE)) / SQUARE).floor() as i32);
            (edge[0], edge[1])
        });
        let squares = (self.squares.range((low.0, i32::MIN)..=(high.0, i32::MAX)))
            .filter(|(s, _)| (low.1..=high.1).contains(&s.1) && near(middle(**s), SQUARE * 0.71))
            .map(|(s, _)| *s);
        let models = (self.models.iter())
            .filter(|n| {
                let t = &self.town.things[**n as usize];
                near([t.x, t.z], t.w.hypot(t.d) / 2.0)
            })
            .map(|n| {
                let light = self.shape(&self.town.things[*n as usize]);
                let light = light.is_some_and(|s| s.light.is_some());
                (MODEL, *n as i32 * 4 + i32::from(light) * LIGHT)
            });
        let rows = (self.rows.iter().enumerate())
            .filter(|(_, (s, _))| near(middle(*s), SQUARE * 0.71))
            .map(|(k, _)| (ROWS, k as i32 * 2));
        squares.chain(models).chain(rows).collect()
    }

    /// The squares of the street with something in them, near ones first.
    fn street(&self, camera: &Camera) -> Vec<Square> {
        // A little more than half a square's diagonal: a house stands over its square's border.
        const REACH: f32 = SQUARE * 0.71 + 30.0;
        let reach = ((camera.far + REACH) / SQUARE).ceil() as i32;
        let (cx, cz) = (
            (camera.eye[0] / SQUARE).floor() as i32,
            (camera.eye[2] / SQUARE).floor() as i32,
        );
        // Whoever sees farther than the town is wide goes through its squares, and not through those around it.
        let mut seen: Vec<(i32, Square)> = (self.squares)
            .range((cx - reach, i32::MIN)..=(cx + reach, i32::MAX))
            .map(|(s, _)| *s)
            .filter(|(_, j)| (cz - reach..=cz + reach).contains(j))
            .filter(|(i, j)| {
                let middle = |n: i32| (n as f32 + 0.5) * SQUARE;
                // The quickest question first: a city has thousands of squares.
                if !camera.sees(middle(*i), middle(*j), REACH) {
                    return false;
                }
                let here = [camera.eye[0], camera.eye[2]];
                // No square has things from two parts of a town in it, so its first one speaks for all.
                let first = self.squares[&(*i, *j)].first();
                let mid = [middle(*i), middle(*j)];
                let at = first.map_or(mid, |n| {
                    let t = &self.town.things[*n as usize];
                    [t.x, t.z]
                });
                self.town.in_reach(here, at) && !self.town.hides(here, mid, SQUARE / 2.0)
            })
            .map(|s| ((s.0 - cx).pow(2) + (s.1 - cz).pow(2), s))
            .collect();
        for n in &self.models {
            let t = &self.town.things[*n as usize];
            let here = [camera.eye[0], camera.eye[2]];
            let away = (t.x - here[0]).hypot(t.z - here[1]);
            let reach = t.w.hypot(t.d) / 2.0;
            let sees = away < camera.far + reach
                && camera.sees(t.x, t.z, reach)
                && self.town.in_reach(here, [t.x, t.z])
                && !self.town.hides(here, [t.x, t.z], reach);
            if sees {
                let light = away > LIGHT_FROM * self.detail
                    && self.shape(t).is_some_and(|s| s.light.is_some());
                let square = (MODEL, *n as i32 * 4 + i32::from(light) * LIGHT);
                seen.push(((away / SQUARE).powi(2) as i32, square));
            }
        }
        for (k, ((i, j), things)) in self.rows.iter().enumerate() {
            let mid = [*i, *j].map(|n| (n as f32 + 0.5) * SQUARE);
            let here = [camera.eye[0], camera.eye[2]];
            let t = &self.town.things[things[0] as usize];
            const REACH: f32 = SQUARE * 0.71 + 2.0;
            let sees = (mid[0] - here[0]).hypot(mid[1] - here[1]) < camera.far + REACH
                && camera.sees(mid[0], mid[1], REACH)
                && self.town.in_reach(here, [t.x, t.z])
                && !self.town.hides(here, mid, SQUARE / 2.0);
            if !sees {
                continue;
            }
            // What is a few blocks usually is only that farther away, in a finer picture.
            let [light_from, blocks_from, few_from] =
                [ROW_LIGHT_FROM, ROW_BLOCKS_FROM, ROW_FEW_FROM].map(|v| v * self.detail);
            let few = (mid[0] - here[0])
                .hypot(mid[1] - here[1])
                .hypot(camera.eye[1])
                > few_from;
            // Something in a row next to whoever looks is painted on its own, and then so is all the rest of its square.
            let far = (i - cx).pow(2) + (j - cz).pow(2);
            let up = camera.eye[1];
            let away = |n: &u32| {
                let t = &self.town.things[*n as usize];
                let flat = (t.x - here[0]).hypot(t.z - here[1]);
                flat.hypot((up - t.high).max(0.0))
            };
            if things.iter().all(|n| away(n) > blocks_from) {
                seen.push((far, (ROWS, k as i32 * 2 + i32::from(few))));
                continue;
            }
            for n in things {
                let t = &self.town.things[*n as usize];
                let how = match away(n) {
                    v if v > blocks_from => BLOCKS,
                    v if v > light_from => LIGHT,
                    v if v > HALO_FROM => 0,
                    _ => CLOSE,
                };
                if camera.sees(t.x, t.z, t.w) {
                    seen.push((far, (MODEL, *n as i32 * 4 + how)));
                }
            }
        }
        seen.sort_unstable();
        seen.into_iter().map(|s| s.1).collect()
    }

    /// The triangles of one square.
    pub fn mesh(&self, square: Square) -> Mesh {
        let mut mesh = self.on_the_level(square);
        mesh.on_hills(&self.town);
        mesh
    }

    /// The same, as if the town had no hills.
    fn on_the_level(&self, square: Square) -> Mesh {
        let mut mesh = Mesh::default();
        if square.0 == ROOM {
            let (n, part) = (square.1 / (2 * PARTS), square.1 / 2 % PARTS);
            if (n as usize) < self.town.rooms.len() {
                self.room(
                    &mut mesh,
                    n as usize,
                    (part as usize).checked_sub(1),
                    |_| true,
                );
            }
            if square.1 % 2 == 1 {
                mesh.night_falls();
            }
            return mesh;
        }
        if square.0 == WELL {
            let floor = square.1 as usize / 2;
            self.through_the_well(&mut mesh, floor / SHAFT, floor % SHAFT);
            if square.1 % 2 == 1 {
                mesh.night_falls();
            }
            return mesh;
        }
        if square.0 == MODEL {
            let t = &self.town.things[square.1 as usize / 4];
            match (square.1 % 4, self.shape(t)) {
                (BLOCKS, _) => self.in_blocks(&mut mesh, t, false),
                (how, Some(shape)) => {
                    mesh.model(
                        t,
                        if how == LIGHT {
                            shape.light()
                        } else {
                            &shape.model
                        },
                    );
                    if how != CLOSE {
                        mesh.shine(t, shape.light(), true);
                    }
                }
                (_, None) => {}
            }
            return mesh;
        }
        if square.0 == ROWS {
            for n in &self.rows[square.1 as usize / 2].1 {
                self.in_blocks(&mut mesh, &self.town.things[*n as usize], square.1 % 2 == 1);
            }
            return mesh;
        }
        for n in self.squares.get(&square).into_iter().flatten() {
            let t = &self.town.things[*n as usize];
            match t.stand {
                Stand::Shop(n) => mesh.shop(t, &self.town.fronts[usize::from(n)].1),
                Stand::Stall(k) => mesh.stall(t, &self.town.fronts[usize::from(k)].1),
                Stand::Building(b) => {
                    let door = self.houses.get(n).map(|d| &self.town.doors[*d]);
                    mesh.building(t, b, door);
                }
                _ => mesh.stand(t),
            }
        }
        let low = [square.0, square.1].map(|n| n as f32 * SQUARE);
        for t in self.town.wild_trees(low, low.map(|v| v + SQUARE)) {
            mesh.stand(&t);
        }
        mesh
    }

    /// What is in a room, seen from one part of it.
    fn room(&self, mesh: &mut Mesh, n: usize, part: Option<usize>, shows: impl Fn(&Thing) -> bool) {
        let room = &self.town.rooms[n];
        for t in room.things.iter().filter(|t| shows(t)) {
            match t.stand {
                Stand::Wall(n) | Stand::Face(n) => mesh.face(t, &room.inner.faces[usize::from(n)]),
                Stand::Fitting { model, up, fit } => {
                    let shape = &self.town.models[usize::from(model)].shape;
                    let near = part.is_some_and(|n| room.in_chamber(n, [t.x, t.z]));
                    let model = if near { &shape.model } else { shape.light() };
                    mesh.fitting(t, model, up, fit);
                }
                Stand::Room { finish, door } => {
                    let mut doors = self.town.doors.iter();
                    let own = doors.find(|d| d.way == Way::House && d.room == n);
                    mesh.room(t, finish, door, own);
                }
                Stand::Storey(floor) => {
                    let mut doors = self.town.doors.iter();
                    let own = doors.find(|d| d.way == Way::House && d.room == n);
                    mesh.storey(t, &floor, own);
                }
                _ => mesh.stand(t),
            }
        }
    }

    /// The floors that one sees through holes from a room, near ones first: the number of each is in `other`, and the rest
    /// says how far it lies from here.
    fn shaft(&self, n: usize) -> Vec<Well> {
        let rooms = &self.town.rooms;
        let mut found: Vec<Well> = rooms.get(n).map_or(vec![], |r| r.wells.clone());
        let mut at = 0;
        while at < found.len() && found.len() < SHAFT {
            let from = found[at].clone();
            for well in &rooms[from.other].wells {
                let known = well.other == n || found.iter().any(|f| f.other == well.other);
                if !known && found.len() < SHAFT {
                    let back = |p: &[f32; 2]| [0, 1].map(|i| p[i] - from.shift[i]);
                    found.push(Well {
                        hole: well.hole.iter().map(back).collect(),
                        other: well.other,
                        shift: [0, 1].map(|i| from.shift[i] + well.shift[i]),
                        rise: from.rise + well.rise,
                    });
                }
            }
            at += 1;
        }
        found
    }

    /// The part of another floor that a hole leads to, where it really is. Its doors stay shut.
    fn through_the_well(&self, mesh: &mut Mesh, n: usize, which: usize) {
        let shaft = self.shaft(n);
        let Some(well) = shaft.get(which) else {
            return;
        };
        let other = &self.town.rooms[well.other];
        let there = |at: [f32; 2]| [at[0] + well.shift[0], at[1] + well.shift[1]];
        let part = other.chamber_at(there(town::middle(&well.hole)));
        self.room(mesh, well.other, part, |t| {
            part.is_none_or(|n| other.in_chamber(n, [t.x, t.z]))
        });
        for leaf in &other.inner.leaves {
            if part.is_none_or(|n| other.in_chamber(n, [leaf.door.x, leaf.door.z])) {
                mesh.leaf(self, leaf, 0.0);
            }
        }
        for v in &mut mesh.corners {
            v.at[0] -= well.shift[0];
            v.at[1] += well.rise;
            v.at[2] -= well.shift[1];
        }
    }

    /// How high the ground lies for this eye, in metres: over a hole in the floor it is one floor lower.
    pub fn ground(&self, camera: &Camera) -> f32 {
        // A mountain with steps has no level ground between them. Each step is painted as a hill is.
        let here = [camera.eye[0], camera.eye[2]];
        if self.town.plan.on_steps() && !self.town.under_the_mountain(here) {
            return camera.eye[1] + 1.0;
        }
        let room = self.town.room_around(camera.eye);
        let shaft = room.map_or(vec![], |n| self.shaft(n));
        let low = shaft.iter().map(|w| w.rise).fold(0.0, f32::min);
        // The level ground of the town lies lower than a house on a hill.
        let up = self.town.rise([camera.eye[0], camera.eye[2]]);
        if low < 0.0 { (low + up).min(0.0) } else { 0.0 }
    }

    /// The part of the land that the ground of the town takes the place of: west, north, east and south, seen from `at`.
    /// Nothing for a town on the steps of a mountain, because the mountain is between them.
    pub fn instead(&self, at: [f32; 2]) -> [f32; 4] {
        if self.town.plan.on_steps() {
            return [1.0, 1.0, -1.0, -1.0];
        }
        let mut open = self.town.ground.oblong(at);
        // The mountain of the land lies over the town inside of it.
        if let Some([door, into]) = self.town.main_door() {
            let k = usize::from(into[1] != 0.0);
            let foot = door[k] + at[k] - into[k] * town::FOOT;
            open[if into[k] < 0.0 { k } else { k + 2 }] = foot;
        }
        open
    }

    /// Who is on the floors that one sees through holes from this one, as they are seen from here, and how much higher they
    /// are.
    pub fn beyond_the_well(
        &self,
        eye: [f32; 3],
        far: f32,
        seconds: f64,
        hour: f32,
    ) -> Vec<(Vec<town::Person>, f32)> {
        let room = self.town.room_around(eye);
        let shaft = room.map_or(vec![], |n| self.shaft(n));
        let floor = |well: Well| {
            let there = [eye[0] + well.shift[0], eye[2] + well.shift[1]];
            let mut people = self.town.people(there, far, seconds, hour);
            for p in &mut people {
                p.at = [p.at[0] - well.shift[0], p.at[1] - well.shift[1]];
            }
            (people, well.rise)
        };
        shaft.into_iter().map(floor).collect()
    }

    /// The models that stand in the town, by the numbers of their things.
    pub(crate) fn models(&self) -> impl Iterator<Item = (i32, Mesh)> {
        self.models.iter().map(|n| {
            let n = *n as i32;
            (n, self.mesh((MODEL, n * 4)))
        })
    }

    /// What stands in rows in one square.
    pub(crate) fn row(&self, square: Square) -> Option<Mesh> {
        let k = self.rows.binary_search_by_key(&square, |r| r.0).ok()?;
        Some(self.mesh((ROWS, k as i32 * 2)))
    }

    /// How far away a square of the street begins, in metres. A room is always near.
    pub fn away(&self, square: Square, camera: &Camera) -> f32 {
        let from = |x: f32, z: f32| (x - camera.eye[0]).hypot(z - camera.eye[2]);
        let whole = |(i, j): Square| {
            let [x, z] = [i, j].map(|n| (n as f32 + 0.5) * SQUARE);
            from(x, z) - SQUARE * 0.71
        };
        match square {
            (ROOM | WELL, _) => 0.0,
            (MODEL, n) => {
                let t = &self.town.things[n as usize / 4];
                from(t.x, t.z)
            }
            (ROWS, n) => whole(self.rows[n as usize / 2].0),
            own => whole(own),
        }
    }

    /// Is this next to nothing to make ready? Then it never waits for its turn, or a lamp would be gone for a moment
    /// whenever one comes near its row.
    pub fn small(square: Square) -> bool {
        square.0 == MODEL
    }

    fn in_blocks(&self, mesh: &mut Mesh, t: &Thing, few: bool) {
        if let Stand::Model(n) = t.stand
            && let Some(blocks) = self.blocks.get(&n)
        {
            let model = &blocks[usize::from(few)];
            mesh.model(t, model);
            mesh.shine(t, model, false);
        }
    }

    /// The model that stands for a thing.
    fn shape(&self, t: &Thing) -> Option<&Shape> {
        match t.stand {
            Stand::Model(n) => Some(&self.town.models[usize::from(n)].shape),
            _ => None,
        }
    }

    /// Adds the smoke, the steam and the flames of the street at one moment, for an eye at one spot and in
    /// a wind. And what one still sees beyond where everything else ends.
    pub fn rising(&self, moving: &mut Mesh, camera: &Camera, wind: [f32; 2], seconds: f64) {
        if self.shows_the_street(camera) {
            let eye = [camera.eye[0], camera.eye[2]];
            moving.rising(&self.rising, eye, camera.far, wind, seconds);
            moving.beyond(&self.rising, camera.eye, camera.far);
        }
    }

    /// Adds the rain or the snow around the eye. It falls in the street and in no house, also where one sees into one, and
    /// from a room one sees it fall before the door.
    pub fn falling(&self, street: &mut Mesh, air: &Air, camera: &Camera, seconds: f64) {
        let own = self.town.room_around(camera.eye);
        let mut eye = camera.eye;
        if let Some(d) = self.open_doors(camera).find(|d| Some(d.room) == own) {
            [eye[0], eye[2]] = d.sides[0].stand.0;
        }
        let mut falls = Mesh::default();
        falls.falling(air, eye, seconds);
        let open = self.open_doors(camera).map(|d| &self.town.rooms[d.room]);
        let open: Vec<&town::Room> = open.collect();
        for drop in falls.corners.as_chunks::<3>().0 {
            let [x, _, z] = drop[0].at;
            if !open.iter().any(|r| r.holds([x, z])) {
                street.corners.extend(drop);
            }
        }
    }

    /// The ground of the town's hills, three corners to a triangle, in the metres of the town.
    pub fn hills(&self) -> &[crate::Corner] {
        &self.hills
    }

    /// How many squares have something in them.
    pub fn squares(&self) -> usize {
        self.squares.len()
    }
}
